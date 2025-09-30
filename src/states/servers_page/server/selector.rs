use std::fmt::Display;

use crate::settings::servers::server::selector::ResponseSelectorSettings;

#[derive(Clone, Debug, PartialEq)]
pub enum ResponseSelectorType {
    Header,
    Body,
    QueryString,
}

impl Display for ResponseSelectorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseSelectorType::Header => write!(f, "Header"),
            ResponseSelectorType::Body => write!(f, "Body"),
            ResponseSelectorType::QueryString => write!(f, "QueryString"),
        }
    }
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
            ResponseSelectorType::QueryString => "QueryString".into(),
        }
    }

    pub fn default() -> Self {
        Self {
            key: "".into(),
            value: "".into(),
            response_id: "".into(),
            selector_type: ResponseSelectorType::Body,
            is_folded: false,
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
                value: match value.as_str() {
                    Some(val) => val.to_string(),
                    None => value.to_string(),
                },
                response_id: response_id.clone(),
                selector_type: ResponseSelectorType::Body,
                is_folded: true,
            },
            ResponseSelectorSettings::QueryString {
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
                selector_type: ResponseSelectorType::Body,
                is_folded: true,
            },
        }
    }
}
