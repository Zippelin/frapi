use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::states::servers_page::server::response_data::ServerResponseData;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerResponseDataSettings {
    pub name: String,
    pub fields: HashMap<String, Value>,
    pub collection_id: String,
}

impl From<&ServerResponseData> for ServerResponseDataSettings {
    fn from(value: &ServerResponseData) -> Self {
        Self {
            name: value.name.clone(),
            fields: value.fields.clone(),
            collection_id: value.collection_id.clone(),
        }
    }
}
