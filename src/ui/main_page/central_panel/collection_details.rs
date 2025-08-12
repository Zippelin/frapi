use egui::{vec2, Align, Grid, Label, Layout, ScrollArea, Stroke, TextEdit, Ui};

use crate::states::States;

pub struct CollectionDetailsPanel {}

impl CollectionDetailsPanel {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        let collection_option = states.main_page.selected_collection_mut();
        if let Some(collection) = collection_option {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    // Remove Frame when selected TextEdit
                    ui.style_mut().visuals.selection.stroke = Stroke::NONE;
                    ui.style_mut().visuals.extreme_bg_color = states.style.details_panel().weak;

                    let resp_collection_name = ui
                        .with_layout(Layout::left_to_right(Align::LEFT), |ui| {
                            ui.add(
                                TextEdit::singleline(&mut collection.draft.name)
                                    .desired_width(ui.available_width() / 2.)
                                    .font(states.style.fonts.textedit_collection_name())
                                    .text_color(states.style.text_color().main),
                            )
                        })
                        .inner;

                    if resp_collection_name.changed() {
                        collection.is_changed = true;
                    };

                    ui.add_space(10.);
                    let resp_collection_desc = ui.add(
                        TextEdit::multiline(&mut collection.draft.description)
                            .min_size(vec2(ui.available_width() / 2., 200.))
                            .desired_width(ui.available_width() / 2.)
                            .font(states.style.fonts.textedit_collection_desc()),
                    );
                    if resp_collection_desc.changed() {
                        collection.is_changed = true;
                    };
                });

                ui.group(|ui| {
                    ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                            Grid::new("collection-details-reqesuts-list")
                                .num_columns(3)
                                .striped(true)
                                .min_col_width(ui.available_width() / 3.3)
                                .max_col_width(ui.available_width() / 3.)
                                .spacing(vec2(10., 5.))
                                .show(ui, |ui| {
                                    ui.add(Label::new("Name").selectable(false));

                                    ui.add(Label::new("Method").selectable(false));

                                    ui.add(Label::new("State").selectable(false));

                                    ui.end_row();
                                    for request in &collection.requests {
                                        ui.add(
                                            Label::new(request.draft.name.clone())
                                                .truncate()
                                                .selectable(false),
                                        );
                                        ui.add(
                                            Label::new(request.draft.protocol.clone().to_string())
                                                .truncate()
                                                .selectable(false),
                                        );
                                        ui.add(
                                            Label::new(
                                                request.executor.state.lock().unwrap().to_string(),
                                            )
                                            .truncate()
                                            .selectable(false),
                                        );

                                        ui.end_row();
                                    }
                                })
                        })
                    })
                });
            });
        };
    }
}
