use egui::Color32;

#[derive(Debug, Clone)]
pub struct Palete {
    pub main: Color32,
    pub weak: Color32,
    pub strong: Color32,
    pub shadow: Color32,
}

impl Palete {
    pub fn default() -> Self {
        Self {
            main: Color32::from_hex("#ffffff").unwrap(),
            weak: Color32::from_hex("#ffffff").unwrap(),
            strong: Color32::from_hex("#ffffff").unwrap(),
            shadow: Color32::from_hex("#ffffff").unwrap(),
        }
    }

    pub fn main(mut self, main: &str) -> Self {
        self.main = Color32::from_hex(main).unwrap();
        self
    }

    pub fn weak(mut self, weak: &str) -> Self {
        self.weak = Color32::from_hex(weak).unwrap();
        self
    }
    pub fn strong(mut self, strong: &str) -> Self {
        self.strong = Color32::from_hex(strong).unwrap();
        self
    }
    pub fn shadow(mut self, shadow: &str) -> Self {
        self.shadow = Color32::from_hex(shadow).unwrap();
        self
    }
}

#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub menu_bar: Palete,
    pub left_panel: Palete,
    pub right_panel: Palete,
    pub text_color: Palete,
    pub details_panel: Palete,
    pub bottom_panel: Palete,
    pub right_panel_unfold: Palete,
}

// TODO: make more colors for various widgets
impl ThemeColors {
    pub fn dark() -> Self {
        Self {
            menu_bar: Palete::default()
                .main("#21282a")
                .strong("#181d1f")
                .weak("#1c2325")
                .shadow("#181d1f"),
            left_panel: Palete::default()
                .main("#1c2325")
                .strong("#181d1f")
                .weak("#2c3032")
                .shadow("#181d1f"),
            right_panel: Palete::default()
                .main("#1c2325")
                .strong("#181d1f")
                .weak("#2c3032")
                .shadow("#181d1f"),
            details_panel: Palete::default()
                .main("#181d1f")
                .strong("#0f1213ff")
                .weak("#21282a")
                .shadow("#181d1f"),
            bottom_panel: Palete::default()
                .main("#21282a")
                .strong("#181d1f")
                .weak("#1c2325")
                .shadow("#181d1f"),
            right_panel_unfold: Palete::default()
                .main("#21282a")
                .strong("#181d1f")
                .weak("#1c2325")
                .shadow("#181d1f"),
            text_color: Palete::default().weak("#595c5d"),
            success: Color32::from_hex("#386f62").unwrap(),
            warning: Color32::from_hex("#ccb851").unwrap(),
            danger: Color32::from_hex("#c63621").unwrap(),
        }
    }

    pub fn light() -> Self {
        Self {
            menu_bar: Palete::default()
                .main("#e8e8e8")
                .strong("#d1d1d1")
                .weak("#d1d1d1")
                .shadow("#d1d1d1"),
            bottom_panel: Palete::default()
                .main("#e8e8e8")
                .strong("#d1d1d1")
                .weak("#d1d1d1")
                .shadow("#d1d1d1"),
            right_panel_unfold: Palete::default()
                .main("#e8e8e8")
                .strong("#d1d1d1")
                .weak("#d1d1d1")
                .shadow("#d1d1d1"),
            right_panel: Palete::default()
                .main("#e8e8e8")
                .strong("#d1d1d1")
                .weak("#d1d1d1")
                .shadow("#d1d1d1"),
            left_panel: Palete::default().weak("#d1d1d1").shadow("#d1d1d1"),
            details_panel: Palete::default()
                .weak("#DDDDDD")
                .shadow("#DDDDDD")
                .strong("#CCCCCC"),

            text_color: Palete::default()
                .main("#000000")
                .strong("#21282a")
                .weak("#000000"),
            success: Color32::from_hex("#386f62").unwrap(),
            warning: Color32::from_hex("#ccb851").unwrap(),
            danger: Color32::from_hex("#c63621").unwrap(),
        }
    }
}
