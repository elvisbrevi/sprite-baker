use crate::{Bake, Format, blender::Capture};
use anyhow::{Result, ensure};
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use image::{Rgb, RgbImage, RgbaImage, imageops};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub source: Bake,
    pub clip: String,
    pub source_fps: f64,
    /// Sheet pixels per model unit. Missing for the bundled samples.
    pub pixels_per_unit: Option<f64>,
    pub columns: u32,
    pub rows: u32,
    pub frames: Vec<Cell>,
    pub files: Vec<PathBuf>,
    pub manifest: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub source_frame: f64,
    pub duration_ms: u32,
    /// Where the model's world origin lands, in pixels from the cell's top left.
    pub origin: Option<[f64; 2]>,
}

pub fn columns_for(frames: u32) -> u32 {
    (frames as f32).sqrt().ceil() as u32
}

pub fn validate(job: &Bake, cols: Option<u32>, fps: Option<f64>, formats: &[Format]) -> Result<()> {
    job.validate()?;
    let columns = cols.unwrap_or_else(|| columns_for(job.frames));
    ensure!(
        (1..=job.frames).contains(&columns),
        "The column count must be between 1 and the number of frames."
    );
    let (w, h) = (columns * job.size, job.frames.div_ceil(columns) * job.size);
    ensure!(
        fps.is_none_or(|f| (0.01..=100.).contains(&f)),
        "Frame rate must be between 0.01 and 100 FPS."
    );
    if formats
        .iter()
        .any(|f| matches!(f, Format::Jpg | Format::GifSheet))
    {
        ensure!(
            w <= 65535 && h <= 65535,
            "The sheet is too large for JPEG or GIF."
        );
    }
    if formats.contains(&Format::Webp) {
        ensure!(w <= 16383 && h <= 16383, "The sheet is too large for WebP.");
    }
    Ok(())
}

pub fn durations(c: &Capture, fps: Option<f64>) -> Vec<u32> {
    let n = c.times.len();
    if let Some(rate) = fps {
        return vec![(1000. / rate).round() as u32; n];
    }
    let period = (c.end - c.times[0]) / c.catalog.fps;
    if period <= 0. {
        return vec![(1000. / c.catalog.fps).round().max(1.) as u32; n];
    }
    // One-shot clips need a visible last pose. Put their boundaries halfway
    // between adjacent samples. For loops, the end wraps back to the first key.
    let mut elapsed = 0_f64;
    (0..n)
        .map(|i| {
            let boundary = if i + 1 == n {
                c.end
            } else if c.job.once {
                (c.times[i] + c.times[i + 1]) * 0.5
            } else {
                c.times[i + 1]
            };
            let next = ((boundary - c.times[0]) * 1000. / c.catalog.fps).round();
            let ms = (next - elapsed).max(1.);
            elapsed = next;
            ms as u32
        })
        .collect()
}

fn sheet(c: &Capture, columns: u32) -> RgbaImage {
    let size = c.job.size;
    let mut atlas = RgbaImage::new(columns * size, c.job.frames.div_ceil(columns) * size);
    for (i, img) in c.images.iter().enumerate() {
        imageops::replace(
            &mut atlas,
            img,
            ((i as u32 % columns) * size) as i64,
            ((i as u32 / columns) * size) as i64,
        );
    }
    atlas
}

fn write_gif(path: &Path, images: &[RgbaImage], durations: &[u32], repeat: bool) -> Result<()> {
    let (w, h) = images[0].dimensions();
    let mut file = BufWriter::new(fs::File::create(path)?);
    {
        let mut encoder = Encoder::new(&mut file, w as u16, h as u16, &[])?;
        if repeat {
            encoder.set_repeat(Repeat::Infinite)?;
        }
        let mut remainder = 0_i64;
        for (img, ms) in images.iter().zip(durations) {
            let mut pixels = img.as_raw().clone();
            for rgba in pixels.as_chunks_mut::<4>().0 {
                if rgba[3] < 128 {
                    rgba.fill(0)
                }
            }
            let mut frame = Frame::from_rgba_speed(w as u16, h as u16, &mut pixels, 10);
            frame.dispose = DisposalMethod::Background;
            remainder += *ms as i64;
            frame.delay = ((remainder + 5) / 10).clamp(1, 65535) as u16;
            remainder -= frame.delay as i64 * 10;
            encoder.write_frame(&frame)?;
        }
        encoder.into_inner()?;
    }
    file.flush()?;
    Ok(())
}

fn filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect()
}

pub fn write(
    c: &Capture,
    out: &Path,
    formats: &[Format],
    columns: Option<u32>,
    fps: Option<f64>,
) -> Result<Manifest> {
    validate(&c.job, columns, fps, formats)?;
    fs::create_dir_all(out)?;
    let columns = columns.unwrap_or_else(|| columns_for(c.job.frames));
    let size = c.job.size;
    let stem = filename(
        &c.job
            .model
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy(),
    );
    let base = format!("{stem}-{}", filename(&c.clip));
    let dest = |ext: &str| out.join(format!("{base}.{ext}"));
    let timing = durations(c, fps);
    let mut files = vec![];
    let mut atlas = None;
    for format in formats {
        let path = match format {
            Format::Frames => {
                let folder = out.join(format!("{base}-frames"));
                fs::create_dir_all(&folder)?;
                for (n, img) in c.images.iter().enumerate() {
                    let path = folder.join(format!("{n:04}.png"));
                    img.save(&path)?;
                    files.push(path);
                }
                continue;
            }
            Format::Gif => {
                let path = dest("gif");
                write_gif(&path, &c.images, &timing, !c.job.once)?;
                path
            }
            format => {
                let img = atlas.get_or_insert_with(|| sheet(c, columns));
                match format {
                    Format::Png | Format::Webp => {
                        let path = dest(if *format == Format::Png {
                            "png"
                        } else {
                            "webp"
                        });
                        img.save(&path)?;
                        path
                    }
                    Format::GifSheet => {
                        let path = dest("sheet.gif");
                        write_gif(&path, std::slice::from_ref(img), &[0], false)?;
                        path
                    }
                    Format::Jpg => {
                        let path = dest("jpg");
                        let rgb = RgbImage::from_fn(img.width(), img.height(), |x, y| {
                            let [r, g, b, a] = img.get_pixel(x, y).0;
                            Rgb([r, g, b].map(|v| 255 - ((255 - v) as u16 * a as u16 / 255) as u8))
                        });
                        let mut out = BufWriter::new(fs::File::create(&path)?);
                        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 94)
                            .encode_image(&rgb)?;
                        out.flush()?;
                        path
                    }
                    _ => unreachable!(),
                }
            }
        };
        files.push(path);
    }
    let frames = (0..c.job.frames)
        .map(|i| Cell {
            x: (i % columns) * size,
            y: (i / columns) * size,
            w: size,
            h: size,
            source_frame: c.times[i as usize],
            duration_ms: timing[i as usize],
            origin: c.framing.as_ref().map(|f| f.origins[i as usize]),
        })
        .collect();
    let result = Manifest {
        source: c.job.clone(),
        clip: c.clip.clone(),
        source_fps: c.catalog.fps,
        pixels_per_unit: c.framing.as_ref().map(|f| f.pixels_per_unit),
        columns,
        rows: c.job.frames.div_ceil(columns),
        frames,
        files,
        manifest: dest("json"),
    };
    fs::write(&result.manifest, serde_json::to_vec_pretty(&result)?)?;
    Ok(result)
}
