use std::{collections::HashMap, fmt::Display};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::settings::servers::server::response::ServerResponseSettings;

/// Server response field types
#[derive(Clone, Debug, PartialEq)]
pub enum ServerResponseFieldType {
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

    pub fn clone(&self) -> Self {
        match self {
            ServerResponseFiledValue::String(val) => Self::String(val.clone()),
            ServerResponseFiledValue::Bool(b) => Self::Bool(b.clone()),
            ServerResponseFiledValue::Null => Self::Null,
            ServerResponseFiledValue::Object(server_response_fields) => {
                Self::Object(server_response_fields.iter().map(|f| f.clone()).collect())
            }
        }
    }
}

/// Server  response field
#[derive(Clone, Debug, PartialEq)]
pub struct ServerResponseField {
    // Id for field - must be enique
    pub id: String,
    // Type of field
    pub field_type: ServerResponseFieldType,
    //  key value for field name
    pub key: String,
    // Value of field
    pub value: ServerResponseFiledValue,
    // Mark that this field should be deleted on next frame
    pub marked_for_delete: bool,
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

    pub fn set_field_default_bool(&mut self) {
        self.value = ServerResponseFiledValue::Bool(true)
    }

    pub fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            field_type: ServerResponseFieldType::String,
            key: "".into(),
            value: ServerResponseFiledValue::String("".into()),
            marked_for_delete: false,
        }
    }

    pub fn drop(&mut self) {
        self.field_type = ServerResponseFieldType::String;
        self.key = "".into();
        self.value = ServerResponseFiledValue::String("".into());
    }

    pub fn clone(&self) -> Self {
        let new_value = match &self.value {
            ServerResponseFiledValue::String(val) => ServerResponseFiledValue::String(val.clone()),
            ServerResponseFiledValue::Bool(b) => ServerResponseFiledValue::Bool(b.clone()),
            ServerResponseFiledValue::Null => ServerResponseFiledValue::Null,
            ServerResponseFiledValue::Object(server_response_fields) => {
                ServerResponseFiledValue::Object(
                    server_response_fields.iter().map(|f| f.clone()).collect(),
                )
            }
        };
        Self {
            id: self.id.clone(),
            field_type: self.field_type.clone(),
            key: self.key.clone(),
            value: new_value,
            marked_for_delete: self.marked_for_delete.clone(),
        }
    }
}

impl From<&(String, Value)> for ServerResponseField {
    fn from(value: &(String, Value)) -> Self {
        let field_type = if value.1.is_boolean() {
            ServerResponseFieldType::Bool
        } else if value.1.is_null() {
            ServerResponseFieldType::Null
        } else if value.1.is_f64() || value.1.is_i64() {
            ServerResponseFieldType::Numeric
        } else if value.1.is_array() {
            ServerResponseFieldType::Array
        } else if value.1.is_object() {
            ServerResponseFieldType::Object
        } else {
            ServerResponseFieldType::String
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
            marked_for_delete: false,
        }
    }
}

impl Display for ServerResponseFieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerResponseFieldType::String => write!(f, "String"),
            ServerResponseFieldType::Bool => write!(f, "Bool"),
            ServerResponseFieldType::Null => write!(f, "Null"),
            ServerResponseFieldType::Numeric => write!(f, "Numeric"),
            ServerResponseFieldType::Object => write!(f, "Object"),
            ServerResponseFieldType::Array => write!(f, "Array"),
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

    pub fn fields(&self) -> &Vec<ServerResponseField> {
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

    pub fn clone(&self) -> Self {
        match self {
            ServerResponse::Info {
                id,
                code,
                name,
                fields,
            } => Self::Info {
                id: id.clone(),
                code: code.clone(),
                name: name.clone(),
                fields: fields.iter().map(|f| f.clone()).collect(),
            },
            ServerResponse::Success {
                id,
                code,
                name,
                fields,
            } => Self::Success {
                id: id.clone(),
                code: code.clone(),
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
                code: code.clone(),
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
                code: code.clone(),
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
                code: code.clone(),
                name: name.clone(),
                fields: fields.clone(),
            },
        }
    }
}

impl Default for ServerResponse {
    fn default() -> Self {
        Self::Success {
            id: uuid::Uuid::new_v4().to_string(),
            code: 200,
            name: "new response".into(),
            fields: vec![ServerResponseField::default()],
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

impl Into<Value> for &ServerResponse {
    fn into(self) -> Value {
        let fields: Vec<&ServerResponseField> =
            self.fields().iter().filter(|f| !f.key.is_empty()).collect();
        if fields.len() == 0 {
            return json!({});
        };

        let mut result: HashMap<String, Value> = HashMap::new();

        for field in fields {
            let value = match &field.field_type {
                ServerResponseFieldType::String => Value::String(field.value.as_string()),
                ServerResponseFieldType::Bool => Value::Bool(field.value.as_bool()),
                ServerResponseFieldType::Null => Value::Null,
                ServerResponseFieldType::Numeric => {
                    json!(field.value.as_string().parse::<i32>().unwrap_or(0))
                }
                ServerResponseFieldType::Array => {
                    let mut result: Vec<Value> = vec![];

                    for item in field.value.as_object().unwrap() {
                        result.push(item.into());
                    }
                    json!(result)
                }
                ServerResponseFieldType::Object => {
                    let mut result: HashMap<String, Value> = HashMap::new();

                    for object_value in field.value.as_object().unwrap() {
                        let converted_object_value: Value = match object_value.field_type {
                            ServerResponseFieldType::String => {
                                json!(object_value.value.as_string())
                            }
                            ServerResponseFieldType::Bool => json!(object_value.value.as_bool()),
                            ServerResponseFieldType::Null => Value::Null,
                            ServerResponseFieldType::Numeric => {
                                json!(object_value.value.as_string().parse::<i32>().unwrap_or(0))
                            }
                            ServerResponseFieldType::Object => {
                                let mut result: HashMap<String, Value> = HashMap::new();
                                if let Some(fields) = object_value.value.as_object() {
                                    for field in fields {
                                        let field_value = match field.field_type {
                                            ServerResponseFieldType::String => field.into(),
                                            ServerResponseFieldType::Bool => field.into(),
                                            ServerResponseFieldType::Null => field.into(),
                                            ServerResponseFieldType::Numeric => field.into(),
                                            ServerResponseFieldType::Object => field.into(),
                                            ServerResponseFieldType::Array => field.into(),
                                        };
                                        result.insert(field.key.clone(), field_value);
                                    }
                                }
                                json!(result)
                            }
                            ServerResponseFieldType::Array => {
                                let mut result: Vec<Value> = vec![];
                                if let Some(fields) = object_value.value.as_object() {
                                    for field in fields {
                                        let field_value = match field.field_type {
                                            ServerResponseFieldType::String => field.into(),
                                            ServerResponseFieldType::Bool => field.into(),
                                            ServerResponseFieldType::Null => field.into(),
                                            ServerResponseFieldType::Numeric => field.into(),
                                            ServerResponseFieldType::Object => field.into(),
                                            ServerResponseFieldType::Array => field.into(),
                                        };
                                        result.push(field_value);
                                    }
                                }
                                json!(result)
                            }
                        };
                        result.insert(object_value.key.clone(), converted_object_value);
                    }

                    json!(result)
                }
            };
            result.insert(field.key.clone(), value);
        }

        return json!(result);
    }
}
