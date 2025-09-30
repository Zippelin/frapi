use std::fmt::Display;

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default, Copy)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    #[default]
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
}

impl Into<rocket::http::Method> for Method {
    fn into(self) -> rocket::http::Method {
        match self {
            Method::GET => rocket::http::Method::Get,
            Method::POST => rocket::http::Method::Post,
            Method::PUT => rocket::http::Method::Put,
            Method::PATCH => rocket::http::Method::Patch,
            Method::DELETE => rocket::http::Method::Delete,
        }
    }
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::GET => write!(f, "GET"),
            Method::POST => write!(f, "POST"),
            Method::PUT => write!(f, "PUT"),
            Method::PATCH => write!(f, "PATCH"),
            Method::DELETE => write!(f, "DELETE"),
        }
    }
}

impl Into<reqwest::Method> for Method {
    fn into(self) -> reqwest::Method {
        match self {
            Method::GET => reqwest::Method::GET,
            Method::POST => reqwest::Method::POST,
            Method::PUT => reqwest::Method::PUT,
            Method::PATCH => reqwest::Method::PATCH,
            // TODO: requester dont support this
            //HTTPMethod::UPDATE => Method::PATCH,
            Method::DELETE => reqwest::Method::DELETE,
        }
    }
}
