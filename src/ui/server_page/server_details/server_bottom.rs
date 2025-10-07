use egui::{vec2, Align, Frame, Layout, Margin, Separator, Ui};

use crate::{
    states::{
        servers_page::{ServerBottomPanel, ServersPage},
        style::Style,
    },
    ui::{
        server_page::server_details::server_bottom::{
            server_logs::ServerLogsTable, server_response_data_table::ServerResponseDataTable,
        },
        widgets::radio_button::HorizontalRadioButton,
    },
};

mod server_logs;
mod server_response_data_table;

pub struct ServerBottom {}

impl ServerBottom {
    pub fn update(ui: &mut Ui, server_page: &mut ServersPage, style: &Style) {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);
        Frame::new()
            .fill(style.details_panel().main)
            .inner_margin(Margin::same(5))
            .show(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
                    ui.style_mut().spacing.button_padding = vec2(10., 10.);

                    ui.style_mut().spacing.item_spacing = vec2(10., 0.);

                    if server_page.selected_response.is_some() {
                        HorizontalRadioButton::update(
                            ui,
                            style,
                            &mut server_page.visible_bottom_panel,
                            ServerBottomPanel::Collection,
                        );
                    }

                    HorizontalRadioButton::update(
                        ui,
                        style,
                        &mut server_page.visible_bottom_panel,
                        ServerBottomPanel::Log,
                    );

                    ui.add_sized(
                        vec2(ui.available_width(), 73.),
                        Separator::default().horizontal(),
                    )
                })
            });

        match server_page.visible_bottom_panel {
            ServerBottomPanel::Collection => {
                if server_page.selected_response.is_none() {
                    return;
                }
                let selected_response = server_page.get_selected_response_mut().unwrap();

                let response_is_changed =
                    ServerResponseDataTable::update(ui, selected_response, style);

                if response_is_changed {
                    if let Some(server) = server_page.selected_http_server_mut() {
                        server.is_changed = true
                    }
                    if let Some(server) = server_page.selected_ws_server_mut() {
                        server.is_changed = true
                    }
                }
            }
            ServerBottomPanel::Log => {
                ServerLogsTable::update(ui, &server_page, style);
            }
        }
    }
}
