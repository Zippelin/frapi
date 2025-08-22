use egui::{CentralPanel, TopBottomPanel, Ui};

use crate::states::States;

pub struct ServersList {}

impl ServersList {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        TopBottomPanel::top("servers-list-http")
            .resizable(true)
            .default_height(ui.available_height() / 2.)
            .height_range(200.0..=ui.available_height() - 300.)
            .show_inside(ui, |ui| {
                ui.label("Https");

                ui.add_space(ui.available_height());
            });
        CentralPanel::default().show_inside(ui, |ui| {
            ui.label("ws");
        });
    }
}
