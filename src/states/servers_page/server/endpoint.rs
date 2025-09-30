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
    pub response_selectors: Vec<ResponseSelector>,
}

impl From<&ServerEndpointSettings> for ServerEndpoint {
    fn from(value: &ServerEndpointSettings) -> Self {
        Self {
            uri: value.uri.clone(),
            method: value.method.clone(),
            response_selectors: value
                .response_selectors
                .iter()
                .map(|f| ResponseSelector::from(f))
                .collect(),
        }
    }
}

impl ServerEndpoint {
    pub fn clone(&mut self, other: &Self) {
        self.uri = other.uri.clone();
        self.method = other.method.clone();
        self.response_selectors = other.response_selectors.iter().map(|f| f.clone()).collect();
    }

    pub fn add_default_response_selector(&mut self) {
        self.response_selectors.push(ResponseSelector::default());
    }

    pub fn default() -> Self {
        Self {
            uri: "/".into(),
            method: Method::GET,
            response_selectors: vec![],
        }
    }
}
