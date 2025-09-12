use std::fmt::Debug;

use egui::{FontFamily, FontId, FontSelection, RichText};

#[derive(Debug, Clone)]
pub struct Fonts {}
// TODO: Add this fonts support across application
/// Fonts settings for application
impl Fonts {
    pub fn new() -> Self {
        Self {}
    }

    pub fn search_text_edit(&self) -> FontSelection {
        FontSelection::FontId(FontId {
            size: 16.,
            family: FontFamily::Proportional,
        })
    }

    pub fn textedit_collection_name(&self) -> FontSelection {
        FontSelection::FontId(FontId {
            size: 22.,
            family: FontFamily::Monospace,
        })
    }

    pub fn textedit_collection_desc(&self) -> FontSelection {
        FontSelection::FontId(FontId {
            size: 18.,
            family: FontFamily::Monospace,
        })
    }

    pub fn textedit_medium(&self) -> FontSelection {
        FontSelection::FontId(FontId {
            size: 14.,
            family: FontFamily::Monospace,
        })
    }

    pub fn textedit_small(&self) -> FontSelection {
        FontSelection::FontId(FontId {
            size: 12.,
            family: FontFamily::Monospace,
        })
    }

    pub fn menu_text(&self, text: &str) -> RichText {
        RichText::new(text).monospace().strong().size(14.)
    }

    pub fn label_text(&self, text: &str) -> RichText {
        RichText::new(text).monospace().strong().size(14.)
    }

    pub fn header1(&self) -> FontId {
        FontId::new(30.0, FontFamily::Monospace)
    }

    pub fn header2(&self) -> FontId {
        FontId::new(15.0, FontFamily::Monospace)
    }

    pub fn label_strong(&self) -> FontId {
        FontId {
            size: 12.,
            family: FontFamily::Monospace,
        }
    }

    pub fn label_weak(&self) -> FontId {
        FontId {
            size: 10.,
            family: FontFamily::Monospace,
        }
    }
}
