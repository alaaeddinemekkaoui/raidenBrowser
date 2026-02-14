use crate::storage::history::{self, HistoryItem};

#[tauri::command]
pub fn get_history() -> Result<Vec<HistoryItem>, String> {
    history::get_history().map_err(|e| e.to_string())
}
