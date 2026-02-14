use crate::core::settings::{Settings, load_settings, update_settings};

#[tauri::command]
pub fn get_settings() -> Result<Settings, String> {
    match load_settings() {
        Ok(s) => Ok(s),
        Err(e) => Err(format!("Failed to load settings: {}", e)),
    }
}

#[tauri::command]
pub fn save_settings(
    theme: Option<String>,
    search_engine: Option<String>,
    startup_page: Option<String>,
    font_size: Option<String>,
) -> Result<Settings, String> {
    match update_settings(theme, search_engine, startup_page, font_size) {
        Ok(s) => Ok(s),
        Err(e) => Err(format!("Failed to save settings: {}", e)),
    }
}
