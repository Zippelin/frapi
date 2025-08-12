use egui::Color32;

use crate::{
    settings::ui_settings::{UISettings, UITheme},
    states::Theme,
    ui::{
        colors::{Palete, ThemeColors},
        fonts::Fonts,
    },
};

/// Style states for Current applciation
/// Contain colors
#[derive(Debug, Clone)]
pub struct Style {
    pub theme: Theme,
    pub fonts: Fonts,
}

impl From<&UISettings> for Style {
    fn from(value: &UISettings) -> Self {
        let theme = match value.theme {
            UITheme::Light => Theme::Light(ThemeColors::light()),
            UITheme::Dark => Theme::Dark(ThemeColors::dark()),
        };
        Self {
            theme,
            fonts: Fonts::new(),
        }
    }
}

impl Style {
    pub fn to_dark_theme(&mut self) {
        self.theme = Theme::Dark(ThemeColors::dark())
    }

    pub fn to_light_theme(&mut self) {
        self.theme = Theme::Light(ThemeColors::light())
    }
    //

    pub fn menu_bar(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.menu_bar,
            Theme::Dark(theme_colors) => &theme_colors.menu_bar,
        }
    }
    pub fn bottom_panel(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.bottom_panel,
            Theme::Dark(theme_colors) => &theme_colors.bottom_panel,
        }
    }
    pub fn right_panel(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.right_panel,
            Theme::Dark(theme_colors) => &theme_colors.right_panel,
        }
    }

    pub fn details_panel(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.details_panel,
            Theme::Dark(theme_colors) => &theme_colors.details_panel,
        }
    }
    pub fn text_color(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.text_color,
            Theme::Dark(theme_colors) => &theme_colors.text_color,
        }
    }

    pub fn left_panel(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.left_panel,
            Theme::Dark(theme_colors) => &theme_colors.left_panel,
        }
    }
    pub fn right_panel_unfold(&self) -> &Palete {
        match &self.theme {
            Theme::Light(theme_colors) => &theme_colors.right_panel_unfold,
            Theme::Dark(theme_colors) => &theme_colors.right_panel_unfold,
        }
    }

    pub fn color_danger(&self) -> Color32 {
        match &self.theme {
            Theme::Light(theme_colors) => theme_colors.danger,
            Theme::Dark(theme_colors) => theme_colors.danger,
        }
    }

    pub fn color_success(&self) -> Color32 {
        match &self.theme {
            Theme::Light(theme_colors) => theme_colors.success,
            Theme::Dark(theme_colors) => theme_colors.success,
        }
    }

    pub fn color_warning(&self) -> Color32 {
        match &self.theme {
            Theme::Light(theme_colors) => theme_colors.warning,
            Theme::Dark(theme_colors) => theme_colors.warning,
        }
    }
    pub fn is_dark_theme(&self) -> bool {
        match self.theme {
            Theme::Light(_) => false,
            Theme::Dark(_) => true,
        }
    }
}
