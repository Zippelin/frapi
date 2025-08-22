use crate::{
    settings::servers::server::ServerSettings,
    states::servers_page::server::endpoint::ServerEndpoint,
};

pub mod endpoint;
pub mod response;
pub mod response_data;
pub mod selector;

/// Structure for server workspace
#[derive(Clone, Debug)]
pub struct Server {
    /// original server data, before save
    pub original: ServerData,
    /// draft server data, currently alloweed for edit
    pub draft: ServerData,
}

impl From<&ServerSettings> for Server {
    fn from(value: &ServerSettings) -> Self {
        Self {
            original: ServerData::from(value),
            draft: ServerData::from(value),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ServerData {
    pub port: usize,
    pub base_uri: String,
    pub endpoints: Vec<ServerEndpoint>,
}

impl From<&ServerSettings> for ServerData {
    fn from(value: &ServerSettings) -> Self {
        Self {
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
