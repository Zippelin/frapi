use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    settings::servers::server::response::ServerResponseSettings,
    states::servers_page::server::selector::ResponseSelector,
};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ResponseSelectorSettings {
    Header {
        key: String,
        value: Value,
        response_id: String,
    },
    Body {
        key: String,
        value: Value,
        response_id: String,
    },
}
impl Default for ResponseSelectorSettings {
    fn default() -> Self {
        Self::Header {
            key: "".into(),
            value: "".into(),
            response_id: "".into(),
        }
    }
}

impl From<&ResponseSelector> for ResponseSelectorSettings {
    fn from(value: &ResponseSelector) -> Self {
        match value {
            ResponseSelector::Header {
                key,
                value,
                response_id,
            } => Self::Header {
                key: key.clone(),
                value: value.clone(),
                response_id: response_id.clone(),
            },
            ResponseSelector::Body {
                key,
                value,
                response_id,
            } => Self::Body {
                key: key.clone(),
                value: value.clone(),
                response_id: response_id.clone(),
            },
        }
    }
}
