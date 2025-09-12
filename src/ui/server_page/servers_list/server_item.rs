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
            &mut server.draft.name,
            server.draft.port,
            server.is_hovered || is_selected,
            server.is_hovered,
            server.is_working,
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
            &mut server.draft.name,
            server.draft.port,
            server.is_hovered || is_selected,
            server.is_hovered,
            server.is_working,
            style,
        )
    }
}

pub struct GenericServerWidget {}

impl GenericServerWidget {
    pub fn update(
        ui: &mut Ui,
        server_name: &mut str,
        server_port: usize,
        is_selected: bool,
        is_hovered: bool,
        is_working: bool,
        style: &Style,
    ) -> InnerResponse<()> {
        let fill_color = if is_hovered || is_selected {
            style.left_panel().weak
        } else {
            style.left_panel().strong
        };
        Frame::new()
            .inner_margin(Margin::same(5))
            .outer_margin(10.)
            .fill(fill_color)
            .corner_radius(5)
            .stroke(Stroke::new(2., style.left_panel().shadow))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.add(
                            Label::new(
                                RichText::new("ws")
                                    .size(11.)
                                    .color(Color32::ORANGE)
                                    .strong(),
                            )
                            .selectable(false)
                            .sense(Sense::empty()),
                        );

                        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::TRANSPARENT;
                        ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::TRANSPARENT;

                        ui.add_sized(
                            vec2(80., 30.),
                            Button::new(RichText::new(server_name).color(style.text_color().main))
                                .fill(fill_color)
                                .stroke(Stroke::NONE)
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
            })
    }
}
