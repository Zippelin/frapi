use serde_json::Value;

use crate::settings::servers::server::selector::ResponseSelectorSettings;

#[derive(Clone, Debug)]
pub enum ResponseSelectorType {
    Header,
    Body,
}

#[derive(Clone, Debug)]
pub struct ResponseSelector {
    pub key: String,
    pub value: String,
    pub response_id: String,
    pub selector_type: ResponseSelectorType,
    pub is_folded: bool,
}

impl ResponseSelector {
    pub fn selector_type(&self) -> String {
        match self.selector_type {
            ResponseSelectorType::Header => "Header".into(),
            ResponseSelectorType::Body => "Body".into(),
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
            } => Self {
                key: key.clone(),
                value: match value.as_str() {
                    Some(val) => val.to_string(),
                    None => value.to_string(),
                },
                response_id: response_id.clone(),
                selector_type: ResponseSelectorType::Header,
                is_folded: true,
            },
            ResponseSelectorSettings::Body {
                key,
                value,
                response_id,
            } => Self {
                key: key.clone(),
                value: value.to_string(),
                response_id: response_id.clone(),
                selector_type: ResponseSelectorType::Body,
                is_folded: true,
            },
        }
    }
}
