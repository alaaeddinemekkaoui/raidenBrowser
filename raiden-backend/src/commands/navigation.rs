use tauri::State;

use crate::core::navigation::{NavigationResponse, validate_url};
use crate::core::tab_manager::TabManager;
use crate::storage::history;

#[tauri::command]
pub fn navigate(state: State<TabManager>, url: String, tab_id: Option<u32>) -> NavigationResponse {
    match validate_url(&url) {
        Ok(normalized_url) => {
            let target_id = tab_id.or_else(|| state.get_active_tab().ok().flatten().map(|t| t.id));

            if let Some(id) = target_id {
                if state.update_tab_url(id, normalized_url.clone()).ok().flatten().is_none() {
                    return NavigationResponse {
                        success: false,
                        url: String::new(),
                        message: "Tab not found".to_string(),
                    };
                }
            }

            let title = normalized_url.clone();
            if let Err(err) = history::add_to_history(normalized_url.clone(), title) {
                return NavigationResponse {
                    success: false,
                    url: String::new(),
                    message: format!("History error: {}", err),
                };
            }

            NavigationResponse {
                success: true,
                url: normalized_url,
                message: "Navigation successful".to_string(),
            }
        }
        Err(err) => NavigationResponse {
            success: false,
            url: String::new(),
            message: err,
        },
    }
}
