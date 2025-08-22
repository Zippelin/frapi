use serde::{Deserialize, Serialize};

use crate::settings::servers::server::endpoint::ServerEndpointSettings;

pub mod collection;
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
