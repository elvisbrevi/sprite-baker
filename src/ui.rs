mod gallery;
mod icons;
mod view;

use crate::{
    Bake, Catalog, Format, Sampling,
    blender::{self, Capture},
    export,
};
use anyhow::Result;
use gallery::Demo;
use gpui::{prelude::*, *};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

fn render_image(source: &image::RgbaImage) -> Arc<RenderImage> {
    let mut img = source.clone();
    for pixel in img.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(img)]))
}

enum Update {
    Info(Catalog),
    Progress(u32),
    Done(Result<Arc<Capture>>),
}

struct Editor {
    focus: FocusHandle,
    _temp: tempfile::TempDir,
    gallery: Vec<Demo>,
    job: Bake,
    catalog: Catalog,
    current: Arc<Capture>,
    frames: Vec<Arc<RenderImage>>,
    durations: Vec<u32>,
    index: usize,
    playing: bool,
    deadline: Instant,
    timeline: ScrollHandle,
    sheet: bool,
    light: bool,
    columns: u32,
    format: Format,
    out: PathBuf,
    pending: Option<Instant>,
    worker: Option<Receiver<Update>>,
    progress: u32,
    writing: bool,
    message: String,
    error: bool,
    saved: Option<PathBuf>,
}

impl Editor {
    fn new(cx: &mut Context<Self>, gallery: Vec<Demo>, temp: tempfile::TempDir) -> Self {
        let current = gallery[0].capture.clone();
        let now = Instant::now();
        let mut editor = Self {
            focus: cx.focus_handle(),
            _temp: temp,
            gallery,
            job: current.job.clone(),
            catalog: current.catalog.clone(),
            current: current.clone(),
            frames: vec![],
            durations: vec![],
            index: 2,
            playing: false,
            deadline: now,
            timeline: ScrollHandle::new(),
            sheet: false,
            light: false,
            columns: 4,
            format: Format::Png,
            out: std::env::current_dir().unwrap_or_default().join("output"),
            pending: None,
            worker: None,
            progress: 0,
            writing: false,
            message: String::new(),
            error: false,
            saved: None,
        };
        editor.display(current, cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                if this.update(cx, |v, cx| v.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        editor
    }

    fn display(&mut self, capture: Arc<Capture>, cx: &mut Context<Self>) {
        self.worker = None;
        self.pending = None;
        self.progress = 0;
        self.message.clear();
        self.error = false;
        self.playing = false;
        self.job = capture.job.clone();
        self.job.clip = Some(capture.clip.clone());
        self.catalog = capture.catalog.clone();
        self.columns = self.columns.min(self.job.frames);
        self.durations = export::durations(&capture, None);
        self.index = 2.min(capture.images.len() - 1);
        self.timeline.set_offset(point(px(0.), px(0.)));
        for old in self.frames.drain(..) {
            cx.drop_image(old, None);
        }
        self.frames = capture.images.iter().map(render_image).collect();
        self.current = capture;
        cx.notify();
    }

    fn busy(&self) -> bool {
        self.worker.is_some() || self.pending.is_some()
    }

    fn status(&mut self, msg: String, error: bool) {
        self.error = error;
        self.message = msg;
        self.saved = None;
    }

    fn open_model(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.job.model = path;
        self.job.clip = None;
        self.job.yaw = 0.;
        self.job.elevation = 0.;
        self.catalog.clips.clear();
        self.refresh(cx);
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.status(String::new(), false);
        self.playing = false;
        self.progress = 0;
        self.columns = self.columns.min(self.job.frames);
        // Dropping the receiver cancels the old job at its next progress event.
        self.worker = None;
        if let Some(demo) = self.gallery.iter().find(|d| d.capture.job == self.job) {
            self.display(demo.capture.clone(), cx);
        } else {
            self.pending = Some(Instant::now() + Duration::from_millis(450));
            cx.notify();
        }
    }

    fn start(&mut self) {
        self.pending = None;
        let job = self.job.clone();
        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        std::thread::spawn(move || {
            let result = (|| {
                let mut capture = blender::capture(job.clone(), |event| {
                    let update = match event {
                        blender::Event::Catalog(info) => Update::Info(info.clone()),
                        blender::Event::Rendered(i, _) => Update::Progress(i),
                    };
                    tx.send(update).is_ok()
                })?;
                capture.job.model = job.model;
                Ok(Arc::new(capture))
            })();
            let _ = tx.send(Update::Done(result));
        });
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.pending.is_some_and(|when| when <= now) {
            self.start();
            cx.notify();
        }
        if let Some(rx) = &self.worker {
            match rx.try_recv() {
                Ok(Update::Info(catalog)) => {
                    if self.job.clip.is_none() {
                        self.job.clip = catalog.clips.first().map(|a| a.name.clone());
                    }
                    self.catalog = catalog;
                    cx.notify();
                }
                Ok(Update::Progress(n)) => {
                    self.progress = n;
                    cx.notify();
                }
                Ok(Update::Done(Ok(capture))) => self.display(capture, cx),
                Ok(Update::Done(Err(error))) => {
                    self.display(self.current.clone(), cx);
                    self.status(format!("{error:#}"), true);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.display(self.current.clone(), cx);
                    self.status("The capture process stopped unexpectedly.".into(), true);
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.playing && now >= self.deadline {
            if self.index + 1 == self.frames.len() && self.job.once {
                self.playing = false;
            } else {
                self.index = (self.index + 1) % self.frames.len();
                self.deadline += Duration::from_millis(self.durations[self.index] as u64);
                if self.deadline < now {
                    self.deadline = now;
                }
                self.timeline.scroll_to_item(self.index);
            }
            cx.notify();
        }
    }

    fn play(&mut self) {
        if self.busy() {
            return;
        }
        if !self.playing && self.job.once && self.index + 1 == self.frames.len() {
            self.index = 0;
        }
        self.playing = !self.playing;
        self.deadline = Instant::now() + Duration::from_millis(self.durations[self.index] as u64);
    }

    fn step(&mut self, by: isize) {
        self.playing = false;
        self.index = (self.index as isize + by).rem_euclid(self.frames.len() as isize) as usize;
        self.timeline.scroll_to_item(self.index);
    }

    fn pick(&mut self, folder: bool, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: Some(
                if folder {
                    "Choose folder"
                } else {
                    "Open model"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let response = selection.await;
            let _ = this.update(cx, |v, cx| {
                match response {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            if folder {
                                v.out = path;
                                v.status("Folder selected".into(), false)
                            } else {
                                v.open_model(path, cx);
                            }
                        }
                    }
                    Ok(Ok(None)) => {}
                    _ => v.status(
                        "Could not open the file picker. Drop a model or folder here instead."
                            .into(),
                        true,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if self.busy() || self.writing {
            return;
        }
        let capture = self.current.clone();
        let (out, format, columns) = (self.out.clone(), self.format, self.columns);
        self.writing = true;
        self.status("Saving files…".into(), false);
        let task = cx
            .background_executor()
            .spawn(async move { export::write(&capture, &out, &[format], Some(columns), None) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.writing = false;
                match result {
                    Ok(manifest) => {
                        v.status(format!("Saved to {}", manifest.files[0].display()), false);
                        v.saved = Some(manifest.files[0].clone());
                    }
                    Err(e) => v.status(format!("Export failed: {e:#}"), true),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn copy_command(&mut self, cx: &mut Context<Self>) {
        let job = &self.job;
        let quote = |s: &str| format!("'{}'", s.replace('\'', "'\"'\"'"));
        let format = self.format.to_possible_value().unwrap();
        let mode = job.sampling.to_possible_value().unwrap();
        let mut text = format!(
            "sprite-baker bake {} --clip {} --frames {} --size {} --columns {} --yaw {} --elevation {} --sampling {} --format {} --out {}",
            quote(&job.model.to_string_lossy()),
            quote(job.clip.as_deref().unwrap_or("")),
            job.frames,
            job.size,
            self.columns,
            job.yaw,
            job.elevation,
            mode.get_name(),
            format.get_name(),
            quote(&self.out.to_string_lossy())
        );
        if job.once {
            text.push_str(" --once");
        }
        if job.center_x {
            text.push_str(" --center-x");
        }
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.status("CLI command copied to clipboard".into(), false);
    }
}

use clap::ValueEnum;

pub fn open(model: Option<PathBuf>) -> Result<()> {
    #[cfg(target_os = "linux")]
    anyhow::ensure!(
        std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some(),
        "No display available. Use inspect or bake from the terminal."
    );
    let temp = tempfile::tempdir()?;
    let demos = gallery::gallery(temp.path())?;
    gpui_platform::application()
        .with_assets(icons::Icons)
        .run(move |cx| {
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Sprite Baker".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(970.), px(660.))),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            let result = cx.open_window(options, move |window, cx| {
                cx.new(move |cx| {
                    let mut editor = Editor::new(cx, demos, temp);
                    editor.focus.focus(window, cx);
                    if let Some(model) = model {
                        editor.open_model(model, cx);
                    }
                    editor
                })
            });
            cx.spawn(async move |cx| {
                if let Err(e) = result.await {
                    eprintln!("GPUI: {e:#}");
                    cx.update(|app| app.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    Ok(())
}
