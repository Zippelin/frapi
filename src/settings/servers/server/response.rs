use serde::{Deserialize, Serialize};

use crate::settings::servers::server::response_data::ServerResponseDataSettings;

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
