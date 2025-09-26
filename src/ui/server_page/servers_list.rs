use egui::{
    Align, CentralPanel, Color32, Frame, Grid, Label, Layout, Margin, RichText, ScrollArea, Stroke,
    TopBottomPanel, Ui,
};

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
        let columns_num = ((ui.available_width() - 90.) / 90.).round() as usize;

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

                ui.separator();

                ScrollArea::vertical().show(ui, |ui| {
                    // Remove separator visialization, but separator need to expand ScrollArea
                    ui.style_mut().visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
                    ui.separator();
                    Grid::new("http-list-grid")
                        .num_columns(columns_num)
                        .show(ui, |ui| {
                            for i in 0..states.servers_page.filtered_entities.http_items.len() {
                                let filtered_http_server =
                                    &states.servers_page.filtered_entities.http_items[i];
                                let server = &mut states.servers_page.http_servers
                                    [filtered_http_server.server_idx];
                                let is_selected = if states.servers_page.selected_server.is_http() {
                                    states.servers_page.selected_server.get_idx()
                                        == filtered_http_server.server_idx
                                } else {
                                    false
                                };

                                let response = HttpServerWidget::update(
                                    ui,
                                    server,
                                    is_selected,
                                    &states.style,
                                );

                                if response.response.contains_pointer() {
                                    server.is_hovered = true
                                } else {
                                    server.is_hovered = false
                                };

                                // Cant detect clicked form Frame, using hard way to detect clicks
                                if response.response.contains_pointer()
                                    && ui.input(|r| r.pointer.primary_clicked())
                                {
                                    states
                                        .servers_page
                                        .selected_server
                                        .select_http(filtered_http_server.server_idx);
                                    states.servers_page.selected_response = None;
                                };

                                if (i + 1) % columns_num == 0 {
                                    ui.end_row();
                                }
                            }
                            ui.end_row();
                        });
                });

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
                ui.separator();

                ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        // Remove separator visialization, but separator need to expand ScrollArea
                        ui.style_mut().visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
                        ui.separator();
                        Grid::new("ws-list-grid")
                            .num_columns(columns_num)
                            .show(ui, |ui| {
                                for i in 0..states.servers_page.filtered_entities.ws_items.len() {
                                    let filtered_ws_server =
                                        &states.servers_page.filtered_entities.ws_items[i];
                                    let server = &mut states.servers_page.ws_servers
                                        [filtered_ws_server.server_idx];
                                    let is_selected = if states.servers_page.selected_server.is_ws()
                                    {
                                        states.servers_page.selected_server.get_idx()
                                            == filtered_ws_server.server_idx
                                    } else {
                                        false
                                    };

                                    let response = WsServerWidget::update(
                                        ui,
                                        server,
                                        is_selected,
                                        &states.style,
                                    );

                                    if response.response.contains_pointer() {
                                        server.is_hovered = true
                                    } else {
                                        server.is_hovered = false
                                    };

                                    // Cant detect clicked form Frame, using hard way to detect clicks
                                    if response.response.contains_pointer()
                                        && ui.input(|r| r.pointer.primary_clicked())
                                    {
                                        states
                                            .servers_page
                                            .selected_server
                                            .select_ws(filtered_ws_server.server_idx);
                                        states.servers_page.selected_response = None;
                                    };

                                    if (i + 1) % columns_num == 0 {
                                        ui.end_row();
                                    }
                                }
                                ui.end_row();
                            })
                    });
                });
            });
    }
}
