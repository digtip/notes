// Prevents additional console window on Windows (debug & release), DO NOT REMOVE!!
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    studymate_lib::run()
}
