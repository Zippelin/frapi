use std::fmt::Display;

use serde_json::Value;
use uuid::Uuid;

use crate::settings::servers::server::response::ServerResponseSettings;

/// Server response field types
#[derive(Clone, Debug, PartialEq)]
pub enum ServerResponseFiledType {
    String,
    Bool,
    Null,
    Numeric,
    Object,
    Array,
}

// Generic type for Table of Response
// String - for strings and numberics
// Objects - for arrays and maps
#[derive(Clone, Debug, PartialEq)]
pub enum ServerResponseFiledValue {
    String(String),
    Bool(bool),
    Null,
    Object(Vec<ServerResponseField>),
}

impl ServerResponseFiledValue {
    pub fn as_string(&self) -> String {
        match self {
            ServerResponseFiledValue::String(val) => val.to_string(),
            _ => "".into(),
        }
    }

    pub fn as_string_mut(&mut self) -> Option<&mut String> {
        match self {
            ServerResponseFiledValue::String(val) => Some(val),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            ServerResponseFiledValue::Bool(val) => *val,
            _ => false,
        }
    }

    pub fn as_bool_mut(&mut self) -> Option<&mut bool> {
        match self {
            ServerResponseFiledValue::Bool(val) => Some(val),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&Vec<ServerResponseField>> {
        match self {
            ServerResponseFiledValue::Object(val) => Some(val),
            _ => None,
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut Vec<ServerResponseField>> {
        match self {
            ServerResponseFiledValue::Object(val) => Some(val),
            _ => None,
        }
    }
}

/// Server  response fields
#[derive(Clone, Debug, PartialEq)]
pub struct ServerResponseField {
    pub id: String,
    pub field_type: ServerResponseFiledType,
    pub key: String,
    pub value: ServerResponseFiledValue,
}

impl ServerResponseField {
    pub fn set_field_default_null(&mut self) {
        self.value = ServerResponseFiledValue::Null
    }
    pub fn set_field_default_string(&mut self) {
        self.value = ServerResponseFiledValue::String("".into())
    }

    pub fn set_field_default_object(&mut self) {
        self.value = ServerResponseFiledValue::Object(vec![ServerResponseField::default()])
    }

    pub fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            field_type: ServerResponseFiledType::String,
            key: "".into(),
            value: ServerResponseFiledValue::String("".into()),
        }
    }

    pub fn drop(&mut self) {
        self.field_type = ServerResponseFiledType::String;
        self.key = "".into();
        self.value = ServerResponseFiledValue::String("".into());
    }
}

impl From<&(String, Value)> for ServerResponseField {
    fn from(value: &(String, Value)) -> Self {
        let field_type = if value.1.is_boolean() {
            ServerResponseFiledType::Bool
        } else if value.1.is_null() {
            ServerResponseFiledType::Null
        } else if value.1.is_f64() || value.1.is_i64() {
            ServerResponseFiledType::Numeric
        } else if value.1.is_array() {
            ServerResponseFiledType::Array
        } else if value.1.is_object() {
            ServerResponseFiledType::Object
        } else {
            ServerResponseFiledType::String
        };

        let converted_value = match &value.1 {
            Value::Null => ServerResponseFiledValue::Null,
            Value::Bool(val) => ServerResponseFiledValue::Bool(*val),
            Value::Number(number) => ServerResponseFiledValue::String(number.to_string()),
            Value::String(val) => ServerResponseFiledValue::String(match value.1.as_str() {
                Some(v) => v.to_string(),
                None => val.clone(),
            }),
            Value::Array(values) => {
                let mut result = vec![];

                for (i, iter_value) in values.iter().enumerate() {
                    result.push(ServerResponseField::from(&(
                        i.to_string(),
                        iter_value.clone(),
                    )));
                }
                // Adding last empty value as "new value"
                result.push(ServerResponseField::default());
                ServerResponseFiledValue::Object(result)
            }
            Value::Object(map) => {
                let mut result = vec![];

                for (key, iter_value) in map {
                    result.push(ServerResponseField::from(&(
                        key.clone(),
                        iter_value.clone(),
                    )));
                }
                // Adding last empty value as "new value"
                result.push(ServerResponseField::default());
                ServerResponseFiledValue::Object(result)
            }
        };

        Self {
            id: Uuid::new_v4().to_string(),
            field_type,
            key: value.0.clone(),
            value: converted_value,
        }
    }
}

impl Display for ServerResponseFiledType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerResponseFiledType::String => write!(f, "String"),
            ServerResponseFiledType::Bool => write!(f, "Bool"),
            ServerResponseFiledType::Null => write!(f, "Null"),
            ServerResponseFiledType::Numeric => write!(f, "Numeric"),
            ServerResponseFiledType::Object => write!(f, "Object"),
            ServerResponseFiledType::Array => write!(f, "Array"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ServerResponse {
    Info {
        id: String,
        code: usize,
        name: String,
        fields: Vec<ServerResponseField>,
    },
    Success {
        id: String,
        code: usize,
        name: String,
        fields: Vec<ServerResponseField>,
    },
    Redirection {
        id: String,
        code: usize,
        name: String,
        fields: Vec<ServerResponseField>,
    },
    ClientError {
        id: String,
        code: usize,
        name: String,
        fields: Vec<ServerResponseField>,
    },
    ServerError {
        id: String,
        code: usize,
        name: String,
        fields: Vec<ServerResponseField>,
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

    pub fn fields_mut(&mut self) -> &mut Vec<ServerResponseField> {
        match self {
            ServerResponse::Info {
                id: _,
                code: _,
                name: _,
                fields,
            } => fields,
            ServerResponse::Success {
                id: _,
                code: _,
                name: _,
                fields,
            } => fields,
            ServerResponse::Redirection {
                id: _,
                code: _,
                name: _,
                fields,
            } => fields,
            ServerResponse::ClientError {
                id: _,
                code: _,
                name: _,
                fields,
            } => fields,
            ServerResponse::ServerError {
                id: _,
                code: _,
                name: _,
                fields,
            } => fields,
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
            fields: vec![],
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
            } => {
                let mut fields: Vec<ServerResponseField> = fields
                    .iter()
                    .map(|f| ServerResponseField::from(f))
                    .collect();

                fields.push(ServerResponseField::default());

                Self::Info {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponseSettings::Success {
                id,
                code,
                name,
                fields,
            } => {
                let mut fields: Vec<ServerResponseField> = fields
                    .iter()
                    .map(|f| ServerResponseField::from(f))
                    .collect();

                fields.push(ServerResponseField::default());

                Self::Success {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponseSettings::Redirection {
                id,
                code,
                name,
                fields,
            } => {
                let mut fields: Vec<ServerResponseField> = fields
                    .iter()
                    .map(|f| ServerResponseField::from(f))
                    .collect();

                fields.push(ServerResponseField::default());

                Self::Redirection {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponseSettings::ClientError {
                id,
                code,
                name,
                fields,
            } => {
                let mut fields: Vec<ServerResponseField> = fields
                    .iter()
                    .map(|f| ServerResponseField::from(f))
                    .collect();

                fields.push(ServerResponseField::default());

                Self::ClientError {
                    id: id.clone(),
                    code: *code,
                    name: name.clone(),
                    fields,
                }
            }
            ServerResponseSettings::ServerError {
                id,
                code,
                name,
                fields,
            } => {
                let mut fields: Vec<ServerResponseField> = fields
                    .iter()
                    .map(|f| ServerResponseField::from(f))
                    .collect();

                fields.push(ServerResponseField::default());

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
