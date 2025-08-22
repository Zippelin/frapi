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
    pub response_selector: ResponseSelectorSettings,
}

impl From<&ServerEndpoint> for ServerEndpointSettings {
    fn from(value: &ServerEndpoint) -> Self {
        Self {
            uri: value.uri.clone(),
            method: value.method.clone(),
            response_selector: ResponseSelectorSettings::from(&value.response_selector),
        }
    }
}
