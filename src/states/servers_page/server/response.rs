use crate::{
    settings::servers::server::response::ServerResponseSettings,
    states::servers_page::server::response_data::ServerResponseData,
};

#[derive(Clone, Debug)]
pub enum ServerResponse {
    Info {
        code: usize,
        data_collection: ServerResponseData,
    },
    Success {
        code: usize,
        data_collection: ServerResponseData,
    },
    Redirection {
        code: usize,
        data_collection: ServerResponseData,
    },
    ClientError {
        code: usize,
        data_collection: ServerResponseData,
    },
    ServerError {
        code: usize,
        data_collection: ServerResponseData,
    },
}

impl Default for ServerResponse {
    fn default() -> Self {
        Self::Success {
            code: 200,
            data_collection: ServerResponseData::default(),
        }
    }
}

impl From<&ServerResponseSettings> for ServerResponse {
    fn from(value: &ServerResponseSettings) -> Self {
        match value {
            ServerResponseSettings::Info {
                code,
                data_collection,
            } => Self::Info {
                code: *code,
                data_collection: ServerResponseData::from(data_collection),
            },
            ServerResponseSettings::Success {
                code,
                data_collection,
            } => Self::Success {
                code: *code,
                data_collection: ServerResponseData::from(data_collection),
            },
            ServerResponseSettings::Redirection {
                code,
                data_collection,
            } => Self::Redirection {
                code: *code,
                data_collection: ServerResponseData::from(data_collection),
            },
            ServerResponseSettings::ClientError {
                code,
                data_collection,
            } => Self::ClientError {
                code: *code,
                data_collection: ServerResponseData::from(data_collection),
            },
            ServerResponseSettings::ServerError {
                code,
                data_collection,
            } => Self::ServerError {
                code: *code,
                data_collection: ServerResponseData::from(data_collection),
            },
        }
    }
}
