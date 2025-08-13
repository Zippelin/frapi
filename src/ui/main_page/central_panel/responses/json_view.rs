use std::sync::Arc;

use egui::{
    text::LayoutJob, vec2, Align, Button, CollapsingHeader, Color32, FontFamily, FontId, Frame,
    Label, Layout, RichText, ScrollArea, TextEdit, TextFormat, Ui, WidgetText,
};
use serde_json::Value;

use crate::states::{
    main_page::response::{JsonViewType, Response},
    style::Style,
};

pub struct JsonView {}

impl JsonView {
    pub fn new() -> Self {
        Self {}
    }

    pub fn update(&self, ui: &mut Ui, response: &mut Response, style: &Style) {
        ui.group(|ui| {
            ui.with_layout(Layout::top_down_justified(Align::RIGHT), |ui| {
                ui.horizontal(|ui| {
                    ui.style_mut().spacing.button_padding = vec2(10., 10.);
                    let simple_view_btn = Button::new("Simple").fill(
                        if response.data.json.view_type == JsonViewType::Simple {
                            style.details_panel().strong
                        } else {
                            {
                                style.details_panel().main
                            }
                        },
                    );

                    let complex_view_btn = Button::new("Complex").fill(
                        if response.data.json.view_type == JsonViewType::Comlex {
                            style.details_panel().strong
                        } else {
                            {
                                style.details_panel().main
                            }
                        },
                    );

                    if ui.add(complex_view_btn).clicked() {
                        response.data.json.view_type = JsonViewType::Comlex
                    }
                    if ui.add(simple_view_btn).clicked() {
                        response.data.json.view_type = JsonViewType::Simple
                    };
                })
            })
        });

        if response.data.json.view_type == JsonViewType::Comlex {
            self.update_complex(ui, response, style);
        }

        if response.data.json.view_type == JsonViewType::Simple {
            self.update_simple(ui, response, style);
        }
    }

    fn update_simple(&self, ui: &mut Ui, response: &Response, style: &Style) {
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                let mut text = response.data.json.simple.clone();
                let te = TextEdit::multiline(&mut text)
                    .code_editor()
                    .text_color(style.text_color().main)
                    .desired_rows(20);
                ui.add(te);
            })
        });
    }

    fn update_complex(&self, ui: &mut Ui, response: &Response, style: &Style) {
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            if !response.data.json_is_exist() {
                ui.label(RichText::new("{}").color(style.text_color().main));
                return;
            }

            ScrollArea::vertical()
                .scroll([true, true])
                .max_height(300.)
                .show(ui, |ui| {
                    Frame::default()
                        .fill(style.details_panel().strong)
                        .show(ui, |ui| {
                            // Используется как пустой сепаратор
                            ui.add_sized(vec2(ui.available_width(), 1.), Label::new(""));
                            //
                            match &response.data.json.complex {
                                Value::Object(map) => {
                                    CollapsingHeader::new(WidgetText::RichText(Arc::new(
                                        RichText::new("[root object]")
                                            .color(style.text_color().main)
                                            .size(11.)
                                            .strong(),
                                    )))
                                    .default_open(true)
                                    .id_salt(format!("{:#?}", map))
                                    .show(ui, |ui| {
                                        for (map_key, map_value) in map {
                                            match map_value {
                                                Value::Null => {
                                                    ui.horizontal(|ui| {
                                                        ui.add(self.label_for_key(&map_key, style));
                                                        ui.add(self.label_for_straight_value(
                                                            &"null".to_string(),
                                                            style,
                                                        ));
                                                    });
                                                    continue;
                                                }
                                                Value::Bool(val) => {
                                                    let label = self.label_for_key(&map_key, style);
                                                    ui.horizontal(|ui| {
                                                        ui.add(label);
                                                        ui.add(self.label_for_straight_value(
                                                            &val.to_string(),
                                                            style,
                                                        ));
                                                    });
                                                    continue;
                                                }
                                                Value::Number(number) => {
                                                    ui.horizontal(|ui| {
                                                        ui.add(self.label_for_key(&map_key, style));
                                                        ui.add(self.label_for_straight_value(
                                                            &number.to_string(),
                                                            style,
                                                        ));
                                                    });
                                                    continue;
                                                }
                                                Value::String(val) => {
                                                    ui.horizontal(|ui| {
                                                        ui.add(self.label_for_key(&map_key, style));
                                                        ui.add(
                                                            self.label_for_text_value(&val, style),
                                                        );
                                                    });
                                                    continue;
                                                }
                                                Value::Array(_) => {
                                                    ui.with_layout(
                                                        Layout::top_down_justified(Align::LEFT),
                                                        |ui| {
                                                            CollapsingHeader::new(
                                                                self.text_for_vec_key(
                                                                    &map_key, style,
                                                                ),
                                                            )
                                                            .default_open(true)
                                                            .id_salt(format!(
                                                                "{:#?}-{:#?}",
                                                                map_key, map_value
                                                            ))
                                                            .show(ui, |ui| {
                                                                self.update_fold_tree(
                                                                    ui, &map_value, style,
                                                                );
                                                            });
                                                        },
                                                    );
                                                }
                                                Value::Object(_) => {
                                                    ui.with_layout(
                                                        Layout::top_down(Align::LEFT),
                                                        |ui| {
                                                            CollapsingHeader::new(
                                                                self.text_for_obj_key(
                                                                    &map_key, style,
                                                                ),
                                                            )
                                                            .default_open(true)
                                                            .id_salt(format!(
                                                                "{:#?}-{:#?}",
                                                                map_key, map_value
                                                            ))
                                                            .show(ui, |ui| {
                                                                self.update_fold_tree(
                                                                    ui, &map_value, style,
                                                                );
                                                            });
                                                        },
                                                    );
                                                }
                                            }
                                        }
                                    });
                                }
                                _ => {
                                    return;
                                }
                            };
                        });
                });
        });
    }

    fn update_fold_tree(&self, ui: &mut Ui, data: &Value, style: &Style) {
        match data {
            Value::Array(items) => {
                for i in 0..items.len() {
                    match &items[i] {
                        Value::Null => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_index(&i, style));
                                ui.add(self.label_for_straight_value(&"null".to_string(), style));
                            });
                            continue;
                        }
                        Value::Bool(val) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_index(&i, style));
                                ui.add(self.label_for_straight_value(&val.to_string(), style));
                            });
                            continue;
                        }
                        Value::Number(number) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_index(&i, style));
                                ui.add(self.label_for_straight_value(&number.to_string(), style));
                            });
                            continue;
                        }
                        Value::String(val) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_index(&i, style));
                                ui.add(self.label_for_text_value(&val.to_string(), style));
                            });
                            continue;
                        }
                        Value::Array(inner_items) => {
                            ui.horizontal(|ui| {
                                // ui.add(self.label_for_index(&i));
                                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                    CollapsingHeader::new(self.text_for_index_as_vec(&i, style))
                                        .default_open(true)
                                        .id_salt(format!("{:#?}", items[i]))
                                        .show(ui, |ui| {
                                            for j in 0..inner_items.len() {
                                                self.update_fold_tree(ui, &inner_items[j], style);
                                            }
                                        });
                                });
                            });
                        }
                        Value::Object(_) => {
                            ui.horizontal(|ui| {
                                // ui.add(self.label_for_index(&i));
                                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                    CollapsingHeader::new(self.text_for_index_as_object(&i, style))
                                        .default_open(true)
                                        .id_salt(format!("{:#?}", items[i]))
                                        .show(ui, |ui| {
                                            self.update_fold_tree(ui, &items[i], style);
                                        });
                                });
                            });
                        }
                    }
                }
            }
            Value::Object(fields) => {
                for (field_key, field_value) in fields {
                    match field_value {
                        Value::Null => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_key(&field_key, style));
                                ui.add(self.label_for_straight_value(&"null".to_string(), style));
                            });
                            continue;
                        }
                        Value::Bool(val) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_key(&field_key, style));
                                ui.add(self.label_for_straight_value(&val.to_string(), style));
                            });
                            continue;
                        }
                        Value::Number(number) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_key(&field_key, style));
                                ui.add(self.label_for_straight_value(&number.to_string(), style));
                            });
                            continue;
                        }
                        Value::String(val) => {
                            ui.horizontal(|ui| {
                                ui.add(self.label_for_key(&field_key, style));
                                ui.add(self.label_for_text_value(val, style));
                            });
                            continue;
                        }
                        Value::Array(inner_items) => {
                            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                CollapsingHeader::new(self.text_for_obj_key(&field_key, style))
                                    .default_open(true)
                                    .id_salt(format!("{:#?}-{:#?}", &field_key, &field_value))
                                    .show(ui, |ui| {
                                        for j in 0..inner_items.len() {
                                            self.update_fold_tree(ui, &inner_items[j], style);
                                        }
                                    });
                            });
                        }
                        Value::Object(_) => {
                            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                CollapsingHeader::new(self.text_for_obj_key(&field_key, style))
                                    .default_open(true)
                                    .id_salt(format!("{:#?}-{:#?}", &field_key, &field_value))
                                    .show(ui, |ui| {
                                        self.update_fold_tree(ui, &field_value, style);
                                    });
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn label_for_text_value(&self, text: &String, style: &Style) -> Label {
        let mut job = LayoutJob::default();
        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            &text,
            0.0,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            ",",
            0.0,
            TextFormat {
                color: style.color_warning(),
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        Label::new(WidgetText::LayoutJob(Arc::new(job)))
    }

    fn label_for_straight_value(&self, text: &String, style: &Style) -> Label {
        let mut job = LayoutJob::default();

        job.append(
            &text.clone(),
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            ",",
            0.0,
            TextFormat {
                color: style.color_warning(),
                font_id: FontId::new(13.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        Label::new(WidgetText::LayoutJob(Arc::new(job)))
    }

    fn label_for_index(&self, index: &usize, style: &Style) -> Label {
        let mut job = self.text_for_index(index, style);

        job.append(
            ":",
            0.0,
            TextFormat {
                color: style.color_warning(),
                font_id: FontId::new(11.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        Label::new(WidgetText::LayoutJob(Arc::new(job)))
    }

    fn text_for_index(&self, index: &usize, style: &Style) -> LayoutJob {
        let mut job = LayoutJob::default();

        job.append(
            &index.to_string(),
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(11.0, FontFamily::Monospace),
                ..Default::default()
            },
        );

        job
    }

    fn text_for_index_as_object(&self, index: &usize, style: &Style) -> WidgetText {
        let mut job = self.text_for_index(index, style);

        job.append(
            ":",
            0.0,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        job.append(
            "[object]",
            15.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(11.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        WidgetText::LayoutJob(Arc::new(job))
    }

    fn text_for_index_as_vec(&self, index: &usize, style: &Style) -> WidgetText {
        let mut job = self.text_for_index(index, style);

        job.append(
            ":",
            0.0,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        job.append(
            "[array]",
            15.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(11.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        WidgetText::LayoutJob(Arc::new(job))
    }

    fn label_for_key(&self, text: &String, style: &Style) -> Label {
        let mut job = LayoutJob::default();
        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            &text.clone(),
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            ":",
            0.0,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        Label::new(WidgetText::LayoutJob(Arc::new(job)))
    }

    fn text_for_obj_key(&self, text: &String, style: &Style) -> WidgetText {
        let mut job = LayoutJob::default();

        if text.len() > 0 {
            job.append(
                "\"",
                0.0,
                TextFormat {
                    color: style.text_color().main,
                    font_id: FontId::new(12.0, FontFamily::Proportional),

                    ..Default::default()
                },
            );
            job.append(
                &text,
                0.0,
                TextFormat {
                    color: Color32::ORANGE,
                    font_id: FontId::new(12.0, FontFamily::Proportional),
                    ..Default::default()
                },
            );
            job.append(
                "\"",
                0.0,
                TextFormat {
                    color: style.text_color().main,
                    font_id: FontId::new(12.0, FontFamily::Proportional),
                    ..Default::default()
                },
            );
            job.append(
                ":",
                0.0,
                TextFormat {
                    color: style.color_success(),
                    font_id: FontId::new(12.0, FontFamily::Proportional),
                    ..Default::default()
                },
            );
        };

        job.append(
            "[object]",
            15.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(11.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        WidgetText::LayoutJob(Arc::new(job))
    }

    fn text_for_vec_key(&self, text: &String, style: &Style) -> WidgetText {
        let mut job = LayoutJob::default();
        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            &text,
            0.0,
            TextFormat {
                color: Color32::ORANGE,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            "\"",
            0.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        job.append(
            ":",
            0.0,
            TextFormat {
                color: style.color_success(),
                font_id: FontId::new(12.0, FontFamily::Proportional),
                ..Default::default()
            },
        );

        job.append(
            "[array]",
            15.0,
            TextFormat {
                color: style.text_color().main,
                font_id: FontId::new(11.0, FontFamily::Proportional),
                ..Default::default()
            },
        );
        WidgetText::LayoutJob(Arc::new(job))
    }
}
