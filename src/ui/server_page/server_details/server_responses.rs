use std::collections::HashMap;

use egui::{
    vec2, Align, Button, Frame, ImageButton, Label, Layout, Margin, RichText, ScrollArea, Stroke,
    Ui,
};

use crate::{
    states::{
        servers_page::{
            filtered_entities::FilteredEntity,
            server::{response::ServerResponse, HttpServer, WsServer},
        },
        style::Style,
    },
    ui::icons::Icon,
};

pub struct ServerResponses {}

impl ServerResponses {
    /// Updating view for selected server.
    pub fn update_as_ws(
        ui: &mut Ui,
        server: &mut WsServer,
        // Representation of this server with filteres response list
        filtered_server: Option<&FilteredEntity>,
        selected_response: &mut Option<String>,
        style: &Style,
    ) {
        Self::update_header(ui, style);
        Self::update_responses_list(
            ui,
            &mut server.draft.responses,
            &mut server.is_changed,
            filtered_server,
            selected_response,
            style,
        );
    }

    pub fn update_as_http(
        ui: &mut Ui,
        server: &mut HttpServer,
        // Representation of this server with filteres response list
        filtered_server: Option<&FilteredEntity>,
        selected_response: &mut Option<String>,
        style: &Style,
    ) {
        Self::update_header(ui, style);
        Self::update_responses_list(
            ui,
            &mut server.draft.responses,
            &mut server.is_changed,
            filtered_server,
            selected_response,
            style,
        );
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

    fn update_responses_list(
        ui: &mut Ui,
        responses: &mut HashMap<String, ServerResponse>, // Representation of this server with filteres response list
        is_changed: &mut bool,
        filtered_server: Option<&FilteredEntity>,
        selected_response: &mut Option<String>,
        style: &Style,
    ) {
        let mut responses_for_deletion = vec![];

        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            Frame::new()
                .fill(style.details_panel().main)
                .inner_margin(Margin::same(5))
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.style_mut().spacing.button_padding = vec2(10., 10.);
                        ui.style_mut().spacing.item_spacing = vec2(5., 2.);

                        for (response_id, response) in &mut *responses {
                            if let Some(filtered_server) = filtered_server {
                                if !filtered_server.response_ids.contains(response_id) {
                                    continue;
                                }
                            }

                            let fill_color = if selected_response.is_some()
                                && *selected_response.as_ref().unwrap() == *response_id
                            {
                                style.details_panel().weak
                            } else {
                                style.details_panel().main
                            };

                            if ui
                                .horizontal(|ui| {
                                    let response_resp = ui.add(
                                        Button::new(
                                            RichText::new(response.name())
                                                .color(style.text_color().main),
                                        )
                                        .stroke(Stroke::new(1., style.details_panel().weak))
                                        .fill(fill_color)
                                        .min_size(vec2(ui.available_width() - 20., 10.)),
                                    );
                                    if response_resp.clicked() {
                                        *selected_response = Some(response_id.clone());
                                    }

                                    if response.is_hovered {
                                        if ui
                                            .add(
                                                ImageButton::new(if style.is_dark_theme() {
                                                    Icon::trash_white()
                                                } else {
                                                    Icon::trash_black()
                                                })
                                                .frame(false),
                                            )
                                            .clicked()
                                        {
                                            responses_for_deletion.push(response_id.clone());
                                        };
                                    } else {
                                        ui.add_space(15.);
                                    }
                                })
                                .response
                                .contains_pointer()
                            {
                                response.is_hovered = true
                            } else {
                                response.is_hovered = false
                            }
                        }

                        for deletion_idx in responses_for_deletion {
                            responses.remove_entry(&deletion_idx);
                            *is_changed = true;
                        }
                    });
                });
        });
    }
}
