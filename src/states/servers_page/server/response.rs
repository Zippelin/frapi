use std::collections::HashMap;

use serde_json::Value;

use crate::settings::servers::server::response::ServerResponseSettings;

#[derive(Clone, Debug)]
pub enum ServerResponse {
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

impl ServerResponse {
    pub fn id(&self) -> String {
        match self {
            ServerResponse::Info {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponse::Success {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponse::Redirection {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponse::ClientError {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
            ServerResponse::ServerError {
                id,
                code: _,
                name: _,
                fields: _,
            } => id.clone(),
        }
    }

    pub fn name(&self) -> String {
        match self {
            ServerResponse::Info {
                id: _,
                code: _,
                name,
                fields: _,
            } => name.clone(),
            ServerResponse::Success {
                id: _,
                code: _,
                name,
                fields: _,
            } => name.clone(),
            ServerResponse::Redirection {
                id: _,
                code: _,
                name,
                fields: _,
            } => name.clone(),
            ServerResponse::ClientError {
                id: _,
                code: _,
                name,
                fields: _,
            } => name.clone(),
            ServerResponse::ServerError {
                id: _,
                code: _,
                name,
                fields: _,
            } => name.clone(),
        }
    }

    pub fn name_mut(&mut self) -> &mut String {
        match self {
            ServerResponse::Info {
                id: _,
                code: _,
                name,
                fields: _,
            } => name,
            ServerResponse::Success {
                id: _,
                code: _,
                name,
                fields: _,
            } => name,
            ServerResponse::Redirection {
                id: _,
                code: _,
                name,
                fields: _,
            } => name,
            ServerResponse::ClientError {
                id: _,
                code: _,
                name,
                fields: _,
            } => name,
            ServerResponse::ServerError {
                id: _,
                code: _,
                name,
                fields: _,
            } => name,
        }
    }

    pub fn is_filtered(&self, filter: &String) -> bool {
        self.name().to_lowercase().contains(&filter.to_lowercase())
    }
}

impl Default for ServerResponse {
    fn default() -> Self {
        Self::Success {
            id: uuid::Uuid::new_v4().to_string(),
            code: 200,
            name: "new response".into(),
            fields: HashMap::new(),
        }
    }
}

impl From<&ServerResponseSettings> for ServerResponse {
    fn from(value: &ServerResponseSettings) -> Self {
        match value {
            ServerResponseSettings::Info {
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
            ServerResponseSettings::Success {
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
            ServerResponseSettings::Redirection {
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
            ServerResponseSettings::ClientError {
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
            ServerResponseSettings::ServerError {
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
