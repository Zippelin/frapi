use std::{
    collections::HashMap,
    sync::mpsc::{channel, Receiver, Sender},
};

use rocket::{
    catch, catchers,
    http::Status,
    response::status::Custom,
    route::{Handler, Outcome},
    serde::json::json,
    Config, Data, Request, Route,
};
use serde_json::Value;
use tokio::task::JoinHandle;

use crate::states::servers_page::server::{
    endpoint::ServerEndpoint, logs::ServerLogMessage, response::ServerResponse,
    selector::ResponseSelectorType, HttpServerData,
};

pub enum ServerMessage {
    Stoped,
    Text(ServerLogMessage),
}

impl ServerMessage {
    pub fn text(text: String) -> Self {
        Self::Text(ServerLogMessage::new(text))
    }
}

/// Executor for Http server
/// Launch Http server based on Rocket in separate thread
#[derive(Debug)]
pub struct HttpServerExecutor {
    // Handler for http server thread
    handler: Option<JoinHandle<()>>,
    // queue for received messaged from server thread
    message_receiver: Option<Receiver<ServerMessage>>,
}

impl HttpServerExecutor {
    pub fn new() -> Self {
        Self {
            handler: None,
            message_receiver: None,
        }
    }

    pub fn run(&mut self, server_data: &HttpServerData) {
        let (sender, receiver) = channel::<ServerMessage>();

        self.message_receiver = Some(receiver);
        self.handler = Some(tokio::spawn(Self::run_thread(server_data.clone(), sender)));
    }

    pub fn stop(&mut self) {
        let handler = self.handler.take();
        if let Some(h) = handler {
            h.abort();
        }
    }

    /// Run Rocket server in separate thread
    async fn run_thread(server_data: HttpServerData, message_sender: Sender<ServerMessage>) {
        let _ = message_sender.send(ServerMessage::text(format!(
            "Starting server:\n>>address: 127.0.0.1\n>>port: {}\n>>uri: {}",
            server_data.port, server_data.base_uri,
        )));
        let config = Config::figment().merge(("port", server_data.port.parse::<usize>().unwrap()));

        let mount_path_is_valid = validate_mount_path(&server_data.base_uri);

        if !mount_path_is_valid {
            let _ = message_sender.send(ServerMessage::Stoped);
            let _ =
                message_sender.send(ServerMessage::text(format!("Server mount URI is invalid")));
            return;
        }
        // let mut mount = rocket::custom(config);

        let mut routes: Vec<Route> = vec![];

        for endpoint in server_data.endpoints {
            if !validate_mount_path(&endpoint.uri) {
                continue;
            };

            routes.push(Route::new(
                endpoint.method.into(),
                &endpoint.uri,
                CustomHandler {
                    endpoints: endpoint.clone(),
                    responses: server_data.responses.clone(),
                    message_queue: message_sender.clone(),
                },
            ));
        }

        let mount = rocket::custom(config).mount(server_data.base_uri.clone(), routes);

        let result: Result<rocket::Rocket<rocket::Ignite>, rocket::Error> = mount.launch().await;

        if let Err(err) = result {
            let _ = message_sender.send(ServerMessage::text(format!("Server error: {}", err)));
        }
        let _ = message_sender.send(ServerMessage::Stoped);
        let _ = message_sender.send(ServerMessage::text(format!("Server thread stopped")));
    }

    /// Read Http server state
    /// Return is_stoped - signal from server that it stops, vec[] of text messages from server
    pub fn read_state(&mut self) -> (bool, Vec<ServerLogMessage>) {
        let mut text_result = vec![];
        let mut is_stoped = false;

        if let Some(receiver) = &self.message_receiver {
            loop {
                match receiver.try_recv() {
                    Ok(val) => match val {
                        ServerMessage::Stoped => is_stoped = true,
                        ServerMessage::Text(msg) => text_result.push(msg),
                    },
                    Err(_) => break,
                }
            }
        } else {
            is_stoped = true
        };

        if let Some(handler) = &mut self.handler {
            if handler.is_finished() {
                is_stoped = true
            }
        }

        if is_stoped && self.handler.is_some() {
            self.handler = None;
            text_result.push(ServerLogMessage::new("Detected: Server stop".to_string()));
        }

        (is_stoped, text_result)
    }
}

impl Clone for HttpServerExecutor {
    fn clone(&self) -> Self {
        Self::new()
    }
}

// fn test<'r>(req: &'r Request, _: Data<'r>) -> route::BoxFuture<'r> {
//     Outcome::from(req, "Hello!").pin()
// }

/// Cutom handler to decide response strategy
#[derive(Clone)]
pub struct CustomHandler {
    endpoints: ServerEndpoint,
    responses: HashMap<String, ServerResponse>,
    message_queue: Sender<ServerMessage>,
}

#[rocket::async_trait]
impl Handler for CustomHandler {
    async fn handle<'r>(&self, req: &'r Request<'_>, data: Data<'r>) -> Outcome<'r> {
        let endpoint = self.endpoints.clone();
        let responses = self.responses.clone();

        let _ = self.message_queue.send(ServerMessage::text(format!(
            "Start Selector for Endpoint - {}; Method - {}",
            endpoint.uri, endpoint.method
        )));

        for selector in endpoint.response_selectors {
            match selector.selector_type {
                ResponseSelectorType::Header => {
                    let _ = self.message_queue.send(ServerMessage::text(format!(
                        "Selector Type - By Header Key-Value",
                    )));
                    let found_values = req.headers().get(&selector.key);

                    for found_value in found_values {
                        if found_value == selector.value {
                            let _ = self.message_queue.send(ServerMessage::text(format!(
                                "Selector Key-Value found value - {{{}:{}}}",
                                selector.key, found_value
                            )));
                            if let Some(response_data) = responses.get(&selector.response_id) {
                                let _ = self.message_queue.send(ServerMessage::text(format!(
                                    "Selector {{{}:{}}} - Found Response Id {}",
                                    selector.key, found_value, selector.response_id
                                )));
                                let value: Value = response_data.into();
                                let formated_string = serde_json::to_string_pretty(&value);

                                if let Ok(string) = formated_string {
                                    let _ = self.message_queue.send(ServerMessage::text(format!(
                                        "Selector {{{}:{}}} Response Id {} - Converted to pretty string Success",
                                        selector.key, found_value, selector.response_id
                                    )));
                                    // TODO: добавить генерацию статус кодов
                                    return Outcome::from(
                                        req,
                                        Custom(Status { code: 201 }, string),
                                    );
                                }
                            };
                        }
                    }
                }
                ResponseSelectorType::Body => {
                    let _ = self.message_queue.send(ServerMessage::text(format!(
                        "Selector Type - By Body Key-Value",
                    )));

                    return Outcome::error(Status::NotFound);
                }
                ResponseSelectorType::QueryString => {
                    let _ = self.message_queue.send(ServerMessage::text(format!(
                        "Selector Type - By QueryString Key-Value",
                    )));
                    return Outcome::error(Status::NotFound);
                }
            }
        }

        let _ = self.message_queue.send(ServerMessage::text(format!(
            "No Selectors matching the conditions were found"
        )));
        Outcome::error(Status::NotFound)
    }
}

/// Validator for endpoint path
fn validate_mount_path(path: &String) -> bool {
    if !path.starts_with("/") || path.contains("\\") {
        return false;
    }
    true
}
