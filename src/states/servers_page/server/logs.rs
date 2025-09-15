use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct ServerLogMessage {
    pub time: String,
    pub msg: String,
}

impl ServerLogMessage {
    pub fn new(time: String, msg: String) -> Self {
        Self { time, msg }
    }
}

#[derive(Clone, Debug)]
pub struct ServerLogs {
    pub list: Arc<Mutex<Vec<ServerLogMessage>>>,
}

impl ServerLogs {
    pub fn new() -> Self {
        Self {
            list: Arc::new(Mutex::new(vec![])),
        }
    }

    pub fn add(&self, msg: ServerLogMessage) {
        self.list.lock().unwrap().push(msg);
    }
}
