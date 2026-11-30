// No console window alongside the app on Windows (macOS only for now, but harmless).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    slidesclub_desktop_lib::run();
}
