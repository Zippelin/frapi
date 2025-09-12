use serde::{Deserialize, Serialize};

use crate::states::servers_page::response_collection::ServerResponsesCollection;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerResponsesCollectionSettings {
    pub id: String,
    pub name: String,
    pub description: String,
}

impl From<&ServerResponsesCollection> for ServerResponsesCollectionSettings {
    fn from(value: &ServerResponsesCollection) -> Self {
        Self {
            id: value.id.clone(),
            name: value.draft.name.clone(),
            description: value.draft.description.clone(),
        }
    }
}

impl ServerResponsesCollectionSettings {
    pub fn from_original(value: &ServerResponsesCollection) -> Self {
        Self {
            id: value.id.clone(),
            name: value.original.name.clone(),
            description: value.original.description.clone(),
        }
    }
}
