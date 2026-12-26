//! Desktop binary entry point for Levi.

// Prevents an additional console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    levi_desktop_lib::run();
}
