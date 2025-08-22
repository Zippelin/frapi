use serde_json::Value;

use crate::settings::servers::server::selector::ResponseSelectorSettings;

use crate::states::servers_page::server::response::ServerResponse;

#[derive(Clone, Debug)]
pub enum ResponseSelector {
    Header {
        key: String,
        value: Value,
        response: ServerResponse,
    },
    Body {
        key: String,
        value: Value,
        response: ServerResponse,
    },
}
impl Default for ResponseSelector {
    fn default() -> Self {
        Self::Header {
            key: "".into(),
            value: "".into(),
            response: ServerResponse::default(),
        }
    }
}

impl From<&ResponseSelectorSettings> for ResponseSelector {
    fn from(value: &ResponseSelectorSettings) -> Self {
        match value {
            ResponseSelectorSettings::Header {
                key,
                value,
                response,
            } => Self::Header {
                key: key.clone(),
                value: value.clone(),
                response: ServerResponse::from(response),
            },
            ResponseSelectorSettings::Body {
                key,
                value,
                response,
            } => Self::Body {
                key: key.clone(),
                value: value.clone(),
                response: ServerResponse::from(response),
            },
        }
    }
}
