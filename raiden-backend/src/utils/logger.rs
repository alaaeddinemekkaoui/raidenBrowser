use std::fs::OpenOptions;
use std::io::Write;
use chrono::Local;
use std::sync::Mutex;

lazy_static::lazy_static! {
    static ref LOGGER: Mutex<Option<std::fs::File>> = Mutex::new(None);
}

pub fn init_logger() -> Result<(), Box<dyn std::error::Error>> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("raiden.log")?;
    
    let mut logger = LOGGER.lock().unwrap();
    *logger = Some(file);
    Ok(())
}

pub fn log(level: &str, message: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let log_message = format!("[{}] {}: {}\n", timestamp, level, message);
    
    if let Ok(mut logger) = LOGGER.lock() {
        if let Some(ref mut file) = *logger {
            let _ = file.write_all(log_message.as_bytes());
        }
    }
}

pub fn info(message: &str) {
    log("INFO", message);
}

pub fn warn(message: &str) {
    log("WARN", message);
}

pub fn error(message: &str) {
    log("ERROR", message);
}
