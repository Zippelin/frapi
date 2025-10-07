use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::states::servers_page::server::response::{
    HttpStatus, ServerResponse, ServerResponseField, ServerResponseFieldType,
};

impl From<&ServerResponseField> for Value {
    fn from(value: &ServerResponseField) -> Self {
        match value.field_type {
            ServerResponseFieldType::String => Value::String(value.value.as_string()),
            ServerResponseFieldType::Bool => Value::Bool(value.value.as_bool()),
            ServerResponseFieldType::Null => Value::Null,
            ServerResponseFieldType::Numeric => Value::from(value.value.as_string()),
            ServerResponseFieldType::Object => {
                let objects: HashMap<String, Value> = value
                    .value
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|p| !p.is_temp_field)
                    .map(|f| match f.field_type {
                        ServerResponseFieldType::String => {
                            (f.key.clone(), Value::String(f.value.as_string()))
                        }
                        ServerResponseFieldType::Bool => {
                            (f.key.clone(), Value::Bool(f.value.as_bool()))
                        }
                        ServerResponseFieldType::Null => (f.key.clone(), Value::Null),
                        ServerResponseFieldType::Numeric => {
                            (f.key.clone(), Value::from(f.value.as_string()))
                        }
                        ServerResponseFieldType::Object => (f.key.clone(), Value::from(f)),
                        ServerResponseFieldType::Array => (f.key.clone(), Value::from(f)),
                    })
                    .collect();

                json!(objects)
            }
            ServerResponseFieldType::Array => {
                let objects: Vec<Value> = value
                    .value
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|p| !p.is_temp_field)
                    .map(|f| match f.field_type {
                        ServerResponseFieldType::String => Value::String(f.value.as_string()),
                        ServerResponseFieldType::Bool => Value::Bool(f.value.as_bool()),
                        ServerResponseFieldType::Null => Value::Null,
                        ServerResponseFieldType::Numeric => Value::from(f.value.as_string()),
                        ServerResponseFieldType::Object => Value::from(f),
                        ServerResponseFieldType::Array => Value::from(f),
                    })
                    .collect();
                // Value::Object(objects)
                println!("{value:?}");
                json!(objects)
            }
        }
    }
}

/// Response type
/// Each response contains fields list as (unique field id, field name, field value)
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ServerResponseSettings {
    Info {
        id: String,
        code: usize,
        name: String,
        fields: Vec<(String, Value)>,
    },
    Success {
        id: String,
        code: usize,
        name: String,
        fields: Vec<(String, Value)>,
    },
    Redirection {
        id: String,
        code: usize,
        name: String,
        fields: Vec<(String, Value)>,
    },
    ClientError {
        id: String,
        code: usize,
        name: String,
        fields: Vec<(String, Value)>,
    },
    ServerError {
        id: String,
        code: usize,
        name: String,
        fields: Vec<(String, Value)>,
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
            fields: vec![],
        }
    }
}

impl From<&ServerResponse> for ServerResponseSettings {
    fn from(value: &ServerResponse) -> Self {
        let fields: Vec<(String, Value)> = value
            .fields()
            .iter()
            .filter(|p| !p.key.is_empty())
            .map(|f| (f.key.clone(), Value::from(f)))
            .collect();

        match value.response_status() {
            HttpStatus::Info => Self::Info {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
            HttpStatus::Success => Self::Success {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
            HttpStatus::Redirection => Self::Redirection {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
            HttpStatus::ClientError => Self::ClientError {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
            HttpStatus::ServerError => Self::ServerError {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
            HttpStatus::Unknown => Self::ServerError {
                id: value.id().clone(),
                code: *value.code(),
                name: value.name().clone(),
                fields,
            },
        }
    }
}
