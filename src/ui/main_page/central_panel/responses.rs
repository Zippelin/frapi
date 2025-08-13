use std::sync::Arc;

use egui::{
    text::LayoutJob, vec2, Align, Button, CentralPanel, Color32, FontFamily, FontId, Frame, Grid,
    Label, Layout, Margin, RichText, ScrollArea, TextEdit, TextFormat, TextWrapMode, Ui,
    WidgetText,
};

use crate::{
    settings::main_settings::entity::request_settings::protocol_settings::Protocol,
    states::{
        main_page::response::{Response, ResponseView},
        style::Style,
        States,
    },
    ui::{
        icons::Icon, main_page::central_panel::responses::json_view::JsonView,
        widgets::radio_button::HorizontalRadioButton,
    },
};

mod json_view;

pub struct ResponsesListPanel {
    json_view: JsonView,
}

impl ResponsesListPanel {
    pub fn new() -> Self {
        Self {
            json_view: JsonView::new(),
        }
    }

    pub fn update(&self, ui: &mut Ui, states: &mut States) {
        let request = states.main_page.selected_request_mut();

        if request.is_none() {
            return;
        }

        let request = request.unwrap();
        let responses = request.responses.lock();

        let protocol = &request.draft.protocol;
        if responses.is_err() {
            return;
        }

        let mut responses = responses.unwrap();

        if responses.len() == 0 {
            return;
        }

        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(states.style.details_panel().main)
                    .inner_margin(Margin::same(10)),
            )
            .show_inside(ui, |ui| {
                ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                    ui.group(|ui| {
                        ui.with_layout(Layout::top_down_justified(Align::RIGHT), |ui| {
                            ui.horizontal(|ui| {
                                ui.style_mut().spacing.button_padding = vec2(10., 10.);
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new("Clear all")
                                                .color(states.style.text_color().main),
                                        )
                                        .fill(states.style.details_panel().weak),
                                    )
                                    .clicked()
                                    && responses.len() > 0
                                {
                                    responses.clear();
                                }
                            })
                        });
                    });

                    ScrollArea::vertical()
                        .max_height(ui.available_height() - 10.)
                        .show(ui, |ui| {
                            Frame::new().inner_margin(Margin::same(10)).show(ui, |ui| {
                                for i in (0..responses.len()).rev() {
                                    self.update_response(
                                        ui,
                                        &mut responses[i],
                                        protocol,
                                        &states.style,
                                    );
                                    ui.separator();
                                }
                            });
                        });
                });
            });
    }

    fn update_response(
        &self,
        ui: &mut Ui,
        response: &mut Response,
        protocol: &Protocol,
        style: &Style,
    ) {
        ui.style_mut().spacing.button_padding = vec2(10., 10.);
        if ui
            .selectable_label(
                !response.is_folded,
                self.get_response_header(!response.is_folded, protocol, &response, style),
            )
            .clicked()
        {
            response.is_folded = !response.is_folded;
        };

        if !response.is_folded {
            self.update_response_unfolded(ui, response, style);
        }
    }

    fn update_response_unfolded(&self, ui: &mut Ui, response: &mut Response, style: &Style) {
        ui.horizontal(|ui| {
            HorizontalRadioButton::update(
                ui,
                style,
                &mut response.selected_view,
                ResponseView::RAW,
            );

            if response.data.json_is_exist() {
                HorizontalRadioButton::update(
                    ui,
                    style,
                    &mut response.selected_view,
                    ResponseView::JSON,
                );
            }

            HorizontalRadioButton::update(
                ui,
                style,
                &mut response.selected_view,
                ResponseView::HEADERS,
            );
        });
        match response.selected_view {
            ResponseView::JSON => {
                self.json_view.update(ui, response, style);
            }
            ResponseView::RAW => {
                let mut raw_text = response.data.raw.clone();
                ui.add(
                    TextEdit::multiline(&mut raw_text)
                        .code_editor()
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().strong),
                );
            }
            ResponseView::HEADERS => {
                ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                    ScrollArea::vertical().max_height(200.).show(ui, |ui| {
                        Frame::new()
                            .inner_margin(Margin::same(5))
                            .fill(style.details_panel().weak)
                            .show(ui, |ui| {
                                Grid::new(format!("response-headers-{}", response.time))
                                    .num_columns(2)
                                    .spacing(vec2(2., 5.))
                                    .min_col_width(100.)
                                    .max_col_width(ui.available_width() / 2.)
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.label("Header Key");
                                        ui.label("Header Value");
                                        ui.end_row();

                                        ui.separator();
                                        ui.separator();
                                        ui.end_row();

                                        if response.data.redictection_url.len() > 0 {
                                            ui.add(
                                                Label::new(
                                                    RichText::new("Redirect URL")
                                                        .color(style.text_color().main),
                                                )
                                                .wrap_mode(TextWrapMode::Wrap),
                                            );

                                            ui.add(
                                                Label::new(WidgetText::RichText(Arc::new(
                                                    RichText::new(
                                                        response.data.redictection_url.clone(),
                                                    )
                                                    .font(style.fonts.label_strong())
                                                    .color(style.text_color().main)
                                                    .strong(),
                                                )))
                                                .wrap_mode(TextWrapMode::Wrap),
                                            );

                                            ui.end_row();
                                        }

                                        for header in &response.data.headers {
                                            ui.add(
                                                Label::new(
                                                    RichText::new(header.key.clone())
                                                        .color(style.text_color().main),
                                                )
                                                .wrap_mode(TextWrapMode::Wrap),
                                            );

                                            ui.add(
                                                Label::new(WidgetText::RichText(Arc::new(
                                                    RichText::new(header.value.clone())
                                                        .font(style.fonts.label_strong())
                                                        .color(style.text_color().main)
                                                        .strong(),
                                                )))
                                                .wrap_mode(TextWrapMode::Wrap),
                                            );

                                            ui.end_row();
                                        }
                                    })
                            });
                    });
                });
            }
        };
    }

    fn get_response_header(
        &self,
        is_selected: bool,
        protocol: &Protocol,
        response: &Response,
        style: &Style,
    ) -> LayoutJob {
        let mut job = LayoutJob::default();
        let icon = if is_selected {
            &Icon::triangle_bottom()
        } else {
            &Icon::triangle_right()
        };

        job.append(
            icon,
            10.,
            TextFormat {
                color: Color32::LIGHT_GRAY,
                font_id: FontId::new(15.0, FontFamily::Monospace),
                ..Default::default()
            },
        );
        job.append(
            &format!("{}", response.time.format("%Y-%m-%d %H:%M:%S")),
            5.,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        if [Protocol::HTTP, Protocol::HTTPS].contains(protocol) {
            job.append(
                "       ",
                0.0,
                TextFormat {
                    color: Color32::LIGHT_BLUE,
                    font_id: FontId::new(12.0, FontFamily::Proportional),
                    ..Default::default()
                },
            );

            let (code_color, code_text) = if 100 <= response.code && response.code <= 199 {
                (Color32::BLUE, format!("{} INFO", response.code))
            } else if 200 <= response.code && response.code <= 200 {
                (style.color_success(), format!("{} OK", response.code))
            } else if 300 <= response.code && response.code <= 399 {
                (style.color_warning(), format!("{} REDIRECT", response.code))
            } else if 400 <= response.code && response.code <= 499 {
                (
                    style.color_danger(),
                    format!("{} CLIENT ERROR", response.code),
                )
            } else {
                (Color32::ORANGE, format!("{} SERVER ERROR", response.code))
            };

            job.append(
                &code_text,
                0.0,
                TextFormat {
                    color: code_color,
                    font_id: FontId::new(14.0, FontFamily::Monospace),
                    ..Default::default()
                },
            );
        }

        job
    }
}
