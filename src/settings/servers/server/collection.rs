use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerResponseDataCollectionSettings {
    pub id: String,
    pub name: String,
    pub description: String,
}
