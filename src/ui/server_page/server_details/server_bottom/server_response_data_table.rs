use std::usize;

use egui::{
    vec2, Align, Button, ComboBox, Frame, Label, Layout, Margin, Response, RichText, ScrollArea,
    Stroke, TextEdit, Ui,
};

use crate::{
    states::{
        servers_page::server::response::{
            HttpStatus, ServerResponse, ServerResponseField, ServerResponseFieldType,
        },
        style::Style,
    },
    ui::icons::Icon,
};

pub struct ServerResponseDataTable {}

impl ServerResponseDataTable {
    pub fn update(ui: &mut Ui, server_response: &mut ServerResponse, style: &Style) -> bool {
        let mut is_changed = false;

        ui.with_layout(Layout::left_to_right(Align::LEFT), |ui| {
            ui.style_mut().spacing.item_spacing = vec2(10., 5.);
            if ui
                .add(
                    TextEdit::singleline(server_response.name_mut())
                        .desired_width(ui.available_width() - 250.)
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(ui.available_width() - 250., 30.))
                        .vertical_align(Align::Center)
                        .hint_text("response name"),
                )
                .changed()
            {
                is_changed = true
            };

            ui.vertical(|ui| {
                let mut string_code = server_response.code().to_string();
                let code_resp = ui.add(
                    TextEdit::singleline(&mut string_code)
                        .desired_width(100.)
                        .text_color(style.text_color().main)
                        .background_color(style.details_panel().weak)
                        .font(style.fonts.textedit_medium())
                        .min_size(vec2(100., 30.))
                        .vertical_align(Align::Center)
                        .hint_text("response code"),
                );

                if string_code != "" {
                    if let Ok(new_code) = string_code.parse::<usize>() {
                        server_response.set_code(new_code);
                    }
                } else {
                    server_response.set_code(0);
                }

                if code_resp.lost_focus() {
                    let new_code_is_valid = HttpStatus::code_is_valid(server_response.code());
                    if !new_code_is_valid {
                        let (min_code, _) = server_response.response_status().codes_range();
                        server_response.set_code(min_code);
                    }
                    let new_response_status = HttpStatus::status_by_code(server_response.code());
                    server_response.set_response_status(new_response_status);
                    is_changed = true;
                }

                ui.add_sized(
                    vec2(100., 25.),
                    Label::new(
                        RichText::new(format!(
                            "{}",
                            HttpStatus::rfc9110_name(server_response.code()),
                        ))
                        .color(style.text_color().weak)
                        .size(10.),
                    )
                    .selectable(false)
                    .wrap(),
                )
            });

            ui.style_mut().spacing.button_padding = vec2(5., 7.);

            ui.vertical(|ui| {
                ComboBox::from_id_salt("response-type-selector")
                    .width(100.)
                    .selected_text(server_response.response_status().to_string())
                    .show_ui(ui, |ui| {
                        let info_resp = ui.selectable_value(
                            server_response.response_status_mut(),
                            HttpStatus::Info,
                            HttpStatus::Info.to_string(),
                        );
                        let success_resp = ui.selectable_value(
                            server_response.response_status_mut(),
                            HttpStatus::Success,
                            HttpStatus::Success.to_string(),
                        );
                        let redirection_resp = ui.selectable_value(
                            server_response.response_status_mut(),
                            HttpStatus::Redirection,
                            HttpStatus::Redirection.to_string(),
                        );
                        let clienterror_resp = ui.selectable_value(
                            server_response.response_status_mut(),
                            HttpStatus::ClientError,
                            HttpStatus::ClientError.to_string(),
                        );
                        let servererror_resp = ui.selectable_value(
                            server_response.response_status_mut(),
                            HttpStatus::ServerError,
                            HttpStatus::ServerError.to_string(),
                        );

                        if info_resp.changed()
                            || success_resp.changed()
                            || redirection_resp.changed()
                            || clienterror_resp.changed()
                            || servererror_resp.changed()
                        {
                            is_changed = true;

                            let (min_code, max_code) =
                                server_response.response_status().codes_range();
                            if !(min_code..=max_code).contains(server_response.code()) {
                                let code = server_response.code_mut();
                                *code = min_code;
                            }
                        }
                    });

                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "{} - {}",
                            server_response.response_status().codes_range().0,
                            server_response.response_status().codes_range().1
                        ))
                        .color(style.text_color().weak)
                        .size(10.),
                    )
                    .selectable(false),
                )
            })
        });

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

                    if Self::update_response_table(
                        ui,
                        0,
                        server_response.fields_mut(),
                        false,
                        style,
                    ) {
                        is_changed = true
                    }
                });
        });
        is_changed
    }

    /// Table of JSON-like structure for response
    fn update_response_table(
        ui: &mut Ui,
        folding_count: usize,
        response_fields: &mut Vec<ServerResponseField>,
        label_read_only: bool,
        style: &Style,
    ) -> bool {
        let mut is_changed = false;
        let mut response_fields_len = response_fields.len() - 1;
        for i in 0..response_fields_len {
            // If current field marked for deletion on pref frame
            // We reduce array len and delete this item so it wont be drawn
            // In debug mode this method will cause debug info blinking on error cause by
            // data deleteion that was used on last frame for draw.
            // With Release builds it wont be notisable
            if response_fields[i].marked_for_delete {
                response_fields.remove(i);
                response_fields_len -= 1;
                is_changed = true
            }

            match response_fields[i].field_type {
                // Adding Null field
                ServerResponseFieldType::Null => {
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }

                        let key_resp = Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        let type_resp =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);
                        ui.add_space(ui.available_width() - 40.);

                        if key_resp.changed() || type_resp.is_some() && type_resp.unwrap().changed()
                        {
                            is_changed = true
                        }
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            response_fields[i].marked_for_delete = true;
                        }
                    });
                }
                // Adding Bool field
                ServerResponseFieldType::Bool => {
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }

                        let key_resp = Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        let type_resp =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);
                        let value_is_changed = Self::update_table_row_value_as_bool(
                            ui,
                            &mut response_fields[i],
                            style,
                        );
                        ui.add_space(ui.available_width() - 40.);

                        if key_resp.changed()
                            || type_resp.is_some() && type_resp.unwrap().changed()
                            || value_is_changed
                        {
                            is_changed = true
                        }
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            response_fields[i].marked_for_delete = true;
                        }
                    });
                }
                // Adding Numeric field
                ServerResponseFieldType::Numeric => {
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }

                        let key_resp = Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        let type_resp =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);
                        let value_resp = Self::update_table_row_value_as_numeric(
                            ui,
                            &mut response_fields[i],
                            style,
                        );

                        if key_resp.changed()
                            || type_resp.is_some() && type_resp.unwrap().changed()
                            || value_resp.is_some() && value_resp.unwrap().changed()
                        {
                            is_changed = true
                        }
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            response_fields[i].marked_for_delete = true;
                        }
                    });
                }
                // Adding String field
                ServerResponseFieldType::String => {
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }
                        if label_read_only {
                            Self::update_table_row_index(ui, i, style);
                        } else {
                            let key_resp = Self::update_table_row_label(
                                ui,
                                folding_count,
                                &mut response_fields[i],
                                style,
                            );

                            if key_resp.changed() {
                                is_changed = true
                            }
                        }

                        let type_resp =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);
                        let value_resp = Self::update_table_row_value_as_string(
                            ui,
                            &mut response_fields[i],
                            style,
                        );

                        if type_resp.is_some() && type_resp.unwrap().changed()
                            || value_resp.is_some() && value_resp.unwrap().changed()
                        {
                            is_changed = true
                        }
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            // response_fields.swap_remove(i);
                            response_fields[i].marked_for_delete = true;
                            return;
                        }
                    });
                }
                // Adding Array field
                ServerResponseFieldType::Array => {
                    // Label and field type
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }

                        let key_resp = Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        let type_rep =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);

                        if key_resp.changed() || type_rep.is_some() && type_rep.unwrap().changed() {
                            is_changed = true
                        }

                        ui.label(RichText::new(Icon::arrow_bottom_right()));
                        ui.add_space(ui.available_width() - 40.);
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            response_fields[i].marked_for_delete = true;
                        }
                    });

                    // Folded data of array
                    ui.horizontal(|ui| {
                        ui.add_space(15.);
                        ui.vertical(|ui| {
                            let mut inner_field = match response_fields[i].value.as_object_mut() {
                                Some(val) => val,
                                None => return,
                            };
                            Frame::new()
                                .fill(if folding_count % 2 == 0 {
                                    style.details_panel().weak.gamma_multiply(0.3)
                                } else {
                                    style.details_panel().main.gamma_multiply(0.9)
                                })
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    is_changed = Self::update_response_table(
                                        ui,
                                        folding_count + 1,
                                        &mut inner_field,
                                        true,
                                        style,
                                    );
                                });
                        });
                    });
                }
                // Adding Map field
                ServerResponseFieldType::Object => {
                    // Lavel and field type
                    ui.horizontal(|ui| {
                        if folding_count > 0 {
                            ui.label(RichText::new(Icon::arrow_bottom_right()));
                        }

                        let key_resp = Self::update_table_row_label(
                            ui,
                            folding_count,
                            &mut response_fields[i],
                            style,
                        );
                        let type_resp =
                            Self::update_table_row_type(ui, &mut response_fields[i], style);

                        if key_resp.changed() || type_resp.is_some() && type_resp.unwrap().changed()
                        {
                            is_changed = true
                        }
                        ui.label(RichText::new(Icon::arrow_bottom_right()));
                        ui.add_space(ui.available_width() - 40.);
                        if ui.add(Button::new("X").min_size(vec2(20., 20.))).clicked() {
                            // response_fields.swap_remove(i);
                            response_fields[i].marked_for_delete = true;
                        }
                    });

                    // Folded data of Map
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
                                    let mut inner_field =
                                        match response_fields[i].value.as_object_mut() {
                                            Some(val) => val,
                                            None => return,
                                        };
                                    is_changed = Self::update_response_table(
                                        ui,
                                        folding_count + 1,
                                        &mut inner_field,
                                        false,
                                        style,
                                    );
                                })
                        })
                    });
                }
            }
        }

        // Part with new value for parrent object
        let mut added_new_field = false;
        let index_of_new = response_fields.len() - 1;
        ui.horizontal(|ui| {
            if folding_count > 0 {
                ui.label(RichText::new(Icon::arrow_bottom_right()));
            }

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
            let index_of_prev_temp = response_fields.len() - 1;
            response_fields[index_of_prev_temp].as_regular();
            response_fields.push(ServerResponseField::temp());
            is_changed = true;
        };

        is_changed
    }

    fn update_table_row_label(
        ui: &mut Ui,
        folding_count: usize,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> Response {
        let width = (ui.available_width() / 2. - 100.) - (15 * folding_count) as f32;
        ui.add(
            TextEdit::singleline(&mut field.key)
                .desired_width(width)
                .text_color(style.text_color().main)
                .background_color(style.details_panel().weak)
                .font(style.fonts.textedit_small())
                .min_size(vec2(width, 20.))
                .vertical_align(Align::Center)
                .hint_text("response name"),
        )
    }

    /// Draw Array index Label
    fn update_table_row_index(ui: &mut Ui, index: usize, style: &Style) -> Response {
        ui.add_sized(
            vec2(50., 20.),
            Label::new(RichText::new(index.to_string()).color(style.text_color().main))
                .selectable(false),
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
                    ServerResponseFieldType::Null,
                    RichText::new("Null").color(style.text_color().main),
                );
                let resp_bool = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFieldType::Bool,
                    RichText::new("Bool").color(style.text_color().main),
                );
                let resp_num = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFieldType::Numeric,
                    RichText::new("Numeric").color(style.text_color().main),
                );
                let resp_str = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFieldType::String,
                    RichText::new("String").color(style.text_color().main),
                );
                let resp_arr = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFieldType::Array,
                    RichText::new("Array").color(style.text_color().main),
                );
                let resp_obj = ui.selectable_value(
                    &mut field.field_type,
                    ServerResponseFieldType::Object,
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
                if resp_bool.changed() {
                    field.set_field_default_bool();
                    return resp_bool;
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

    // Draw true\false buttons, return flag signaled if changes made
    fn update_table_row_value_as_bool(
        ui: &mut Ui,
        field: &mut ServerResponseField,
        style: &Style,
    ) -> bool {
        let mut is_changed = false;
        ui.horizontal(|ui| {
            ui.style_mut().spacing.item_spacing = vec2(1., 0.);
            if let Some(field) = field.value.as_bool_mut() {
                if ui
                    .add(
                        Button::new(RichText::new("true").color(style.text_color().main)).fill(
                            if *field {
                                style.color_success()
                            } else {
                                style.details_panel().main
                            },
                        ),
                    )
                    .clicked()
                {
                    *field = true;
                    is_changed = true;
                };

                if ui
                    .add(
                        Button::new(RichText::new("false").color(style.text_color().main)).fill(
                            if *field {
                                style.details_panel().main
                            } else {
                                style.color_danger()
                            },
                        ),
                    )
                    .clicked()
                {
                    *field = false;
                    is_changed = true;
                }
            }
        });
        is_changed
    }
}
