use std::fmt::Display;

use crate::{
    settings::main_settings::entity::request_settings::{
        authotization_settings::AuthorizationType,
        body_settings::{FormFieldTypeSettings, RequestBodySettigns},
        method_settigns::Method,
        protocol_settings::Protocol,
        RequestSettings,
    },
    states::main_page::{
        generics::{CountedText, Header},
        request::RequestSetup,
    },
};

/// Request data representation
#[derive(Debug, Clone)]
pub struct RequestData {
    pub name: String,
    pub authorization_type: AuthorizationType,
    pub protocol: Protocol,
    pub method: Method,
    pub uri: String,
    pub headers: Vec<Header>,
    pub body: RequestBody,
    pub message: CountedText,
    /// List of query params.
    /// Constructed on fly, dont store in settings
    pub query_params: Vec<Header>,
    /// Settings for request
    pub setup: RequestSetup,
}

/// From Settigns -> State
impl From<&RequestSettings> for RequestData {
    fn from(value: &RequestSettings) -> Self {
        let mut headers = vec![];

        for header in &value.headers {
            // Remove redundant quotes from only string-like values
            match header.value.as_str() {
                Some(val) => {
                    headers.push(Header {
                        key: header.key.clone(),
                        value: val.to_string(),
                    });
                }
                None => {
                    headers.push(Header {
                        key: header.key.clone(),
                        value: header.value.to_string(),
                    });
                }
            };
        }

        let mut message = CountedText::default();
        message.set(value.message.clone());

        let mut data = Self {
            name: value.name.clone(),
            protocol: value.protocol.clone(),
            method: value.method.clone(),
            uri: value.uri.clone(),
            headers,
            body: RequestBody::from(&value.body),
            query_params: vec![],
            message,
            setup: RequestSetup::from(&value.setup),
            authorization_type: AuthorizationType::None,
        };
        data.parse_query_params();
        data
    }
}

impl RequestData {
    pub fn default() -> Self {
        Self {
            name: "New Request".into(),
            protocol: Protocol::HTTP,
            method: Method::GET,
            uri: "".into(),
            headers: vec![],
            body: RequestBody::default(),
            query_params: vec![],
            message: CountedText::default(),
            setup: RequestSetup::default(),
            authorization_type: AuthorizationType::None,
        }
    }
    /// Copy from other Self.
    /// Usualy used on Save.
    pub fn copy_from_other(&mut self, other_request: &Self) {
        self.name = other_request.name.clone();
        self.protocol = other_request.protocol.clone();
        self.method = other_request.method.clone();
        self.uri = other_request.uri.clone();
        self.body = other_request.body.clone();
        self.message = other_request.message.clone();
        self.setup = other_request.setup.clone();
        self.query_params = other_request.query_params.clone();

        self.headers = other_request
            .headers
            .iter()
            .map(|val| Header {
                key: val.key.clone(),
                value: val.value.clone(),
            })
            .collect();
    }

    /// Parse Url string
    pub fn parse_url(&mut self) {
        self.parse_url_protocol();
        self.parse_query_params();
    }

    // Parsing protocol of URL and trim it
    fn parse_url_protocol(&mut self) {
        let url = self.uri.to_lowercase();
        let mut split_url = if url.starts_with("http:") {
            self.protocol = Protocol::HTTP;
            url.split_at(5).1.to_string()
        } else if url.starts_with("https:") {
            self.protocol = Protocol::HTTPS;
            url.split_at(6).1.to_string()
        } else if url.starts_with("ws:") {
            self.protocol = Protocol::WS;
            url.split_at(3).1.to_string()
        } else if url.starts_with("wss:") {
            self.protocol = Protocol::WSS;
            url.split_at(4).1.to_string()
        } else {
            self.protocol = Protocol::HTTPS;
            url
        };

        while split_url.starts_with("\\") || split_url.starts_with("/") {
            split_url = split_url.split_at(1).1.to_string();
        }
        self.uri = split_url;
    }

    /// Parse from URL QeryParams
    fn parse_query_params(&mut self) {
        let url = self.uri.clone();
        let url_parts = url.split_once("?");

        let mut query_params_vec: Vec<Header> = vec![];
        if let Some((_, query_string_part)) = url_parts {
            let query_strings = query_string_part.split("&");
            for part in query_strings {
                let part_split = part.split_once("=");

                if let Some((part_key, part_value)) = part_split {
                    query_params_vec.push(Header {
                        key: part_key.to_string(),
                        value: part_value.to_string(),
                    });
                } else {
                    query_params_vec.push(Header {
                        key: part.to_string(),
                        value: "".into(),
                    });
                }
            }

            self.query_params = query_params_vec;
        };
    }

    /// Constructing URL from base url and QueryParams
    pub fn contruct_url(&mut self) {
        if self.query_params.len() == 0 {
            self.uri = self
                .uri
                .split("?")
                .next()
                .unwrap_or(self.uri.as_str())
                .into();
            return;
        };

        let base_url = self.uri.split("?").next().unwrap_or(self.uri.as_str());

        let mut query_params_string = "".to_string();
        for i in 0..self.query_params.len() {
            query_params_string = format!(
                "{}{}={}",
                query_params_string, self.query_params[i].key, self.query_params[i].value
            );

            if i < self.query_params.len() - 1 {
                query_params_string += "&";
            }
        }

        self.uri = format!("{}?{}", base_url, query_params_string)
    }

    pub fn protocot_is_ws(&self) -> bool {
        if [Protocol::WS, Protocol::WSS].contains(&self.protocol) {
            return true;
        }
        false
    }

    pub fn protocot_is_http(&self) -> bool {
        if [Protocol::HTTP, Protocol::HTTPS].contains(&self.protocol) {
            return true;
        }
        false
    }
}

/// Request Form Body data Fied Type
#[derive(Debug, Clone, PartialEq)]
pub enum FormFieldType {
    Text,
    File,
}

impl Display for FormFieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormFieldType::Text => f.write_str("Text"),
            FormFieldType::File => f.write_str("File"),
        }
    }
}

/// Request Form Body data
#[derive(Debug, Clone)]
pub struct BodyFromData {
    pub key: String,
    pub value: String,
    pub field_type: FormFieldType,
}

/// Body representation for request
#[derive(Debug, Clone)]
pub struct RequestBody {
    pub raw: CountedText,
    pub form_data: Vec<BodyFromData>,
    pub binary_path: String,
}

impl Default for RequestBody {
    fn default() -> Self {
        Self {
            raw: CountedText::default(),
            form_data: vec![],
            binary_path: "".into(),
        }
    }
}

impl From<&RequestBodySettigns> for RequestBody {
    fn from(value: &RequestBodySettigns) -> Self {
        let mut form_data = vec![];

        for data in &value.form_data {
            // Remove redundant quotes from only string-like values
            match data.value.as_str() {
                Some(val) => {
                    form_data.push(BodyFromData {
                        key: data.key.clone(),
                        value: val.to_string(),
                        field_type: match data.field_type {
                            FormFieldTypeSettings::Text => FormFieldType::Text,
                            FormFieldTypeSettings::File => FormFieldType::File,
                        },
                    });
                }
                None => {
                    form_data.push(BodyFromData {
                        key: data.key.clone(),
                        value: data.value.to_string(),
                        field_type: match data.field_type {
                            FormFieldTypeSettings::Text => FormFieldType::Text,
                            FormFieldTypeSettings::File => FormFieldType::File,
                        },
                    });
                }
            };
        }

        let mut raw = CountedText::default();
        raw.set(value.raw.clone());
        Self {
            raw,
            form_data,
            binary_path: value.binary_path.clone(),
        }
    }
}
