use serde_json::Value;

use crate::settings::servers::server::selector::ResponseSelectorSettings;

use crate::states::servers_page::server::response::ServerResponse;

#[derive(Clone, Debug)]
pub enum ResponseSelector {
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
impl Default for ResponseSelector {
    fn default() -> Self {
        Self::Header {
            key: "".into(),
            value: "".into(),
            response_id: "".into(),
        }
    }
}

impl From<&ResponseSelectorSettings> for ResponseSelector {
    fn from(value: &ResponseSelectorSettings) -> Self {
        match value {
            ResponseSelectorSettings::Header {
                key,
                value,
                response_id,
            } => Self::Header {
                key: key.clone(),
                value: value.clone(),
                response_id: response_id.clone(),
            },
            ResponseSelectorSettings::Body {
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
