use serde::{Deserialize, Serialize};

use crate::settings::{
    main_settings::entity::request::method::Method,
    servers::server::selector::ResponseSelectorSettings,
};

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
pub struct ServerEndpointSettings {
    pub uri: String,
    pub method: Method,
    pub response_selector: ResponseSelectorSettings,
}
