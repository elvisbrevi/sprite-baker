mod blender;
mod export;
mod motion;
#[cfg(feature = "desktop")]
mod ui;

use anyhow::{Result, ensure};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about = "Turn 3D animations into 2D sprites. Run without arguments to open the editor."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List animation clips, frame ranges, and frame rate as JSON.
    Inspect { model: PathBuf },
    /// Render an animation and print its JSON manifest.
    Bake {
        #[command(flatten)]
        job: Bake,
        /// Output directory.
        #[arg(long, short, default_value = "output")]
        out: PathBuf,
        /// Comma-separated formats. Use gif for animation or gif-sheet for a static sheet.
        #[arg(long, short, value_enum, value_delimiter = ',', default_value = "png")]
        format: Vec<Format>,
        /// Number of columns. Defaults to a nearly square grid.
        #[arg(long)]
        columns: Option<u32>,
        /// Use a fixed frame rate for the GIF and manifest.
        #[arg(long)]
        fps: Option<f64>,
    },
    /// Open the desktop editor, optionally with a model.
    Gui { model: Option<PathBuf> },
}

#[derive(Args, Clone, Debug, Serialize, Deserialize, PartialEq)]
#[group(id = "capture")]
struct Bake {
    /// Path to a 3D model or Blender scene.
    model: PathBuf,
    /// Clip name or alias, such as run, jump, or idle.
    #[arg(long, short)]
    clip: Option<String>,
    /// Clips that share this framing, or all. Separate bakes keep one scale and origin.
    #[arg(long, value_name = "CLIPS", value_delimiter = ',')]
    #[serde(default)]
    fit: Vec<String>,
    /// Number of poses to capture.
    #[arg(long,default_value_t=8,value_parser=clap::value_parser!(u32).range(1..=256))]
    frames: u32,
    /// Side length of each square cell in pixels.
    #[arg(long,default_value_t=256,value_parser=clap::value_parser!(u32).range(16..=2048))]
    size: u32,
    /// Horizontal angle in degrees. At 0, the camera looks from -Y toward +Y.
    #[arg(long, default_value_t = 0., allow_hyphen_values = true)]
    yaw: f32,
    /// Elevation in degrees, from -90 to 90.
    #[arg(long, default_value_t = 0., allow_hyphen_values = true)]
    elevation: f32,
    /// Margin on each side as a fraction of the cell size.
    #[arg(long, default_value_t = 0.06)]
    padding: f32,
    /// Cycles samples per pixel.
    #[arg(long,default_value_t=6,value_parser=clap::value_parser!(u32).range(1..=512))]
    samples: u32,
    /// Include the final pose and play the GIF once.
    #[arg(long)]
    once: bool,
    /// Keep the silhouette horizontally centered as the model moves.
    #[arg(long)]
    center_x: bool,
    /// Start frame on the Blender timeline.
    #[arg(long, allow_hyphen_values = true)]
    start: Option<f64>,
    /// End frame on the Blender timeline.
    #[arg(long, allow_hyphen_values = true)]
    end: Option<f64>,
    /// Select key poses or sample at regular intervals.
    #[arg(long,value_enum,default_value_t=Sampling::Adaptive)]
    sampling: Sampling,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Sampling {
    Adaptive,
    Uniform,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq)]
enum Format {
    Png,
    #[value(alias = "jpeg")]
    Jpg,
    Webp,
    Gif,
    GifSheet,
    Frames,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Catalog {
    fps: f64,
    clips: Vec<Clip>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Clip {
    name: String,
    start: f64,
    end: f64,
}

impl Bake {
    fn validate(&self) -> Result<()> {
        ensure!(
            self.yaw.is_finite() && (-90.0..=90.0).contains(&self.elevation),
            "Invalid camera angle. Use a finite yaw and an elevation between -90 and 90 degrees."
        );
        ensure!(
            (0.0..0.49).contains(&self.padding),
            "Padding must be at least 0 and less than 0.49."
        );
        ensure!(
            self.frames > 0
                && self.frames <= 256
                && (16..=2048).contains(&self.size)
                && self.size as u64 * self.size as u64 * self.frames as u64 <= 64 * 1024 * 1024,
            "The capture exceeds 64 megapixels. Reduce the cell size or frame count."
        );
        Ok(())
    }
}

fn run() -> Result<()> {
    let result = match Cli::parse().command.unwrap_or(Command::Gui { model: None }) {
        Command::Inspect { model } => serde_json::to_string_pretty(&blender::inspect(&model)?)?,
        Command::Bake {
            job,
            out,
            format,
            columns,
            fps,
        } => {
            export::validate(&job, columns, fps, &format)?;
            let capture = blender::capture(job, |event| {
                match event {
                    blender::Event::Catalog(catalog) => {
                        eprintln!("Available clips: {}", catalog.clips.len())
                    }
                    blender::Event::Rendered(i, n) => eprintln!("Captured frame {i}/{n}"),
                }
                true
            })?;
            let manifest = export::write(&capture, &out, &format, columns, fps)?;
            serde_json::to_string_pretty(&manifest)?
        }
        #[cfg(feature = "desktop")]
        Command::Gui { model } => return ui::open(model),
        #[cfg(not(feature = "desktop"))]
        Command::Gui { .. } => anyhow::bail!(
            "This build has no desktop editor. Use bake or inspect, or rebuild with default features."
        ),
    };
    println!("{result}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", serde_json::json!({"error":format!("{e:#}")}));
        std::process::exit(1);
    }
}
