use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::states::servers_page::server::selector::{ResponseSelector, ResponseSelectorType};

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
    QueryString {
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
        match value.selector_type {
            ResponseSelectorType::Header => Self::Header {
                key: value.key.clone(),
                value: Value::from(value.value.clone()),
                response_id: value.response_id.clone(),
            },
            ResponseSelectorType::Body => Self::Body {
                key: value.key.clone(),
                value: Value::from(value.value.clone()),
                response_id: value.response_id.clone(),
            },
            ResponseSelectorType::QueryString => Self::Body {
                key: value.key.clone(),
                value: Value::from(value.value.clone()),
                response_id: value.response_id.clone(),
            },
        }
    }
}
