use crate::states::servers_page::server::{HttpServer, WsServer};

/// Index representations of filtered Server WS or HTTP
#[derive(Clone, Debug)]
pub struct FilteredEntity {
    // index of server in vec
    pub server_idx: usize,
    //  index of data collection in vec
    pub response_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct FilteredEntities {
    pub ws_items: Vec<FilteredEntity>,
    pub http_items: Vec<FilteredEntity>,
}

impl FilteredEntities {
    pub fn new() -> Self {
        Self {
            ws_items: vec![],
            http_items: vec![],
        }
    }

    pub fn from_ws_http_servers(
        ws_servers: &Vec<WsServer>,
        http_servers: &Vec<HttpServer>,
    ) -> Self {
        let mut ws_servers_filtered = vec![];

        for (i, server) in ws_servers.iter().enumerate() {
            ws_servers_filtered.push(FilteredEntity {
                server_idx: i,
                response_ids: server.draft.responses.keys().map(|f| f.clone()).collect(),
            });
        }

        let mut http_servers_filtered = vec![];

        for (i, server) in http_servers.iter().enumerate() {
            http_servers_filtered.push(FilteredEntity {
                server_idx: i,
                response_ids: server.draft.responses.keys().map(|f| f.clone()).collect(),
            });
        }

        Self {
            ws_items: ws_servers_filtered,
            http_items: http_servers_filtered,
        }
    }

    pub fn add_ws(&mut self, server_idx: usize, response_id: Option<&String>) {
        for server in &mut self.ws_items {
            if server.server_idx == server_idx {
                // if have server_idx - add collection_id
                if let Some(response_id) = response_id {
                    if !server.response_ids.contains(response_id) {
                        server.response_ids.push(response_id.clone());
                        return;
                    }
                };
                return;
            }
        }

        // if dont have server_idx - adding
        let mut new_server = FilteredEntity {
            server_idx: server_idx,
            response_ids: vec![],
        };

        if let Some(response_id) = response_id {
            new_server.response_ids.push(response_id.clone());
        }
        self.ws_items.push(new_server);
    }

    pub fn add_http(&mut self, server_idx: usize, response_id: Option<&String>) {
        for server in &mut self.http_items {
            if server.server_idx == server_idx {
                // if have server_idx - add collection_id
                if let Some(response_id) = response_id {
                    if !server.response_ids.contains(response_id) {
                        server.response_ids.push(response_id.clone());
                        return;
                    }
                };
                return;
            }
        }

        // if dont have server_idx - adding
        let mut new_server = FilteredEntity {
            server_idx: server_idx,
            response_ids: vec![],
        };

        if let Some(response_id) = response_id {
            new_server.response_ids.push(response_id.clone());
        }
        self.http_items.push(new_server);
    }

    pub fn filtered_ws_server(&self, server_idx: usize) -> Option<&FilteredEntity> {
        for ws_server in &self.ws_items {
            if ws_server.server_idx == server_idx {
                return Some(&ws_server);
            }
        }
        None
    }

    pub fn filtered_http_server(&self, server_idx: usize) -> Option<&FilteredEntity> {
        for http_server in &self.http_items {
            if http_server.server_idx == server_idx {
                return Some(&http_server);
            }
        }
        None
    }
}
