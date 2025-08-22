use crate::{
    settings::{
        main_settings::entity::request::method::Method,
        servers::server::endpoint::ServerEndpointSettings,
    },
    states::servers_page::server::selector::ResponseSelector,
};

#[derive(Clone, Debug)]
pub struct ServerEndpoint {
    pub uri: String,
    pub method: Method,
    pub response_selector: ResponseSelector,
}

impl From<&ServerEndpointSettings> for ServerEndpoint {
    fn from(value: &ServerEndpointSettings) -> Self {
        Self {
            uri: value.uri.clone(),
            method: value.method.clone(),
            response_selector: ResponseSelector::from(&value.response_selector),
        }
    }
}
