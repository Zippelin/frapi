use crate::{
    settings::servers::server::{HttpServerSettings, WsServerSettings},
    states::servers_page::server::{endpoint::ServerEndpoint, selector::ResponseSelector},
};

pub mod endpoint;
pub mod response;
pub mod response_data;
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
}

impl From<&WsServerSettings> for WsServer {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            original: WsServerData::from(value),
            draft: WsServerData::from(value),
            is_hovered: false,
            is_working: false,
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
    pub response_selector: ResponseSelector,
}

impl From<&WsServerSettings> for WsServerData {
    fn from(value: &WsServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            port: value.port,
            base_uri: value.base_uri.clone(),
            response_selector: ResponseSelector::from(&value.response_selector),
        }
    }
}

#[derive(Clone, Debug)]
pub struct HttpServerData {
    pub name: String,
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpoint>,
}

impl From<&HttpServerSettings> for HttpServerData {
    fn from(value: &HttpServerSettings) -> Self {
        Self {
            name: value.name.clone(),
            port: value.port,
            base_uri: value.base_uri.clone(),
            endpoints: value
                .endpoints
                .iter()
                .map(|f| ServerEndpoint::from(f))
                .collect(),
        }
    }
}
