use gpui::{AssetSource, SharedString, Svg, prelude::*, px, rgb, svg};
use std::borrow::Cow;

pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, name: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let path = match name {
            "brand" => "M2 7L12 2 22 7 12 12Z M2 12L12 17 22 12 M2 17L12 22 22 17",
            "cube" => "M3 7L12 2 21 7 21 17 12 22 3 17Z M3 7L12 12 21 7 M12 12V22",
            "folder" => "M2 18V5Q2 4 4 4H9L12 7H20Q22 7 22 9V10M2 19L5 11H22L19 20H3Z",
            "export" => "M12 3V16 M7 11L12 16 17 11 M3 16V20Q3 21 5 21H19Q21 21 21 20V16",
            "film" => "M2 5H22V19H2Z M6 5V19 M18 5V19 M2 10H6 M2 14H6 M18 10H22 M18 14H22",
            "camera" => "M3 7H7L9 4H15L17 7H21V20H3Z M16 13A4 4 0 1 1 8 13A4 4 0 1 1 16 13Z",
            "sliders" => {
                "M3 6H8 M12 6H21 M3 18H13 M17 18H21 M3 12H5 M9 12H21 M12 6A2 2 0 1 1 8 6A2 2 0 1 1 12 6 M9 12A2 2 0 1 1 5 12A2 2 0 1 1 9 12 M17 18A2 2 0 1 1 13 18A2 2 0 1 1 17 18"
            }
            "clip" => "M4 12L9 6 14 12 9 18Z M14 6L20 12 14 18",
            "grid" => "M3 3H10V10H3Z M14 3H21V10H14Z M3 14H10V21H3Z M14 14H21V21H14Z",
            "preview" => "M2 4H22V17H2Z M8 21H16 M12 17V21",
            "plus" => "M5 12H19 M12 5V19",
            "minus" => "M5 12H19",
            "next" => "M5 5L16 12 5 19Z M19 5V19",
            "back" => "M19 5L8 12 19 19Z M5 5V19",
            "play" => "M6 4L20 12 6 20Z",
            "pause" => "M6 5H9V19H6Z M15 5H18V19H15Z",
            "loop" => "M4 11V8Q4 6 6 6H20L17 3 M17 9L20 6 M20 13V16Q20 18 18 18H4L7 21 M7 15L4 18",
            "check" => "M4 12L9 17 20 6",
            "close" => "M6 6L18 18 M6 18L18 6",
            "right" => "M9 5L16 12 9 19",
            "left" => "M15 5L8 12 15 19",
            "code" => "M7 7L2 12 7 17 M17 7L22 12 17 17 M14 4L10 20",
            "clock" => "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12 M12 6V12L16 14",
            "add" => "M3 5H8L11 8H21V20H3Z M12 11V17 M9 14H15",
            "reset" => "M4 10A8 8 0 1 1 5 17 M4 4V10H10",
            _ => return Ok(None),
        };
        let fill = if ["play", "pause"].contains(&name) {
            "white"
        } else {
            "none"
        };
        Ok(Some(Cow::Owned(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path stroke="white" fill="{fill}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="{path}"/></svg>"#).into_bytes())))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
pub fn icon(name: &'static str, size: f32, color: u32) -> Svg {
    svg()
        .path(name)
        .size(px(size))
        .flex_shrink_0()
        .text_color(rgb(color))
}
