use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use crate::{
    settings::Settings,
    states::{
        events::Events,
        main_page::{entity::Entity, MainPage},
        options::Options,
        servers_page::ServersPage,
        style::Style,
    },
    ui::colors::ThemeColors,
};

pub mod events;
pub mod main_page;
pub mod options;
pub mod servers_page;
pub mod style;

/// Main states of data for appliation
#[derive(Clone, Debug)]
pub struct States {
    pub current_page: Page,
    pub main_page: MainPage,
    pub servers_page: ServersPage,
    pub style: Style,
    pub options: Options,
    pub events: Arc<Mutex<Events>>,
}

impl From<&Settings> for States {
    /// Convertin from Settings to States
    fn from(value: &Settings) -> Self {
        Self {
            current_page: Page::MAIN,
            main_page: MainPage::from(value),
            servers_page: ServersPage::from(value),
            style: Style::from(&value.ui),
            options: Options::from(&value.options),
            events: Arc::new(Mutex::new(Events::new())),
        }
    }
}

impl States {
    /// Log Event for Main mage - Level Info
    pub fn event_info(&mut self, msg: &String) {
        self.events.lock().unwrap().event_info(msg);
    }

    /// Log Event for Main mage - Level Warning
    pub fn event_warning(&mut self, msg: &String) {
        self.events.lock().unwrap().event_warning(msg);
    }

    /// Log Event for Main mage - Level Error
    pub fn event_error(&mut self, msg: &String) {
        self.events.lock().unwrap().event_error(msg);
    }

    /// Clear all Events
    pub fn clear_events(&mut self) {
        self.events.lock().unwrap().clear_events();
    }

    /// Process Entities after save - removing chage status
    pub fn on_save_complete(&mut self) {
        for i in 0..self.main_page.entities.len() {
            match &mut self.main_page.entities[i] {
                Entity::COLLECTION(collection) => collection.on_save(),
                Entity::REQUEST(request) => request.on_save(),
            }
        }

        for i in 0..self.servers_page.ws_servers.len() {
            self.servers_page.ws_servers[i].on_save();
        }
        for i in 0..self.servers_page.http_servers.len() {
            self.servers_page.http_servers[i].on_save();
        }
    }

    /// Load settings from path.
    /// Replace partialy currrent states
    pub fn load(&mut self, file_path: Option<PathBuf>) {
        let settings = match Settings::dyn_load(file_path) {
            Ok(val) => val,
            Err(err) => {
                self.event_error(&err);
                return;
            }
        };

        let new_states: Self = Self::from(&settings);
        self.style = new_states.style;
        self.options = new_states.options;
        self.main_page = new_states.main_page;
    }

    /// Saving all data and mark changed entities to unchanged
    pub fn save(&mut self, save_to_path: Option<PathBuf>) {
        match Settings::from(&*self).save(save_to_path) {
            Ok(_) => {
                self.event_info(&"Settings [all] save complete successful".into());
                self.on_save_complete();
            }
            Err(err) => self.event_error(&err),
        };
    }

    /// Update all planned changes for States Data, for next Frame
    pub fn update(&mut self) {
        let move_done = self.main_page.update_request_move();

        let dnd_done = self.main_page.update_dnd();

        let deletion_done = self.main_page.delete_marked_entity();

        if move_done || deletion_done || dnd_done {
            self.save_original(None);
        }
    }

    /// Save data with original states. Mostly need for savings on moved entity
    pub fn save_original(&mut self, save_to_path: Option<PathBuf>) {
        match Settings::from_original(&*self).save(save_to_path) {
            Ok(_) => {
                self.event_info(&"Settings Data [original] save complete successful".into());
                self.on_save_complete();
            }
            Err(err) => self.event_error(&err),
        };
    }

    /// Save data with original states. Mostly need for savings on moved entity
    pub fn save_theme(&mut self, save_to_path: Option<PathBuf>) {
        match Settings::from_original(&*self).save(save_to_path) {
            Ok(_) => {
                self.event_info(&"Settings Theme [original] save complete successful".into());
            }
            Err(err) => self.event_error(&err),
        };
    }

    /// Saving only selected Entity
    pub fn save_selected(&mut self, save_to_path: Option<PathBuf>) {
        if self.current_page == Page::MAIN {
            self.save_selected_for_main_page(save_to_path);
        } else {
            self.save_selected_for_server_page(save_to_path)
        }
    }

    /// Save only currently selected Entity from Main Page
    fn save_selected_for_main_page(&mut self, save_to_path: Option<PathBuf>) {
        let request = self.main_page.selected_request_mut();

        if request.is_some() {
            let request = request.unwrap();

            let backup_original_data = request.original.clone();
            request.on_save();

            let save_result = Settings::from_original(&*self).save(save_to_path);

            if save_result.is_err() {
                let err = save_result.unwrap_err();
                let request = self.main_page.selected_request_mut().unwrap();
                request.original.copy_from_other(&backup_original_data);
                request.is_changed = true;
                self.event_error(&format!("Could not save selected request. Error: {err}"))
            } else {
                self.event_info(&"Settings Data [selected] save complete successful".into());
            }
            return;
        };

        let collection = self.main_page.selected_collection_mut();

        if collection.is_some() {
            let collection = collection.unwrap();

            let backup_original_data = collection.original.clone();
            collection.on_save();

            let save_result = Settings::from_original(&*self).save(save_to_path);

            if save_result.is_err() {
                let err = save_result.unwrap_err();
                let collection = self.main_page.selected_collection_mut().unwrap();
                collection.original.copy_from_other(&backup_original_data);
                collection.is_changed = true;
                self.event_error(&format!("Could not save selected collection. Error: {err}"))
            } else {
                self.event_info(
                    &"Settings save complete successful for selected collection".into(),
                );
            }
            return;
        };
    }

    /// Save only currently selected Entity from Server Page
    fn save_selected_for_server_page(&mut self, save_to_path: Option<PathBuf>) {
        let server = self.servers_page.selected_http_server_mut();

        if server.is_some() {
            let server = server.unwrap();

            let backup_original_data = server.original.clone();
            server.on_save();

            let save_result = Settings::from_original(&*self).save(save_to_path);

            if save_result.is_err() {
                let err = save_result.unwrap_err();
                let server = self.servers_page.selected_http_server_mut().unwrap();
                server.original.copy_from_other(&backup_original_data);
                server.is_changed = true;
                self.event_error(&format!(
                    "Could not save selected HTTP Server. Error: {err}"
                ))
            } else {
                self.event_info(
                    &"Settings Data [selected http server] save complete successful".into(),
                );
            }
            return;
        };

        let server = self.servers_page.selected_ws_server_mut();

        if server.is_some() {
            let server = server.unwrap();

            let backup_original_data = server.original.clone();
            server.on_save();

            let save_result = Settings::from_original(&*self).save(save_to_path);

            if save_result.is_err() {
                let err = save_result.unwrap_err();
                let server = self.servers_page.selected_ws_server_mut().unwrap();
                server.original.copy_from_other(&backup_original_data);
                server.is_changed = true;
                self.event_error(&format!("Could not save selected WS Server. Error: {err}"))
            } else {
                self.event_info(
                    &"Settings Data [selected ws server] save complete successful".into(),
                );
            }
            return;
        };
    }

    pub fn events_count(&self) -> usize {
        self.events.lock().unwrap().len()
    }
}

/// Color Themes for application
#[derive(Debug, Clone)]
pub enum Theme {
    Light(ThemeColors),
    Dark(ThemeColors),
}

/// Application Page Types
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    MAIN,
    SERVER,
}
