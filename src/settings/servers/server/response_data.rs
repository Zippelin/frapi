use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerResponseDataSettings {
    pub name: String,
    pub fields: HashMap<String, Value>,
    pub collection_id: String,
}
