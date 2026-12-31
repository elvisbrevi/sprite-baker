use crate::{Bake, Catalog, Clip, motion};
use anyhow::{Context, Result, bail, ensure};
use image::RgbaImage;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{ChildStdin, Command, Stdio},
};

pub enum Event<'a> {
    Catalog(&'a Catalog),
    Rendered(u32, u32),
}

pub struct Capture {
    pub job: Bake,
    pub images: Vec<RgbaImage>,
    pub times: Vec<f64>,
    pub end: f64,
    pub clip: String,
    pub catalog: Catalog,
    pub framing: Option<Framing>,
}

/// Where the model's world origin lands in each cell, and the scale.
#[derive(Deserialize)]
pub struct Framing {
    pub pixels_per_unit: f64,
    pub origins: Vec<[f64; 2]>,
}

fn resolve<'a>(catalog: &'a Catalog, requested: Option<&str>) -> Result<&'a Clip> {
    let clips = &catalog.clips;
    let Some(name) = requested else {
        return clips.first().context("No animation clips found.");
    };
    if let Some(found) = clips.iter().find(|c| c.name == name) {
        return Ok(found);
    }
    let normalized = name.to_lowercase();
    let groups: &[&[&str]] = &[
        &["run", "running", "correr", "carrera", "corriendo"],
        &["walk", "walking", "caminar", "andar", "caminata"],
        &["jump", "jumping", "saltar", "salto"],
        &["idle", "stand", "reposo", "quieto", "espera"],
        &["drive", "driving", "conducir", "manejar"],
    ];
    let exact: Vec<_> = clips
        .iter()
        .filter(|c| c.name.to_lowercase() == normalized)
        .collect();
    if exact.len() == 1 {
        return Ok(exact[0]);
    }
    let aliases = groups
        .iter()
        .find(|group| group.contains(&normalized.as_str()));
    let candidates: Vec<_> = clips
        .iter()
        .filter(|clip| {
            let lower = clip.name.to_lowercase();
            lower.split(|ch: char| !ch.is_alphanumeric()).any(|part| {
                !part.is_empty()
                    && (part == normalized || aliases.is_some_and(|set| set.contains(&part)))
            })
        })
        .collect();
    let list = clips
        .iter()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match candidates.as_slice() {
        [clip] => Ok(clip),
        [] => bail!("Clip '{name}' was not found. Available clips: {list}"),
        _ => {
            bail!("Multiple clips match '{name}'. Choose an exact clip name from this list: {list}")
        }
    }
}

// Every clip is measured at the same instants whatever the job captures, so
// bakes with other frame counts or trims still get the exact same framing.
// Those instants include every whole frame, where the poses are keyed.
const FIT_STEPS: usize = 48;

fn instants(clip: &Clip) -> Vec<f64> {
    let frames = ((clip.end - clip.start).ceil() as usize).max(1);
    motion::evenly(clip.start, clip.end, frames * FIT_STEPS.div_ceil(frames))
}

/// The clips that decide the framing. Always includes the captured one. Empty
/// without --fit.
fn shared<'a>(catalog: &'a Catalog, fit: &[String], own: &'a Clip) -> Result<Vec<&'a Clip>> {
    let mut clips = if fit == ["all"] {
        // The scene timeline is not a clip of its own.
        catalog
            .clips
            .iter()
            .filter(|c| c.name != "@scene")
            .collect()
    } else {
        fit.iter()
            .map(|name| resolve(catalog, Some(name)))
            .collect::<Result<Vec<_>>>()?
    };
    if !fit.is_empty() && !clips.iter().any(|c| c.name == own.name) {
        // With a list, adding it here would give this bake a framing of its own.
        ensure!(
            fit == ["all"],
            "Add '{}' to --fit. Clips that share a framing must all be in the list.",
            own.name
        );
        clips.push(own);
    }
    Ok(clips)
}

fn read<T: DeserializeOwned>(dir: &Path, file: &str) -> Result<T> {
    Ok(serde_json::from_slice(
        &fs::read(dir.join(file)).with_context(|| format!("Blender did not generate {file}"))?,
    )?)
}

fn send(stdin: &mut ChildStdin, value: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *stdin, value)?;
    writeln!(stdin)?;
    stdin.flush()?;
    Ok(())
}

fn blender_path() -> PathBuf {
    if let Some(path) = std::env::var_os("BLENDER") {
        return PathBuf::from(path);
    }
    #[cfg(target_os = "macos")]
    {
        let path = PathBuf::from("/Applications/Blender.app/Contents/MacOS/Blender");
        if path.is_file() {
            return path;
        }
    }
    "blender".into()
}

/// Extract the bundled bridge into an isolated scratch directory. Only the
/// control messages cross the pipes. Blender logs never pollute CLI stdout.
fn execute(
    dir: &Path,
    config: impl Serialize,
    mut handler: impl FnMut(&str, &mut ChildStdin) -> Result<()>,
) -> Result<()> {
    fs::write(
        dir.join("bridge.py"),
        include_bytes!("../blender/bridge.py"),
    )?;
    fs::write(dir.join("request.json"), serde_json::to_vec(&config)?)?;
    let mut child = Command::new(blender_path())
        .args([
            "--background",
            "--factory-startup",
            "--disable-autoexec",
            "--python-exit-code",
            "1",
            "--python",
        ])
        .arg(dir.join("bridge.py"))
        .arg("--")
        .arg(dir)
        .stdout(Stdio::piped())
        .stdin(Stdio::piped())
        .stderr(fs::File::create(dir.join("log"))?)
        .env("OPENBLAS_NUM_THREADS", "1")
        .spawn()
        .context(
            "Could not start Blender. Add it to PATH or set BLENDER to the executable path.",
        )?;
    let mut stdin = child.stdin.take().unwrap();
    let reader = BufReader::new(child.stdout.take().unwrap());
    let mut last = String::new();
    let result: Result<()> = (|| {
        for line in reader.split(b'\n') {
            let line = line?;
            let text = String::from_utf8_lossy(&line);
            if let Some(event) = text.trim().strip_prefix("SPRITE_BAKER ") {
                handler(event, &mut stdin)?;
            } else if !text.trim().is_empty() {
                last = text.into_owned();
            }
        }
        Ok(())
    })();
    drop(stdin);
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    if !status.success() {
        let error = fs::read_to_string(dir.join("error.txt")).unwrap_or_else(|_| {
            fs::read_to_string(dir.join("log"))
                .ok()
                .and_then(|log| log.lines().last().map(String::from))
                .unwrap_or(last)
        });
        bail!("Blender ({status}): {error}");
    }
    Ok(())
}

fn model_path(path: &Path) -> Result<PathBuf> {
    ensure!(path.is_file(), "Model not found: {}", path.display());
    Ok(path.canonicalize()?)
}

pub fn inspect(path: &Path) -> Result<Catalog> {
    let temp = tempfile::tempdir()?;
    execute(
        temp.path(),
        json!({"inspect":true,"model":model_path(path)?}),
        |_, _| Ok(()),
    )?;
    read(temp.path(), "info.json")
}

pub fn capture(mut job: Bake, mut progress: impl FnMut(Event) -> bool) -> Result<Capture> {
    job.validate()?;
    job.model = model_path(&job.model)?;
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut frames = Vec::new();
    let mut times = Vec::new();
    let mut clip = String::new();
    execute(dir, &job, |event, stdin| {
        match event {
            "catalog" => {
                let catalog = read(dir, "info.json")?;
                let selected = resolve(&catalog, job.clip.as_deref())?;
                ensure!(progress(Event::Catalog(&catalog)), "Capture canceled");
                clip = selected.name.clone();
                frames = motion::candidates(&job, selected.start, selected.end)?;
                let fit: Vec<_> = shared(&catalog, &job.fit, selected)?
                    .into_iter()
                    .map(|c| (&c.name, instants(c)))
                    .collect();
                send(stdin, &json!({"name":clip,"frames":frames,"fit":fit}))?;
            }
            "motion" => {
                let data: Vec<Vec<f32>> = read(dir, "motion.json")?;
                ensure!(
                    data.len() == frames.len() && !frames.is_empty(),
                    "Motion analysis did not finish."
                );
                let indices = motion::select(&data, job.frames as usize, job.once, job.sampling);
                times = indices.iter().map(|&i| frames[i]).collect();
                send(stdin, &indices)?;
            }
            text if text.starts_with("render ") => {
                ensure!(
                    progress(Event::Rendered(text[7..].parse()?, job.frames)),
                    "Capture canceled"
                )
            }
            _ => bail!("Unexpected Blender event: {event}"),
        }
        Ok(())
    })?;
    let catalog: Catalog = read(dir, "info.json")?;
    ensure!(
        times.len() == job.frames as usize,
        "Blender did not finish the capture."
    );
    let images = (0..job.frames)
        .map(|i| -> Result<_> {
            let frame = image::open(dir.join(format!("{i}.png")))?.into_rgba8();
            ensure!(
                frame.dimensions() == (job.size, job.size),
                "The rendered frame has unexpected dimensions."
            );
            Ok(frame)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Capture {
        job,
        images,
        times,
        end: *frames.last().unwrap(),
        clip,
        catalog,
        framing: Some(read(dir, "framing.json")?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_aliases_without_guessing() {
        let mut cat = Catalog {
            fps: 24.,
            clips: ["Rig|Running", "Jump", "Idle"]
                .into_iter()
                .map(|name| Clip {
                    name: name.into(),
                    start: 0.,
                    end: 10.,
                })
                .collect(),
        };
        assert_eq!(resolve(&cat, Some("correr")).unwrap().name, "Rig|Running");
        assert_eq!(resolve(&cat, Some("salto")).unwrap().name, "Jump");
        assert!(resolve(&cat, Some("fly")).is_err());
        cat.clips.push(Clip {
            name: "Fast run".into(),
            start: 0.,
            end: 10.,
        });
        assert!(resolve(&cat, Some("correr")).is_err());
        assert!(resolve(&cat, Some("Fast run")).is_ok());
    }

    #[test]
    fn shared_framing_includes_the_captured_clip_once() {
        let clip = |name: &str| Clip {
            name: name.into(),
            start: 0.,
            end: 10.,
        };
        let cat = Catalog {
            fps: 24.,
            clips: ["Run", "Jump", "Idle", "@scene"].map(clip).into(),
        };
        let names = |fit: &[&str]| -> Vec<&str> {
            let fit: Vec<_> = fit.iter().map(|s| s.to_string()).collect();
            let clips = shared(&cat, &fit, &cat.clips[0]).unwrap();
            clips.iter().map(|c| c.name.as_str()).collect()
        };
        assert!(names(&[]).is_empty());
        assert_eq!(names(&["all"]), ["Run", "Jump", "Idle"]);
        assert_eq!(names(&["salto", "Run"]), ["Jump", "Run"]);
        assert!(shared(&cat, &["Idle".into()], &cat.clips[0]).is_err());
        assert_eq!(
            shared(&cat, &["all".into()], &cat.clips[3]).unwrap().len(),
            4
        );
        // What a trailing comma leaves is not @scene.
        assert!(resolve(&cat, Some("")).is_err());
    }

    #[test]
    fn framing_samples_every_whole_frame() {
        let sampled = |start, end| {
            let name = "Run".into();
            instants(&Clip { name, start, end })
        };
        for (end, count) in [(11., 51), (101., 101), (1., 49)] {
            let times = sampled(1., end);
            assert_eq!(times.len(), count);
            for frame in 1..=end as usize {
                assert!(times.iter().any(|t| (t - frame as f64).abs() < 1e-6));
            }
        }
    }
}
