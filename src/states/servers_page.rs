use crate::{
    settings::{servers::ServerTypeSettings, Settings},
    states::servers_page::{
        response_collection::ServerResponsesCollection,
        selected_server::SelectedServer,
        server::{HttpServer, WsServer},
    },
};

pub mod response_collection;
pub mod selected_server;
pub mod server;

/// Server page representation
#[derive(Clone, Debug)]
pub struct ServersPage {
    // List of all data collections
    pub response_collections: Vec<ServerResponsesCollection>,
    pub selected_server: SelectedServer,
    pub selected_response_collections: Option<usize>,
    pub ws_servers: Vec<WsServer>,
    pub http_servers: Vec<HttpServer>,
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
            ws_servers,
            http_servers,
            response_collections: value
                .servers_page
                .response_collections
                .iter()
                .map(|f| ServerResponsesCollection::from(f))
                .collect(),

            selected_server: SelectedServer::new(),
            selected_response_collections: None,
        }
    }
}

impl ServersPage {
    pub fn get_selected_ws_server_mut(&mut self) -> Option<&mut WsServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_ws() {
            return Some(&mut self.ws_servers[self.selected_server.get_idx()]);
        };

        None
    }

    pub fn get_selected_http_server_mut(&mut self) -> Option<&mut HttpServer> {
        if !self.selected_server.is_selected() {
            return None;
        };

        if self.selected_server.is_http() {
            return Some(&mut self.http_servers[self.selected_server.get_idx()]);
        };

        None
    }
}
