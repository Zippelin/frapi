use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::server::{
        endpoint::ServerEndpointSettings, selector::ResponseSelectorSettings,
    },
    states::servers_page::server::{HttpServer, WsServer},
};

pub mod endpoint;
pub mod response;
pub mod response_data;
pub mod selector;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct WsServerSettings {
    pub name: String,
    pub port: usize,
    pub base_uri: String,
    pub response_selector: ResponseSelectorSettings,
}

impl From<&WsServer> for WsServerSettings {
    fn from(value: &WsServer) -> Self {
        Self {
            name: value.draft.name.clone(),
            port: value.draft.port,
            base_uri: value.draft.base_uri.clone(),
            response_selector: ResponseSelectorSettings::from(&value.draft.response_selector),
        }
    }
}

impl WsServerSettings {
    pub fn from_original(value: &WsServer) -> Self {
        Self {
            name: value.original.name.clone(),
            port: value.original.port,
            base_uri: value.original.base_uri.clone(),
            response_selector: ResponseSelectorSettings::from(&value.original.response_selector),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct HttpServerSettings {
    pub name: String,
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpointSettings>,
}

impl Default for HttpServerSettings {
    fn default() -> Self {
        Self {
            name: "new server".into(),
            port: 443,
            base_uri: "api".into(),
            endpoints: vec![],
        }
    }
}

impl From<&HttpServer> for HttpServerSettings {
    fn from(value: &HttpServer) -> Self {
        Self {
            name: value.draft.name.clone(),
            port: value.draft.port,
            base_uri: value.draft.base_uri.clone(),
            endpoints: value
                .draft
                .endpoints
                .iter()
                .map(|f| ServerEndpointSettings::from(f))
                .collect(),
        }
    }
}

impl HttpServerSettings {
    pub fn from_original(value: &HttpServer) -> Self {
        Self {
            name: value.original.name.clone(),
            port: value.original.port,
            base_uri: value.original.base_uri.clone(),
            endpoints: value
                .original
                .endpoints
                .iter()
                .map(|f| ServerEndpointSettings::from(f))
                .collect(),
        }
    }
}
