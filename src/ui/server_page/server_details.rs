use egui::{CentralPanel, Frame, Margin, SidePanel, TopBottomPanel, Ui};

use crate::{
    states::States,
    ui::server_page::server_details::{
        server_bottom::ServerBottom, server_responses::ServerResponses,
        server_routes::ServerRoutes, server_settings::ServerSettings,
    },
};

mod server_bottom;
mod server_logs;
mod server_responses;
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
                        if states.servers_page.selected_server.is_http() {
                            let server = &mut states.servers_page.http_servers
                                [states.servers_page.selected_server.get_idx()];
                            if states.servers_page.selected_server.is_http() {
                                if ServerSettings::update_as_http(ui, server, &states.style) {
                                    server.is_changed = true;
                                }
                            }
                        }

                        if states.servers_page.selected_server.is_ws() {
                            let server = &mut states.servers_page.ws_servers
                                [states.servers_page.selected_server.get_idx()];
                            if ServerSettings::update_as_ws(ui, server, &states.style) {
                                server.is_changed = true
                            };
                        }
                    });

                // Server routes and list of collections
                CentralPanel::default()
                    .frame(Frame::new().fill(states.style.details_panel().main))
                    .show_inside(ui, |ui| {
                        // Routes canvas
                        SidePanel::left("server-routes-panel")
                            .default_width(ui.available_width() - 200.)
                            .width_range(400.0..=ui.available_width() - 200.)
                            .frame(Frame::new().fill(states.style.details_panel().main))
                            .show_inside(ui, |ui| {
                                if states.servers_page.selected_server.is_http() {
                                    let server = &mut states.servers_page.http_servers
                                        [states.servers_page.selected_server.get_idx()];
                                    if ServerRoutes::update_as_http(ui, server, &states.style) {
                                        server.is_changed = true
                                    }
                                };

                                if states.servers_page.selected_server.is_ws() {
                                    let server = &mut states.servers_page.ws_servers
                                        [states.servers_page.selected_server.get_idx()];
                                    if ServerRoutes::update_as_ws(ui, server, &states.style) {
                                        server.is_changed = true;
                                    }
                                }
                            });

                        // List of data collections
                        CentralPanel::default()
                            .frame(
                                Frame::new().fill(states.style.details_panel().main), // .inner_margin(Margin::symmetric(5, 0)),
                            )
                            .show_inside(ui, |ui| {
                                if states.servers_page.selected_server.is_ws() {
                                    ServerResponses::update_as_ws(
                                        ui,
                                        &mut states.servers_page.ws_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        states.servers_page.filtered_entities.filtered_ws_server(
                                            states.servers_page.selected_server.get_idx(),
                                        ),
                                        &mut states.servers_page.selected_response,
                                        &states.style,
                                    );
                                };

                                if states.servers_page.selected_server.is_http() {
                                    ServerResponses::update_as_http(
                                        ui,
                                        &mut states.servers_page.http_servers
                                            [states.servers_page.selected_server.get_idx()],
                                        states.servers_page.filtered_entities.filtered_http_server(
                                            states.servers_page.selected_server.get_idx(),
                                        ),
                                        &mut states.servers_page.selected_response,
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
                ServerBottom::update(ui, &mut states.servers_page, &states.style);
            });
    }
}
