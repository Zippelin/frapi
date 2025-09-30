use std::{path::PathBuf, process::exit, sync::Arc};

use egui::{
    containers::menu::MenuButton, style::Selection, vec2, Align, Button, Color32, Context,
    CornerRadius, Frame, Key, Label, Layout, Margin, MenuBar, Pos2, RichText, Sense, Stroke,
    TextEdit, TopBottomPanel, Ui, Visuals, WidgetText, Window,
};
use rfd::FileDialog;

use crate::states::{Page, States};

pub struct MainMenu {
    export_folder_path: Option<PathBuf>,
    import_file_path: Option<PathBuf>,
    modal_about_is_visilbe: bool,
}

impl MainMenu {
    pub fn new() -> Self {
        Self {
            export_folder_path: None,
            import_file_path: None,
            modal_about_is_visilbe: false,
        }
    }

    // Settings Styles
    fn style(&self, ui: &mut Ui, states: &States) {
        // Settings Hover colors of Root menu buttons
        ui.style_mut().visuals.widgets.hovered.weak_bg_fill = states.style.menu_bar().weak;

        // Setting color on mouse down
        ui.style_mut().visuals.widgets.active.weak_bg_fill = states.style.menu_bar().strong;

        // Settings Opened menu color
        ui.style_mut().visuals.widgets.open.weak_bg_fill = states.style.menu_bar().weak;

        // Padding for buttons
        ui.style_mut().spacing.button_padding = vec2(10., 10.);

        // Settings Selected bg color
        let mut selection = Selection::default();
        selection.bg_fill = states.style.menu_bar().strong;

        // Adding Frame Color
        ui.ctx().set_visuals(Visuals {
            menu_corner_radius: CornerRadius::ZERO,
            window_fill: states.style.menu_bar().main,
            selection,
            ..ui.visuals().clone()
        });
    }

    fn panel_shadow(&self, ctx: &Context, states: &mut States) {
        TopBottomPanel::top("top-panle-shadow")
            .exact_height(5.)
            .show_separator_line(true)
            .frame(Frame::new().fill(states.style.menu_bar().shadow))
            .show(ctx, |_| {});
    }

    pub fn update(&mut self, ctx: &Context, states: &mut States) {
        TopBottomPanel::top("main_menubar")
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(states.style.menu_bar().main)
                    .inner_margin(Margin::same(2)),
            )
            .show(ctx, |ui| {
                MenuBar::new().ui(ui, |ui| {
                    self.style(ui, states);

                    ui.menu_button(
                        states
                            .style
                            .fonts
                            .menu_text("File")
                            .color(states.style.text_color().main),
                        |ui| {
                            self.style(ui, states);

                            if ui
                                .button(
                                    states
                                        .style
                                        .fonts
                                        .menu_text("Save All               Ctrl+Shift+S")
                                        .color(states.style.text_color().main),
                                )
                                .clicked()
                            {
                                states.save(None);
                            };

                            if ui
                                .button(
                                    states
                                        .style
                                        .fonts
                                        .menu_text("Save Selected          Ctrl+S")
                                        .color(states.style.text_color().main),
                                )
                                .clicked()
                            {
                                states.save_selected(None);
                            };

                            ui.menu_button(
                                states
                                    .style
                                    .fonts
                                    .menu_text("Export / Import")
                                    .color(states.style.text_color().main),
                                |ui| {
                                    self.style(ui, states);

                                    if ui
                                        .button(
                                            states
                                                .style
                                                .fonts
                                                .menu_text("Export Settings To...")
                                                .color(states.style.text_color().main),
                                        )
                                        .clicked()
                                    {
                                        self.folders_picker();
                                    };

                                    if ui
                                        .button(
                                            states
                                                .style
                                                .fonts
                                                .menu_text("Import Settings From...")
                                                .color(states.style.text_color().main),
                                        )
                                        .clicked()
                                    {
                                        self.file_picker();
                                    };
                                },
                            );

                            if self.export_folder_path.is_some() {
                                states.save(self.export_folder_path.take());
                            };

                            if self.import_file_path.is_some() {
                                states.load(self.import_file_path.take());
                            };

                            ui.separator();

                            if ui
                                .button(
                                    states
                                        .style
                                        .fonts
                                        .menu_text("Exit             ")
                                        .color(states.style.text_color().main),
                                )
                                .clicked()
                            {
                                exit(0)
                            };
                        },
                    );

                    ui.menu_button(
                        states
                            .style
                            .fonts
                            .menu_text("Options")
                            .color(states.style.text_color().main),
                        |ui| {
                            self.style(ui, states);

                            ui.menu_button(
                                states
                                    .style
                                    .fonts
                                    .menu_text("Settings")
                                    .color(states.style.text_color().main),
                                |ui| {
                                    self.style(ui, states);

                                    ui.menu_button(
                                        states
                                            .style
                                            .fonts
                                            .menu_text("Theme")
                                            .color(states.style.text_color().main),
                                        |ui| {
                                            self.style(ui, states);

                                            if ui
                                                .add(
                                                    Button::new(
                                                        states
                                                            .style
                                                            .fonts
                                                            .menu_text("Light")
                                                            .color(states.style.text_color().main),
                                                    )
                                                    .selected(!states.style.is_dark_theme()),
                                                )
                                                .clicked()
                                            {
                                                states.style.to_light_theme();
                                                states.save_theme(None);
                                            };
                                            if ui
                                                .add(
                                                    Button::new(
                                                        states
                                                            .style
                                                            .fonts
                                                            .menu_text("Dark")
                                                            .color(states.style.text_color().main),
                                                    )
                                                    .selected(states.style.is_dark_theme()),
                                                )
                                                .clicked()
                                            {
                                                states.style.to_dark_theme();
                                                states.save_theme(None);
                                            };
                                        },
                                    );
                                },
                            );
                        },
                    );

                    ui.menu_button(
                        states
                            .style
                            .fonts
                            .menu_text("About")
                            .color(states.style.text_color().main),
                        |ui| {
                            self.style(ui, states);

                            if ui
                                .button(
                                    states
                                        .style
                                        .fonts
                                        .menu_text("About Frapi   ")
                                        .color(states.style.text_color().main),
                                )
                                .clicked()
                            {
                                self.modal_about_is_visilbe = true;
                            }
                        },
                    );

                    let space = if states.main_page.selected_entity.is_selected()
                        || states.servers_page.selected_server.is_selected()
                    {
                        ui.available_width() - 500.
                    } else {
                        ui.available_width() - 330.
                    };

                    ui.add_space(space);

                    self.update_search_and_new(ctx, ui, states);

                    self.update_cancel_save(ui, states);
                });
            });

        self.panel_shadow(ctx, states);
        self.about_window(ctx, states);
    }

    fn folders_picker(&mut self) {
        let folder = FileDialog::new()
            .set_directory("./")
            .set_file_name("settings.json")
            .add_filter("json", &["json"])
            .save_file();
        self.export_folder_path = folder;
    }

    fn file_picker(&mut self) {
        let file = FileDialog::new()
            .set_directory("./")
            .set_file_name("settings.json")
            .add_filter("json", &["json"])
            .pick_file();
        self.import_file_path = file;
    }

    fn about_window(&mut self, ctx: &Context, states: &mut States) {
        let window_size = vec2(300., 250.);

        Window::new("About Frapi")
            .collapsible(false)
            .resizable(true)
            // Position is relative to main window inner coords
            .fixed_pos(Pos2::new(
                ctx.screen_rect().center().x - window_size.x / 2.,
                ctx.screen_rect().center().y - window_size.y / 2.,
            ))
            .fixed_size(window_size)
            .open(&mut self.modal_about_is_visilbe)
            .show(ctx, |ui| {
                Frame::default()
                    .fill(states.style.details_panel().weak)
                    .inner_margin(Margin::same(10))
                    .corner_radius(CornerRadius::same(5))
                    .show(ui, |ui| {
                        // Hack for Window, since it wont react on fixed_size
                        ui.set_width(ui.available_width());
                        ui.set_height(ui.available_height());

                        ui.add(
                            Label::new(WidgetText::RichText(Arc::new(
                                RichText::new("About Frapi - Free API")
                                    .size(15.)
                                    .monospace(),
                            )))
                            .selectable(false),
                        );

                        ui.add_space(10.);
                        ui.add(Label::new(format!("Ver: {}",env!("CARGO_PKG_VERSION"))).selectable(false));
                        ui.add_space(10.);
                        ui.add(
                            Label::new(
                                "This is free and light HTTP\\WS requests tracker and tester. Easy to use and easy to copy between desktops.",
                            )
                            .selectable(false),
                        );
                        ui.add(
                            Label::new("Application based on Rust lang, powered by Egui.").selectable(false),
                        );
                        ui.add_space(10.);
                        ui.add(Label::new("License: MiT").selectable(false));
                        ui.add(Label::new("GitHub: https://github.com/Zippelin/frapi").selectable(true));
                        ui.add_space(10.);
                        ui.add(Label::new("@2025 Frapi Team").selectable(false));
                    })
            });
    }

    fn update_cancel_save(&self, ui: &mut Ui, states: &mut States) {
        if states.current_page == Page::MAIN && !states.main_page.selected_entity.is_selected() {
            return;
        }

        if states.current_page == Page::SERVER && !states.servers_page.selected_server.is_selected()
        {
            return;
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(30.);

            let entity_is_changed = if states.current_page == Page::MAIN {
                states.main_page.entity_is_changed()
            } else {
                states.servers_page.server_is_changed()
            };

            ui.style_mut().spacing.button_padding = vec2(10., 10.);
            if ui
                .add(
                    Button::new(WidgetText::RichText(Arc::new(
                        RichText::new("cancel")
                            .color(if entity_is_changed {
                                Color32::WHITE
                            } else {
                                states.style.text_color().weak
                            })
                            .size(13.)
                            .monospace(),
                    )))
                    .sense(if entity_is_changed {
                        Sense::click()
                    } else {
                        Sense::empty()
                    })
                    .fill(if entity_is_changed {
                        states.style.color_danger()
                    } else {
                        states.style.menu_bar().weak
                    }),
                )
                .clicked()
            {
                if states.current_page == Page::MAIN {
                    states.main_page.cancel_changes_of_selected_entity();
                } else {
                    states.servers_page.cancel_changes_of_selected_server();
                }
            };
            if ui
                .add(
                    Button::new(WidgetText::RichText(Arc::new(
                        RichText::new("save")
                            .color(if entity_is_changed {
                                Color32::WHITE
                            } else {
                                states.style.text_color().weak
                            })
                            .monospace()
                            .size(13.),
                    )))
                    .sense(if entity_is_changed {
                        Sense::click()
                    } else {
                        Sense::empty()
                    })
                    .fill(if entity_is_changed {
                        states.style.color_success()
                    } else {
                        states.style.menu_bar().weak
                    }),
                )
                .clicked()
            {
                states.save_selected(None);
            };
        });
    }

    /// Draw Search and New Panel
    fn update_search_and_new(&self, ctx: &Context, ui: &mut Ui, states: &mut States) {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            // Color of textedit
            ui.style_mut().visuals.extreme_bg_color = states.style.menu_bar().main;
            ui.style_mut().visuals.window_corner_radius = CornerRadius::ZERO;

            let mut new_btn_menu = MenuButton::new("New");
            new_btn_menu.button = new_btn_menu
                .button
                .fill(states.style.menu_bar().weak)
                .corner_radius(CornerRadius::ZERO);

            new_btn_menu.ui(ui, |ui| {
                self.style(ui, states);

                // New items for Requests and Collections
                if states.current_page == Page::MAIN {
                    if ui
                        .button(
                            states
                                .style
                                .fonts
                                .menu_text("Request")
                                .color(states.style.text_color().main),
                        )
                        .clicked()
                    {
                        let (collection_idx, request_idx) = states.main_page.new_request();
                        if let Some(c_idx) = collection_idx {
                            states.main_page.set_collection_fold_state(c_idx, false);
                        };
                        states
                            .main_page
                            .selected_entity
                            .select_request(collection_idx, request_idx);
                        states.main_page.drop_filter();
                        states.save_original(None);
                    };

                    if ui
                        .button(
                            states
                                .style
                                .fonts
                                .menu_text("Collection")
                                .color(states.style.text_color().main),
                        )
                        .clicked()
                    {
                        let new_collection_idx = states.main_page.new_collection();
                        states
                            .main_page
                            .selected_entity
                            .select_collection(new_collection_idx);
                        states.main_page.drop_filter();
                        states.save_original(None);
                    };
                }
                // New items for Servers
                else {
                    if ui
                        .button(
                            states
                                .style
                                .fonts
                                .menu_text("HTTP Server ")
                                .color(states.style.text_color().main),
                        )
                        .clicked()
                    {
                        states.servers_page.new_http_server();
                        states.servers_page.drop_filter();
                        states.save_original(None);
                    };

                    if ui
                        .button(
                            states
                                .style
                                .fonts
                                .menu_text("WS Server")
                                .color(states.style.text_color().main),
                        )
                        .clicked()
                    {
                        states.servers_page.new_ws_server();
                        states.servers_page.drop_filter();
                        states.save_original(None);
                    };

                    if states.servers_page.selected_server.is_selected() {
                        if ui
                            .button(
                                states
                                    .style
                                    .fonts
                                    .menu_text("Response")
                                    .color(states.style.text_color().main),
                            )
                            .clicked()
                        {
                            states.servers_page.new_server_response();
                            states.servers_page.drop_filter();
                        };
                    }

                    if states.servers_page.selected_server.is_selected()
                        && states.servers_page.selected_server.is_http()
                    {
                        if ui
                            .button(
                                states
                                    .style
                                    .fonts
                                    .menu_text("Endpoint")
                                    .color(states.style.text_color().main),
                            )
                            .clicked()
                        {
                            states.servers_page.new_http_server_endpoint();
                            states.servers_page.drop_filter();
                        };
                    }

                    if states.servers_page.selected_server.is_selected()
                        && states.servers_page.selected_server.is_ws()
                    {
                        if ui
                            .button(
                                states
                                    .style
                                    .fonts
                                    .menu_text("Selector")
                                    .color(states.style.text_color().main),
                            )
                            .clicked()
                        {
                            states.servers_page.new_ws_server_selector();
                            states.servers_page.drop_filter();
                        };
                    }
                }
            });

            ui.add_space(5.);

            ui.style_mut().spacing.item_spacing = vec2(0., 0.);

            self.style(ui, states);

            let filer_text_by_page = if states.current_page == Page::MAIN {
                &mut states.main_page.filter_text
            } else {
                &mut states.servers_page.filter_text
            };

            let filter_textedit = TextEdit::singleline(filer_text_by_page)
                .desired_width(200.)
                .char_limit(50)
                .hint_text(RichText::new("search").color(states.style.text_color().weak))
                .text_color(states.style.text_color().main)
                .font(states.style.fonts.search_text_edit())
                .min_size(vec2(200., 27.))
                .vertical_align(Align::Center)
                .frame(false);

            let filter_textedit_response = Frame::new()
                .fill(states.style.menu_bar().weak)
                .inner_margin(3)
                .show(ui, |ui| ui.add(filter_textedit))
                .inner;
            if filter_textedit_response.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                if states.current_page == Page::MAIN {
                    states.main_page.apply_filter();
                } else {
                    states.servers_page.apply_filter();
                };
            };

            if ui
                .add(
                    Button::new(
                        RichText::new("X")
                            .color(states.style.text_color().main)
                            .size(14.),
                    )
                    .corner_radius(CornerRadius::ZERO)
                    .fill(states.style.menu_bar().weak)
                    .stroke(Stroke::NONE),
                )
                .clicked()
            {
                if states.current_page == Page::MAIN {
                    states.main_page.drop_filter();
                } else {
                    states.servers_page.drop_filter();
                };
            }
        });
    }
}
