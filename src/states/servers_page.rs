use crate::{
    settings::{servers::ServerTypeSettings, Settings},
    states::servers_page::{collection::ServerResponsesCollection, server::Server},
};

pub mod collection;
pub mod server;

#[derive(Clone, Debug)]
pub struct ServersPage {
    pub servers: Vec<ServerType>,
    pub response_collections: Vec<ServerResponsesCollection>,
}

impl From<&Settings> for ServersPage {
    fn from(value: &Settings) -> Self {
        Self {
            servers: value
                .servers_page
                .servers
                .iter()
                .map(|f| ServerType::from(f))
                .collect(),
            response_collections: value
                .servers_page
                .response_collections
                .iter()
                .map(|f| ServerResponsesCollection::from(f))
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ServerType {
    WS(Server),
    HTTP(Server),
}

impl From<&ServerTypeSettings> for ServerType {
    fn from(value: &ServerTypeSettings) -> Self {
        match value {
            ServerTypeSettings::WS(server_settings) => Self::WS(Server::from(server_settings)),
            ServerTypeSettings::HTTP(server_settings) => Self::HTTP(Server::from(server_settings)),
        }
    }
}
