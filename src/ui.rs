use egui::{
    vec2, Color32, Context, Frame, ImageButton, Key, Label, Layout, Margin, RichText, SidePanel,
    ThemePreference,
};

use crate::{
    settings::Settings,
    states::{Page, States},
    ui::{
        bottom::BottomPanel, icons::Icon, main_menu::MainMenu, main_page::MainPage,
        server_page::ServerPage,
    },
};

mod bottom;
pub mod colors;
pub mod fonts;
pub mod icons;
mod main_menu;
mod main_page;
mod server_page;
pub mod widgets;

/// UI states of data and window
/// Add to `fn controls()` - to add mode keybinding shortcuts
pub struct UI {
    /// States pf application
    pub states: States,
    /// Main Page repr for draw
    main_page: MainPage,
    /// Server Page repr for draw
    server_page: ServerPage,
    /// Main Menu repr for draw
    main_menu: MainMenu,
    /// Bottom Page repr for draw
    bottom: BottomPanel,
    /// Frames before global save occures
    /// 0 - max count, 1 - current counter
    throttling: (usize, usize),
    /// Where we hover mouse in most left menu
    application_part_hovered: Option<Page>,
}

impl UI {
    pub fn new(states: States) -> Self {
        Self {
            states,
            main_page: MainPage::new(),
            main_menu: MainMenu::new(),
            server_page: ServerPage::new(),
            bottom: BottomPanel::new(),
            throttling: (240, 0),
            application_part_hovered: None,
        }
    }

    /// Redraw this UI
    pub fn update(&mut self, ctx: &Context) {
        if self.states.style.is_dark_theme() {
            ctx.set_theme(ThemePreference::Dark);
        } else {
            ctx.set_theme(ThemePreference::Light);
        }

        self.main_menu.update(ctx, &mut self.states);

        self.update_application_selection(ctx);

        self.bottom.update(ctx, &mut self.states);
        match self.states.current_page {
            Page::MAIN => self.main_page.update(ctx, &mut self.states),
            Page::SERVER => self.server_page.update(ctx, &mut self.states),
        }

        // Checking if move is possible.
        // We must check it after all possible iterations over antities done.
        self.states.update();
        self.controls(ctx);
        self.slow_autoupdate(ctx);
    }

    /// Panel with left icons - Cliend or Server selection
    fn update_application_selection(&mut self, ctx: &Context) {
        SidePanel::left("application-part")
            .default_width(80.)
            .resizable(false)
            .show_separator_line(true)
            .frame(
                Frame::new()
                    .fill(self.states.style.details_panel().main)
                    .inner_margin(Margin::same(5)),
            )
            .show(ctx, |ui| {
                ui.style_mut().spacing.item_spacing = vec2(0., 5.);
                ui.style_mut().spacing.button_padding = vec2(10., 10.);
                // Remove hover on buttons
                ui.style_mut().visuals.widgets.hovered.weak_bg_fill = Color32::default();
                // Remove press down on buttons
                ui.style_mut().visuals.widgets.active.weak_bg_fill = Color32::default();

                let main_page_resp = Frame::new()
                    .fill(if self.states.current_page == Page::MAIN {
                        self.states.style.details_panel().weak
                    } else if let Some(hovered) = &self.application_part_hovered {
                        if *hovered == Page::MAIN {
                            self.states.style.details_panel().weak
                        } else {
                            self.states.style.details_panel().main
                        }
                    } else {
                        self.states.style.details_panel().main
                    })
                    .show(ui, |ui| {
                        ui.with_layout(Layout::top_down_justified(egui::Align::Center), |ui| {
                            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
                            let main_page_resp =
                                ui.add_sized(vec2(40., 40.), ImageButton::new(Icon::client_gray()));
                            if main_page_resp.clicked() && self.states.current_page != Page::MAIN {
                                self.states.current_page = Page::MAIN;
                                self.states.servers_page.selected_server.unselect();
                                self.states.servers_page.selected_response = None;
                            };

                            if main_page_resp.contains_pointer() {
                                self.application_part_hovered = Some(Page::MAIN)
                            }

                            ui.add(
                                Label::new(RichText::new("Collections").size(12.))
                                    .selectable(false)
                                    .halign(egui::Align::Center),
                            );
                            main_page_resp
                        })
                        .inner
                    })
                    .inner;

                let server_page_resp = Frame::new()
                    .fill(if self.states.current_page == Page::SERVER {
                        self.states.style.details_panel().weak
                    } else if let Some(hovered) = &self.application_part_hovered {
                        if *hovered == Page::SERVER {
                            self.states.style.details_panel().weak
                        } else {
                            self.states.style.details_panel().main
                        }
                    } else {
                        self.states.style.details_panel().main
                    })
                    .show(ui, |ui| {
                        ui.with_layout(Layout::top_down_justified(egui::Align::Center), |ui| {
                            ui.style_mut().spacing.item_spacing = vec2(0., 0.);
                            let server_page_resp =
                                ui.add_sized(vec2(40., 40.), ImageButton::new(Icon::server_gray()));
                            if server_page_resp.clicked()
                                && self.states.current_page != Page::SERVER
                            {
                                self.states.current_page = Page::SERVER;
                                self.states.main_page.selected_entity.unselect_request();
                            };

                            if server_page_resp.contains_pointer() {
                                self.application_part_hovered = Some(Page::SERVER)
                            }

                            ui.add(
                                Label::new(RichText::new("Servers").size(12.))
                                    .selectable(false)
                                    .halign(egui::Align::Center),
                            );
                            server_page_resp
                        })
                        .inner
                    })
                    .inner;

                if !main_page_resp.contains_pointer() && !server_page_resp.contains_pointer() {
                    self.application_part_hovered = None;
                };
            });
    }

    /// Try slow action to perform. Once per `throttling.0` frames
    fn slow_autoupdate(&mut self, ctx: &Context) {
        if self.throttling.0 == self.throttling.1 {
            self.throttling.1 = 0;

            let mut is_changed = false;

            let current_size = ctx.used_size();
            if current_size != self.states.options.window_size {
                self.states.options.window_size = current_size;
                is_changed = true;
            }

            let current_position = ctx.viewport(|r| match r.input.raw.viewport().outer_rect {
                Some(pos) => Some(pos.min),
                None => None,
            });

            if current_position.is_some() {
                let current = current_position.unwrap();

                if self.states.options.window_position.is_none() {
                    self.states.options.window_position = Some(current);
                    is_changed = true;
                } else {
                    let old_position = self.states.options.window_position.unwrap();
                    if current != old_position {
                        self.states.options.window_position = Some(current);
                        is_changed = true;
                    }
                }
            }

            if is_changed {
                let settings = Settings::from_original(&self.states);
                let _ = settings.save(None);
            }
        } else {
            self.throttling.1 += 1;
        }
    }

    /// Process all key shortcats
    fn controls(&mut self, ctx: &Context) {
        // Save selectted item changes
        if ctx.input(|input| {
            input.key_pressed(Key::S) && (input.modifiers.ctrl || input.modifiers.command)
        }) {
            self.states.save_selected(None);
        }

        // Save all changes
        if ctx.input(|input| {
            input.key_pressed(Key::S)
                && (input.modifiers.shift && (input.modifiers.ctrl || input.modifiers.command))
        }) {
            self.states.save(None);
        }
    }
}
