use egui::{CentralPanel, Context, SidePanel};

use crate::{states::States, ui::server_page::servers_list::ServersList};

pub mod servers_list;

pub struct ServerPage {
    servers_list: ServersList,
}

impl ServerPage {
    pub fn new() -> Self {
        Self {
            servers_list: ServersList::new(),
        }
    }

    pub fn update(&mut self, ctx: &Context, states: &mut States) {
        SidePanel::left("servers-list")
            .width_range(200.0..=500.)
            .show(ctx, |ui| {
                self.servers_list.update(ui, states);
            });
        CentralPanel::default().show(ctx, |ui| {
            ui.label("central");
        });
    }
    
}
