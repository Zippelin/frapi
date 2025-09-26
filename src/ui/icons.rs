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
    pub fn check() -> String {
        format!("\u{2714}")
    }
    pub fn arrow_bottom_right() -> String {
        "↘".into()
    }

    pub fn trash_black() -> ImageSource<'static> {
        include_image!("../../assets/trash-black.png")
    }

    pub fn trash_white() -> ImageSource<'static> {
        include_image!("../../assets/trash-white.png")
    }
    pub fn server_gray() -> ImageSource<'static> {
        include_image!("../../assets/server-gray.png")
    }

    pub fn client_gray() -> ImageSource<'static> {
        include_image!("../../assets/client-gray.png")
    }

    pub fn arrow_right() -> ImageSource<'static> {
        include_image!("../../assets/arrow-right.png")
    }
}
