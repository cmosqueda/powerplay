#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri_plugin_dialog::DialogExt;

const STYLES: &str = include_str!("../../web/deck/styles.css");
const PLAYER: &str = include_str!("../../web/deck/slides.js");
const COVER: &[u8] = include_bytes!("../../web/deck/assets/summit.jpg");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Deck {
    title: String,
    is_sample: bool,
    includes_cover: bool,
    html: String,
    source_json: String,
}

fn write_version(root: &Path, deck: &Deck) -> io::Result<PathBuf> {
    let project = if deck.is_sample {
        root.join("The next market")
    } else {
        let sanitized: String = deck.title.chars().take(80)
            .map(|character| if character.is_alphanumeric() { character } else { ' ' })
            .collect();
        let title = sanitized.split_whitespace().collect::<Vec<_>>().join(" ");
        let title = if title.is_empty() { "Untitled" } else { &title };
        root.join(format!("Draft - {title}"))
    };
    match fs::create_dir(&project) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(&project)?.file_type().is_dir() {
                return Err(error);
            }
        }
        Err(error) => return Err(error),
    }
    let staging = tempfile::Builder::new()
        .prefix(".powerplay-")
        .tempdir_in(&project)?;
    let folder = staging.path();
    if deck.includes_cover {
        fs::create_dir(folder.join("assets"))?;
        fs::write(folder.join("assets/summit.jpg"), COVER)?;
    }
    fs::write(folder.join("index.html"), &deck.html)?;
    fs::write(folder.join("styles.css"), STYLES)?;
    fs::write(folder.join("slides.js"), PLAYER)?;
    fs::write(folder.join("deck.json"), &deck.source_json)?;

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();
    for number in 1..=u32::MAX {
        let version = format!("v{number:03}");
        let destination = project.join(&version);
        if destination.symlink_metadata().is_ok() {
            continue;
        }
        let metadata = serde_json::json!({
            "schemaVersion": 1,
            "version": version,
            "source": if deck.is_sample { "sample" } else { "draft" },
            "createdAtUnixSeconds": created_at,
            "parentVersion": null
        });
        fs::write(folder.join("version.json"), serde_json::to_vec_pretty(&metadata)?)?;
        match fs::rename(folder, &destination) {
            Ok(()) => return Ok(destination.join("index.html")),
            Err(_) if destination.symlink_metadata().is_ok() => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("The presentation has reached its version limit."))
}

#[tauri::command]
async fn export_deck(app: tauri::AppHandle, deck: Deck) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app
            .dialog()
            .file()
            .set_title("Choose a presentation output folder")
            .blocking_pick_folder()
        else {
            return Ok(None);
        };
        let folder = folder.into_path().map_err(|error| error.to_string())?;
        write_version(&folder, &deck)
            .map(|path| Some(path.to_string_lossy().into_owned()))
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![export_deck])
        .run(tauri::generate_context!())
        .expect("could not start Powerplay");
}
