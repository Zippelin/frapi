use egui::{CentralPanel, Frame, Label, Margin, RichText, TopBottomPanel, Ui};

use crate::{
    states::{servers_page::ServerType, States},
    ui::server_page::servers_list::server_item::WsServerWidget,
};

pub mod server_item;

pub struct ServersList {}

impl ServersList {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        // List of HTTP Servers
        TopBottomPanel::top("servers-list-http")
            .resizable(true)
            .default_height(ui.available_height() / 2.)
            .height_range(200.0..=ui.available_height() - 300.)
            .frame(Frame::new().fill(states.style.left_panel().main))
            .show_inside(ui, |ui| {
                ui.add(
                    Label::new(RichText::new("HTTP servers").font(states.style.fonts.header2()))
                        .selectable(false),
                );
                for i in 0..states.servers_page.servers.len() {
                    if let ServerType::HTTP(server) = &mut states.servers_page.servers[i] {
                        ui.label(server.draft.name.clone());
                    }
                }

                ui.add_space(ui.available_height());
            });
        // List of WS Servers
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(states.style.left_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show_inside(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new("Websocket servers").font(states.style.fonts.header2()),
                    )
                    .selectable(false),
                );
                for i in 0..states.servers_page.servers.len() {
                    if let ServerType::WS(server) = &mut states.servers_page.servers[i] {
                        let is_selected =
                            if let Some(selected_idx) = states.servers_page.selected_server_idx {
                                selected_idx == i
                            } else {
                                false
                            };

                        let response =
                            WsServerWidget::update(ui, server, is_selected, &states.style);

                        if response.response.contains_pointer() {
                            server.is_hovered = true
                        } else {
                            server.is_hovered = false
                        };

                        // Cant detect clicked form Frame, using hard way to detect clicks
                        if response.response.contains_pointer()
                            && ui.input(|r| r.pointer.primary_clicked())
                        {
                            states.servers_page.selected_server_idx = Some(i);
                        };
                    }
                }
            });
    }
}
