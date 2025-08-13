/// Types of right panel
#[derive(Debug, Clone, PartialEq)]
pub enum RightPanelType {
    EVENTS,
}

/// State of right panel bassed on user interraction
#[derive(Debug, Clone)]
pub struct RightPanel {
    pub is_visible: bool,
    pub panel_type: RightPanelType,
}

impl Default for RightPanel {
    fn default() -> Self {
        Self {
            is_visible: false,
            panel_type: RightPanelType::EVENTS,
        }
    }
}

impl RightPanel {
    pub fn toggle(&mut self) {
        self.is_visible = !self.is_visible;
    }

    pub fn toggle_events(&mut self) {
        if self.panel_type == RightPanelType::EVENTS {
            self.is_visible = !self.is_visible;
        } else {
            self.panel_type = RightPanelType::EVENTS;
        }
    }

    pub fn is_events_panel(&self) -> bool {
        if !self.is_visible {
            return false;
        };

        match self.panel_type {
            RightPanelType::EVENTS => return true,
        };
    }
}
