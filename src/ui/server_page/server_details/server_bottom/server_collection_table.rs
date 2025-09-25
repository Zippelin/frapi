use egui::{
    vec2, Align, Button, ComboBox, Frame, InnerResponse, Label, Margin, Response, RichText,
    ScrollArea, Stroke, TextEdit, Ui,
};

use crate::states::{
    servers_page::server::response::{
        ServerResponse, ServerResponseField, ServerResponseFiledType,
    },
    style::Style,
};

pub struct ServerCollectionTable {}

impl ServerCollectionTable {
    pub fn update(ui: &mut Ui, server_response: &mut ServerResponse, style: &Style) {
        ui.add(
            TextEdit::singleline(server_response.name_mut())
                .desired_width(ui.available_width())
                .text_color(style.text_color().main)
                .background_color(style.details_panel().weak)
                .font(style.fonts.textedit_medium())
                .min_size(vec2(200., 30.))
                .vertical_align(Align::Center)
                .hint_text("response name"),
        );

        ui.add_space(10.);
        ScrollArea::vertical().show(ui, |ui| {
            Frame::default()
                .fill(style.details_panel().main)
                .inner_margin(5.)
                .show(ui, |ui| {
                    ui.separator();
                    ui.style_mut().spacing.item_spacing = vec2(2., 1.);
                    ui.style_mut().visuals.selection.stroke = Stroke::NONE;
                    // Remove size enlardge on focus
                    ui.style_mut().visuals.widgets.active.expansion = 0.;
                    ui.style_mut().visuals.widgets.hovered.expansion = 0.;

                    Self::update_response_table(ui, 0, server_response.fields_mut(), false, style);
                });
        });
    }

    // TODO: решить как хранить новые поля инкременталь, по идее - это должно быть последнее поле во всех вложенных объектах
    fn update_response_table(
        ui: &mut Ui,
        folding_count: usize,
        response_fields: &mut Vec<ServerResponseField>,
        label_read_only: bool,
        style: &Style,
    ) {
        for i in 0..response_fields.len() - 1 {
            match response_fields[i].field_type {
                ServerResponseFiledType::Null => {
                    ui.horizontal(|ui| {
                        Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });
                }
                ServerResponseFiledType::Bool => {
                    ui.horizontal(|ui| {
                        Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        Self::update_table_row_value_as_bool(ui, &mut response_fields[i], style);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });
                }
                ServerResponseFiledType::Numeric => {
                    ui.horizontal(|ui| {
                        Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        Self::update_table_row_value_as_numeric(ui, &mut response_fields[i], style);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });
                }
                ServerResponseFiledType::String => {
                    ui.horizontal(|ui| {
                        if label_read_only {
                            Self::update_table_row_index(ui, i, style);
                        } else {
                            Self::update_table_row_label(
                                ui,
                                folding_count,
                                &mut response_fields[i],
                                style,
                            );
                        }

                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        Self::update_table_row_value_as_string(ui, &mut response_fields[i], style);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });
                }
                ServerResponseFiledType::Array => {
                    ui.horizontal(|ui| {
                        Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        ui.add_space(ui.available_width() - 40.);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });

                    ui.horizontal(|ui| {
                        ui.add_space(15.);
                        ui.vertical(|ui| {
                            Frame::new()
                                .fill(if folding_count % 2 == 0 {
                                    style.details_panel().weak.gamma_multiply(0.3)
                                } else {
                                    style.details_panel().main.gamma_multiply(0.9)
                                })
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    Self::update_response_table(
                                        ui,
                                        folding_count + 1,
                                        &mut response_fields[i].value.as_object_mut().unwrap(),
                                        true,
                                        style,
                                    );
                                })
                        });
                    });
                }
                ServerResponseFiledType::Object => {
                    ui.horizontal(|ui| {
                        Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        Self::update_table_row_type(ui, &mut response_fields[i], style);
                        ui.add_space(ui.available_width() - 40.);
                        ui.add(Button::new("X").min_size(vec2(20., 20.)));
                    });

                    ui.horizontal(|ui| {
                        ui.add_space(15.);
                        ui.vertical(|ui| {
                            Frame::new()
                                .fill(if folding_count % 2 == 0 {
                                    style.details_panel().weak.gamma_multiply(0.3)
                                } else {
                                    style.details_panel().main.gamma_multiply(0.9)
                                })
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    Self::update_response_table(
                                        ui,
                                        folding_count + 1,
                                        &mut response_fields[i].value.as_object_mut().unwrap(),
                                        false,
                                        style,
                                    );
                                })
                        })
                    });
                }
            }
        }

        let mut added_new_field = false;
        let index_of_new = response_fields.len() - 1;
        ui.horizontal(|ui| {
            if label_read_only {
                Self::update_table_row_index(ui, index_of_new, style);

                let resp_new_type =
                    Self::update_table_row_type(ui, &mut response_fields[index_of_new], style);
                let resp_new_value = Self::update_table_row_value_as_string(
                    ui,
                    &mut response_fields[index_of_new],
                    style,
                );

                if (resp_new_type.is_some() && resp_new_type.unwrap().changed())
                    || (resp_new_value.is_some() && resp_new_value.unwrap().changed())
                {
                    added_new_field = true;
                }
            } else {
                let resp_new_label = Self::update_table_row_label(
                    ui,
                    folding_count,
                    &mut response_fields[index_of_new],
                    style,
                );

                Self::update_table_row_type(ui, &mut response_fields[index_of_new], style);
                Self::update_table_row_value_as_string(
                    ui,
                    &mut response_fields[index_of_new],
                    style,
                );

                if resp_new_label.changed() {
                    added_new_field = true;
                }
            }
        });

        // Adding new value to response
        if added_new_field {
            response_fields.push(ServerResponseField::default());
        }
    }

    fn update_table_row_label(
        ui: &mut Ui,
        folding_count: usize,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> Response {
        ui.add(
            TextEdit::singleline(&mut field.key)
                .desired_width((ui.available_width() / 2. - 100.) - (15 * folding_count) as f32)
                .text_color(style.text_color().main)
                .background_color(style.details_panel().weak)
                .font(style.fonts.textedit_small())
                .min_size(vec2(ui.available_width() / 2. - 100., 20.))
                .vertical_align(Align::Center)
                .hint_text("response name"),
        )
    }

    fn update_table_row_index(ui: &mut Ui, index: usize, style: &Style) -> Response {
        ui.add_sized(
            vec2(50., 20.),
            Label::new(index.to_string()).selectable(false),
        )
    }

    fn update_table_row_type(
        ui: &mut Ui,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> Option<Response> {
        ComboBox::from_id_salt(format!("server-response-filed-type-{}", field.id))
            .selected_text(
                RichText::new(field.field_type.to_string()).color(style.text_color().main),
            )
            .width(100.)
            .show_ui(ui, |ui| {
                ui.style_mut().spacing.button_padding = vec2(5., 10.);

                let resp_null = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFiledType::Null,
                    RichText::new("Null").color(style.text_color().main),
                );
                let resp_num = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFiledType::Numeric,
                    RichText::new("Numeric").color(style.text_color().main),
                );
                let resp_str = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFiledType::String,
                    RichText::new("String").color(style.text_color().main),
                );
                let resp_arr = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFiledType::Array,
                    RichText::new("Array").color(style.text_color().main),
                );
                let resp_obj = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFiledType::Object,
                    RichText::new("Object").color(style.text_color().main),
                );

                if resp_null.changed() {
                    field.set_field_default_null();
                    return resp_null;
                }
                if resp_num.changed() {
                    field.set_field_default_string();
                    return resp_num;
                }
                if resp_str.changed() {
                    field.set_field_default_string();
                    return resp_str;
                }
                if resp_arr.changed() {
                    field.set_field_default_object();
                    return resp_arr;
                }
                if resp_obj.changed() {
                    field.set_field_default_object();
                    return resp_obj;
                }
                return resp_null;
            })
            .inner
    }

    fn update_table_row_value_as_numeric(
        ui: &mut Ui,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> Option<Response> {
        if let Some(field) = field.value.as_string_mut() {
            let response = ui.add(
                TextEdit::singleline(field)
                    .desired_width(ui.available_width())
                    .text_color(style.text_color().main)
                    .background_color(style.details_panel().weak)
                    .font(style.fonts.textedit_small())
                    .min_size(vec2(ui.available_width(), 20.))
                    .vertical_align(Align::Center)
                    .hint_text("response name"),
            );
            return Some(response);
        }
        None
    }

    fn update_table_row_value_as_string(
        ui: &mut Ui,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> Option<Response> {
        if let Some(field) = field.value.as_string_mut() {
            let response = ui.add(
                TextEdit::singleline(field)
                    .desired_width(ui.available_width() - 50.)
                    .text_color(style.text_color().main)
                    .background_color(style.details_panel().weak)
                    .font(style.fonts.textedit_small())
                    .min_size(vec2(ui.available_width() - 50., 20.))
                    .vertical_align(Align::Center)
                    .hint_text("response name"),
            );
            return Some(response);
        }
        return None;
    }

    fn update_table_row_value_as_bool(ui: &mut Ui, field: &mut ServerResponseField, style: &Style) {
        ui.horizontal(|ui| {
            ui.style_mut().spacing.item_spacing = vec2(1., 0.);
            if let Some(field) = field.value.as_bool_mut() {
                if ui
                    .add(
                        Button::new(RichText::new("true").color(style.text_color().main)).fill(
                            if *field {
                                style.details_panel().weak
                            } else {
                                style.details_panel().main
                            },
                        ),
                    )
                    .clicked()
                {
                    *field = true;
                };

                if ui
                    .add(
                        Button::new(RichText::new("false").color(style.text_color().main)).fill(
                            if *field {
                                style.details_panel().main
                            } else {
                                style.details_panel().weak
                            },
                        ),
                    )
                    .clicked()
                {
                    *field = false;
                }
            }
        });
    }
}
