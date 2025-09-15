use std::collections::HashMap;

use crate::{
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
    pub logs: ServerLogs,
}

impl From<&WsServerSettings> for WsServer {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            original: WsServerData::from(value),
            draft: WsServerData::from(value),
            is_hovered: false,
            is_working: false,
            logs: ServerLogs::new(),
        }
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
}

impl From<&HttpServerSettings> for HttpServer {
    fn from(value: &HttpServerSettings) -> Self {
        Self {
            original: HttpServerData::from(value),
            draft: HttpServerData::from(value),
            is_hovered: false,
            is_working: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WsServerData {
    pub name: String,
    pub port: usize,
    pub base_uri: String,
    pub response_selectors: Vec<ResponseSelector>,
    pub responses: HashMap<String, ServerResponse>,
}

impl From<&WsServerSettings> for WsServerData {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            port: value.port,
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
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpoint>,
    pub responses: HashMap<String, ServerResponse>,
}

impl From<&HttpServerSettings> for HttpServerData {
    fn from(value: &HttpServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            port: value.port,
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
