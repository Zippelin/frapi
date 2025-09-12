use crate::{
    settings::{servers::ServerTypeSettings, Settings},
    states::servers_page::{
        response_collection::ServerResponsesCollection,
        server::{HttpServer, WsServer},
    },
};

pub mod response_collection;
pub mod server;

#[derive(Clone, Debug)]
pub struct ServersPage {
    // pub servers: Vec<ServerType>,
    pub response_collections: Vec<ServerResponsesCollection>,
    pub selected_server_idx: Option<usize>,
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
            // servers: value
            //     .servers_page
            //     .servers
            //     .iter()
            //     .map(|f| ServerType::from(f))
            //     .collect(),
            ws_servers,
            http_servers,
            response_collections: value
                .servers_page
                .response_collections
                .iter()
                .map(|f| ServerResponsesCollection::from(f))
                .collect(),

            selected_server_idx: None,
        }
    }
}

impl ServersPage {
    pub fn get_selected_server_mut(&mut self) -> Option<&mut ServerType> {
        if let Some(selected_idx) = self.selected_server_idx {
            Some(&mut self.servers[selected_idx])
        } else {
            None
        }
    }
}

// #[derive(Clone, Debug)]
// pub enum ServerType {
//     WS(WsServer),
//     HTTP(HttpServer),
// }

// impl From<&ServerTypeSettings> for ServerType {
//     fn from(value: &ServerTypeSettings) -> Self {
//         match value {
//             ServerTypeSettings::WS(server_settings) => Self::WS(WsServer::from(server_settings)),
//             ServerTypeSettings::HTTP(server_settings) => {
//                 Self::HTTP(HttpServer::from(server_settings))
//             }
//         }
//     }
// }
