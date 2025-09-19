#[derive(Clone, Debug, PartialEq)]
pub enum SelectedServerType {
    WS,
    HTTP,
    None,
}

#[derive(Clone, Debug)]
pub struct SelectedServer {
    pub server_type: SelectedServerType,
    server_idx: Option<usize>,
}

impl SelectedServer {
    pub fn new() -> Self {
        Self {
            server_type: SelectedServerType::None,
            server_idx: None,
        }
    }

    pub fn is_selected(&self) -> bool {
        self.server_type != SelectedServerType::None
    }

    pub fn select_ws(&mut self, idx: usize) {
        self.server_idx = Some(idx);
        self.server_type = SelectedServerType::WS;
    }

    pub fn select_http(&mut self, idx: usize) {
        self.server_idx = Some(idx);
        self.server_type = SelectedServerType::HTTP;
    }

    pub fn unselect(&mut self) {
        self.server_idx = None;
        self.server_type = SelectedServerType::None;
    }

    pub fn is_ws(&self) -> bool {
        self.server_type == SelectedServerType::WS
    }

    pub fn is_http(&self) -> bool {
        self.server_type == SelectedServerType::HTTP
    }

    pub fn get_idx(&self) -> usize {
        self.server_idx.unwrap()
    }
}
