fn main() {
    // The app's own commands, so each window can be granted only the one it needs
    // (capabilities/): the first screen opens Sessions; the Audience view only talks back.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&["open_session", "desktop_message", "start_drag", "leave_fullscreen", "close_window"]),
    ))
    .expect("the build script");
}
