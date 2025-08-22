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

impl From<&ResponseSelector> for ResponseSelectorSettings {
    fn from(value: &ResponseSelector) -> Self {
        match value {
            ResponseSelector::Header {
                key,
                value,
                response,
            } => Self::Header {
                key: key.clone(),
                value: value.clone(),
                response: ServerResponseSettings::from(response),
            },
            ResponseSelector::Body {
                key,
                value,
                response,
            } => Self::Body {
                key: key.clone(),
                value: value.clone(),
                response: ServerResponseSettings::from(response),
            },
        }
    }
}
