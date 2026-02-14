use crate::core::browser::Tab;
use crate::core::tab_manager::TabManager;
use tauri::State;

#[tauri::command]
pub fn create_tab(state: State<TabManager>, url: String) -> Result<Tab, String> {
    state.create_tab(url)
}

#[tauri::command]
pub fn close_tab(state: State<TabManager>, id: u32) -> Result<bool, String> {
    state.close_tab(id)
}

#[tauri::command]
pub fn get_tabs(state: State<TabManager>) -> Result<Vec<Tab>, String> {
    state.get_tabs()
}
