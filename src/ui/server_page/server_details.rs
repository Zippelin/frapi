use egui::{
    vec2, Align, Button, CentralPanel, Frame, Label, Layout, Margin, RichText, SidePanel, TextEdit,
    Ui,
};

use crate::states::{
    servers_page::{server::WsServer, ServerType},
    style::Style,
    States,
};

/// Details of selected server
pub struct ServersDetails {}

impl ServersDetails {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        let server = if let Some(s) = states.servers_page.get_selected_server_mut() {
            s
        } else {
            return;
        };

        match server {
            ServerType::WS(ws_server) => self.update_ws_server(ui, ws_server, &states.style),
            ServerType::HTTP(http_server) => return,
        }
    }

    fn update_ws_server(&self, ui: &mut Ui, server: &mut WsServer, style: &Style) {
        SidePanel::left("server-details-settings")
            .resizable(true)
            .width_range(200.0..=400.)
            .frame(
                Frame::new()
                    .fill(style.details_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show_inside(ui, |ui| {
                ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                    ui.add(
                        Label::new(
                            RichText::new("server name:")
                                .font(style.fonts.label_weak())
                                .color(style.text_color().main),
                        )
                        .selectable(false),
                    );
                    ui.add(
                        TextEdit::singleline(&mut server.draft.name)
                            .desired_width(ui.available_width())
                            .text_color(style.text_color().main)
                            .background_color(style.details_panel().weak)
                            .font(style.fonts.textedit_medium())
                            .min_size(vec2(ui.available_width(), 30.))
                            .vertical_align(Align::Center)
                            .hint_text("server name"),
                    );

                    ui.add_space(10.);

                    ui.add(
                        Label::new(
                            RichText::new("server uri:")
                                .font(style.fonts.label_weak())
                                .color(style.text_color().main),
                        )
                        .selectable(false),
                    );
                    ui.add(
                        TextEdit::singleline(&mut server.draft.base_uri)
                            .desired_width(ui.available_width())
                            .text_color(style.text_color().main)
                            .background_color(style.details_panel().weak)
                            .font(style.fonts.textedit_medium())
                            .min_size(vec2(ui.available_width(), 30.))
                            .vertical_align(Align::Center)
                            .hint_text("server name"),
                    );
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "http:\\\\0.0.0.0:{}\\{}",
                                server.draft.port, server.draft.base_uri
                            ))
                            .font(style.fonts.label_weak())
                            .color(style.text_color().weak),
                        )
                        .selectable(false),
                    );

                    ui.add_space(10.);

                    ui.horizontal(|ui| {
                        ui.add(
                            Button::new(
                                RichText::new(if server.is_working { "Start" } else { "Stop" })
                                    .font(style.fonts.header2())
                                    .color(style.text_color().main),
                            )
                            .min_size(vec2(ui.available_width(), 40.))
                            .fill(if server.is_working {
                                style.color_danger()
                            } else {
                                style.color_success()
                            }),
                        );
                    });
                });
            });

        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(style.details_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show_inside(ui, |ui| {
                ui.label("text");
            });
    }
}
