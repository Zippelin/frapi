use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::states::servers_page::server::response::{
    ServerResponse, ServerResponseField, ServerResponseFieldType,
};

impl From<&ServerResponseField> for Value {
    fn from(value: &ServerResponseField) -> Self {
        // println!("from: {:?}", value);
        // println!("===");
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
                    .filter(|p| !p.key.is_empty())
                    .map(|f| {
                        // println!("Iterated over: {:?}", f);
                        match f.field_type {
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
                        }
                    })
                    .collect();
                // println!("converted object: {:?}", objects);
                // Value::Array(objects)
                json!(objects)
            }
            ServerResponseFieldType::Array => {
                let objects: Vec<(String, Value)> = value
                    .value
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|p| !p.key.is_empty())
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
                // Value::Object(objects)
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
        match value {
            ServerResponse::Info {
                id,
                code,
                name,
                fields,
            } => {
                let fields: Vec<(String, Value)> = fields
                    .iter()
                    .filter(|p| !p.key.is_empty())
                    .map(|f| (f.key.clone(), Value::from(f)))
                    .collect();

                Self::Info {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponse::Success {
                id,
                code,
                name,
                fields,
            } => {
                // println!("before: {:?}", fields);
                let fields: Vec<(String, Value)> = fields
                    .iter()
                    .filter(|p| !p.key.is_empty())
                    .map(|f| {
                        // println!("From: {:?}", f);
                        // println!("To: {:?}", Value::from(f));
                        (f.key.clone(), Value::from(f))
                    })
                    .collect();

                Self::Success {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponse::Redirection {
                id,
                code,
                name,
                fields,
            } => {
                let fields: Vec<(String, Value)> = fields
                    .iter()
                    .filter(|p| !p.key.is_empty())
                    .map(|f| (f.key.clone(), Value::from(f)))
                    .collect();

                // fields.pop();

                Self::Redirection {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponse::ClientError {
                id,
                code,
                name,
                fields,
            } => {
                let fields: Vec<(String, Value)> = fields
                    .iter()
                    .filter(|p| !p.key.is_empty())
                    .map(|f| (f.key.clone(), Value::from(f)))
                    .collect();

                // fields.pop();

                Self::ClientError {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponse::ServerError {
                id,
                code,
                name,
                fields,
            } => {
                let fields: Vec<(String, Value)> = fields
                    .iter()
                    .filter(|p| !p.key.is_empty() && !p.value.as_string().is_empty())
                    .map(|f| (f.key.clone(), Value::from(f)))
                    .collect();

                // fields.pop();

                Self::ServerError {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
        }
    }
}
