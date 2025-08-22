use serde::{Deserialize, Serialize};

use crate::{
    settings::servers::server::response_data::ServerResponseDataSettings,
    states::servers_page::server::response::ServerResponse,
};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub enum ServerResponseSettings {
    Info {
        code: usize,
        data_collection: ServerResponseDataSettings,
    },
    Success {
        code: usize,
        data_collection: ServerResponseDataSettings,
    },
    Redirection {
        code: usize,
        data_collection: ServerResponseDataSettings,
    },
    ClientError {
        code: usize,
        data_collection: ServerResponseDataSettings,
    },
    ServerError {
        code: usize,
        data_collection: ServerResponseDataSettings,
    },
}

impl Default for ServerResponseSettings {
    fn default() -> Self {
        Self::Success {
            code: 200,
            data_collection: ServerResponseDataSettings::default(),
        }
    }
}

impl From<&ServerResponse> for ServerResponseSettings {
    fn from(value: &ServerResponse) -> Self {
        match value {
            ServerResponse::Info {
                code,
                data_collection,
            } => Self::Info {
                code: *code,
                data_collection: ServerResponseDataSettings::from(data_collection),
            },
            ServerResponse::Success {
                code,
                data_collection,
            } => Self::Success {
                code: *code,
                data_collection: ServerResponseDataSettings::from(data_collection),
            },
            ServerResponse::Redirection {
                code,
                data_collection,
            } => Self::Redirection {
                code: *code,
                data_collection: ServerResponseDataSettings::from(data_collection),
            },
            ServerResponse::ClientError {
                code,
                data_collection,
            } => Self::ClientError {
                code: *code,
                data_collection: ServerResponseDataSettings::from(data_collection),
            },
            ServerResponse::ServerError {
                code,
                data_collection,
            } => Self::ServerError {
                code: *code,
                data_collection: ServerResponseDataSettings::from(data_collection),
            },
        }
    }
}
