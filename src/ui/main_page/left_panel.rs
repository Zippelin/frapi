use std::sync::Arc;

use egui::{
    text::LayoutJob, vec2, Align, Button, Context, CornerRadius, FontFamily, FontId, Frame,
    ImageButton, Layout, Margin, Rect, Response, RichText, ScrollArea, Sense, SidePanel,
    TextFormat, Ui, WidgetText,
};

use crate::{
    settings::main_settings::entity::request::{method::Method, protocol::Protocol},
    states::{style::Style, States},
    ui::icons::Icon,
};

/// Left Panek windget
pub struct LeftPanel {
    /// Time spend while dragging on same Collection item
    /// Used to auto open Collection if drag holded under it
    time_elapsed: usize,
}

impl LeftPanel {
    pub fn new() -> Self {
        Self { time_elapsed: 0 }
    }

    pub fn update(&mut self, ctx: &Context, states: &mut States) {
        // Заголовок с фильтром
        SidePanel::left("left")
            .default_width(200.)
            .width_range(200.0..=300.)
            .frame(Frame::new().fill(states.style.left_panel().main))
            .show_separator_line(false)
            .resizable(true)
            .show(ctx, |ui| {
                // Ivisible separator, to store resize
                Frame::new()
                    .fill(states.style.left_panel().main)
                    .show(ui, |ui| {
                        ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
                            (0.5, states.style.left_panel().main).into();
                        ui.separator();
                    });
                // Entities list
                // ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                ui.style_mut().spacing.scroll.bar_outer_margin = 2.;

                ScrollArea::vertical()
                    .max_height(ui.available_height() - 10.)
                    .show(ui, |ui| {
                        for i in states.main_page.filtered_entities.root_entities_idxs() {
                            VisualEntity::new().update(ui, i, states, &mut self.time_elapsed);
                        }
                    });
                // });
            });

        // Левый разделитель - визуальный
        SidePanel::left("left-separator")
            .exact_width(5.)
            .resizable(false)
            .show_separator_line(true)
            .frame(Frame::new().fill(states.style.left_panel().shadow))
            .show(ctx, |_| {});
    }
}

/// Entity for request/collections list
pub struct VisualEntity {}

impl VisualEntity {
    pub fn new() -> Self {
        Self {}
    }

    /// Draw collection item
    fn update_collection(
        &self,
        ui: &mut Ui,
        collection_idx: usize,
        states: &mut States,
        time_elapsed: &mut usize,
    ) {
        let collection = match states.main_page.entities[collection_idx].as_collection_mut() {
            Some(val) => val,
            None => return,
        };

        let is_selected = states
            .main_page
            .selected_entity
            .collection_is_selected(collection_idx);

        self.update_drop_target(
            ui,
            states
                .main_page
                .dnd_data
                .is_drop_entity(Some(collection_idx), None),
            states.main_page.dnd_data.is_dragged(),
            &states.style,
        );

        let (fold_btn_resp, folder_btn_resp, delete_btn_resp, frame_response) = self
            .update_collection_item(
                ui,
                collection.is_folded,
                is_selected,
                collection.is_changed,
                &collection.is_hovered,
                &collection.draft.name,
                states.style.clone(),
            );

        collection.is_hovered = frame_response.contains_pointer();

        if fold_btn_resp.clicked() {
            collection.is_folded = !collection.is_folded;
        };

        if folder_btn_resp.drag_started() {
            states
                .main_page
                .dnd_data
                .set_dragged(Some(collection_idx), None);
        }

        if folder_btn_resp.contains_pointer() && states.main_page.dnd_data.is_dragged() {
            let drop_is_changed = states
                .main_page
                .dnd_data
                .set_dropped(Some(collection_idx), None);

            // Unfolding Collection folder if Drag over it for some time
            if drop_is_changed {
                *time_elapsed = 0;
            } else {
                *time_elapsed += 1;
            }

            // Unfolding after 60 frames
            if collection.is_folded && *time_elapsed == 60 {
                collection.is_folded = false;
                *time_elapsed = 0;
            }
        }

        if folder_btn_resp.clicked() {
            states
                .main_page
                .selected_entity
                .select_collection(collection_idx);
        };
        if folder_btn_resp.double_clicked() {
            collection.is_folded = !collection.is_folded;
        };

        if let Some(delete_btn_resp) = delete_btn_resp {
            if delete_btn_resp.clicked() {
                states
                    .main_page
                    .deletion_entity
                    .select_collection(collection_idx);
            };
        }

        self.update_collection_content(ui, collection_idx, states);
    }

    /// Draw collection content when unfolded
    fn update_collection_content(&self, ui: &mut Ui, collection_idx: usize, states: &mut States) {
        let collection = match states.main_page.entities[collection_idx].as_collection_mut() {
            Some(val) => val,
            None => return,
        };

        if collection.is_folded {
            return;
        }

        let requests_idxs = states
            .main_page
            .filtered_entities
            .collection_requests_idxs(collection_idx);

        if requests_idxs.is_none() {
            return;
        };

        let requests_idxs = requests_idxs.unwrap();

        if requests_idxs.len() == 0 {
            let empty_space_button = Button::selectable(
                false,
                RichText::new("no items").color(states.style.text_color().weak),
            )
            .min_size(vec2(ui.available_width() - 30., 15.))
            .corner_radius(CornerRadius::ZERO)
            .sense(Sense::click_and_drag())
            .sense(Sense::DRAG);

            self.update_drop_target(
                ui,
                states
                    .main_page
                    .dnd_data
                    .is_drop_entity(Some(collection_idx), Some(0)),
                states.main_page.dnd_data.is_dragged(),
                &states.style,
            );

            let empty_space_button = Frame::new()
                .fill(states.style.left_panel().main)
                .show(ui, |ui| {
                    ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                        ui.add(empty_space_button)
                    })
                })
                .inner
                .inner;

            if empty_space_button.contains_pointer() && states.main_page.dnd_data.is_dragged() {
                states
                    .main_page
                    .dnd_data
                    .set_dropped(Some(collection_idx), Some(0));
            }
        }

        Frame::new()
            .fill(states.style.left_panel().main)
            .show(ui, |ui| {
                ui.indent(format!("collection-{}-requests", collection_idx), |ui| {
                    for request_idx in requests_idxs {
                        let is_selected = states
                            .main_page
                            .selected_entity
                            .request_is_selected(Some(collection_idx), request_idx);

                        let request = &mut collection.requests[request_idx];

                        self.update_drop_target(
                            ui,
                            states
                                .main_page
                                .dnd_data
                                .is_drop_entity(Some(collection_idx), Some(request_idx)),
                            states.main_page.dnd_data.is_dragged(),
                            &states.style,
                        );

                        let (request_btn_resp, request_delete_resp, frame_response) = self
                            .update_request_item(
                                ui,
                                &request.draft.name,
                                &request.draft.method,
                                &request.draft.protocol,
                                request.is_changed,
                                is_selected,
                                true,
                                &request.is_hovered,
                                states.style.clone(),
                            );

                        request.is_hovered = frame_response.contains_pointer();

                        if request_btn_resp.drag_started() {
                            states
                                .main_page
                                .dnd_data
                                .set_dragged(Some(collection_idx), Some(request_idx));
                        };

                        if request_btn_resp.contains_pointer()
                            && states.main_page.dnd_data.is_dragged()
                        {
                            states
                                .main_page
                                .dnd_data
                                .set_dropped(Some(collection_idx), Some(request_idx));
                        }

                        if request_btn_resp.clicked() {
                            states
                                .main_page
                                .selected_entity
                                .select_request(Some(collection_idx), request_idx);
                        };

                        if let Some(request_delete_resp) = request_delete_resp {
                            if request_delete_resp.clicked() {
                                states
                                    .main_page
                                    .deletion_entity
                                    .select_request(Some(collection_idx), request_idx);
                            }
                        }
                    }
                });
            });
    }

    /// Draw requeus item
    fn update_request(&self, ui: &mut Ui, request_idx: usize, states: &mut States) {
        let request = match states.main_page.entities[request_idx].as_request_mut() {
            Some(val) => val,
            None => return,
        };

        let is_selected = states
            .main_page
            .selected_entity
            .request_is_selected(None, request_idx);

        // Draw Separator for drop place indication
        self.update_drop_target(
            ui,
            states
                .main_page
                .dnd_data
                .is_drop_entity(None, Some(request_idx)),
            states.main_page.dnd_data.is_dragged(),
            &states.style,
        );

        let (request_btn_resp, request_delete_resp, frame_response) = self.update_request_item(
            ui,
            &request.draft.name,
            &request.draft.method,
            &request.draft.protocol,
            request.is_changed,
            is_selected,
            false,
            &request.is_hovered,
            states.style.clone(),
        );

        request.is_hovered = frame_response.contains_pointer();

        // Settings dragged item
        if request_btn_resp.drag_started() {
            states
                .main_page
                .dnd_data
                .set_dragged(None, Some(request_idx));
        }

        // If Dragged setting this entity as drop target
        if request_btn_resp.contains_pointer() && states.main_page.dnd_data.is_dragged() {
            states
                .main_page
                .dnd_data
                .set_dropped(None, Some(request_idx));
        }

        if request_btn_resp.clicked() {
            states
                .main_page
                .selected_entity
                .select_request(None, request_idx);
        }

        if let Some(request_delete_resp) = request_delete_resp {
            if request_delete_resp.clicked() {
                states
                    .main_page
                    .deletion_entity
                    .select_request(None, request_idx);
            }
        }
    }

    pub fn update(
        &self,
        ui: &mut Ui,
        entity_idx: usize,
        states: &mut States,
        time_elapsed: &mut usize,
    ) {
        ui.style_mut().spacing.item_spacing = vec2(0., 0.);
        if states.main_page.entities[entity_idx].is_collection() {
            self.update_collection(ui, entity_idx, states, time_elapsed);
        };
        if states.main_page.entities[entity_idx].is_request() {
            self.update_request(ui, entity_idx, states);
        };

        self.update_drop(ui, states);
        self.update_dragged(ui, states);
    }

    /// Draw request  item
    /// Return tuplet: (folder_btn, Option<delete_btn>, frame_resp) of responses
    fn update_request_item(
        &self,
        ui: &mut Ui,
        request_text: &String,
        method: &Method,
        protocol: &Protocol,
        is_changed: bool,
        is_selected: bool,
        is_nested: bool,
        is_hovered: &bool,
        style: Style,
    ) -> (Response, Option<Response>, Response) {
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ui.horizontal(|ui| {
                // Truncatet name so layout wont break cos of overflow
                let allowed_letters = (ui.available_size().x - 40.) / 8.5;
                let request_text = if request_text.len() as f32 >= allowed_letters {
                    &format!(
                        "{}...",
                        request_text.split_at(allowed_letters as usize - 3).0
                    )
                } else {
                    request_text
                };

                let request_text = self.get_request_text(
                    is_changed,
                    request_text,
                    method,
                    protocol,
                    is_nested,
                    &style,
                );

                let item_color;
                if *is_hovered && !is_selected {
                    item_color = style.left_panel().weak
                } else if !is_selected {
                    item_color = style.left_panel().main
                } else {
                    item_color = style.left_panel().weak
                };

                let frame_response = Frame::new()
                    .fill(item_color)
                    .outer_margin(Margin::same(2))
                    .inner_margin(Margin::symmetric(5, 0))
                    .show(ui, |ui| {
                        let request_btn_response = ui
                            .with_layout(Layout::top_down(Align::LEFT), |ui| {
                                let btn_width = if *is_hovered {
                                    ui.available_width() - 25.
                                } else {
                                    ui.available_width()
                                };
                                ui.add(
                                    Button::selectable(is_selected, request_text)
                                        .min_size(vec2(btn_width, 50.))
                                        .corner_radius(CornerRadius::ZERO)
                                        .sense(Sense::click_and_drag())
                                        .frame(false),
                                )
                            })
                            .inner;

                        let delete_btn_response;
                        if *is_hovered {
                            delete_btn_response = Some(
                                ui.add_sized(
                                    vec2(25., 18.),
                                    ImageButton::new(if style.is_dark_theme() {
                                        Icon::trash_white()
                                    } else {
                                        Icon::trash_black()
                                    })
                                    .frame(false),
                                ),
                            );
                        } else {
                            delete_btn_response = None
                        }

                        (request_btn_response, delete_btn_response)
                    });

                let (request_btn_response, delete_btn_response) = frame_response.inner;

                return (
                    request_btn_response,
                    delete_btn_response,
                    frame_response.response,
                );
            })
        })
        .inner
        .inner
    }

    /// Draw collection folder item
    /// Return tuplet: (fold_btn, folder_btn, Option<delete_btn>, frame_resp) of responses
    fn update_collection_item(
        &self,
        ui: &mut Ui,
        is_folded: bool,
        is_selected: bool,
        is_changed: bool,
        is_hovered: &bool,
        collection_text: &String,
        style: Style,
    ) -> (Response, Response, Option<Response>, Response) {
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ui.horizontal(|ui| {
                // Truncatet name so layout wont break cos of overflow
                let trunk_value = if *is_hovered { 75. } else { 50. };
                let allowed_letters = (ui.available_size().x - trunk_value) / 8.;
                let collection_text = if collection_text.len() as f32 >= allowed_letters {
                    &format!(
                        "{}...",
                        collection_text.split_at(allowed_letters as usize - 3).0
                    )
                } else {
                    collection_text
                };

                let item_color;
                if *is_hovered && !is_selected {
                    item_color = style.left_panel().weak
                } else if !is_selected {
                    item_color = style.left_panel().main
                } else {
                    item_color = style.left_panel().weak
                };

                let frame_response = Frame::new()
                    .fill(item_color)
                    .inner_margin(Margin::symmetric(5, 0))
                    .outer_margin(Margin::same(2))
                    .show(ui, |ui| {
                        // Folding Button
                        let fold_btn_response = ui.add(
                            Button::new(if is_folded {
                                WidgetText::RichText(Arc::new(
                                    RichText::new(Icon::triangle_right()),
                                ))
                                .monospace()
                            } else {
                                WidgetText::RichText(Arc::new(RichText::new(
                                    Icon::triangle_bottom(),
                                )))
                                .monospace()
                            })
                            .fill(style.left_panel().main)
                            .corner_radius(CornerRadius::ZERO)
                            .min_size(vec2(20., 50.))
                            .frame(false),
                        );

                        let btn_width = if *is_hovered {
                            ui.available_width() - 25.
                        } else {
                            ui.available_width()
                        };

                        // Main Button
                        let collection_folder_response = ui
                            .with_layout(Layout::top_down(Align::LEFT), |ui| {
                                // Button selectable of collection
                                let collection_folder = Button::selectable(
                                    is_selected,
                                    self.get_collection_text(is_changed, &collection_text, &style),
                                )
                                .corner_radius(CornerRadius::ZERO)
                                .min_size(vec2(btn_width, 50.))
                                .sense(Sense::click_and_drag())
                                .frame(false);

                                let collection_folder_response = ui.add(collection_folder);
                                return collection_folder_response;
                            })
                            .inner;

                        // Delete Button
                        let delete_btn_response;

                        if *is_hovered {
                            delete_btn_response = Some(
                                ui.add_sized(
                                    vec2(25., 18.),
                                    ImageButton::new(if style.is_dark_theme() {
                                        Icon::trash_white()
                                    } else {
                                        Icon::trash_black()
                                    })
                                    .frame(false),
                                ),
                            )
                        } else {
                            delete_btn_response = None
                        };

                        (
                            fold_btn_response,
                            collection_folder_response,
                            delete_btn_response,
                        )
                    });

                let (fold_btn_response, collection_folder_response, delete_btn_response) =
                    frame_response.inner;
                return (
                    fold_btn_response,
                    collection_folder_response,
                    delete_btn_response,
                    frame_response.response,
                );
            })
            .inner
        })
        .inner
    }

    /// Painted request item text
    fn get_request_text(
        &self,
        is_changed: bool,
        request_text: &String,
        method: &Method,
        protocol: &Protocol,
        is_nested: bool,
        style: &Style,
    ) -> LayoutJob {
        let mut job = LayoutJob::default();
        job.break_on_newline = true;

        job.append(
            &format!(
                "{}  {}",
                protocol.to_string().to_uppercase(),
                method.to_string().to_uppercase()
            ),
            0.,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(7.0, FontFamily::Monospace),

                ..Default::default()
            },
        );

        job.append(
            "\n",
            0.,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(6.0, FontFamily::Monospace),

                ..Default::default()
            },
        );

        let request_text = if is_changed {
            &format!("{} *", request_text)
        } else {
            request_text
        };

        job.append(
            &request_text,
            0.,
            TextFormat {
                color: if is_nested {
                    style.text_color().main
                } else {
                    style.text_color().main
                },
                font_id: FontId::new(13.0, FontFamily::Monospace),
                ..Default::default()
            },
        );
        job
    }

    /// Painted collection item text
    fn get_collection_text(
        &self,
        is_changed: bool,
        collection_text: &String,
        style: &Style,
    ) -> LayoutJob {
        let mut job = LayoutJob::default();

        let collection_text = if is_changed {
            &format!("{} *", collection_text)
        } else {
            collection_text
        };

        job.append(
            collection_text,
            5.,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(13.0, FontFamily::Monospace),
                ..Default::default()
            },
        );

        job
    }

    fn update_drop(&self, ui: &mut Ui, states: &mut States) {
        if !states.main_page.dnd_data.is_dragged() {
            return;
        }

        ui.ctx().input(|r| {
            if r.pointer.button_released(egui::PointerButton::Primary) {
                states.main_page.dnd_data.finalize();
            }
        });
    }

    /// Draw dragget item
    fn update_dragged(&self, ui: &mut Ui, states: &mut States) {
        if states.main_page.dnd_data.is_dragged() {
            let pointer_pos = match ui.ctx().pointer_hover_pos() {
                Some(val) => val,
                None => {
                    states.main_page.dnd_data.clear();
                    return;
                }
            };

            let size = vec2(ui.available_width(), 40.);
            let topmost_layer_on_pos = match ui.ctx().layer_id_at(pointer_pos) {
                Some(val) => val,
                None => {
                    states.main_page.dnd_data.clear();
                    return;
                }
            };
            let mut painter = ui.ctx().layer_painter(topmost_layer_on_pos);

            painter.set_opacity(0.3);
            painter.rect_filled(
                Rect::from_center_size(pointer_pos, size),
                2.0,
                states.style.left_panel().weak,
            );

            if let Some(selected_text) = states.main_page.get_dragged_entity_text() {
                painter.text(
                    pointer_pos,
                    egui::Align2::CENTER_CENTER,
                    &selected_text,
                    egui::FontId::default(),
                    states.style.text_color().main,
                );
            }
        }
    }

    /// Draw Separator for drop place indication
    fn update_drop_target(
        &self,
        ui: &mut Ui,
        is_drop_target: bool,
        is_dragged: bool,
        style: &Style,
    ) {
        if !is_drop_target || !is_dragged {
            return;
        }

        Frame::new()
            .fill(style.left_panel().weak)
            .inner_margin(Margin::same(1))
            .show(ui, |ui| {
                ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
                    (0.2, style.left_panel().weak).into();
                ui.separator();
            });
    }
}
