use egui::{
    text::LayoutJob, CentralPanel as EguiCentralPanel, Context, Direction, Frame, Label, Layout,
    Margin, TextFormat, Ui,
};

use crate::{
    states::States,
    ui::main_page::central_panel::{
        collection_details::CollectionDetailsPanel, request_details::RequestDetailsPanel,
        responses::ResponsesListPanel,
    },
};
mod collection_details;
mod request_details;
mod responses;

pub struct CentralPanel {
    request_details: RequestDetailsPanel,
    collection_details: CollectionDetailsPanel,
    responses_list: ResponsesListPanel,
}

impl CentralPanel {
    pub fn new() -> Self {
        Self {
            request_details: RequestDetailsPanel::new(),
            responses_list: ResponsesListPanel::new(),
            collection_details: CollectionDetailsPanel::new(),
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
                        self.collection_details.update(ui, states);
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
                color: states.style.text_color().weak,
                font_id: states.style.fonts.header1(),

                ..Default::default()
            },
        );
        ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
            ui.add(Label::new(job).selectable(false))
        });
    }
}
