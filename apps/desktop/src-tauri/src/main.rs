// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Started by Chrome/Edge as the extension's Native Messaging host: relay only, no UI.
    if openpassword_desktop_lib::native_host::is_host_invocation() {
        openpassword_desktop_lib::native_host::run();
        return;
    }
    openpassword_desktop_lib::run()
}
