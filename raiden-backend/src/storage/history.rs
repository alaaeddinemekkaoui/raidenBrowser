use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use chrono::Local;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub url: String,
    pub title: String,
    pub timestamp: String,
    pub visit_count: u32,
}

fn history_path() -> PathBuf {
    let mut path = std::env::current_dir().unwrap();
    path.push("data");
    fs::create_dir_all(&path).ok();
    path.push("history.json");
    path
}

pub fn add_to_history(url: String, title: String) -> Result<(), Box<dyn std::error::Error>> {
    let path = history_path();
    let mut history: Vec<HistoryItem> = if path.exists() {
        let content = fs::read_to_string(&path)?;
        serde_json::from_str(&content)?
    } else {
        Vec::new()
    };

    let timestamp = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    
    // Check if URL already exists
    if let Some(item) = history.iter_mut().find(|h| h.url == url) {
        item.visit_count += 1;
        item.timestamp = timestamp;
    } else {
        history.push(HistoryItem {
            url,
            title,
            timestamp,
            visit_count: 1,
        });
    }

    // Keep only last 500 items
    const HISTORY_LIMIT: usize = 500;
    if history.len() > HISTORY_LIMIT {
        history = history[history.len() - HISTORY_LIMIT..].to_vec();
    }

    let json = serde_json::to_string_pretty(&history)?;
    fs::write(&path, json)?;
    Ok(())
}

pub fn get_history() -> Result<Vec<HistoryItem>, Box<dyn std::error::Error>> {
    let path = history_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    
    let content = fs::read_to_string(&path)?;
    let history: Vec<HistoryItem> = serde_json::from_str(&content)?;
    Ok(history)
}

pub fn clear_history() -> Result<(), Box<dyn std::error::Error>> {
    let path = history_path();
    fs::write(&path, "[]")?;
    Ok(())
}
