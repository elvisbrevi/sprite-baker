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
    about = "Convierte animaciones 3D en sprites 2D. Sin argumentos abre el editor."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Lista los clips, rangos y FPS en JSON.
    Inspect { model: PathBuf },
    /// Renderiza una animación y devuelve el manifiesto JSON.
    Bake {
        #[command(flatten)]
        job: Bake,
        /// Carpeta de destino.
        #[arg(long, short, default_value = "output")]
        out: PathBuf,
        /// Uno o varios formatos separados por comas. gif es animado y gif-sheet es estático.
        #[arg(long, short, value_enum, value_delimiter = ',', default_value = "png")]
        format: Vec<Format>,
        /// Columnas de la hoja. Por defecto se usa una cuadrícula casi cuadrada.
        #[arg(long)]
        columns: Option<u32>,
        /// Fuerza velocidad constante en GIF y metadatos.
        #[arg(long)]
        fps: Option<f64>,
    },
    /// Abre el editor gráfico, opcionalmente con un modelo.
    Gui { model: Option<PathBuf> },
}

#[derive(Args, Clone, Debug, Serialize, Deserialize, PartialEq)]
#[group(id = "capture")]
struct Bake {
    /// Archivo de modelo o escena de Blender.
    model: PathBuf,
    /// Nombre del clip. Se aceptan aliases como correr, salto, reposo.
    #[arg(long, short)]
    clip: Option<String>,
    /// Número de poses a extraer.
    #[arg(long,default_value_t=8,value_parser=clap::value_parser!(u32).range(1..=256))]
    frames: u32,
    /// Tamaño de cada celda en píxeles.
    #[arg(long,default_value_t=256,value_parser=clap::value_parser!(u32).range(16..=2048))]
    size: u32,
    /// Giro horizontal en grados. 0 mira desde -Y hacia +Y.
    #[arg(long, default_value_t = 0., allow_hyphen_values = true)]
    yaw: f32,
    /// Elevación en grados, entre -90 y 90.
    #[arg(long, default_value_t = 0., allow_hyphen_values = true)]
    elevation: f32,
    /// Fracción del lado reservada como margen a cada lado.
    #[arg(long, default_value_t = 0.06)]
    padding: f32,
    /// Muestras de Cycles por píxel.
    #[arg(long,default_value_t=6,value_parser=clap::value_parser!(u32).range(1..=512))]
    samples: u32,
    /// Incluye la última pose del clip y reproduce el GIF solo una vez.
    #[arg(long)]
    once: bool,
    /// Mantén la silueta centrada horizontalmente cuando el modelo se desplaza.
    #[arg(long)]
    center_x: bool,
    /// Fotograma inicial en la escala temporal de Blender.
    #[arg(long, allow_hyphen_values = true)]
    start: Option<f64>,
    /// Fotograma final en la escala temporal de Blender.
    #[arg(long, allow_hyphen_values = true)]
    end: Option<f64>,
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
            "Ángulo de cámara inválido"
        );
        ensure!(
            (0.0..0.49).contains(&self.padding),
            "El margen debe estar entre 0 y 0.49"
        );
        ensure!(
            self.frames > 0
                && self.frames <= 256
                && (16..=2048).contains(&self.size)
                && self.size as u64 * self.size as u64 * self.frames as u64 <= 64 * 1024 * 1024,
            "La captura supera el límite de 64 megapíxeles. Reduce el tamaño o los cuadros."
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
                        eprintln!("{} clips disponibles", catalog.clips.len())
                    }
                    blender::Event::Rendered(i, n) => eprintln!("Captura {i}/{n}"),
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
            "Ejecutable sin GPUI. Recompila con las funciones predeterminadas o usa bake/inspect."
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
