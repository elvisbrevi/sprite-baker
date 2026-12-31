//! Run with cargo test --test end_to_end -- --ignored on a host with Blender.
use image::{AnimationDecoder, codecs::gif::GifDecoder};
use serde_json::Value;
use std::process::{Command, Output};
use std::{fs::File, io::BufReader};

fn run(args: &[&str]) -> Output {
    Command::new(std::env::var_os("CARGO_BIN_EXE_sprite-baker").unwrap())
        .args(args)
        .output()
        .unwrap()
}

fn cli(args: &[&str]) -> Value {
    let result = run(args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).expect("stdout must contain only JSON")
}

#[test]
fn help_and_invalid_parameters() {
    let bin = std::env::var_os("CARGO_BIN_EXE_sprite-baker").unwrap();
    assert!(
        Command::new(&bin)
            .args(["bake", "--help"])
            .output()
            .unwrap()
            .status
            .success()
    );
    for args in [
        ["--frames", "0"],
        ["--columns", "9"],
        ["--size", "4096"],
        ["--elevation", "91"],
    ] {
        let result = Command::new(&bin)
            .args(["bake", "examples/fox.glb"])
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
    }
}

#[test]
#[ignore = "requires Blender and Cycles"]
fn renders_demo_clips() {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().to_str().unwrap();
    for (model, requested, name) in [
        ("examples/courier.glb", "jumping", "Jump"),
        ("examples/rover.blend", "driving", "Drive"),
        ("examples/fox.glb", "running", "Run"),
    ] {
        let info = cli(&["inspect", model]);
        assert!(
            info["clips"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["name"] == name)
        );
        let manifest = cli(&[
            "bake",
            model,
            "--clip",
            requested,
            "--frames",
            "3",
            "--size",
            "64",
            "--columns",
            "2",
            "--samples",
            "2",
            "--yaw",
            "25",
            "--format",
            "png,jpg,webp,gif,gif-sheet,frames",
            "--out",
            out,
        ]);
        assert_eq!(manifest["clip"], name);
        assert_eq!(manifest["frames"][2]["y"], 64);
        let files = manifest["files"].as_array().unwrap();
        let path = |i: usize| files[i].as_str().unwrap();
        assert_eq!(files.len(), 8);
        let atlas = image::open(path(0)).unwrap().into_rgba8();
        assert_eq!(atlas.dimensions(), (128, 128));
        assert_eq!(atlas.get_pixel(0, 0)[3], 0);
        assert!(atlas.pixels().any(|p| p[3] > 200));
        assert!(
            image::imageops::crop_imm(&atlas, 64, 64, 64, 64)
                .to_image()
                .pixels()
                .all(|p| p[3] == 0)
        );
        assert_ne!(
            std::fs::read(path(5)).unwrap(),
            std::fs::read(path(6)).unwrap()
        );
        for i in [1, 2] {
            assert_eq!(image::image_dimensions(path(i)).unwrap(), (128, 128));
        }
        for (idx, count) in [(3, 3), (4, 1)] {
            let gif = GifDecoder::new(BufReader::new(File::open(path(idx)).unwrap())).unwrap();
            assert_eq!(gif.into_frames().collect_frames().unwrap().len(), count);
        }
    }
}

#[test]
#[ignore = "requires Blender and Cycles"]
fn fitted_clips_share_scale_and_origin() {
    let folder = tempfile::tempdir().unwrap();
    let bake = |clip: &str, more: &[&str]| {
        let mut args = vec!["bake", "examples/courier.glb", "--clip", clip];
        args.extend(["--size", "64", "--samples", "1", "--out"]);
        args.push(folder.path().to_str().unwrap());
        args.extend(more);
        cli(&args)
    };
    let scale = |bake: &Value| bake["pixels_per_unit"].as_f64().unwrap();
    // The jump goes higher, so on its own it gets a smaller scale.
    let alone = bake("Jump", &["--frames", "2"]);
    assert!(scale(&bake("Idle", &["--frames", "1"])) > scale(&alone));
    // The trim leaves the top of the jump out, but not out of the framing.
    let idle = bake("Idle", &["--frames", "1", "--fit", "all"]);
    let trim = ["--frames", "1", "--start", "1", "--end", "5"];
    let jump = bake("Jump", &[&trim[..], &["--fit", "all"]].concat());
    assert_eq!(scale(&idle), scale(&jump));
    assert_eq!(idle["frames"][0]["origin"], jump["frames"][0]["origin"]);
    // Both stand on the origin.
    for sheet in [&idle, &jump] {
        let [x, y] = origin(sheet, 0);
        let (left, right, feet) = silhouette(sheet);
        assert!((left..right).contains(&x), "{x} outside {left}..{right}");
        assert!((y - feet).abs() < 2., "origin at {y}, feet at {feet}");
    }
}

#[test]
#[ignore = "requires Blender and Cycles"]
fn fitted_clips_do_not_leak_poses_or_get_cropped() {
    let folder = tempfile::tempdir().unwrap();
    let model = folder.path().join("box.blend");
    // Up lifts the box and hides it for a moment. Side does not key the height.
    let script = format!(
        r#"
import bpy
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.mesh.primitive_cube_add(size=1)
box = bpy.context.object
for name, axis, frames in (("Up", 2, 20), ("Side", 0, 10)):
    for frame, value in ((1, 0), (frames, 4)):
        box.location[axis] = value
        box.keyframe_insert("location", index=axis, frame=frame)
    if name == "Up":
        for frame, hidden in ((1, False), (5, True), (7, False)):
            box.hide_render = hidden
            box.keyframe_insert("hide_render", frame=frame)
    data = box.animation_data
    track = data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, data.action)
    track.mute = name != "Up"
    data.action = None
    box.location = (0, 0, 0)
bpy.context.scene.frame_end = 10
bpy.ops.wm.save_as_mainfile(filepath={model:?})
"#
    );
    let blender = std::env::var_os("BLENDER").unwrap_or("blender".into());
    let built = Command::new(blender)
        .args(["--background", "--factory-startup", "--python-exit-code"])
        .args(["1", "--python-expr", &script])
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let (model, out) = (model.to_str().unwrap(), folder.path().to_str().unwrap());
    let args = |clip, start, end, fit| {
        let mut args = vec!["bake", model, "--clip", clip, "--fit", fit, "--out", out];
        args.extend(["--start", start, "--end", end, "--frames", "2", "--once"]);
        args.extend(["--size", "64", "--samples", "1", "--center-x"]);
        args
    };
    // Measured after Up, the box is still on the ground.
    let side = cli(&args("Side", "1", "10", "Up,Side"));
    let scale = side["pixels_per_unit"].as_f64().unwrap();
    let feet = origin(&side, 0)[1] + scale / 2.;
    assert!((silhouette(&side).2 - feet).abs() < 2., "the box floats");
    // --center-x cancels the travel in the drawing, but not in the origin.
    let travel = origin(&side, 0)[0] - origin(&side, 1)[0];
    assert!((travel - 4. * scale).abs() < 0.2, "{travel}");
    // Without it, the box starts away from the center of the cell, still on its origin.
    let mut plain = args("Side", "1", "10", "Up,Side");
    plain.pop();
    let plain = cli(&plain);
    let (x, (left, right, _)) = (origin(&plain, 0)[0], silhouette(&plain));
    assert!(
        (x - (left + right) / 2.).abs() < 1.5,
        "{x} in {left}..{right}"
    );
    // The scene ends at frame 10, halfway up.
    let error = run(&args("@scene", "8", "20", "@scene"));
    assert!(!error.status.success());
    assert!(String::from_utf8_lossy(&error.stderr).contains("outside the --fit framing"));
}

fn origin(bake: &Value, frame: usize) -> [f64; 2] {
    [0, 1].map(|axis| bake["frames"][frame]["origin"][axis].as_f64().unwrap())
}

/// Left, right, and bottom edges of what is drawn in the first cell.
fn silhouette(bake: &Value) -> (f64, f64, f64) {
    let sheet = image::open(bake["files"][0].as_str().unwrap()).unwrap();
    let cell = sheet.crop_imm(0, 0, 64, 64).into_rgba8();
    let drawn = || cell.enumerate_pixels().filter(|(.., p)| p[3] > 128);
    let edge = |at: Option<u32>| f64::from(at.expect("the cell is empty"));
    (
        edge(drawn().map(|(x, ..)| x).min()),
        edge(drawn().map(|(x, ..)| x + 1).max()),
        edge(drawn().map(|(_, y, _)| y + 1).max()),
    )
}
