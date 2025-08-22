use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::server::endpoint::ServerEndpointSettings,
    states::servers_page::server::Server,
};

pub mod endpoint;
pub mod response;
pub mod response_data;
pub mod selector;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct ServerSettings {
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpointSettings>,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            port: 443,
            base_uri: "api".into(),
            endpoints: vec![],
        }
    }
}

impl From<&Server> for ServerSettings {
    fn from(value: &Server) -> Self {
        Self {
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

impl ServerSettings {
    pub fn from_original(value: &Server) -> Self {
        Self {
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
