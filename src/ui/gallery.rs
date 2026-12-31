use super::*;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct Preset {
    job: Bake,
    catalog: Catalog,
    times: Vec<f64>,
}

pub struct Demo {
    pub name: &'static str,
    pub kind: &'static str,
    pub capture: Arc<Capture>,
    pub thumb: Arc<RenderImage>,
}

impl Demo {
    fn load(
        dir: &Path,
        name: &'static str,
        kind: &'static str,
        data: &[u8],
        sheet: &[u8],
        model: &[u8],
    ) -> Result<Self> {
        let Preset {
            mut job,
            catalog,
            times,
        } = serde_json::from_slice(data)?;
        // Standalone binaries can use the demos without a source checkout.
        if fs::read(&job.model).as_deref().ok() != Some(model) {
            job.model = dir.join(job.model.file_name().unwrap());
            fs::write(&job.model, model)?;
        }
        let atlas = image::load_from_memory(sheet)?.into_rgba8();
        let size = job.size;
        let images: Vec<_> = (0..job.frames)
            .map(|i| {
                image::imageops::crop_imm(&atlas, i % 4 * size, i / 4 * size, size, size).to_image()
            })
            .collect();
        let thumb = render_image(&images[2]);
        let clip = catalog.clips[0].name.clone();
        let capture = Arc::new(Capture {
            job,
            images,
            clip,
            times,
            end: catalog.clips[0].end,
            catalog,
            framing: None,
        });
        Ok(Self {
            name,
            kind,
            capture,
            thumb,
        })
    }
}

pub fn gallery(dir: &Path) -> Result<Vec<Demo>> {
    macro_rules! demo {
        ($file:literal,$name:literal,$kind:literal) => {
            Demo::load(
                dir,
                $name,
                $kind,
                include_bytes!(concat!("../../assets/", $file, ".json")),
                include_bytes!(concat!("../../assets/", $file, ".png")),
                include_bytes!(concat!("../../examples/", $file, ".glb")),
            )?
        };
    }
    Ok(vec![
        demo!("courier", "Courier", "Humanoid"),
        demo!("rover", "Rover", "Vehicle"),
        demo!("fox", "Fox", "Animal"),
    ])
}
