use egui::{
    text::LayoutJob, vec2, Align, CentralPanel as EguiCentralPanel, Context, Direction, Frame,
    Grid, Label, Layout, Margin, ScrollArea, Stroke, TextEdit, TextFormat, Ui,
};

use crate::{
    states::States,
    ui::main_page::central_panel::{
        request_details::RequestDetailsPanel, responses::ResponsesListPanel,
    },
};
mod request_details;
mod responses;

pub struct CentralPanel {
    request_details: RequestDetailsPanel,
    responses_list: ResponsesListPanel,
}

impl CentralPanel {
    pub fn new() -> Self {
        Self {
            request_details: RequestDetailsPanel::new(),
            responses_list: ResponsesListPanel::new(),
        }
    }

    pub fn update(&self, ctx: &Context, states: &mut States) {
        EguiCentralPanel::default()
            .frame(
                Frame::new()
                    .fill(states.style.details_panel().main)
                    .inner_margin(Margin::same(20)),
            )
            .show(ctx, |ui| {
                if states.main_page.is_collection_selected() {
                    if states.main_page.is_request_selected() {
                        // Show Request Details when selected Request in Collection
                        self.update_request_details(ui, states);
                        return;
                    } else {
                        // Show Collection Details when selected only Collection
                        self.update_collection_details(ui, states);
                        return;
                    }
                }

                if states.main_page.is_request_selected() {
                    // Show Request Details when selected Request in Root
                    self.update_request_details(ui, states);
                    return;
                } else {
                    self.update_empty_details(ui, states)
                }
            });
    }

    fn update_collection_details(&self, ui: &mut Ui, states: &mut States) {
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

    fn update_request_details(&self, ui: &mut Ui, states: &mut States) {
        self.request_details.update(ui, states);
        self.responses_list.update(ui, states);
    }

    fn update_empty_details(&self, ui: &mut Ui, states: &mut States) {
        let mut job = LayoutJob::default();

        job.append(
            "Enjoy Frapi :)",
            0.,
            TextFormat {
                color: states.style.color_light(),
                font_id: states.style.fonts.header1(),

                ..Default::default()
            },
        );
        ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
            ui.add(Label::new(job).selectable(false))
        });
    }
}
