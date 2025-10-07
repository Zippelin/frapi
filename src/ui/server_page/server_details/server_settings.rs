use egui::{vec2, Align, Button, Frame, Label, Layout, Margin, RichText, ScrollArea, TextEdit, Ui};

use crate::states::{
    servers_page::server::{HttpServer, WsServer},
    style::Style,
};

pub struct ServerSettings {}

impl ServerSettings {
    /// Draw server settings, return bool if data was changed
    pub fn update_as_ws(ui: &mut Ui, server: &mut WsServer, style: &Style) -> bool {
        // is_changed
        let (is_changed, is_started, is_stoped) = Self::update_generic_settings(
            ui,
            &mut server.draft.name,
            &mut server.draft.address,
            &mut server.draft.port,
            &mut server.draft.base_uri,
            server.is_working,
            style,
        );

        if is_started {
            server.is_working = true;
            // server.executor.run();
        }

        if is_stoped {
            server.is_working = false;
            // server.executor.stop();
        }

        is_changed
    }

    /// Generic draw for server setting.
    /// Return tuplet - settings_is_changed, server_is_started, server_is_stoped
    fn update_generic_settings(
        ui: &mut Ui,
        server_name: &mut String,
        server_address: &mut String,
        server_port: &mut String,
        server_uri: &mut String,
        server_is_working: bool,
        style: &Style,
    ) -> (bool, bool, bool) {
        let mut is_changed = false;
        let mut is_started = false;
        let mut is_stoped = false;

        Frame::new()
            .fill(style.details_panel().main)
            .inner_margin(Margin::symmetric(20, 5))
            .show(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new("Settings")
                            .font(style.fonts.header2())
                            .color(style.text_color().weak),
                    )
                    .selectable(false),
                );
            });

        ui.separator();

        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new("server name:")
                            .font(style.fonts.label_weak())
                            .color(style.text_color().main),
                    )
                    .selectable(false),
                );
                let name_response = ui.add(
                    TextEdit::singleline(server_name)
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
                        RichText::new("server address:")
                            .font(style.fonts.label_weak())
                            .color(style.text_color().main),
                    )
                    .selectable(false),
                );
                let address_response = ui.add(
                    TextEdit::singleline(server_address)
                        .desired_width(ui.available_width())
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(ui.available_width(), 30.))
                        .vertical_align(Align::Center)
                        .hint_text("server address"),
                );

                ui.add_space(10.);

                ui.add(
                    Label::new(
                        RichText::new("server port:")
                            .font(style.fonts.label_weak())
                            .color(style.text_color().main),
                    )
                    .selectable(false),
                );

                let port_response = ui.add(
                    TextEdit::singleline(server_port)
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

                let uri_response = ui.add(
                    TextEdit::singleline(server_uri)
                        .desired_width(ui.available_width())
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(ui.available_width(), 30.))
                        .vertical_align(Align::Center)
                        .cursor_at_end(true)
                        .hint_text("server uri"),
                );

                if uri_response.changed() {
                    if !server_uri.starts_with("/") {
                        *server_uri = format!("/{server_uri}");
                    }
                }
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "http://{}:{}{}",
                            server_address, server_port, server_uri
                        ))
                        .font(style.fonts.label_weak())
                        .color(style.text_color().weak),
                    )
                    .selectable(false),
                );

                ui.add_space(10.);

                ui.horizontal(|ui| {
                    if ui
                        .add(
                            Button::new(
                                RichText::new(if server_is_working { "Stop" } else { "Start" })
                                    .font(style.fonts.header2())
                                    .color(style.text_color().main),
                            )
                            .min_size(vec2(ui.available_width(), 40.))
                            .fill(if server_is_working {
                                style.color_danger()
                            } else {
                                style.color_success()
                            }),
                        )
                        .clicked()
                    {
                        if server_is_working {
                            is_stoped = true
                        } else {
                            is_started = true
                        }
                    };
                });

                ui.add_space(ui.available_height());

                if name_response.changed()
                    || uri_response.changed()
                    || port_response.changed()
                    || address_response.changed()
                {
                    is_changed = true
                }
            })
        });
        (is_changed, is_started, is_stoped)
    }

    /// Draw server settings, return bool if data was changed.
    /// Checking executor state and receiving it messages here.
    pub fn update_as_http(ui: &mut Ui, server: &mut HttpServer, style: &Style) -> bool {
        let (is_changed, is_started, is_stoped) = Self::update_generic_settings(
            ui,
            &mut server.draft.name,
            &mut server.draft.address,
            &mut server.draft.port,
            &mut server.draft.base_uri,
            server.is_working,
            style,
        );

        if is_started {
            server.is_working = true;
            server.executor.run(&server.draft);
        }

        if is_stoped {
            server.is_working = false;
            server.executor.stop();
        }

        let (server_called_stop, logs) = server.executor.read_state();
        if server_called_stop {
            server.is_working = false
        }

        if logs.len() > 0 {
            server.logs.append(logs);
        }
        is_changed
    }
}
