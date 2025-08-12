use chrono::{DateTime, Local};
use std::vec::IntoIter;

#[derive(Debug, Clone)]
pub struct Events {
    items: Vec<Event>,
}

impl Events {
    pub fn new() -> Self {
        Self { items: vec![] }
    }
    pub fn event_info(&mut self, msg: &String) {
        self.items.push(Event::info(msg));
    }

    pub fn event_warning(&mut self, msg: &String) {
        self.items.push(Event::warning(msg));
    }

    pub fn event_error(&mut self, msg: &String) {
        self.items.push(Event::error(msg));
    }

    pub fn clear_events(&mut self) {
        self.items.clear();
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn get(&self, i: usize) -> &Event {
        &self.items[i]
    }
}

impl IntoIterator for Events {
    type Item = Event;

    type IntoIter = IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Events across application
#[derive(Debug, Clone)]
pub enum Event {
    Info(EventData),
    Warning(EventData),
    Error(EventData),
}

impl Event {
    pub fn info(msg: &String) -> Self {
        Self::Info(EventData {
            message: msg.clone(),
            timestamp: Local::now(),
        })
    }
    pub fn warning(msg: &String) -> Self {
        Self::Warning(EventData {
            message: msg.clone(),
            timestamp: Local::now(),
        })
    }
    pub fn error(msg: &String) -> Self {
        Self::Error(EventData {
            message: msg.clone(),
            timestamp: Local::now(),
        })
    }

    pub fn get_data(&self) -> &EventData {
        match self {
            Event::Info(event_data) => event_data,
            Event::Warning(event_data) => event_data,
            Event::Error(event_data) => event_data,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EventData {
    pub message: String,
    pub timestamp: DateTime<Local>,
}
