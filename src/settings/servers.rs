use serde::{Deserialize, Serialize};

use crate::settings::servers::server::{
    collection::ServerResponseDataCollectionSettings, ServerSettings,
};

pub mod server;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerPageSettings {
    pub servers: Vec<ServerTypeSettings>,
    pub response_collections: Vec<ServerResponseDataCollectionSettings>,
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
