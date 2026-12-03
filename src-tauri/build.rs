fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["export_deck"])),
    )
    .expect("could not build the Tauri application");
}
