use egui::{vec2, Align, Button, Frame, Label, Layout, Margin, RichText, ScrollArea, TextEdit, Ui};

use crate::states::{
    servers_page::server::{HttpServer, WsServer},
    style::Style,
};

pub struct ServerSettings {}

impl ServerSettings {
    pub fn update_as_ws(ui: &mut Ui, server: &mut WsServer, style: &Style) {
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
                        .hint_text("server uri"),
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

                ui.add_space(ui.available_height());
            })
        });
    }

    pub fn update_as_http(ui: &mut Ui, server: &mut HttpServer, style: &Style) {}
}
