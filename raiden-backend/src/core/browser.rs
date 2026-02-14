use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: u32,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: u32,
    pub next_tab_id: u32,
}

impl Default for BrowserState {
    fn default() -> Self {
        BrowserState {
            tabs: Vec::new(),
            active_tab_id: 0,
            next_tab_id: 1,
        }
    }
}

impl BrowserState {
    pub fn create_tab(&mut self, url: String) -> Tab {
        let tab = Tab {
            id: self.next_tab_id,
            title: "New Tab".to_string(),
            url,
            favicon: None,
        };
        self.tabs.push(tab.clone());
        self.next_tab_id += 1;
        self.active_tab_id = tab.id;
        tab
    }

    pub fn close_tab(&mut self, id: u32) -> bool {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            self.tabs.remove(pos);
            if self.active_tab_id == id && !self.tabs.is_empty() {
                self.active_tab_id = self.tabs[0].id;
            }
            true
        } else {
            false
        }
    }

    pub fn get_active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn set_active_tab(&mut self, id: u32) -> Option<Tab> {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab_id = id;
            return self.tabs.iter().find(|t| t.id == id).cloned();
        }
        None
    }

    pub fn update_tab_url(&mut self, id: u32, url: String) -> Option<Tab> {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.url = url.clone();
            tab.title = derive_title(&url);
            return Some(tab.clone());
        }
        None
    }
}

fn derive_title(url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            return host.to_string();
        }
    }
    url.to_string()
}
