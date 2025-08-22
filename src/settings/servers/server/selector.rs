use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::settings::servers::server::response::ServerResponseSettings;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ResponseSelectorSettings {
    Header {
        key: String,
        value: Value,
        response: ServerResponseSettings,
    },
    Body {
        key: String,
        value: Value,
        response: ServerResponseSettings,
    },
}
impl Default for ResponseSelectorSettings {
    fn default() -> Self {
        Self::Header {
            key: "".into(),
            value: "".into(),
            response: ServerResponseSettings::default(),
        }
    }
}
