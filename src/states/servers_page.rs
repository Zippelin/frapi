use std::fmt::Display;

use crate::{
    settings::{servers::ServerTypeSettings, Settings},
    states::servers_page::{
        filtered_entities::FilteredEntities,
        selected_server::SelectedServer,
        server::{
            response::{ServerResponse, ServerResponseField},
            HttpServer, WsServer,
        },
    },
};

pub mod filtered_entities;
pub mod selected_server;
pub mod server;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum ServerBottomPanel {
    #[default]
    Collection,
    Log,
}

impl Display for ServerBottomPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerBottomPanel::Collection => write!(f, "Collection"),
            ServerBottomPanel::Log => write!(f, "Log"),
        }
    }
}

/// Server page representation
#[derive(Clone, Debug)]
pub struct ServersPage {
    pub selected_server: SelectedServer,
    pub selected_response: Option<String>,
    pub ws_servers: Vec<WsServer>,
    pub http_servers: Vec<HttpServer>,
    /// Filter string
    pub filter_text: String,
    pub filtered_entities: FilteredEntities,
    // currentrly visible bottom panel
    pub visible_bottom_panel: ServerBottomPanel,
    pub new_response_field: ServerResponseField,
}

impl From<&Settings> for ServersPage {
    fn from(value: &Settings) -> Self {
        let mut ws_servers = vec![];
        let mut http_servers = vec![];
        for settings_server in &value.servers_page.servers {
            if let ServerTypeSettings::WS(ws) = settings_server {
                ws_servers.push(WsServer::from(ws));
            }
            if let ServerTypeSettings::HTTP(http) = settings_server {
                http_servers.push(HttpServer::from(http));
            }
        }
        Self {
            filtered_entities: FilteredEntities::from_ws_http_servers(&ws_servers, &http_servers),
            ws_servers,
            http_servers,
            selected_server: SelectedServer::new(),
            selected_response: None,
            visible_bottom_panel: ServerBottomPanel::Collection,
            filter_text: "".into(),
            new_response_field: ServerResponseField::default(),
        }
    }
}

impl ServersPage {
    pub fn selected_ws_server_mut(&mut self) -> Option<&mut WsServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_ws() {
            return Some(&mut self.ws_servers[self.selected_server.get_idx()]);
        };

        None
    }

    pub fn selected_ws_server(&self) -> Option<&WsServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_ws() {
            return Some(&self.ws_servers[self.selected_server.get_idx()]);
        };

        None
    }

    pub fn selected_http_server_mut(&mut self) -> Option<&mut HttpServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_http() {
            return Some(&mut self.http_servers[self.selected_server.get_idx()]);
        };

        None
    }

    pub fn selected_http_server(&self) -> Option<&HttpServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_http() {
            return Some(&self.http_servers[self.selected_server.get_idx()]);
        };

        None
    }

    pub fn apply_filter(&mut self) {
        if self.filter_text == "" {
            self.filtered_entities =
                FilteredEntities::from_ws_http_servers(&self.ws_servers, &self.http_servers);
            return;
        }

        let mut filtered_entities = FilteredEntities::new();

        for (server_idx, ws_server) in self.ws_servers.iter().enumerate() {
            for (response_id, response) in &ws_server.draft.responses {
                if response.is_filtered(&self.filter_text) {
                    filtered_entities.add_ws(server_idx, Some(&response_id));
                } else if ws_server.is_filtered(&self.filter_text) {
                    filtered_entities.add_ws(server_idx, None);
                }
            }
        }

        for (server_idx, http_server) in self.http_servers.iter().enumerate() {
            for (response_id, response) in &http_server.draft.responses {
                if response.is_filtered(&self.filter_text) {
                    filtered_entities.add_http(server_idx, Some(&response_id));
                } else if http_server.is_filtered(&self.filter_text) {
                    filtered_entities.add_http(server_idx, None);
                }
            }
        }

        self.filtered_entities = filtered_entities;
    }

    /// Drop filter and regenerate indexes to display
    /// Need to be called EACH time something changed in Entities list
    pub fn drop_filter(&mut self) {
        self.filter_text = "".into();
        self.apply_filter();
    }

    pub fn new_ws_server(&mut self) {
        self.ws_servers.push(WsServer::default());
    }

    pub fn new_http_server(&mut self) {
        self.http_servers.push(HttpServer::default());
    }

    pub fn new_server_response(&mut self) {
        if !self.selected_server.is_selected() {
            return;
        }

        if self.selected_server.is_http() {
            let new_response = ServerResponse::default();
            self.http_servers[self.selected_server.get_idx()]
                .draft
                .responses
                .insert(new_response.id().clone(), new_response);
            self.http_servers[self.selected_server.get_idx()].is_changed = true
        }

        if self.selected_server.is_ws() {
            let new_response = ServerResponse::default();
            self.ws_servers[self.selected_server.get_idx()]
                .draft
                .responses
                .insert(new_response.id().clone(), new_response);
            self.ws_servers[self.selected_server.get_idx()].is_changed = true
        }
    }

    pub fn new_http_server_endpoint(&mut self) {
        if !self.selected_server.is_selected() {
            return;
        }

        if !self.selected_server.is_http() {
            return;
        }

        let server = self.selected_http_server_mut().unwrap();
        server.add_default_endpoint();
        server.is_changed = true;
    }

    pub fn new_ws_server_selector(&mut self) {
        if !self.selected_server.is_selected() {
            return;
        }

        if !self.selected_server.is_ws() {
            return;
        }

        let server = self.selected_ws_server_mut().unwrap();
        server.add_default_response_selector();
        server.is_changed = true;
    }

    pub fn get_selected_response_mut(&mut self) -> Option<&mut ServerResponse> {
        if self.selected_response.is_none() {
            return None;
        };

        let selected_response = self.selected_response.clone().unwrap();

        match self.selected_server.server_type {
            selected_server::SelectedServerType::WS => {
                if let Some(server) = self.selected_ws_server_mut() {
                    server.draft.responses.get_mut(&selected_response)
                } else {
                    None
                }
            }
            selected_server::SelectedServerType::HTTP => {
                if let Some(server) = self.selected_http_server_mut() {
                    return server.draft.responses.get_mut(&selected_response);
                } else {
                    None
                }
            }
            selected_server::SelectedServerType::None => None,
        }
    }

    pub fn server_is_changed(&self) -> bool {
        if let Some(server) = self.selected_http_server() {
            return server.is_changed;
        }
        if let Some(server) = self.selected_ws_server() {
            return server.is_changed;
        }
        false
    }

    /// Cancel changes of selected entity
    pub fn cancel_changes_of_selected_server(&mut self) {
        if let Some(server) = self.selected_http_server_mut() {
            server.cancel_changes();
        }

        if let Some(server) = self.selected_ws_server_mut() {
            server.cancel_changes();
        };
    }
}
