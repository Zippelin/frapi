use std::collections::HashMap;

use serde_json::Value;

use crate::settings::servers::server::response_data::ServerResponseDataSettings;

#[derive(Clone, Debug)]
pub struct ServerResponseData {
    pub name: String,
    pub fields: HashMap<String, Value>,
    pub collection_id: String,
}

impl Default for ServerResponseData {
    fn default() -> Self {
        Self {
            name: "new response collection".into(),
            fields: Default::default(),
            collection_id: Default::default(),
        }
    }
}

impl From<&ServerResponseDataSettings> for ServerResponseData {
    fn from(value: &ServerResponseDataSettings) -> Self {
        Self {
            name: value.name.clone(),
            fields: value.fields.clone(),
            collection_id: value.collection_id.clone(),
        }
    }
}
