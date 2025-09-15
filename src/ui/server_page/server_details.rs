use egui::{CentralPanel, Frame, Margin, SidePanel, TopBottomPanel, Ui};

use crate::{
    states::States,
    ui::server_page::server_details::{
        server_collections::ServerCollections, server_routes::ServerRoutes,
        server_settings::ServerSettings,
    },
};

mod server_collections;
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
                    .min_width(150.)
                    .frame(
                        Frame::new()
                            .fill(states.style.details_panel().main)
                            .inner_margin(Margin::symmetric(5, 0)),
                    )
                    .show_inside(ui, |ui| {
                        // Horizontal invisible spacer for panel resize to work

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

                // Server routes and list of collections
                CentralPanel::default()
                    .frame(Frame::new().fill(states.style.details_panel().main))
                    .show_inside(ui, |ui| {
                        // Routes canvas
                        SidePanel::left("server-routes-panel")
                            .default_width(500.)
                            .min_width(400.)
                            .frame(Frame::new().fill(states.style.details_panel().main))
                            .show_inside(ui, |ui| {
                                if states.servers_page.selected_server.is_http() {
                                    ServerRoutes::update_as_http(
                                        ui,
                                        &mut states.servers_page.http_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        &states.style,
                                    );
                                };

                                if states.servers_page.selected_server.is_ws() {
                                    ServerRoutes::update_as_ws(
                                        ui,
                                        &mut states.servers_page.ws_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        &states.style,
                                    );
                                }
                            });

                        // List of data collections
                        CentralPanel::default()
                            .frame(
                                Frame::new().fill(states.style.details_panel().main), // .inner_margin(Margin::symmetric(5, 0)),
                            )
                            .show_inside(ui, |ui| {
                                if states.servers_page.selected_server.is_ws() {
                                    ServerCollections::update_as_ws(
                                        ui,
                                        &mut states.servers_page.ws_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        &mut states.servers_page.selected_response_collections,
                                        &states.style,
                                    );
                                };

                                if states.servers_page.selected_server.is_http() {
                                    ServerCollections::update_as_http(
                                        ui,
                                        &mut states.servers_page.http_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        &mut states.servers_page.selected_response_collections,
                                        &states.style,
                                    );
                                };
                            })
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
                ui.label(format!(
                    "{:?}",
                    states.servers_page.selected_response_collections
                ));
            });
    }
}
