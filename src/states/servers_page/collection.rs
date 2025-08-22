use crate::settings::servers::collection::ServerResponsesCollectionSettings;

#[derive(Clone, Debug)]
pub struct ServerResponsesCollection {
    pub id: String,
    /// original server data, before save
    pub original: ServerResponsesCollectionData,
    /// draft server data, currently alloweed for edit
    pub draft: ServerResponsesCollectionData,
}

impl From<&ServerResponsesCollectionSettings> for ServerResponsesCollection {
    fn from(value: &ServerResponsesCollectionSettings) -> Self {
        Self {
            id: value.id.clone(),
            draft: ServerResponsesCollectionData::from(value),
            original: ServerResponsesCollectionData::from(value),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ServerResponsesCollectionData {
    pub name: String,
    pub description: String,
}

impl From<&ServerResponsesCollectionSettings> for ServerResponsesCollectionData {
    fn from(value: &ServerResponsesCollectionSettings) -> Self {
        Self {
            name: value.name.clone(),
            description: value.description.clone(),
        }
    }
}
