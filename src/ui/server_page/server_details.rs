use egui::{CentralPanel, Frame, Margin, SidePanel, TopBottomPanel, Ui};

use crate::{states::States, ui::server_page::server_details::server_settings::ServerSettings};

mod server_data_collections;
mod server_logs;
mod server_routes;
mod server_settings;

/// Details of selected server
pub struct ServersDetails {}

impl ServersDetails {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        if !states.servers_page.selected_server.is_selected() {
            return;
        }

        // Top panel with settings and routes
        TopBottomPanel::top("server-settings_routes-panel")
            .resizable(true)
            .default_height(ui.available_height() / 2.)
            .min_height(100.)
            .frame(Frame::new().fill(states.style.details_panel().main))
            .show_inside(ui, |ui| {
                // Server Settings
                SidePanel::left("server-settings-panel")
                    .frame(
                        Frame::new()
                            .fill(states.style.details_panel().main)
                            .inner_margin(Margin::same(5)),
                    )
                    .show_inside(ui, |ui| {
                        // Horizontal invisible spacer for panel resize ot work
                        ui.horizontal(|ui| {
                            ui.add_space(ui.available_width());
                        });
                        if states.servers_page.selected_server.is_http() {
                            ServerSettings::update_as_http(
                                ui,
                                &mut states.servers_page.http_servers
                                    [states.servers_page.selected_server.get_idx()],
                                &states.style,
                            );
                        };

                        if states.servers_page.selected_server.is_ws() {
                            ServerSettings::update_as_ws(
                                ui,
                                &mut states.servers_page.ws_servers
                                    [states.servers_page.selected_server.get_idx()],
                                &states.style,
                            );
                        }
                    });

                // Server routes
                CentralPanel::default()
                    .frame(
                        Frame::new()
                            .fill(states.style.details_panel().main)
                            .inner_margin(Margin::same(5)),
                    )
                    .show_inside(ui, |ui| {
                        ui.label("server routes");
                    });
            });

        // Bottom panel with data collections and logs
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(states.style.details_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show_inside(ui, |ui| {
                ui.label("text");
            });
    }
}
