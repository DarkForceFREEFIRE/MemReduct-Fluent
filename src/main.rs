#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod memory;
mod startup;
mod tray_icon;
mod ui;

use windows_reactor::App;

fn main() {
    App::run_application::<app::MemReductApp>(()).unwrap();
}