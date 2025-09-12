use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::states::servers_page::server::response::ServerResponse;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ServerResponseSettings {
    Info {
        id: String,
        code: usize,
        name: String,
        fields: HashMap<String, Value>,
    },
    Success {
        id: String,
        code: usize,
        name: String,
        fields: HashMap<String, Value>,
    },
    Redirection {
        id: String,
        code: usize,
        name: String,
        fields: HashMap<String, Value>,
    },
    ClientError {
        id: String,
        code: usize,
        name: String,
        fields: HashMap<String, Value>,
    },
    ServerError {
        id: String,
        code: usize,
        name: String,
        fields: HashMap<String, Value>,
    },
}

impl ServerResponseSettings {
    pub fn id(&self) -> String {
        match self {
            ServerResponseSettings::Info {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponseSettings::Success {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponseSettings::Redirection {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponseSettings::ClientError {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponseSettings::ServerError {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
        }
    }
}

impl Default for ServerResponseSettings {
    fn default() -> Self {
        Self::Success {
            id: uuid::Uuid::new_v4().to_string(),
            code: 200,
            name: "".into(),
            fields: HashMap::new(),
        }
    }
}

impl From<&ServerResponse> for ServerResponseSettings {
    fn from(value: &ServerResponse) -> Self {
        match value {
            ServerResponse::Info {
                id,
                code,
                name,
                fields,
            } => Self::Info {
                id: id.clone(),
                code: *code,
                name: name.clone(),
                fields: fields.clone(),
            },
            ServerResponse::Success {
                id,
                code,
                name,
                fields,
            } => Self::Success {
                id: id.clone(),
                code: *code,
                name: name.clone(),
                fields: fields.clone(),
            },
            ServerResponse::Redirection {
                id,
                code,
                name,
                fields,
            } => Self::Redirection {
                id: id.clone(),
                code: *code,
                name: name.clone(),
                fields: fields.clone(),
            },
            ServerResponse::ClientError {
                id,
                code,
                name,
                fields,
            } => Self::ClientError {
                id: id.clone(),
                code: *code,
                name: name.clone(),
                fields: fields.clone(),
            },
            ServerResponse::ServerError {
                id,
                code,
                name,
                fields,
            } => Self::ServerError {
                id: id.clone(),
                code: *code,
                name: name.clone(),
                fields: fields.clone(),
            },
        }
    }
}
