use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::{
        collection::ServerResponsesCollectionSettings,
        server::{HttpServerSettings, WsServerSettings},
    },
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
        let mut servers = vec![];

        for http_server in &value.http_servers {
            servers.push(ServerTypeSettings::HTTP(HttpServerSettings::from(
                http_server,
            )));
        }

        for ws_server in &value.ws_servers {
            servers.push(ServerTypeSettings::WS(WsServerSettings::from(ws_server)));
        }

        Self {
            // servers: value
            //     .servers
            //     .iter()
            //     .map(|f| ServerTypeSettings::from(f))
            //     .collect(),
            servers,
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
        let mut servers = vec![];

        for http_server in &value.http_servers {
            servers.push(ServerTypeSettings::HTTP(HttpServerSettings::from_original(
                http_server,
            )));
        }

        for ws_server in &value.ws_servers {
            servers.push(ServerTypeSettings::WS(WsServerSettings::from_original(
                ws_server,
            )));
        }

        Self {
            // servers: value
            //     .servers
            //     .iter()
            //     .map(|f| ServerTypeSettings::from_original(f))
            //     .collect(),
            servers,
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
    WS(WsServerSettings),
    HTTP(HttpServerSettings),
}

impl Default for ServerTypeSettings {
    fn default() -> Self {
        Self::HTTP(HttpServerSettings::default())
    }
}

impl From<&ServerType> for ServerTypeSettings {
    fn from(value: &ServerType) -> Self {
        match value {
            ServerType::WS(server_settings) => Self::WS(WsServerSettings::from(server_settings)),
            ServerType::HTTP(server_settings) => {
                Self::HTTP(HttpServerSettings::from(server_settings))
            }
        }
    }
}

impl ServerTypeSettings {
    pub fn from_original(value: &ServerType) -> Self {
        match value {
            ServerType::WS(server_settings) => {
                Self::WS(WsServerSettings::from_original(server_settings))
            }
            ServerType::HTTP(server_settings) => {
                Self::HTTP(HttpServerSettings::from_original(server_settings))
            }
        }
    }
}
