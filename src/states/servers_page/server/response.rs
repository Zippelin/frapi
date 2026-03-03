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
    // Mark in field is temp - for new values.
    // It wont be represented in structure when saved of transfered to json
    pub is_temp_field: bool,
}

impl ServerResponseField {
    /// Mark Field as temp
    pub fn as_temp(&mut self) {
        self.is_temp_field = true
    }

    /// Mark Field as regular
    pub fn as_regular(&mut self) {
        self.is_temp_field = false
    }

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

    /// Creating default regular field
    pub fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            field_type: ServerResponseFieldType::String,
            key: "".into(),
            value: ServerResponseFiledValue::String("".into()),
            marked_for_delete: false,
            is_temp_field: false,
        }
    }

    /// Creating default temp field
    pub fn temp() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            field_type: ServerResponseFieldType::String,
            key: "".into(),
            value: ServerResponseFiledValue::String("".into()),
            marked_for_delete: false,
            is_temp_field: true,
        }
    }

    /// Drop field values to default
    pub fn drop(&mut self) {
        self.field_type = ServerResponseFieldType::String;
        self.key = "".into();
        self.value = ServerResponseFiledValue::String("".into());
    }

    /// Deep clone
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
            is_temp_field: self.is_temp_field,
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
            is_temp_field: false,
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

#[derive(Clone, Debug, PartialEq)]
pub enum HttpStatus {
    Info,
    Success,
    Redirection,
    ClientError,
    ServerError,
    Unknown,
}

impl Display for HttpStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpStatus::Info => write!(f, "Info"),
            HttpStatus::Success => write!(f, "Success"),
            HttpStatus::Redirection => write!(f, "Redirection"),
            HttpStatus::ClientError => write!(f, "ClientError"),
            HttpStatus::ServerError => write!(f, "ServerError"),
            HttpStatus::Unknown => write!(f, "Unknown"),
        }
    }
}

impl HttpStatus {
    pub fn codes_range(&self) -> (usize, usize) {
        match self {
            HttpStatus::Info => (100, 199),
            HttpStatus::Success => (200, 299),
            HttpStatus::Redirection => (300, 399),
            HttpStatus::ClientError => (400, 499),
            HttpStatus::ServerError => (500, 599),
            HttpStatus::Unknown => (0, 99),
        }
    }

    pub fn code_is_valid(code: &usize) -> bool {
        if (100..=599).contains(code) {
            return true;
        }
        false
    }

    pub fn status_by_code(code: &usize) -> Self {
        if (100..=199).contains(code) {
            Self::Info
        } else if (200..=299).contains(code) {
            Self::Success
        } else if (300..=399).contains(code) {
            Self::Redirection
        } else if (400..=499).contains(code) {
            Self::ClientError
        } else if (500..=599).contains(code) {
            Self::ServerError
        } else {
            Self::Unknown
        }
    }

    pub fn rfc9110_name(code: &usize) -> String {
        if *code == 100 {
            "Continue".into()
        } else if *code == 101 {
            "Switching Protocols".into()
        } else if *code == 102 {
            "Processing".into()
        } else if *code == 103 {
            "Early Hints".into()
        } else if *code == 200 {
            "OK".into()
        } else if *code == 201 {
            "Created".into()
        } else if *code == 202 {
            "Accepted".into()
        } else if *code == 203 {
            "Non-Authoritative Information".into()
        } else if *code == 204 {
            "No Content".into()
        } else if *code == 205 {
            "Reset Content".into()
        } else if *code == 206 {
            "Reset Content".into()
        } else if *code == 207 {
            "Multi-Status".into()
        } else if *code == 208 {
            "Already Reported".into()
        } else if *code == 226 {
            "IM Used".into()
        } else if *code == 300 {
            "Multiple Choices".into()
        } else if *code == 301 {
            "Moved Permanently".into()
        } else if *code == 302 {
            "Found".into()
        } else if *code == 303 {
            "See Other".into()
        } else if *code == 304 {
            "Not Modified".into()
        } else if *code == 305 {
            "Use Proxy".into()
        } else if *code == 306 {
            "unused".into()
        } else if *code == 307 {
            "Temporary Redirect".into()
        } else if *code == 308 {
            "Permanent Redirect".into()
        } else if *code == 400 {
            "Bad Request".into()
        } else if *code == 401 {
            "Unauthorized".into()
        } else if *code == 402 {
            "Payment Required".into()
        } else if *code == 403 {
            "Forbidden".into()
        } else if *code == 404 {
            "Not Found".into()
        } else if *code == 405 {
            "Method Not Allowed".into()
        } else if *code == 406 {
            "Not Acceptable".into()
        } else if *code == 407 {
            "Proxy Authentication Required".into()
        } else if *code == 408 {
            "Request Timeout".into()
        } else if *code == 409 {
            "Conflict".into()
        } else if *code == 410 {
            "Gone".into()
        } else if *code == 411 {
            "Length Required".into()
        } else if *code == 412 {
            "Precondition Failed".into()
        } else if *code == 413 {
            "Content Too Large".into()
        } else if *code == 414 {
            "URI Too Long".into()
        } else if *code == 415 {
            "Unsupported Media Type".into()
        } else if *code == 416 {
            "Range Not Satisfiable".into()
        } else if *code == 417 {
            "Expectation Failed".into()
        } else if *code == 418 {
            "I'm a teapot".into()
        } else if *code == 421 {
            "Misdirected Request".into()
        } else if *code == 422 {
            "Unprocessable Content".into()
        } else if *code == 423 {
            "Locked".into()
        } else if *code == 424 {
            "Failed Dependency".into()
        } else if *code == 425 {
            "Too Early".into()
        } else if *code == 426 {
            "Upgrade Required".into()
        } else if *code == 428 {
            "Precondition Required".into()
        } else if *code == 429 {
            "Too Many Requests".into()
        } else if *code == 431 {
            "Request Header Fields Too Large".into()
        } else if *code == 451 {
            "Unavailable For Legal Reasons".into()
        } else if *code == 500 {
            "Internal Server Error".into()
        } else if *code == 501 {
            "Not Implemented".into()
        } else if *code == 502 {
            "Bad Gateway".into()
        } else if *code == 503 {
            "Service Unavailable".into()
        } else if *code == 504 {
            "Gateway Timeout".into()
        } else if *code == 505 {
            "HTTP Version Not Supported".into()
        } else if *code == 506 {
            "Variant Also Negotiates".into()
        } else if *code == 507 {
            "Insufficient Storage".into()
        } else if *code == 508 {
            "Loop Detected".into()
        } else if *code == 510 {
            "Not Extended".into()
        } else if *code == 511 {
            "Network Authentication Required".into()
        } else {
            "".into()
        }
    }
}

/// Server response data
#[derive(Clone, Debug)]
pub struct ServerResponse {
    // Unique UUidv4 for response. Need for UI
    id: String,
    // Response Code
    code: usize,
    // Response Status (based on code)
    response_status: HttpStatus,
    // Response name in list
    name: String,
    //  List of fields
    fields: Vec<ServerResponseField>,
    //  Mark if house hovered
    pub is_hovered: bool,
}

impl ServerResponse {
    pub fn set_code(&mut self, code: usize) {
        self.code = code;
    }

    pub fn set_response_status(&mut self, response_status: HttpStatus) {
        self.response_status = response_status;
    }

    pub fn id(&self) -> &String {
        &self.id
    }

    pub fn code(&self) -> &usize {
        &self.code
    }

    pub fn code_mut(&mut self) -> &mut usize {
        &mut self.code
    }

    pub fn response_status(&self) -> &HttpStatus {
        &self.response_status
    }

    pub fn response_status_mut(&mut self) -> &mut HttpStatus {
        &mut self.response_status
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn fields_mut(&mut self) -> &mut Vec<ServerResponseField> {
        &mut self.fields
    }

    pub fn fields(&self) -> &Vec<ServerResponseField> {
        &self.fields
    }

    pub fn is_filtered(&self, filter: &String) -> bool {
        self.name().to_lowercase().contains(&filter.to_lowercase())
    }

    pub fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            response_status: self.response_status.clone(),
            code: self.code.clone(),
            name: self.name.clone(),
            fields: self.fields.iter().map(|f| f.clone()).collect(),
            is_hovered: false,
        }
    }
}

impl Default for ServerResponse {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            code: 200,
            response_status: HttpStatus::Success,
            name: "new response".into(),
            fields: vec![ServerResponseField::default()],
            is_hovered: false,
        }
    }
}

/// Converting from Settings to State, also here all Temp field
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

                fields.push(ServerResponseField::temp());

                Self {
                    id: id.clone(),
                    code: *code,
                    response_status: HttpStatus::Info,
                    name: name.clone(),
                    fields,
                    is_hovered: false,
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

                fields.push(ServerResponseField::temp());

                Self {
                    id: id.clone(),
                    code: *code,
                    response_status: HttpStatus::Success,
                    name: name.clone(),
                    fields,
                    is_hovered: false,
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

                fields.push(ServerResponseField::temp());

                Self {
                    id: id.clone(),
                    response_status: HttpStatus::Redirection,
                    code: *code,
                    name: name.clone(),
                    fields,
                    is_hovered: false,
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

                fields.push(ServerResponseField::temp());

                Self {
                    id: id.clone(),
                    response_status: HttpStatus::ClientError,
                    code: *code,
                    name: name.clone(),
                    fields,
                    is_hovered: false,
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

                fields.push(ServerResponseField::temp());

                Self {
                    id: id.clone(),
                    code: *code,
                    response_status: HttpStatus::ServerError,
                    name: name.clone(),
                    fields,
                    is_hovered: false,
                }
            }
        }
    }
}

impl Into<Value> for &ServerResponse {
    fn into(self) -> Value {
        if self.fields().len() == 0 {
            return json!({});
        };

        // println!("{:?}", self.fields());
        let mut result: HashMap<String, Value> = HashMap::new();

        for field in self.fields() {
            if field.is_temp_field {
                continue;
            }
            let value = match &field.field_type {
                ServerResponseFieldType::String => Value::String(field.value.as_string()),
                ServerResponseFieldType::Bool => Value::Bool(field.value.as_bool()),
                ServerResponseFieldType::Null => Value::Null,
                ServerResponseFieldType::Numeric => {
                    json!(field.value.as_string().parse::<i32>().unwrap_or(0))
                }
                ServerResponseFieldType::Array => {
                    let mut result: Vec<Value> = vec![];

                    for item in field.value.as_object().unwrap().iter() {
                        if item.is_temp_field {
                            continue;
                        }
                        result.push(item.into());
                    }
                    json!(result)
                }
                ServerResponseFieldType::Object => {
                    let mut result: HashMap<String, Value> = HashMap::new();

                    for object_value in field.value.as_object().unwrap() {
                        if object_value.is_temp_field {
                            continue;
                        }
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
                                        if field.is_temp_field {
                                            continue;
                                        }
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
                                    for field in fields.iter() {
                                        if field.is_temp_field {
                                            continue;
                                        }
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
