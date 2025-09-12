use egui::{CentralPanel, Frame, Label, Margin, RichText, TopBottomPanel, Ui};

use crate::{
    states::States,
    ui::server_page::servers_list::server_item::{HttpServerWidget, WsServerWidget},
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
                for i in 0..states.servers_page.ws_servers.len() {
                    let server = &mut states.servers_page.http_servers[i];
                    let is_selected = if states.servers_page.selected_server.is_http() {
                        states.servers_page.selected_server.get_idx() == i
                    } else {
                        false
                    };

                    let response = HttpServerWidget::update(ui, server, is_selected, &states.style);

                    if response.response.contains_pointer() {
                        server.is_hovered = true
                    } else {
                        server.is_hovered = false
                    };

                    // Cant detect clicked form Frame, using hard way to detect clicks
                    if response.response.contains_pointer()
                        && ui.input(|r| r.pointer.primary_clicked())
                    {
                        states.servers_page.selected_server.select_http(i);
                    };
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
                for i in 0..states.servers_page.ws_servers.len() {
                    let server = &mut states.servers_page.ws_servers[i];
                    let is_selected = if states.servers_page.selected_server.is_ws() {
                        states.servers_page.selected_server.get_idx() == i
                    } else {
                        false
                    };

                    let response = WsServerWidget::update(ui, server, is_selected, &states.style);

                    if response.response.contains_pointer() {
                        server.is_hovered = true
                    } else {
                        server.is_hovered = false
                    };

                    // Cant detect clicked form Frame, using hard way to detect clicks
                    if response.response.contains_pointer()
                        && ui.input(|r| r.pointer.primary_clicked())
                    {
                        states.servers_page.selected_server.select_ws(i);
                    };
                }
            });
    }
}
