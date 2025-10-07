use egui::{Align, Layout, ScrollArea, TextEdit, Ui};

use crate::states::{servers_page::ServersPage, style::Style};

pub struct ServerLogsTable {}

impl ServerLogsTable {
    pub fn update(ui: &mut Ui, server_page: &ServersPage, style: &Style) {
        if !server_page.selected_server.is_selected() {
            return;
        }

        let mut logs: String = "".to_string();

        if let Some(server) = server_page.selected_ws_server() {
            logs = server.logs.to_string();
        }

        if let Some(server) = server_page.selected_http_server() {
            logs = server.logs.to_string();
        }

        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.style_mut().visuals.selection.bg_fill = style.details_panel().weak;
                ui.add(
                    TextEdit::multiline(&mut logs)
                        .desired_width(ui.available_width())
                        .font(style.fonts.textedit_small())
                        .text_color(style.text_color().main)
                        .code_editor()
                        .frame(false),
                );
            })
        });
    }
}
