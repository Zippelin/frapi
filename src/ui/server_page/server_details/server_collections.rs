use egui::{vec2, Align, Button, Frame, Label, Layout, Margin, RichText, ScrollArea, Ui};

use crate::states::{
    servers_page::server::{HttpServer, WsServer},
    style::Style,
};

pub struct ServerCollections {}

impl ServerCollections {
    pub fn update_as_ws(
        ui: &mut Ui,
        server: &mut WsServer,
        selected_server: &mut Option<String>,
        style: &Style,
    ) {
        Self::update_header(ui, style);
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            Frame::new()
                .fill(style.details_panel().main)
                .inner_margin(Margin::same(5))
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.style_mut().spacing.button_padding = vec2(10., 10.);

                        for (response_id, response) in &server.draft.responses {
                            if ui
                                .add(
                                    Button::new(
                                        RichText::new(response.name())
                                            .color(style.text_color().main),
                                    )
                                    .fill(style.details_panel().weak),
                                )
                                .clicked()
                            {
                                *selected_server = Some(response_id.clone());
                            }
                        }
                    });
                });
        });
    }

    pub fn update_as_http(
        ui: &mut Ui,
        server: &mut HttpServer,
        selected_server: &mut Option<String>,
        style: &Style,
    ) {
        Self::update_header(ui, style);
    }

    fn update_header(ui: &mut Ui, style: &Style) {
        Frame::new()
            .fill(style.details_panel().main)
            .inner_margin(Margin::symmetric(20, 5))
            .show(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new("Data collections")
                            .font(style.fonts.header2())
                            .color(style.text_color().weak),
                    )
                    .selectable(false),
                );
            });

        ui.separator();
    }

    fn update_collection_item(ui: &mut Ui, style: &Style) {}
}
