use egui::{vec2, Align, ScrollArea, TextEdit, Ui};

use crate::states::{servers_page::server::response::ServerResponse, style::Style};

pub struct ServerCollectionTable {}

impl ServerCollectionTable {
    pub fn update(ui: &mut Ui, server_response: &mut ServerResponse, style: &Style) {
        ui.add(
            TextEdit::singleline(server_response.name_mut())
                .desired_width(ui.available_width())
                .text_color(style.text_color().main)
                .background_color(style.details_panel().weak)
                .font(style.fonts.textedit_medium())
                .min_size(vec2(200., 30.))
                .vertical_align(Align::Center)
                .hint_text("response name"),
        );

        ScrollArea::horizontal().show(ui, |ui| {});
    }
}
