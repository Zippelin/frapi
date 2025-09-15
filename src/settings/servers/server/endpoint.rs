use serde::{Deserialize, Serialize};

use crate::{
    settings::{
        main_settings::entity::request::method::Method,
        servers::server::selector::ResponseSelectorSettings,
    },
    states::servers_page::server::endpoint::ServerEndpoint,
};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerEndpointSettings {
    pub uri: String,
    pub method: Method,
    pub response_selectors: Vec<ResponseSelectorSettings>,
}

impl From<&ServerEndpoint> for ServerEndpointSettings {
    fn from(value: &ServerEndpoint) -> Self {
        Self {
            uri: value.uri.clone(),
            method: value.method.clone(),
            response_selectors: value
                .response_selectors
                .iter()
                .map(|f| ResponseSelectorSettings::from(f))
                .collect(),
        }
    }
}
