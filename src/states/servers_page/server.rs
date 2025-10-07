use std::collections::HashMap;

use crate::{
    executor::server::HttpServerExecutor,
    settings::servers::server::{HttpServerSettings, WsServerSettings},
    states::servers_page::server::{
        endpoint::ServerEndpoint, logs::ServerLogs, response::ServerResponse,
        selector::ResponseSelector,
    },
};

pub mod endpoint;
pub mod logs;
pub mod response;
pub mod selector;

/// Server types for generic comparisions when data passed in functions
#[derive(Clone, Debug, PartialEq)]
pub enum ServerType {
    WS,
    HTTP,
}

/// Type of visible bottom panels for server page

/// Structure for ws server workspace
#[derive(Clone, Debug)]
pub struct WsServer {
    /// original server data, before save
    pub original: WsServerData,
    /// draft server data, currently alloweed for edit
    pub draft: WsServerData,
    /// mark if hovered by mouse
    pub is_hovered: bool,
    /// mark if currently working
    pub is_working: bool,
    // mark if entity was changed somehow
    pub is_changed: bool,
    pub logs: ServerLogs,
    pub executor: HttpServerExecutor,
}

impl From<&WsServerSettings> for WsServer {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            original: WsServerData::from(value),
            draft: WsServerData::from(value),
            is_hovered: false,
            is_changed: false,
            is_working: false,
            logs: ServerLogs::new(),
            executor: HttpServerExecutor::new(),
        }
    }
}

impl WsServer {
    pub fn default() -> Self {
        Self {
            original: WsServerData::default(),
            draft: WsServerData::default(),
            is_hovered: false,
            is_working: false,
            is_changed: false,
            logs: ServerLogs::new(),
            executor: HttpServerExecutor::new(),
        }
    }

    pub fn server_type(&self) -> String {
        "ws".into()
    }

    pub fn is_filtered(&self, filter: &String) -> bool {
        if self
            .draft
            .name
            .to_lowercase()
            .contains(&filter.to_lowercase())
            || self
                .draft
                .port
                .to_string()
                .to_lowercase()
                .contains(&filter.to_lowercase())
        {
            return true;
        }
        false
    }

    /// Drop change mark and transfer Draft to Original Data.
    /// Will check if changes accured and save realy need to be.
    /// For Save purpose.
    pub fn on_save(&mut self) {
        if self.is_changed {
            self.is_changed = false;
            self.original.copy_from_other(&self.draft);
        }
    }

    pub fn cancel_changes(&mut self) {
        self.draft.copy_from_other(&self.original);
        self.is_changed = false
    }

    pub fn add_default_response_selector(&mut self) {
        self.draft
            .response_selectors
            .push(ResponseSelector::default());
    }
}

/// Structure for http server workspace
#[derive(Clone, Debug)]
pub struct HttpServer {
    /// original server data, before save
    pub original: HttpServerData,
    /// draft server data, currently alloweed for edit
    pub draft: HttpServerData,
    /// mark if hovered by mouse
    pub is_hovered: bool,
    /// mark if currently working
    pub is_working: bool,
    // mark if entity was changed somehow
    pub is_changed: bool,
    pub logs: ServerLogs,
    pub executor: HttpServerExecutor,
}

impl From<&HttpServerSettings> for HttpServer {
    fn from(value: &HttpServerSettings) -> Self {
        Self {
            original: HttpServerData::from(value),
            draft: HttpServerData::from(value),
            is_hovered: false,
            is_working: false,
            is_changed: false,
            logs: ServerLogs::new(),
            executor: HttpServerExecutor::new(),
        }
    }
}

impl HttpServer {
    pub fn default() -> Self {
        Self {
            original: HttpServerData::default(),
            draft: HttpServerData::default(),
            is_hovered: false,
            is_working: false,
            is_changed: false,
            logs: ServerLogs::new(),
            executor: HttpServerExecutor::new(),
        }
    }

    pub fn is_filtered(&self, filter: &String) -> bool {
        self.draft
            .name
            .to_lowercase()
            .contains(&filter.to_lowercase())
            || self
                .draft
                .port
                .to_string()
                .to_lowercase()
                .contains(&filter.to_lowercase())
    }

    pub fn server_type(&self) -> String {
        "http".into()
    }

    /// Drop change mark and transfer Draft to Original Data.
    /// Will check if changes accured and save realy need to be.
    /// For Save purpose.
    pub fn on_save(&mut self) {
        if self.is_changed {
            self.is_changed = false;
            self.original.copy_from_other(&self.draft);
        }
    }

    pub fn cancel_changes(&mut self) {
        self.draft.copy_from_other(&self.original);
        self.is_changed = false
    }

    pub fn add_default_endpoint(&mut self) {
        self.draft.endpoints.push(ServerEndpoint::default());
    }
}

#[derive(Clone, Debug)]
pub struct WsServerData {
    pub name: String,
    pub address: String,
    pub port: String,
    pub base_uri: String,
    pub response_selectors: Vec<ResponseSelector>,
    pub responses: HashMap<String, ServerResponse>,
}

impl WsServerData {
    pub fn default() -> Self {
        Self {
            name: "new ws server".into(),
            address: "127.0.0.1".into(),
            port: "443".into(),
            base_uri: "".into(),
            response_selectors: vec![],
            responses: HashMap::new(),
        }
    }

    /// Copy from other Self.
    /// Usualy used on Save.
    pub fn copy_from_other(&mut self, other_request: &Self) {
        self.name = other_request.name.clone();
        self.address = other_request.address.clone();
        self.port = other_request.port.clone();
        self.base_uri = other_request.base_uri.clone();
        self.response_selectors = other_request
            .response_selectors
            .iter()
            .map(|f| f.clone())
            .collect();

        self.responses = other_request
            .responses
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
    }
}

impl From<&WsServerSettings> for WsServerData {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            address: value.address.clone(),
            port: value.port.to_string(),
            base_uri: value.base_uri.clone(),
            response_selectors: value
                .response_selectors
                .iter()
                .map(|f| ResponseSelector::from(f))
                .collect(),
            responses: value
                .responses
                .iter()
                .map(|f| (f.id(), ServerResponse::from(f)))
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct HttpServerData {
    pub name: String,
    pub address: String,
    pub port: String,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpoint>,
    pub responses: HashMap<String, ServerResponse>,
}

impl HttpServerData {
    pub fn default() -> Self {
        Self {
            name: "new http server".into(),
            address: "127.0.0.1".into(),
            port: "443".into(),
            base_uri: "".into(),
            endpoints: vec![],
            responses: HashMap::new(),
        }
    }

    /// Copy from other Self.
    /// Usualy used on Save.
    pub fn copy_from_other(&mut self, other_request: &Self) {
        self.name = other_request.name.clone();
        self.address = other_request.address.clone();
        self.port = other_request.port.clone();
        self.base_uri = other_request.base_uri.clone();
        self.endpoints = other_request.endpoints.iter().map(|f| f.clone()).collect();

        self.responses = other_request
            .responses
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
    }
}

impl From<&HttpServerSettings> for HttpServerData {
    fn from(value: &HttpServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            address: value.address.clone(),
            port: value.port.to_string(),
            responses: value
                .responses
                .iter()
                .map(|f| (f.id(), ServerResponse::from(f)))
                .collect(),
            base_uri: value.base_uri.clone(),
            endpoints: value
                .endpoints
                .iter()
                .map(|f| ServerEndpoint::from(f))
                .collect(),
        }
    }
}
