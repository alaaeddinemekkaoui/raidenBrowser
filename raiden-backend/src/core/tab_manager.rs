use super::browser::{BrowserState, Tab};
use std::sync::Mutex;

pub struct TabManager {
    state: Mutex<BrowserState>,
}

impl TabManager {
    pub fn new() -> Self {
        TabManager {
            state: Mutex::new(BrowserState::default()),
        }
    }

    pub fn create_tab(&self, url: String) -> Result<Tab, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.create_tab(url))
    }

    pub fn close_tab(&self, id: u32) -> Result<bool, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.close_tab(id))
    }

    pub fn get_tabs(&self) -> Result<Vec<Tab>, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.tabs.clone())
    }

    pub fn get_active_tab(&self) -> Result<Option<Tab>, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.get_active_tab().cloned())
    }

    pub fn set_active_tab(&self, id: u32) -> Result<Option<Tab>, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.set_active_tab(id))
    }

    pub fn update_tab_url(&self, id: u32, url: String) -> Result<Option<Tab>, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.update_tab_url(id, url))
    }
}
