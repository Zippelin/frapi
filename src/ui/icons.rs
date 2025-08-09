use egui::{include_image, ImageSource};

pub struct Icon {}

impl Icon {
    pub fn go() -> String {
        "⏵".into()
    }
    pub fn triangle_right() -> String {
        "▶".into()
    }
    pub fn triangle_bottom() -> String {
        "▼".into()
    }
    pub fn delete() -> String {
        "✖".into()
    }
    pub fn list() -> String {
        "☰".into()
    }

    pub fn trash_black() -> ImageSource<'static> {
        include_image!("../../assets/trash-black.png")
    }

    pub fn trash_white() -> ImageSource<'static> {
        include_image!("../../assets/trash-white.png")
    }
}
