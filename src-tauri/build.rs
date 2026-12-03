fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "load_workspace",
            "pick_workspace_folder",
            "save_settings",
            "create_project",
            "add_reference_files",
            "remove_reference_file",
            "send_chat_message",
            "export_deck",
        ])),
    )
    .expect("could not build the Tauri application");
}
