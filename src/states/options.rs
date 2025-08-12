use egui::{vec2, Pos2, Vec2};

use crate::settings::options_settings::OptionsSettings;

#[derive(Clone, Debug)]
pub struct Options {
    pub window_size: Vec2,
    pub window_position: Option<Pos2>,
}

impl From<&OptionsSettings> for Options {
    fn from(value: &OptionsSettings) -> Self {
        let window_position = if let Some(pos) = value.window_position {
            Some(Pos2 { x: pos.0, y: pos.1 })
        } else {
            None
        };
        Self {
            window_size: vec2(value.window_size.0, value.window_size.1),
            window_position,
        }
    }
}
