use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::server::{
        endpoint::ServerEndpointSettings, response::ServerResponseSettings,
        selector::ResponseSelectorSettings,
    },
    states::servers_page::server::{HttpServer, WsServer},
};

pub mod endpoint;
pub mod response;
pub mod selector;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct WsServerSettings {
    pub name: String,
    pub address: String,
    pub port: usize,
    pub base_uri: String,
    pub response_selectors: Vec<ResponseSelectorSettings>,
    pub responses: Vec<ServerResponseSettings>,
}

impl From<&WsServer> for WsServerSettings {
    fn from(value: &WsServer) -> Self {
        let port = value.draft.port.parse::<usize>().unwrap_or(8080);
        Self {
            name: value.draft.name.clone(),
            address: value.draft.address.clone(),
            port,
            base_uri: value.draft.base_uri.clone(),
            response_selectors: value
                .draft
                .response_selectors
                .iter()
                .map(|f| ResponseSelectorSettings::from(f))
                .collect(),
            responses: value
                .draft
                .responses
                .iter()
                .map(|(_, settings)| ServerResponseSettings::from(settings))
                .collect(),
        }
    }
}

impl WsServerSettings {
    pub fn from_original(value: &WsServer) -> Self {
        let port = value.original.port.parse::<usize>().unwrap_or(8080);
        Self {
            name: value.original.name.clone(),
            address: value.original.address.clone(),
            port,
            base_uri: value.original.base_uri.clone(),
            response_selectors: value
                .original
                .response_selectors
                .iter()
                .map(|f| ResponseSelectorSettings::from(f))
                .collect(),
            responses: value
                .original
                .responses
                .iter()
                .map(|(_, settings)| ServerResponseSettings::from(settings))
                .collect(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct HttpServerSettings {
    pub name: String,
    pub address: String,
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpointSettings>,
    pub responses: Vec<ServerResponseSettings>,
}

impl Default for HttpServerSettings {
    fn default() -> Self {
        Self {
            name: "new server".into(),
            address: "127.0.0.1".into(),
            port: 443,
            base_uri: "api".into(),
            endpoints: vec![],
            responses: vec![],
        }
    }
}

impl From<&HttpServer> for HttpServerSettings {
    fn from(value: &HttpServer) -> Self {
        let port = value.draft.port.parse::<usize>().unwrap_or(8080);
        Self {
            name: value.draft.name.clone(),
            address: value.draft.address.clone(),
            port,
            base_uri: value.draft.base_uri.clone(),
            endpoints: value
                .draft
                .endpoints
                .iter()
                .map(|f| ServerEndpointSettings::from(f))
                .collect(),
            responses: value
                .draft
                .responses
                .iter()
                .map(|(_, settings)| ServerResponseSettings::from(settings))
                .collect(),
        }
    }
}

impl HttpServerSettings {
    pub fn from_original(value: &HttpServer) -> Self {
        let port = value.original.port.parse::<usize>().unwrap_or(8080);
        Self {
            name: value.original.name.clone(),
            address: value.original.address.clone(),
            port,
            base_uri: value.original.base_uri.clone(),
            endpoints: value
                .original
                .endpoints
                .iter()
                .map(|f| ServerEndpointSettings::from(f))
                .collect(),
            responses: value
                .original
                .responses
                .iter()
                .map(|(_, settings)| ServerResponseSettings::from(settings))
                .collect(),
        }
    }
}
