#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod core;
mod protocols;
mod commands;
mod storage;
mod network;
mod utils;

use tauri::{CustomMenuItem, Menu, MenuItem, Submenu};

use crate::core::tab_manager::TabManager;

fn main() {
    let ctx = tauri::generate_context!();
    
    // Create menu
    let quit = CustomMenuItem::new("quit", "Quit");
    let new_tab = CustomMenuItem::new("new_tab", "New Tab (Ctrl+T)");
    let file_menu = Submenu::new("File", Menu::new()
        .add_item(new_tab)
        .add_native_item(MenuItem::Separator)
        .add_item(quit));
    
    let help = CustomMenuItem::new("help", "About Raiden");
    let help_menu = Submenu::new("Help", Menu::new()
        .add_item(help));
    
    let menu = Menu::new()
        .add_submenu(file_menu)
        .add_submenu(help_menu);
    
    tauri::Builder::default()
        .menu(menu)
        .manage(TabManager::new())
        .register_uri_scheme_protocol("raiden", protocols::router::handle)
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::navigation::navigate,
            commands::tabs::create_tab,
            commands::tabs::close_tab,
            commands::tabs::get_tabs,
            commands::history::get_history,
        ])
        .run(ctx)
        .expect("error while running tauri application");
}
