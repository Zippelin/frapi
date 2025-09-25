use egui::{vec2, Align, Frame, Layout, Margin, Separator, Ui};

use crate::{
    states::{
        servers_page::{ServerBottomPanel, ServersPage},
        style::Style,
    },
    ui::{
        server_page::server_details::server_bottom::server_collection_table::ServerCollectionTable,
        widgets::radio_button::HorizontalRadioButton,
    },
};

mod server_collection_table;
mod server_logs;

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

                    HorizontalRadioButton::update(
                        ui,
                        style,
                        &mut server_page.visible_bottom_panel,
                        ServerBottomPanel::Collection,
                    );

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

                ServerCollectionTable::update(ui, selected_response, style);
            }
            ServerBottomPanel::Log => {
                ui.label("some logs here");
            }
        }
    }
}
