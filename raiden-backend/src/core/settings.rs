use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub search_engine: String,
    pub startup_page: String,
    pub font_size: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "dark".to_string(),
            search_engine: "google".to_string(),
            startup_page: "raiden://home".to_string(),
            font_size: "medium".to_string(),
        }
    }
}

fn settings_path() -> PathBuf {
    let mut path = std::env::current_dir().unwrap();
    path.push("data");
    fs::create_dir_all(&path).ok();
    path.push("settings.json");
    path
}

pub fn load_settings() -> Result<Settings, Box<dyn std::error::Error>> {
    let path = settings_path();
    
    if !path.exists() {
        let settings = Settings::default();
        save_settings(&settings)?;
        return Ok(settings);
    }
    
    let content = fs::read_to_string(&path)?;
    let settings: Settings = serde_json::from_str(&content)?;
    Ok(settings)
}

pub fn save_settings(settings: &Settings) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings_path();
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(&path, json)?;
    Ok(())
}

pub fn update_settings(
    theme: Option<String>,
    search_engine: Option<String>,
    startup_page: Option<String>,
    font_size: Option<String>,
) -> Result<Settings, Box<dyn std::error::Error>> {
    let mut settings = load_settings()?;
    
    if let Some(t) = theme {
        settings.theme = t;
    }
    if let Some(e) = search_engine {
        settings.search_engine = e;
    }
    if let Some(p) = startup_page {
        settings.startup_page = p;
    }
    if let Some(f) = font_size {
        settings.font_size = f;
    }
    
    save_settings(&settings)?;
    Ok(settings)
}
