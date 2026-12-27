use super::icons::icon;
use super::*;

const BASE: u32 = 0x111419;
const PANEL: u32 = 0x191c22;
const FIELD: u32 = 0x242830;
const EDGE: u32 = 0x323741;
const TEXT: u32 = 0xf2f4f7;
const MUTED: u32 = 0xa2aab9;
const DIM: u32 = 0x818c9e;
const MINT: u32 = 0x72e6c2;
const TINT: u32 = 0x203b38;
const DARK: u32 = 0x0e2b25;

fn row() -> Div {
    div().flex().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn spacer() -> Div {
    div().flex_1()
}
fn line() -> Div {
    div().h(px(1.)).w_full().bg(rgb(EDGE)).flex_shrink_0()
}
fn label(s: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .text_color(rgb(color))
        .child(s.into())
}
fn title(symbol: &'static str, s: &'static str) -> Div {
    row()
        .gap(px(8.))
        .h(px(24.))
        .flex_shrink_0()
        .child(icon(symbol, 16., MUTED))
        .child(label(s, 14., TEXT).font_weight(FontWeight::SEMIBOLD))
}

type Button = Stateful<Div>;
fn button(
    id: impl Into<ElementId>,
    cx: &mut Context<Editor>,
    action: impl Fn(&mut Editor, &mut Context<Editor>) + 'static,
) -> Button {
    row()
        .id(id)
        .cursor_pointer()
        .justify_center()
        .rounded(px(6.))
        .gap(px(7.))
        .hover(|s| s.opacity(0.76))
        .on_click(cx.listener(move |v, _, _, cx| {
            action(v, cx);
            cx.notify();
        }))
}
fn choice(
    id: impl Into<ElementId>,
    text: &'static str,
    on: bool,
    cx: &mut Context<Editor>,
    action: impl Fn(&mut Editor, &mut Context<Editor>) + 'static,
) -> Button {
    button(id, cx, action)
        .flex_1()
        .min_w_0()
        .h(px(29.))
        .text_size(px(12.))
        .text_color(rgb(if on { MINT } else { MUTED }))
        .when(on, |el| el.bg(rgb(TINT)))
        .child(text)
}
fn group() -> Div {
    row()
        .w_full()
        .rounded(px(8.))
        .bg(rgb(BASE))
        .p(px(3.))
        .gap(px(2.))
        .flex_shrink_0()
}

fn adjust(
    id: &'static str,
    value: String,
    cx: &mut Context<Editor>,
    action: impl Fn(&mut Editor, i32, &mut Context<Editor>) + Copy + 'static,
) -> Div {
    row()
        .h(px(32.))
        .w(px(125.))
        .rounded(px(6.))
        .bg(rgb(BASE))
        .border_1()
        .border_color(rgb(EDGE))
        .child(
            button((id, 0usize), cx, move |v, cx| action(v, -1, cx))
                .size(px(29.))
                .child(icon("minus", 14., MUTED)),
        )
        .child(label(value, 12., TEXT).flex_1().text_center())
        .child(
            button((id, 1usize), cx, move |v, cx| action(v, 1, cx))
                .size(px(29.))
                .child(icon("plus", 14., MUTED)),
        )
}
fn field(name: &'static str, control: impl IntoElement) -> Div {
    row()
        .w_full()
        .justify_between()
        .flex_shrink_0()
        .child(label(name, 12., MUTED))
        .child(control)
}

fn toggle(
    id: &'static str,
    value: bool,
    cx: &mut Context<Editor>,
    change: impl Fn(&mut Bake) + 'static,
) -> Button {
    button(id, cx, move |v, cx| {
        change(&mut v.job);
        v.refresh(cx)
    })
    .w(px(32.))
    .h(px(18.))
    .rounded_full()
    .p(px(3.))
    .bg(rgb(if value { MINT } else { EDGE }))
    .when(value, |el| el.justify_end())
    .when(!value, |el| el.justify_start())
    .child(
        div()
            .size(px(12.))
            .rounded_full()
            .bg(rgb(if value { DARK } else { MUTED })),
    )
}

impl Editor {
    fn header(&self, cx: &mut Context<Self>) -> Div {
        row()
            .h(px(64.))
            .px(px(21.))
            .bg(rgb(PANEL))
            .border_b_1()
            .border_color(rgb(EDGE))
            .gap(px(10.))
            .flex_shrink_0()
            .child(icon("brand", 28., MINT))
            .child(label("Sprite Baker", 19., TEXT).font_weight(FontWeight::BOLD))
            .child(div().mx(px(10.)).w(px(1.)).h(px(21.)).bg(rgb(EDGE)))
            .child(icon("cube", 16., DIM))
            .child(
                label(
                    self.job
                        .model
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    13.,
                    MUTED,
                )
                .truncate()
                .min_w_0(),
            )
            .child(spacer())
            .child(
                button("import", cx, |v, cx| v.pick(false, cx))
                    .h(px(35.))
                    .px(px(14.))
                    .flex_shrink_0()
                    .border_1()
                    .border_color(rgb(EDGE))
                    .child(icon("folder", 16., TEXT))
                    .child("Abrir modelo"),
            )
            .child(
                button("export", cx, |v, cx| v.save(cx))
                    .h(px(35.))
                    .px(px(17.))
                    .flex_shrink_0()
                    .bg(rgb(MINT))
                    .text_color(rgb(DARK))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(self.busy() || self.writing, |el| el.opacity(0.5))
                    .child(icon("export", 16., DARK))
                    .child(if self.writing {
                        "Guardando…"
                    } else {
                        "Exportar"
                    }),
            )
    }

    fn library(&self, cx: &mut Context<Self>) -> Button {
        let mut list = col()
            .id("library")
            .w(px(238.))
            .h_full()
            .overflow_y_scroll()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(EDGE))
            .p(px(16.))
            .gap(px(7.))
            .child(title("cube", "Modelos").mb(px(6.)));
        for (i, demo) in self.gallery.iter().enumerate() {
            let on = demo.capture.job.model == self.job.model;
            list = list.child(
                button(("demo", i), cx, move |v, cx| {
                    v.columns = 4;
                    v.saved = None;
                    v.display(v.gallery[i].capture.clone(), cx)
                })
                .justify_start()
                .w_full()
                .h(px(65.))
                .flex_shrink_0()
                .px(px(9.))
                .gap(px(11.))
                .bg(rgb(if on { TINT } else { PANEL }))
                .border_1()
                .border_color(rgb(if on { 0x397564 } else { PANEL }))
                .child(
                    row()
                        .size(px(48.))
                        .rounded(px(6.))
                        .bg(rgb(BASE))
                        .justify_center()
                        .child(img(demo.thumb.clone()).size(px(45.))),
                )
                .child(
                    col()
                        .gap(px(3.))
                        .child(
                            label(demo.name, 14., if on { MINT } else { TEXT })
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(label(demo.kind, 12., MUTED)),
                )
                .child(spacer())
                .when(on, |el| el.child(icon("check", 15., MINT))),
            );
        }
        if !self
            .gallery
            .iter()
            .any(|d| d.capture.job.model == self.job.model)
        {
            list = list.child(
                row()
                    .gap(px(8.))
                    .p(px(9.))
                    .rounded(px(6.))
                    .bg(rgb(TINT))
                    .child(icon("cube", 17., MINT))
                    .child(
                        label(
                            self.job
                                .model
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string(),
                            12.,
                            MINT,
                        )
                        .truncate(),
                    ),
            );
        }
        list = list.child(line().my(px(10.))).child(
            title("film", "Animaciones")
                .child(spacer())
                .child(
                    label(self.catalog.clips.len().to_string(), 11., MUTED)
                        .px(px(6.))
                        .rounded(px(4.))
                        .bg(rgb(FIELD)),
                )
                .mb(px(5.)),
        );
        for (i, clip) in self.catalog.clips.iter().enumerate() {
            let on = self.job.clip.as_ref() == Some(&clip.name);
            let color = if on { MINT } else { MUTED };
            list = list.child(
                button(("clip", i), cx, move |v, cx| {
                    if let Some(clip) = v.catalog.clips.get(i) {
                        v.job.clip = Some(clip.name.clone());
                        v.refresh(cx);
                    }
                })
                .justify_start()
                .px(px(11.))
                .h(px(37.))
                .gap(px(9.))
                .flex_shrink_0()
                .when(on, |el| el.bg(rgb(TINT)))
                .child(icon("clip", 16., color))
                .child(
                    label(clip.name.clone(), 13., if on { MINT } else { TEXT })
                        .flex_1()
                        .truncate(),
                )
                .child(
                    label(
                        format!("{:.2} s", (clip.end - clip.start) / self.catalog.fps),
                        12.,
                        color,
                    )
                    .flex_shrink_0(),
                ),
            );
        }
        list.child(spacer()).child(
            button("copy", cx, |v, cx| {
                if !v.busy() {
                    v.copy_command(cx)
                }
            })
            .justify_start()
            .h(px(34.))
            .flex_shrink_0()
            .gap(px(9.))
            .px(px(9.))
            .mt(px(8.))
            .child(icon("code", 17., MUTED))
            .child(label("Copiar comando CLI", 12., MUTED)),
        )
    }

    fn inspector(&self, cx: &mut Context<Self>) -> Button {
        let job = &self.job;
        let sampler = group()
            .child(choice(
                "adaptive",
                "Poses clave",
                job.sampling == Sampling::Adaptive,
                cx,
                |v, cx| {
                    v.job.sampling = Sampling::Adaptive;
                    v.refresh(cx)
                },
            ))
            .child(choice(
                "uniform",
                "Uniforme",
                job.sampling == Sampling::Uniform,
                cx,
                |v, cx| {
                    v.job.sampling = Sampling::Uniform;
                    v.refresh(cx)
                },
            ));
        let mut output = col().gap(px(4.)).flex_shrink_0();
        for (i, opts) in [
            [
                ("PNG", Format::Png),
                ("JPG", Format::Jpg),
                ("WebP", Format::Webp),
            ],
            [
                ("GIF anim.", Format::Gif),
                ("GIF fijo", Format::GifSheet),
                ("Sueltos", Format::Frames),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            let mut formats = group();
            for (j, (text, format)) in opts.into_iter().enumerate() {
                formats = formats.child(choice(
                    ("format", i * 3 + j),
                    text,
                    self.format == format,
                    cx,
                    move |v, _| v.format = format,
                ));
            }
            output = output.child(formats);
        }
        col()
            .id("inspector")
            .w(px(270.))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .p(px(17.))
            .gap(px(9.))
            .bg(rgb(PANEL))
            .border_l_1()
            .border_color(rgb(EDGE))
            .child(title("sliders", "Captura"))
            .child(field(
                "Cuadros",
                adjust("frames", job.frames.to_string(), cx, |v, k, cx| {
                    v.job.frames = (v.job.frames as i32 + k).clamp(1, 256) as u32;
                    v.refresh(cx)
                }),
            ))
            .child(sampler)
            .child(field(
                "Bucle",
                toggle("repeat", !job.once, cx, |job| job.once = !job.once),
            ))
            .child(field(
                "Centrar en X",
                toggle("center", job.center_x, cx, |job| {
                    job.center_x = !job.center_x
                }),
            ))
            .child(line().my(px(2.)))
            .child(title("camera", "Cámara"))
            .child(field(
                "Giro",
                adjust("yaw", format!("{}°", job.yaw), cx, |v, k, cx| {
                    v.job.yaw = (v.job.yaw + 5. * k as f32).rem_euclid(360.);
                    v.refresh(cx)
                }),
            ))
            .child(field(
                "Elevación",
                adjust("height", format!("{}°", job.elevation), cx, |v, k, cx| {
                    v.job.elevation = (v.job.elevation + 5. * k as f32).clamp(-90., 90.);
                    v.refresh(cx)
                }),
            ))
            .child(line().my(px(2.)))
            .child(title("grid", "Salida"))
            .child(field(
                "Celda",
                adjust("resolution", format!("{} px", job.size), cx, |v, k, cx| {
                    const SIZES: [u32; 10] = [32, 48, 64, 96, 128, 192, 256, 320, 512, 1024];
                    let n = SIZES
                        .iter()
                        .position(|&size| size == v.job.size)
                        .unwrap_or(6);
                    v.job.size = SIZES[(n as i32 + k).clamp(0, 9) as usize];
                    v.refresh(cx)
                }),
            ))
            .child(field(
                "Columnas",
                adjust("columns", self.columns.to_string(), cx, |v, k, _| {
                    v.columns = (v.columns as i32 + k).clamp(1, v.job.frames as i32) as u32;
                }),
            ))
            .child(output)
    }
}

fn backdrop(light: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width) as usize;
            let height = f32::from(bounds.size.height) as usize;
            let step = if light { 16 } else { 22 };
            for x in (0..width).step_by(step) {
                for y in (0..height).step_by(step) {
                    if light && (x / step + y / step) % 2 == 0 {
                        continue;
                    }
                    let p = bounds.origin + point(px(x as f32), px(y as f32));
                    let len = px(if light { 16. } else { 1.5 });
                    window.paint_quad(fill(
                        Bounds::new(p, size(len, len)),
                        rgb(if light { 0xcdd2dc } else { 0x303641 }),
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

fn bracket(left: bool, top: bool) -> Div {
    div()
        .absolute()
        .size(px(16.))
        .border_color(rgb(0x687382))
        .when(left, |el| el.left_0().border_l_2())
        .when(!left, |el| el.right_0().border_r_2())
        .when(top, |el| el.top_0().border_t_2())
        .when(!top, |el| el.bottom_0().border_b_2())
}

impl Editor {
    fn stage(&self, width: f32, height: f32, cx: &mut Context<Self>) -> Div {
        let edge = (width - 68.).min(height - 121.).max(100.);
        let mut stage = col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(BASE))
            .relative()
            .overflow_hidden();
        let mut toolbar = row()
            .justify_between()
            .h(px(54.))
            .px(px(17.))
            .flex_shrink_0();
        let mut tabs = row().gap(px(4.));
        for (sheet, text, name) in [(false, "Vista previa", "preview"), (true, "Hoja", "grid")] {
            let active = self.sheet == sheet;
            let color = if active { TEXT } else { MUTED };
            tabs = tabs.child(
                button(name, cx, move |v, _| {
                    v.sheet = sheet;
                    if sheet {
                        v.playing = false
                    }
                })
                .px(px(11.))
                .h(px(30.))
                .when(active, |el| el.bg(rgb(FIELD)))
                .child(icon(name, 15., color))
                .child(label(text, 12., color)),
            );
        }
        toolbar = toolbar.child(tabs).child(
            button("contrast", cx, |v, _| v.light = !v.light)
                .h(px(28.))
                .px(px(7.))
                .child(
                    col()
                        .rounded(px(3.))
                        .overflow_hidden()
                        .children([true, false].map(|even| {
                            row().children([true, false].map(|x| {
                                div().size(px(7.)).bg(rgb(if x == even {
                                    0xc3cad5
                                } else {
                                    0x626c7d
                                }))
                            }))
                        })),
                )
                .child(label("Fondo", 12., MUTED)),
        );
        let mut preview = row()
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .justify_center()
            .overflow_hidden()
            .when(self.light, |el| el.bg(rgb(0xe5e9f0)))
            .child(backdrop(self.light));
        let dims = self.current.job.size;
        let columns = self.columns.min(self.frames.len() as u32);
        let rows = (self.frames.len() as u32).div_ceil(columns);
        if self.sheet {
            let cell = ((width - 50.) / columns as f32).min((height - 135.) / rows as f32);
            let mut grid = col();
            for chunk in self.frames.chunks(columns as usize) {
                grid = grid.child(row().children(chunk.iter().map(|image| {
                    div()
                        .size(px(cell))
                        .border_1()
                        .border_color(rgb(EDGE))
                        .child(
                            img(image.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        )
                })));
            }
            preview = preview.child(grid);
        } else {
            preview = preview.child(
                div()
                    .relative()
                    .size(px(edge))
                    .border_1()
                    .border_color(rgba(0x7e889a35))
                    .child(
                        img(self.frames[self.index].clone())
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(bracket(true, true))
                    .child(bracket(true, false))
                    .child(bracket(false, true))
                    .child(bracket(false, false)),
            );
        }
        if self.busy() {
            preview =
                preview.child(
                    row()
                        .absolute()
                        .inset_0()
                        .bg(rgba(0x10151dc9))
                        .justify_center()
                        .child(
                            col()
                                .w(px(246.))
                                .gap(px(12.))
                                .p(px(16.))
                                .bg(rgb(PANEL))
                                .rounded(px(10.))
                                .border_1()
                                .border_color(rgb(EDGE))
                                .child(
                                    row()
                                        .justify_between()
                                        .child(label(
                                            if self.progress == 0 {
                                                "Analizando poses…".into()
                                            } else {
                                                format!(
                                                    "Capturando  {} / {}",
                                                    self.progress, self.job.frames
                                                )
                                            },
                                            13.,
                                            TEXT,
                                        ))
                                        .child(
                                            button("cancel", cx, |v, cx| {
                                                v.display(v.current.clone(), cx)
                                            })
                                            .size(px(25.))
                                            .child(icon("close", 16., MUTED)),
                                        ),
                                )
                                .child(
                                    div().h(px(4.)).rounded_full().bg(rgb(EDGE)).child(
                                        div().rounded_full().h_full().bg(rgb(MINT)).w(relative(
                                            self.progress as f32 / self.job.frames as f32,
                                        )),
                                    ),
                                ),
                        ),
                );
        }
        stage = stage.child(toolbar).child(preview);
        let mut views = row()
            .h(px(56.))
            .px(px(16.))
            .justify_center()
            .gap(px(5.))
            .flex_shrink_0();
        if self.sheet {
            views = views.child(label(
                format!(
                    "{} × {} px    /    {} columnas    /    {} filas",
                    columns * dims,
                    rows * dims,
                    columns,
                    rows
                ),
                12.,
                MUTED,
            ));
        } else {
            for (i, (text, yaw, elevation)) in [
                ("Lateral", 0., 0.),
                ("3/4", 32., 9.),
                ("Frontal", 90., 0.),
                ("Isométrica", 45., 35.264),
                ("Cenital", 0., 90.),
            ]
            .into_iter()
            .enumerate()
            {
                let on = self.job.yaw == yaw && self.job.elevation == elevation;
                views = views.child(
                    button(("view", i), cx, move |v, cx| {
                        v.job.yaw = yaw;
                        v.job.elevation = elevation;
                        v.refresh(cx)
                    })
                    .h(px(29.))
                    .px(px(11.))
                    .when(on, |el| el.bg(rgb(TINT)))
                    .child(label(text, 12., if on { MINT } else { MUTED })),
                );
            }
        }
        stage.child(views)
    }

    fn strip(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let count = self.frames.len();
        let mut controls = row()
            .h(px(51.))
            .gap(px(10.))
            .flex_shrink_0()
            .child(
                button("back", cx, |v, _| {
                    v.sheet = false;
                    v.step(-1)
                })
                .size(px(29.))
                .child(icon("back", 17., TEXT)),
            )
            .child(
                button("play", cx, |v, _| {
                    v.sheet = false;
                    v.play()
                })
                .size(px(31.))
                .bg(rgb(MINT))
                .rounded_full()
                .child(icon(
                    if self.playing { "pause" } else { "play" },
                    16.,
                    DARK,
                )),
            )
            .child(
                button("next", cx, |v, _| {
                    v.sheet = false;
                    v.step(1)
                })
                .size(px(29.))
                .child(icon("next", 17., TEXT)),
            )
            .child(div().h(px(18.)).w(px(1.)).mx(px(4.)).bg(rgb(EDGE)))
            .child(
                label(format!("{:02}  /  {:02}", self.index + 1, count), 13., TEXT)
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(label(
                format!("{} ms", self.durations[self.index]),
                12.,
                MUTED,
            ))
            .child(spacer())
            .child(icon("clock", 14., MUTED))
            .child(label(
                format!(
                    "{:.2} s",
                    self.durations.iter().map(|&ms| ms as f64).sum::<f64>() / 1000.
                ),
                12.,
                MUTED,
            ))
            .child(div().h(px(15.)).w(px(1.)).mx(px(5.)).bg(rgb(EDGE)))
            .child(icon("film", 15., MUTED))
            .child(
                label(self.current.clip.clone(), 13., TEXT)
                    .max_w(px(200.))
                    .truncate(),
            );
        if !self.current.job.once {
            controls = controls.child(icon("loop", 16., MINT));
        }
        let frame_width = ((width - 40. - (count - 1) as f32 * 9.) / count as f32).clamp(98., 186.);
        let mut strip = row()
            .id("strip")
            .w_full()
            .h(px(107.))
            .overflow_x_scroll()
            .gap(px(9.))
            .track_scroll(&self.timeline);
        for (i, frame) in self.frames.iter().enumerate() {
            let active = i == self.index;
            strip = strip.child(
                button(("frame", i), cx, move |v, _| {
                    v.playing = false;
                    v.index = i;
                    v.sheet = false
                })
                .w(px(frame_width))
                .h(px(103.))
                .flex_shrink_0()
                .relative()
                .border_1()
                .border_color(rgb(if active { MINT } else { EDGE }))
                .bg(rgb(if active { TINT } else { FIELD }))
                .child(
                    img(frame.clone())
                        .size(px(94.))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    label(
                        format!("{:02}", i + 1),
                        11.,
                        if active { MINT } else { MUTED },
                    )
                    .absolute()
                    .top(px(6.))
                    .left(px(8.)),
                ),
            );
        }
        col()
            .bg(rgb(PANEL))
            .h(px(174.))
            .px(px(20.))
            .border_t_1()
            .border_color(rgb(EDGE))
            .flex_shrink_0()
            .child(controls)
            .child(strip)
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let side = self.job.size;
        let status = if self.message.is_empty() {
            format!(
                "{} × {} px por cuadro     /     Hoja de {} × {} px",
                side,
                side,
                side * self.columns,
                side * self.job.frames.div_ceil(self.columns)
            )
        } else {
            self.message.clone()
        };
        let color = if self.error { 0xff947e } else { MINT };
        row()
            .h(px(32.))
            .px(px(20.))
            .gap(px(9.))
            .border_t_1()
            .border_color(rgb(EDGE))
            .bg(rgb(BASE))
            .flex_shrink_0()
            .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
            .child(
                label(status, 11., if self.error { color } else { MUTED })
                    .truncate()
                    .min_w_0(),
            )
            .when(self.saved.is_some(), |el| {
                el.child(
                    button("reveal", cx, |v, cx| {
                        if let Some(file) = &v.saved {
                            cx.reveal_path(file)
                        }
                    })
                    .child(label("Mostrar archivo", 11., MINT)),
                )
            })
            .child(spacer())
            .child(
                button("out", cx, |v, cx| v.pick(true, cx))
                    .px(px(6.))
                    .h(px(24.))
                    .flex_shrink_0()
                    .child(icon("folder", 14., MUTED))
                    .child(
                        label(self.out.to_string_lossy().to_string(), 11., MUTED)
                            .max_w(px(340.))
                            .truncate(),
                    )
                    .child(icon("right", 12., DIM)),
            )
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
        col()
            .size_full()
            .font_family("DejaVu Sans")
            .bg(rgb(BASE))
            .text_color(rgb(TEXT))
            .text_size(px(13.))
            .track_focus(&self.focus)
            .on_drop(cx.listener(|v, paths: &ExternalPaths, _, cx| {
                if let Some(p) = paths.paths().first() {
                    if p.is_dir() {
                        v.out = p.clone();
                        cx.notify()
                    } else {
                        v.open_model(p.clone(), cx)
                    }
                }
            }))
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, _, cx| {
                match e.keystroke.key.as_str() {
                    "space" => {
                        v.sheet = false;
                        v.play()
                    }
                    "left" => {
                        v.sheet = false;
                        v.step(-1)
                    }
                    "right" => {
                        v.sheet = false;
                        v.step(1)
                    }
                    "escape" if v.busy() => v.display(v.current.clone(), cx),
                    "o" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                        v.pick(false, cx)
                    }
                    "v" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            let path = PathBuf::from(text.trim().trim_matches('"'));
                            if path.is_dir() {
                                v.out = path;
                                v.status("Carpeta seleccionada".into(), false);
                            } else if path.is_file() {
                                v.open_model(path, cx);
                            } else {
                                v.status(
                                    "Pega la ruta de un modelo o una carpeta existente".into(),
                                    true,
                                );
                            }
                        }
                    }
                    "s" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                        v.save(cx)
                    }
                    _ => return,
                }
                cx.notify();
            }))
            .child(self.header(cx))
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .child(self.library(cx))
                    .child(self.stage(width - 508., height - 270., cx))
                    .child(self.inspector(cx)),
            )
            .child(self.strip(width, cx))
            .child(self.footer(cx))
    }
}
