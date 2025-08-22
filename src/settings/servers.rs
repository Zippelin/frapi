use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::{collection::ServerResponsesCollectionSettings, server::ServerSettings},
    states::servers_page::{ServerType, ServersPage},
};

pub mod collection;
pub mod server;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerPageSettings {
    pub servers: Vec<ServerTypeSettings>,
    pub response_collections: Vec<ServerResponsesCollectionSettings>,
}

impl From<&ServersPage> for ServerPageSettings {
    fn from(value: &ServersPage) -> Self {
        Self {
            servers: value
                .servers
                .iter()
                .map(|f| ServerTypeSettings::from(f))
                .collect(),
            response_collections: value
                .response_collections
                .iter()
                .map(|f| ServerResponsesCollectionSettings::from(f))
                .collect(),
        }
    }
}

impl ServerPageSettings {
    pub fn from_original(value: &ServersPage) -> Self {
        Self {
            servers: value
                .servers
                .iter()
                .map(|f| ServerTypeSettings::from_original(f))
                .collect(),
            response_collections: value
                .response_collections
                .iter()
                .map(|f| ServerResponsesCollectionSettings::from_original(f))
                .collect(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ServerTypeSettings {
    WS(ServerSettings),
    HTTP(ServerSettings),
}

impl Default for ServerTypeSettings {
    fn default() -> Self {
        Self::HTTP(ServerSettings::default())
    }
}

impl From<&ServerType> for ServerTypeSettings {
    fn from(value: &ServerType) -> Self {
        match value {
            ServerType::WS(server_settings) => Self::WS(ServerSettings::from(server_settings)),
            ServerType::HTTP(server_settings) => Self::HTTP(ServerSettings::from(server_settings)),
        }
    }
}

impl ServerTypeSettings {
    pub fn from_original(value: &ServerType) -> Self {
        match value {
            ServerType::WS(server_settings) => {
                Self::WS(ServerSettings::from_original(server_settings))
            }
            ServerType::HTTP(server_settings) => {
                Self::HTTP(ServerSettings::from_original(server_settings))
            }
        }
    }
}
