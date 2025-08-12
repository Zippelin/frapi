use std::fmt::Display;

use egui::{vec2, Align, Button, Color32, Layout, RichText, Separator, Stroke, Ui};

use crate::states::style::Style;

/// Widget - Button with Underline as Radio Button
pub struct HorizontalRadioButton {}

impl HorizontalRadioButton {
    pub fn update<T: Display + PartialEq + Clone>(
        ui: &mut Ui,
        style: &Style,
        current_value: &mut T,
        current_button: T,
    ) {
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
            let btn = ui.add(
                Button::new(
                    RichText::new(&current_button.to_string()).color(style.text_color().main),
                )
                .fill(if *current_value == current_button {
                    style.details_panel().weak
                } else {
                    style.details_panel().strong
                })
                .frame(true)
                .min_size(vec2(20., 20.)),
            );
            if btn.clicked() {
                *current_value = current_button.clone()
            };
            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
            if *current_value == current_button {
                ui.style_mut().visuals.widgets.noninteractive.bg_stroke =
                    Stroke::new(2., Color32::ORANGE);
            };

            ui.add_sized(
                vec2(btn.intrinsic_size.unwrap().x, 0.),
                Separator::default().horizontal(),
            );
        });
    }
}
