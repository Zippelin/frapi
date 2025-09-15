use egui::{Frame, Label, Margin, RichText, Ui};

use crate::states::{
    servers_page::server::{HttpServer, WsServer},
    style::Style,
};

pub struct ServerCollections {}

impl ServerCollections {
    pub fn update_as_ws(ui: &mut Ui, server: &mut WsServer, style: &Style) {
        Self::update_header(ui, style);
    }

    pub fn update_as_http(ui: &mut Ui, server: &mut HttpServer, style: &Style) {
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
