use std::collections::HashMap;

use egui::{
    text::LayoutJob, vec2, Align, Button, ComboBox, CornerRadius, FontFamily, FontId, Frame, Image,
    Label, Layout, Margin, RichText, ScrollArea, TextEdit, TextFormat, Ui,
};

use crate::{
    states::{
        servers_page::server::{
            response::ServerResponse, selector::ResponseSelector, HttpServer, WsServer,
        },
        style::Style,
    },
    ui::icons::Icon,
};

pub struct ServerRoutes {}

impl ServerRoutes {
    pub fn update_as_ws(ui: &mut Ui, server: &mut WsServer, style: &Style) {
        Self::update_header(ui, style);

        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ScrollArea::both().show(ui, |ui| {
                Frame::default()
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        for (i, selector) in
                            &mut server.draft.response_selectors.iter_mut().enumerate()
                        {
                            Self::update_selector(ui, i, selector, &server.draft.responses, style);
                            ui.separator();
                        }
                    });
            })
        });
    }
    pub fn update_as_http(ui: &mut Ui, server: &mut HttpServer, style: &Style) {
        Self::update_header(ui, style);
    }

    fn update_header(ui: &mut Ui, style: &Style) {
        Frame::new()
            .fill(style.details_panel().main)
            .inner_margin(Margin::symmetric(20, 5))
            .show(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new("Selectors for data routing")
                            .font(style.fonts.header2())
                            .color(style.text_color().weak),
                    )
                    .selectable(false),
                );
            });

        ui.separator();
    }

    fn update_selector(
        ui: &mut Ui,
        index: usize,
        selector: &mut ResponseSelector,
        responses: &HashMap<String, ServerResponse>,
        style: &Style,
    ) {
        ui.style_mut().spacing.button_padding = vec2(15., 20.);

        let mut job = LayoutJob::default();

        job.append(
            "select by: ",
            0.,
            TextFormat {
                color: style.text_color().weak,
                font_id: FontId::new(9.0, FontFamily::Monospace),
                ..Default::default()
            },
        );
        job.append(
            &selector.selector_type(),
            0.,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(11.0, FontFamily::Monospace),
                ..Default::default()
            },
        );

        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            ui.style_mut().spacing.item_spacing = vec2(0., 0.);

            // Remove button expansions so it would blend in one
            ui.style_mut().visuals.widgets.hovered.expansion = 0.;
            ui.style_mut().visuals.widgets.active.expansion = 0.;
            if ui
                .add(
                    Button::new(if selector.is_folded {
                        RichText::new(Icon::triangle_right()).monospace().size(11.)
                    } else {
                        RichText::new(Icon::triangle_bottom()).monospace().size(11.)
                    })
                    .fill(style.details_panel().weak)
                    .corner_radius(CornerRadius::ZERO),
                )
                .clicked()
            {
                selector.is_folded = !selector.is_folded;
            };

            if ui
                .add(
                    Button::new(job)
                        .fill(style.details_panel().weak)
                        .corner_radius(CornerRadius::ZERO),
                )
                .clicked()
            {
                selector.is_folded = !selector.is_folded;
            };

            ui.add_space(10.);
            ui.style_mut().spacing.item_spacing = vec2(10., 0.);

            ui.add_sized(vec2(30., 50.), Image::new(Icon::arrow_right()));

            // Painting Combobox
            ui.style_mut().visuals.widgets.inactive.weak_bg_fill = style.details_panel().weak;

            let selected_text = responses.get(&selector.response_id).unwrap().name();
            ComboBox::from_id_salt(format!("server-route-{index}-response-selector"))
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    ui.style_mut().spacing.button_padding = vec2(5., 10.);

                    for (responses_id, response) in responses {
                        ui.selectable_value(
                            &mut selector.response_id,
                            responses_id.clone(),
                            response.name(),
                        );
                    }
                });
        });

        if !selector.is_folded {
            ui.indent(format!("selector-details-{index}"), |ui| {
                ui.add(Label::new(RichText::new("body key to find:").size(9.)).selectable(false));
                ui.add(
                    TextEdit::singleline(&mut selector.key)
                        .desired_width(500.)
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(200., 30.))
                        .vertical_align(Align::Center)
                        .hint_text("body key"),
                );

                ui.add_space(5.);

                ui.add(Label::new(RichText::new("key value to match:").size(9.)).selectable(false));
                ui.add(
                    TextEdit::singleline(&mut selector.value)
                        .desired_width(500.)
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(200., 30.))
                        .vertical_align(Align::Center)
                        .hint_text("value"),
                );
            });
        }
    }

    fn update_Selector_properties(ui: &mut Ui, selector: &mut ResponseSelector, style: &Style) {}
}
