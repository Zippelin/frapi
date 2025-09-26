use egui::{
    vec2, Align, Button, Color32, Frame, InnerResponse, Label, Layout, Margin, RichText, Sense,
    Stroke, Ui,
};

use crate::states::{
    servers_page::server::{HttpServer, WsServer},
    style::Style,
};

pub struct WsServerWidget {}

impl WsServerWidget {
    pub fn update(
        ui: &mut Ui,
        server: &mut WsServer,
        is_selected: bool,
        style: &Style,
    ) -> InnerResponse<()> {
        GenericServerWidget::update(
            ui,
            server.server_type(),
            &mut server.draft.name,
            server.draft.port.clone(),
            server.is_hovered || is_selected,
            server.is_hovered,
            server.is_working,
            server.is_changed,
            style,
        )
    }
}

pub struct HttpServerWidget {}

impl HttpServerWidget {
    pub fn update(
        ui: &mut Ui,
        server: &mut HttpServer,
        is_selected: bool,
        style: &Style,
    ) -> InnerResponse<()> {
        GenericServerWidget::update(
            ui,
            server.server_type(),
            &mut server.draft.name,
            server.draft.port.clone(),
            server.is_hovered || is_selected,
            server.is_hovered,
            server.is_working,
            server.is_changed,
            style,
        )
    }
}

pub struct GenericServerWidget {}

impl GenericServerWidget {
    pub fn update(
        ui: &mut Ui,
        server_header: String,
        server_name: &mut str,
        server_port: String,
        is_selected: bool,
        is_hovered: bool,
        is_working: bool,
        is_changed: bool,
        style: &Style,
    ) -> InnerResponse<()> {
        let fill_color = if is_hovered || is_selected {
            style.left_panel().weak
        } else {
            style.left_panel().strong
        };
        ui.vertical(|ui| {
            Frame::new()
                .inner_margin(Margin::same(5))
                // .outer_margin(10.)
                .fill(fill_color)
                .corner_radius(5)
                .stroke(Stroke::new(2., style.left_panel().shadow))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(if is_changed {
                                        format!("{server_header}*")
                                    } else {
                                        server_header.to_string()
                                    })
                                    .size(11.)
                                    .color(if server_header == "http" {
                                        Color32::GREEN
                                    } else {
                                        Color32::ORANGE
                                    })
                                    .strong(),
                                )
                                .selectable(false)
                                .sense(Sense::empty()),
                            );

                            ui.style_mut().visuals.widgets.hovered.weak_bg_fill =
                                Color32::TRANSPARENT;
                            ui.style_mut().visuals.widgets.active.weak_bg_fill =
                                Color32::TRANSPARENT;

                            ui.add_sized(
                                vec2(80., 20.),
                                Button::new(
                                    RichText::new(server_name).color(style.text_color().main),
                                )
                                .fill(fill_color)
                                .stroke(Stroke::NONE)
                                .min_size(vec2(80., 20.))
                                .truncate()
                                .sense(Sense::empty()),
                            );
                            ui.add(
                                Label::new(
                                    RichText::new(format!("port:  {}", server_port))
                                        .size(10.)
                                        .color(style.text_color().weak),
                                )
                                .selectable(false)
                                .sense(Sense::empty()),
                            );
                        });

                        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                            Frame::new()
                                .fill(if is_working {
                                    Color32::GREEN
                                } else {
                                    Color32::GRAY
                                })
                                .inner_margin(3.)
                                .corner_radius(2)
                                .show(ui, |ui| {
                                    ui.add_space(ui.available_height());
                                });
                        })
                    });
                });
        })
    }
}
