#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod models;
mod render;
mod storage;

use models::{
    AppSettings, ChatMessage, CreateProjectInput, ExportDeckInput, Project, ProjectRecord,
    SaveSettingsInput, SendChatInput, SendChatResult, WorkspaceState,
};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

fn resolve_dirs(app: &tauri::AppHandle) -> Result<(PathBuf, PathBuf), String> {
    let config_dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve config directory: {error}"))?;
    let default_workspace = app
        .path()
        .document_dir()
        .map(|dir| dir.join("Powerplay"))
        .or_else(|_| app.path().app_data_dir().map(|dir| dir.join("workspace")))
        .map_err(|error| format!("Could not resolve default workspace directory: {error}"))?;
    Ok((config_dir, default_workspace))
}

fn load_current_settings(app: &tauri::AppHandle) -> Result<(PathBuf, AppSettings, PathBuf), String> {
    let (config_dir, default_workspace) = resolve_dirs(app)?;
    let settings = storage::load_settings(&config_dir, &default_workspace);
    let workspace_dir = PathBuf::from(&settings.output_folder);
    Ok((config_dir, settings, workspace_dir))
}

#[tauri::command]
async fn load_workspace(app: tauri::AppHandle) -> Result<WorkspaceState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, settings, workspace_dir) = load_current_settings(&app)?;
        let projects = storage::load_all_projects(&workspace_dir)
            .map_err(|error| format!("Could not load workspace projects: {error}"))?;
        let has_api_keys = storage::check_all_api_keys();
        Ok(WorkspaceState {
            settings,
            projects,
            has_api_keys,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn pick_workspace_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app
            .dialog()
            .file()
            .set_title("Choose Powerplay workspace folder")
            .blocking_pick_folder()
        else {
            return Ok(None);
        };
        let path = folder.into_path().map_err(|error| error.to_string())?;
        Ok(Some(path.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn save_settings(
    app: tauri::AppHandle,
    input: SaveSettingsInput,
) -> Result<WorkspaceState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (config_dir, default_workspace) = resolve_dirs(&app)?;
        let output_folder = if input.output_folder.trim().is_empty() {
            default_workspace.to_string_lossy().into_owned()
        } else {
            input.output_folder.trim().to_string()
        };

        let existing = storage::load_settings(&config_dir, &default_workspace);
        let custom_styles = input.custom_styles.unwrap_or(existing.custom_styles);
        let default_theme = if input.default_theme.trim().is_empty() {
            "alpine".to_string()
        } else {
            input.default_theme.trim().to_string()
        };

        let settings = AppSettings {
            ui_theme: if input.ui_theme == "dark" {
                "dark".into()
            } else {
                "light".into()
            },
            provider: input.provider.trim().to_ascii_lowercase(),
            model: input.model.trim().to_string(),
            output_folder: output_folder.clone(),
            default_theme,
            auto_version: input.auto_version,
            ollama_url: input
                .ollama_url
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .unwrap_or("http://127.0.0.1:11434")
                .to_string(),
            custom_styles,
        };

        if input.clear_api_key {
            storage::set_provider_api_key(&settings.provider, "")?;
        } else if let Some(key) = input.api_key.as_deref().filter(|v| !v.trim().is_empty()) {
            storage::set_provider_api_key(&settings.provider, key)?;
        }

        storage::persist_settings(&config_dir, &settings)
            .map_err(|error| format!("Could not save settings: {error}"))?;

        let workspace_dir = PathBuf::from(&output_folder);
        let projects = storage::load_all_projects(&workspace_dir)
            .map_err(|error| format!("Could not load workspace folder: {error}"))?;
        let has_api_keys = storage::check_all_api_keys();

        Ok(WorkspaceState {
            settings,
            projects,
            has_api_keys,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn create_project(
    app: tauri::AppHandle,
    input: CreateProjectInput,
) -> Result<Project, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, _, workspace_dir) = load_current_settings(&app)?;
        storage::create_project_on_disk(
            &workspace_dir,
            &input.title,
            &input.audience,
            &input.theme,
            &input.brief,
            input.custom_style,
        )
        .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn add_reference_files(
    app: tauri::AppHandle,
    project_id: String,
) -> Result<Option<Project>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(files) = app
            .dialog()
            .file()
            .set_title("Attach reference files to project")
            .blocking_pick_files()
        else {
            return Ok(None);
        };
        let mut paths = Vec::new();
        for file in files {
            paths.push(file.into_path().map_err(|error| error.to_string())?);
        }
        if paths.is_empty() {
            return Ok(None);
        }
        let (_, _, workspace_dir) = load_current_settings(&app)?;
        let project_dir = storage::find_project_dir_by_id(&workspace_dir, &project_id)
            .map_err(|error| error.to_string())?;
        let updated = storage::copy_references_into_project(&project_dir, &paths)
            .map_err(|error| format!("Could not copy reference files: {error}"))?;
        Ok(Some(updated))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn remove_reference_file(
    app: tauri::AppHandle,
    project_id: String,
    ref_id: String,
) -> Result<Project, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, _, workspace_dir) = load_current_settings(&app)?;
        let project_dir = storage::find_project_dir_by_id(&workspace_dir, &project_id)
            .map_err(|error| error.to_string())?;
        storage::delete_reference_from_project(&project_dir, &ref_id)
            .map_err(|error| format!("Could not remove reference file: {error}"))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn send_chat_message(
    app: tauri::AppHandle,
    input: SendChatInput,
) -> Result<SendChatResult, String> {
    let prompt = input.prompt.trim().to_string();
    if prompt.is_empty() {
        return Err("Enter a prompt before sending.".into());
    }

    let (_, settings, workspace_dir) = load_current_settings(&app)?;
    let project_dir = storage::find_project_dir_by_id(&workspace_dir, &input.project_id)
        .map_err(|error| error.to_string())?;
    let project = storage::load_project_from_dir(&project_dir)
        .map_err(|error| format!("Could not read project: {error}"))?;

    let resolved_custom_style = input.custom_style.or_else(|| {
        settings
            .custom_styles
            .iter()
            .find(|style| style.id == input.theme)
            .map(|style| style.tokens.clone())
    });

    let base_output = match input.base_output_id.as_deref() {
        Some(id) => Some(
            project.outputs.iter().find(|output| output.id == id)
                .ok_or("The selected presentation version could not be found.")?,
        ),
        None => project.outputs.first(),
    };
    let generated = ai::generate_deck(
        &settings, &project, &project_dir, base_output, &prompt, &input.theme, resolved_custom_style,
    )
    .await?;

    let parent_version = base_output.map(|output| format!("v{:03}", output.number));

    let write_dir = project_dir.clone();
    let user_prompt = prompt.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let output = storage::write_project_version(
            &write_dir,
            &generated.deck,
            "ai",
            &generated.summary,
            parent_version,
        )
        .map_err(|error| format!("Could not save generated version: {error}"))?;

        let raw = fs::read_to_string(write_dir.join("project.json"))
            .map_err(|error| format!("Could not read project.json: {error}"))?;
        let mut record: ProjectRecord =
            serde_json::from_str(&raw).map_err(|error| error.to_string())?;

        let stamp = storage::now_unix_seconds().unwrap_or(0);
        let time_label = format!("v{:03}", output.number);
        record.theme = generated.deck.theme.clone();
        record.updated_at = format!("Updated · {time_label}");
        record.messages.push(ChatMessage {
            id: format!("msg-u-{stamp}"),
            role: "user".into(),
            text: user_prompt,
            timestamp: time_label.clone(),
            output_id: None,
        });
        record.messages.push(ChatMessage {
            id: format!("msg-a-{stamp}"),
            role: "assistant".into(),
            text: generated.reply,
            timestamp: time_label,
            output_id: Some(output.id.clone()),
        });

        storage::save_project_record(&write_dir, &record)
            .map_err(|error| format!("Could not update project.json: {error}"))?;
        let updated_project = storage::load_project_from_dir(&write_dir)
            .map_err(|error| format!("Could not reload project: {error}"))?;

        Ok(SendChatResult {
            project: updated_project,
            output,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn export_deck(
    app: tauri::AppHandle,
    deck: ExportDeckInput,
) -> Result<Option<String>, String> {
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
        storage::write_exported_version(&folder, &deck)
            .map(|path| Some(path.to_string_lossy().into_owned()))
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            load_workspace,
            pick_workspace_folder,
            save_settings,
            create_project,
            add_reference_files,
            remove_reference_file,
            send_chat_message,
            export_deck
        ])
        .run(tauri::generate_context!())
        .expect("could not start Powerplay");
}
