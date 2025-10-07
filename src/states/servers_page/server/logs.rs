use std::fmt::Display;

use chrono::Local;

#[derive(Clone, Debug)]
pub struct ServerLogMessage {
    pub time: String,
    pub msg: String,
}

impl ServerLogMessage {
    pub fn new(msg: String) -> Self {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();
        let timestamp = timestamp[0..timestamp.len() - 6].to_string();
        Self {
            time: timestamp,
            msg,
        }
    }
}

impl Display for ServerLogMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}   {}", self.time, self.msg)
    }
}

#[derive(Clone, Debug)]
pub struct ServerLogs {
    pub list: Vec<ServerLogMessage>,
}

impl ServerLogs {
    pub fn new() -> Self {
        Self { list: vec![] }
    }

    pub fn push(&mut self, msg: String) {
        self.list.push(ServerLogMessage::new(msg));
    }

    pub fn append(&mut self, msgs: Vec<ServerLogMessage>) {
        let mut msgs = msgs;
        self.list.append(&mut msgs);
    }
}

impl Display for ServerLogs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string: Vec<String> = self.list.iter().map(|f| f.to_string()).rev().collect();
        let string = string.join("\n");
        write!(f, "{}", string)
    }
}
