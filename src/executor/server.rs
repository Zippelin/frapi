use std::sync::mpsc::{channel, Receiver, Sender};

use rocket::{
    http::Method,
    route::{self, Outcome},
    Config, Data, Request, Route,
};
use tokio::task::JoinHandle;

use crate::states::servers_page::server::HttpServerData;

pub enum ServerMessage {
    Stoped,
    Text(String),
}

impl ServerMessage {
    pub fn text(text: String) -> Self {
        Self::Text(text)
    }
}

/// Executor for Http server
/// Launch Http server base on Rocker in sevarate thread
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
            routes.push(Route::new(endpoint.method.into(), &endpoint.uri, test));
        }

        let mount = rocket::custom(config).mount(server_data.base_uri, routes);

        let result = mount.launch().await;

        if let Err(err) = result {
            let _ = message_sender.send(ServerMessage::text(format!("Server error: {}", err)));
        }
        let _ = message_sender.send(ServerMessage::Stoped);
        let _ = message_sender.send(ServerMessage::text(format!("Server thread stopped")));
    }

    // Read Http server state
    // Return is_stoped - signal from server that it stops, vec[] of text messages from server
    pub fn read_state(&mut self) -> (bool, Vec<String>) {
        let mut text_result = vec![];
        let mut is_stoped = false;

        if let Some(receiver) = &self.message_receiver {
            loop {
                match receiver.try_recv() {
                    Ok(val) => match val {
                        ServerMessage::Stoped => is_stoped = true,
                        ServerMessage::Text(text) => text_result.push(text),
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
            text_result.push("Detected: Server stop".into());
        }

        (is_stoped, text_result)
    }
}

impl Clone for HttpServerExecutor {
    fn clone(&self) -> Self {
        Self::new()
    }
}

fn test<'r>(req: &'r Request, _: Data<'r>) -> route::BoxFuture<'r> {
    Outcome::from(req, "Hello!").pin()
}

fn validate_mount_path(path: &String) -> bool {
    if !path.starts_with("/") || path.contains("\\") {
        return false;
    }

    true
}
