use egui::{CentralPanel, Context, Frame, Margin, SidePanel};

use crate::{
    states::States,
    ui::server_page::{server_details::ServersDetails, servers_list::ServersList},
};

pub mod server_details;
pub mod servers_list;

pub struct ServerPage {
    servers_list: ServersList,
    server_details: ServersDetails,
}

impl ServerPage {
    pub fn new() -> Self {
        Self {
            servers_list: ServersList::new(),
            server_details: ServersDetails::new(),
        }
    }

    pub fn update(&mut self, ctx: &Context, states: &mut States) {
        SidePanel::left("servers-list")
            .width_range(200.0..=500.)
            .frame(
                Frame::new()
                    .fill(states.style.left_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show(ctx, |ui| {
                self.servers_list.update(ui, states);
            });
        CentralPanel::default()
            .frame(Frame::new().fill(states.style.details_panel().main))
            .show(ctx, |ui| {
                self.server_details.update(ui, states);
            });
    }
}
