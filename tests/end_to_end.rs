//! Run with cargo test --test end_to_end -- --ignored on a host with Blender.
use image::{AnimationDecoder, codecs::gif::GifDecoder};
use std::process::Command;
use std::{fs::File, io::BufReader};

fn cli(args: &[&str]) -> serde_json::Value {
    let result = Command::new(std::env::var_os("CARGO_BIN_EXE_sprite-baker").unwrap())
        .args(args)
        .output()
        .unwrap();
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
