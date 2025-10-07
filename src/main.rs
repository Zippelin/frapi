#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::App;
use eframe::Frame;
use egui::Context;

use crate::{settings::Settings, states::States, ui::UI};

pub mod executor;
pub mod settings;
pub mod states;
pub mod ui;

/// FRapi application
pub struct Frapi {
    pub ui: UI,
}

impl Frapi {
    /// Load application settings, convert to States
    pub fn new() -> Self {
        let settings = Settings::load();
        let states = States::from(&settings);
        let ui = UI::new(states);
        Self { ui }
    }

    /// Run application
    /// This is start point, it calls new() inside, not need to create instance beforehand
    pub fn run() {
        let app_states = Self::new();

        // Loads PNG icon on build
        let icon_bytes = include_bytes!("../assets/icon.png");
        let icon = eframe::icon_data::from_png_bytes(icon_bytes).unwrap();

        let mut viewport = egui::ViewportBuilder::default()
            .with_inner_size(app_states.ui.states.options.window_size)
            .with_min_inner_size([800.0, 600.])
            .with_icon(icon);

        if let Some(pos) = app_states.ui.states.options.window_position {
            viewport = viewport.with_position(pos)
        };

        let options = eframe::NativeOptions {
            viewport,
            ..Default::default()
        };

        let _ = eframe::run_native("FrAPI", options, Box::new(|_| Ok(Box::new(app_states))));
    }
}

impl App for Frapi {
    fn update(&mut self, ctx: &Context, frame: &mut Frame) {
        let _ = frame;
        // Add image cacher
        egui_extras::install_image_loaders(ctx);
        self.ui.update(ctx);
    }
}

#[tokio::main]
async fn main() {
    Frapi::run();
}
