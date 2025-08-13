use std::fmt::Display;

use serde::{Deserialize, Serialize};

/// Authorization type for request
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum AuthorizationType {
    #[default]
    None,
    Basic {
        name: String,
        password: String,
    },
    Bearer {
        token: String,
    },
}

impl Display for AuthorizationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthorizationType::None => f.write_str("No Authorization"),
            AuthorizationType::Basic {
                name: _,
                password: _,
            } => {
                write!(f, "Basic")
            }
            AuthorizationType::Bearer { token: _ } => write!(f, "Bearer"),
        }
    }
}

impl AuthorizationType {
    pub fn none() -> Self {
        AuthorizationType::None
    }
    pub fn basic(name: String, password: String) -> Self {
        AuthorizationType::Basic { name, password }
    }
    pub fn bearer(token: String) -> Self {
        AuthorizationType::Bearer { token }
    }
    pub fn is_none(&self) -> bool {
        matches!(self, AuthorizationType::None)
    }
    pub fn is_basic(&self) -> bool {
        matches!(self, AuthorizationType::Basic { .. })
    }
    pub fn is_bearer(&self) -> bool {
        matches!(self, AuthorizationType::Bearer { .. })
    }
}
