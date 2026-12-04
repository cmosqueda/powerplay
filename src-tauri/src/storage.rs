use crate::models::{
    AppSettings, ChatMessage, Deck, DeckStyleTokens, ExportDeckInput, OutputVersion, Project,
    ProjectRecord, ReferenceFile, Slide, SlideItem, VersionMetadata,
};
use crate::render::{normalize_theme, render_deck_html, DECK_COVER, DECK_PLAYER, DECK_STYLES};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const KEYRING_SERVICE: &str = "com.powerplay.studio";
const PROVIDERS: [&str; 4] = ["openai", "anthropic", "gemini", "local"];
const MAX_TEXT_PREVIEW_BYTES: usize = 65_536;
const MAX_TEXT_PREVIEW_CHARS: usize = 8_000;

pub fn now_unix_seconds() -> io::Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs())
}

pub fn now_label() -> String {
    let secs = now_unix_seconds().unwrap_or(0);
    format!("Saved #{secs}")
}

pub fn sanitize_title_for_folder(title: &str) -> String {
    let sanitized: String = title
        .chars()
        .take(80)
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect();
    let collapsed = sanitized.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        "Untitled".to_string()
    } else {
        collapsed
    }
}

pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.chars().take(64) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "project".to_string()
    } else {
        slug
    }
}

pub fn is_text_extractable(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("txt" | "md" | "markdown" | "csv" | "json" | "html" | "htm" | "xml" | "yaml" | "yml")
    )
}

pub fn mime_from_extension(path: &Path) -> String {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("md" | "markdown") => "text/markdown".into(),
        Some("txt") => "text/plain".into(),
        Some("csv") => "text/csv".into(),
        Some("json") => "application/json".into(),
        Some("html" | "htm") => "text/html".into(),
        Some("xml") => "application/xml".into(),
        Some("yaml" | "yml") => "text/yaml".into(),
        Some("pdf") => "application/pdf".into(),
        Some("png") => "image/png".into(),
        Some("jpg" | "jpeg") => "image/jpeg".into(),
        Some("gif") => "image/gif".into(),
        Some("webp") => "image/webp".into(),
        _ => "application/octet-stream".into(),
    }
}

pub fn extract_file_preview(path: &Path, name: &str, size: u64, file_type: &str) -> String {
    if !is_text_extractable(path) {
        return format!(
            "Local file attached: {name}\nType: {file_type}\nSize: {size} bytes\n\nBinary document extraction is outside the lightweight text/Markdown/CSV/JSON/HTML scope."
        );
    }
    match fs::read(path) {
        Ok(bytes) => {
            let slice = if bytes.len() > MAX_TEXT_PREVIEW_BYTES {
                &bytes[..MAX_TEXT_PREVIEW_BYTES]
            } else {
                &bytes[..]
            };
            let text = String::from_utf8_lossy(slice);
            let mut preview: String = text.chars().take(MAX_TEXT_PREVIEW_CHARS).collect();
            if text.chars().count() > MAX_TEXT_PREVIEW_CHARS || bytes.len() > MAX_TEXT_PREVIEW_BYTES
            {
                preview.push_str("\n\n…(truncated preview)");
            }
            if preview.trim().is_empty() {
                "(Empty file)".to_string()
            } else {
                preview
            }
        }
        Err(error) => format!("Could not read local file preview: {error}"),
    }
}

/* ---------- Secure API Key Storage (Windows Credential Manager via keyring) ---------- */

fn keyring_entry(provider: &str) -> Result<keyring::Entry, String> {
    let normalized = provider.trim().to_ascii_lowercase();
    keyring::Entry::new(KEYRING_SERVICE, &format!("api_key:{normalized}"))
        .map_err(|error| format!("Could not access OS credential store: {error}"))
}

pub fn set_provider_api_key(provider: &str, api_key: &str) -> Result<(), String> {
    let entry = keyring_entry(provider)?;
    if api_key.trim().is_empty() {
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!("Could not remove API key: {error}")),
        }
    } else {
        entry
            .set_password(api_key.trim())
            .map_err(|error| format!("Could not store API key securely: {error}"))
    }
}

pub fn get_provider_api_key(provider: &str) -> Result<Option<String>, String> {
    let entry = keyring_entry(provider)?;
    match entry.get_password() {
        Ok(secret) if !secret.trim().is_empty() => Ok(Some(secret)),
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(format!("Could not read API key from credential store: {error}")),
    }
}

pub fn check_all_api_keys() -> HashMap<String, bool> {
    let mut map = HashMap::new();
    for provider in PROVIDERS {
        let has_key = if provider == "local" {
            true
        } else {
            get_provider_api_key(provider)
                .ok()
                .flatten()
                .is_some()
        };
        map.insert(provider.to_string(), has_key);
    }
    map
}

/* ---------- Settings Persistence ---------- */

pub fn load_settings(config_dir: &Path, default_workspace: &Path) -> AppSettings {
    let settings_path = config_dir.join("settings.json");
    let mut settings = fs::read_to_string(&settings_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
        .unwrap_or_default();

    if settings.output_folder.trim().is_empty() {
        settings.output_folder = default_workspace.to_string_lossy().into_owned();
    }
    settings
}

pub fn persist_settings(config_dir: &Path, settings: &AppSettings) -> io::Result<()> {
    fs::create_dir_all(config_dir)?;
    let bytes = serde_json::to_vec_pretty(settings).map_err(io::Error::other)?;
    write_atomic(&config_dir.join("settings.json"), &bytes)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Invalid file path."))?;
    fs::create_dir_all(parent)?;
    let temp = tempfile::NamedTempFile::new_in(parent)?;
    fs::write(temp.path(), bytes)?;
    temp.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/* ---------- Version Folder Export & Writing ---------- */

pub fn write_project_version(
    project_dir: &Path,
    deck: &Deck,
    source: &str,
    summary: &str,
    parent_version: Option<String>,
) -> io::Result<OutputVersion> {
    fs::create_dir_all(project_dir)?;
    let staging = tempfile::Builder::new()
        .prefix(".powerplay-")
        .tempdir_in(project_dir)?;
    let folder = staging.path();

    let includes_cover = deck.custom_style.is_none() && normalize_theme(&deck.theme) == "alpine";
    if includes_cover {
        fs::create_dir(folder.join("assets"))?;
        fs::write(folder.join("assets/summit.jpg"), DECK_COVER)?;
    }
    let html = render_deck_html(deck);
    let source_json = serde_json::to_vec_pretty(deck).map_err(io::Error::other)?;
    fs::write(folder.join("index.html"), html)?;
    fs::write(folder.join("styles.css"), DECK_STYLES)?;
    fs::write(folder.join("slides.js"), DECK_PLAYER)?;
    fs::write(folder.join("deck.json"), source_json)?;

    let created_at = now_unix_seconds()?;
    let created_label = format!("Saved · v");

    for number in 1..=u32::MAX {
        let version = format!("v{number:03}");
        let destination = project_dir.join(&version);
        if destination.symlink_metadata().is_ok() {
            continue;
        }
        let label_time = format!("{created_label}{number:03}");
        let metadata = VersionMetadata {
            schema_version: 1,
            version: version.clone(),
            number,
            source: source.to_string(),
            created_at_unix_seconds: created_at,
            created_at_label: label_time.clone(),
            summary: summary.to_string(),
            parent_version: parent_version.clone(),
        };
        let meta_bytes = serde_json::to_vec_pretty(&metadata).map_err(io::Error::other)?;
        fs::write(folder.join("version.json"), meta_bytes)?;

        match fs::rename(folder, &destination) {
            Ok(()) => {
                // Keep staging from trying to clean up the already-renamed path.
                let _ = staging.keep();
                return Ok(OutputVersion {
                    id: format!("out-{version}"),
                    number,
                    label: format!("Version {number}"),
                    created_at: label_time,
                    summary: summary.to_string(),
                    deck: deck.clone(),
                    is_sample: source == "sample",
                    folder_path: Some(destination.to_string_lossy().into_owned()),
                });
            }
            Err(_) if destination.symlink_metadata().is_ok() => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("The presentation has reached its version limit."))
}

pub fn write_exported_version(root: &Path, deck: &ExportDeckInput) -> io::Result<PathBuf> {
    let project = if deck.is_sample {
        root.join("The next market")
    } else {
        let title = sanitize_title_for_folder(&deck.title);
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
        fs::write(folder.join("assets/summit.jpg"), DECK_COVER)?;
    }
    fs::write(folder.join("index.html"), &deck.html)?;
    fs::write(folder.join("styles.css"), DECK_STYLES)?;
    fs::write(folder.join("slides.js"), DECK_PLAYER)?;
    fs::write(folder.join("deck.json"), &deck.source_json)?;

    let created_at = now_unix_seconds()?;
    for number in 1..=u32::MAX {
        let version = format!("v{number:03}");
        let destination = project.join(&version);
        if destination.symlink_metadata().is_ok() {
            continue;
        }
        let parent_version = if number > 1 {
            Some(format!("v{:03}", number - 1))
        } else {
            None
        };
        let metadata = serde_json::json!({
            "schemaVersion": 1,
            "version": version,
            "source": if deck.is_sample { "sample" } else { "draft" },
            "createdAtUnixSeconds": created_at,
            "parentVersion": parent_version
        });
        fs::write(
            folder.join("version.json"),
            serde_json::to_vec_pretty(&metadata).map_err(io::Error::other)?,
        )?;
        match fs::rename(folder, &destination) {
            Ok(()) => {
                let _ = staging.keep();
                return Ok(destination.join("index.html"));
            }
            Err(_) if destination.symlink_metadata().is_ok() => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("The presentation has reached its version limit."))
}

/* ---------- Disk Workspace & Project CRUD ---------- */

pub fn ensure_workspace_seeded(workspace_dir: &Path) -> io::Result<()> {
    fs::create_dir_all(workspace_dir)?;
    let has_projects = fs::read_dir(workspace_dir)?
        .filter_map(Result::ok)
        .any(|entry| entry.path().join("project.json").is_file());

    if has_projects {
        return Ok(());
    }

    let project_dir = workspace_dir.join("the-next-market");
    let refs_dir = project_dir.join("references");
    fs::create_dir_all(&refs_dir)?;

    let notes_content = "# Buyer interviews (12 calls)\n\n- 9 of 12 buyers prefer a paid 90-day pilot before committing to an annual contract.\n- Local partner co-selling cuts onboarding friction in half.\n- Key decision metrics: retention at day 60 and acquisition cost per team.\n";
    let notes_path = refs_dir.join("market-interviews.md");
    fs::write(&notes_path, notes_content)?;

    let sample_deck = Deck {
        schema_version: 1,
        title: "The next market".into(),
        theme: "alpine".into(),
        custom_style: None,
        custom_css: None,
        image_assets: HashMap::new(),
        slides: vec![
            Slide {
                layout: "cover".into(),
                title: "The next market".into(),
                kicker: Some("Expansion strategy".into()),
                body: Some("A phased approach to testing demand and choosing where to grow.".into()),
                ..Default::default()
            },
            Slide {
                layout: "statement".into(),
                title: "Prove demand before scaling".into(),
                kicker: Some("The opportunity".into()),
                body: Some("Start in one market. Use customer interviews to identify a buyer segment, then run a paid pilot with that group.".into()),
                ..Default::default()
            },
            Slide {
                layout: "steps".into(),
                title: "A 90-day pilot".into(),
                kicker: Some("The approach".into()),
                items: Some(vec![
                    SlideItem {
                        title: "Discover".into(),
                        body: "Interview buyers and map the alternatives they already use.".into(),
                        ..Default::default()
                    },
                    SlideItem {
                        title: "Pilot".into(),
                        body: "Launch one offer with a local partner and track paid sign-ups.".into(),
                        ..Default::default()
                    },
                    SlideItem {
                        title: "Decide".into(),
                        body: "Review retention and acquisition cost before expanding.".into(),
                        ..Default::default()
                    },
                ]),
                ..Default::default()
            },
            Slide {
                layout: "statement".into(),
                title: "Start with one partner".into(),
                kicker: Some("Next step".into()),
                body: Some("Choose a launch partner and set the pilot’s budget and success criteria before signing.".into()),
                ..Default::default()
            },
        ],
    };

    let v1 = write_project_version(
        &project_dir,
        &sample_deck,
        "sample",
        "Bundled sample presentation saved locally in your workspace.",
        None,
    )?;

    let record = ProjectRecord {
        schema_version: 1,
        id: "proj-the-next-market".into(),
        title: "The next market".into(),
        audience: "Leadership team".into(),
        theme: "alpine".into(),
        is_sample: true,
        updated_at: "Sample project".into(),
        references: vec![ReferenceFile {
            id: "ref-market-interviews".into(),
            name: "market-interviews.md".into(),
            size: notes_content.len() as u64,
            file_type: "text/markdown".into(),
            added_at: "Bundled".into(),
            preview: notes_content.to_string(),
            stored_name: Some("market-interviews.md".into()),
        }],
        messages: vec![
            ChatMessage {
                id: "msg-sample-1".into(),
                role: "assistant".into(),
                text: "Welcome to Powerplay. This sample project is stored directly inside your workspace folder. Configure an AI provider in Settings, then send a prompt here to generate Version 2 from your references and instructions.".into(),
                timestamp: "Workspace".into(),
                output_id: Some(v1.id),
            },
        ],
    };
    save_project_record(&project_dir, &record)?;
    Ok(())
}

pub fn save_project_record(project_dir: &Path, record: &ProjectRecord) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(record).map_err(io::Error::other)?;
    write_atomic(&project_dir.join("project.json"), &bytes)
}

fn load_outputs(project_dir: &Path) -> Vec<OutputVersion> {
    let mut outputs = Vec::new();
    let Ok(entries) = fs::read_dir(project_dir) else {
        return outputs;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with('v') {
            continue;
        }
        let Ok(number) = name[1..].parse::<u32>() else {
            continue;
        };
        let Ok(deck_raw) = fs::read_to_string(path.join("deck.json")) else {
            continue;
        };
        let Ok(deck) = serde_json::from_str::<Deck>(&deck_raw) else {
            continue;
        };
        let meta = fs::read_to_string(path.join("version.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<VersionMetadata>(&raw).ok());

        let (created_at, summary, is_sample) = match meta {
            Some(m) => (
                if m.created_at_label.is_empty() {
                    name.to_string()
                } else {
                    m.created_at_label
                },
                m.summary,
                m.source == "sample",
            ),
            None => (name.to_string(), String::new(), false),
        };

        outputs.push(OutputVersion {
            id: format!("out-{name}"),
            number,
            label: format!("Version {number}"),
            created_at,
            summary,
            deck,
            is_sample,
            folder_path: Some(path.to_string_lossy().into_owned()),
        });
    }
    outputs.sort_by(|a, b| b.number.cmp(&a.number));
    outputs
}

pub fn load_project_from_dir(project_dir: &Path) -> io::Result<Project> {
    let raw = fs::read_to_string(project_dir.join("project.json"))?;
    let mut record: ProjectRecord = serde_json::from_str(&raw).map_err(io::Error::other)?;
    let slug = project_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_string();

    // Refresh previews from references/ when present on disk.
    let refs_dir = project_dir.join("references");
    for reference in &mut record.references {
        let filename = reference.stored_name.as_deref().unwrap_or(&reference.name);
        let ref_path = refs_dir.join(filename);
        if ref_path.is_file() {
            reference.preview = extract_file_preview(
                &ref_path,
                &reference.name,
                reference.size,
                &reference.file_type,
            );
        }
    }

    let outputs = load_outputs(project_dir);
    Ok(Project {
        id: record.id,
        slug,
        title: record.title,
        audience: record.audience,
        theme: record.theme,
        is_sample: record.is_sample,
        updated_at: record.updated_at,
        outputs,
        references: record.references,
        messages: record.messages,
    })
}

pub fn load_all_projects(workspace_dir: &Path) -> io::Result<Vec<Project>> {
    ensure_workspace_seeded(workspace_dir)?;
    let mut projects = Vec::new();
    for entry in fs::read_dir(workspace_dir)?.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() && path.join("project.json").is_file() {
            if let Ok(project) = load_project_from_dir(&path) {
                projects.push(project);
            }
        }
    }
    projects.sort_by(|a, b| {
        b.outputs
            .first()
            .map(|o| o.number)
            .unwrap_or(0)
            .cmp(&a.outputs.first().map(|o| o.number).unwrap_or(0))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    Ok(projects)
}

pub fn find_project_dir_by_id(workspace_dir: &Path, project_id: &str) -> io::Result<PathBuf> {
    for entry in fs::read_dir(workspace_dir)?.filter_map(Result::ok) {
        let path = entry.path();
        let meta_path = path.join("project.json");
        if meta_path.is_file() {
            if let Ok(raw) = fs::read_to_string(&meta_path) {
                if let Ok(record) = serde_json::from_str::<ProjectRecord>(&raw) {
                    if record.id == project_id {
                        return Ok(path);
                    }
                }
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("Project '{project_id}' was not found in the workspace."),
    ))
}

pub fn create_project_on_disk(
    workspace_dir: &Path,
    title: &str,
    audience: &str,
    theme: &str,
    brief: &str,
    custom_style: Option<DeckStyleTokens>,
) -> io::Result<Project> {
    let trimmed_title = title.trim();
    if trimmed_title.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Enter a project title.",
        ));
    }
    fs::create_dir_all(workspace_dir)?;
    let base_slug = slugify(trimmed_title);
    let mut slug = base_slug.clone();
    let mut counter = 2u32;
    while workspace_dir.join(&slug).exists() {
        slug = format!("{base_slug}-{counter}");
        counter += 1;
    }

    let project_dir = workspace_dir.join(&slug);
    fs::create_dir_all(project_dir.join("references"))?;

    let stamp = now_unix_seconds()?;
    let saved_theme = if theme.trim().is_empty() {
        "alpine".to_string()
    } else {
        theme.trim().to_string()
    };
    let resolved_audience = if audience.trim().is_empty() {
        "General audience".to_string()
    } else {
        audience.trim().to_string()
    };

    let mut messages = vec![ChatMessage {
        id: format!("msg-welcome-{stamp}"),
        role: "assistant".into(),
        text: format!(
            "Workspace folder created for \"{trimmed_title}\". Attach local references or send a prompt to generate your next presentation version."
        ),
        timestamp: "Just now".into(),
        output_id: None,
    }];

    // If an opening outline/brief is provided, immediately scaffold Version 1 offline so the project has a starting deck on disk.
    let trimmed_brief = brief.trim();
    if !trimmed_brief.is_empty() {
        let lines: Vec<String> = trimmed_brief
            .lines()
            .map(|line| line.trim().trim_start_matches(['-', '*', '•', ' ']).trim().to_string())
            .filter(|line| !line.is_empty())
            .take(16)
            .collect();

        let mut slides = vec![Slide {
            layout: "cover".into(),
            title: trimmed_title.to_string(),
            kicker: Some(resolved_audience.clone()),
            body: Some(lines.first().cloned().unwrap_or_else(|| trimmed_brief.to_string())),
            ..Default::default()
        }];
        for line in lines.iter().skip(if lines.len() > 1 { 0 } else { 1 }).take(12) {
            slides.push(Slide {
                layout: "statement".into(),
                title: line.chars().take(90).collect(),
                ..Default::default()
            });
        }
        let deck = Deck {
            schema_version: 1,
            title: trimmed_title.to_string(),
            theme: saved_theme.clone(),
            custom_style,
            custom_css: None,
            image_assets: HashMap::new(),
            slides,
        };
        let v1 = write_project_version(
            &project_dir,
            &deck,
            "draft",
            "Initial Version 1 scaffolded from your project brief.",
            None,
        )?;
        let slide_count = v1.deck.slides.len();
        let slide_word = if slide_count == 1 { "slide" } else { "slides" };
        messages.push(ChatMessage {
            id: format!("msg-brief-u-{stamp}"),
            role: "user".into(),
            text: trimmed_brief.to_string(),
            timestamp: "Just now".into(),
            output_id: None,
        });
        messages.push(ChatMessage {
            id: format!("msg-brief-a-{stamp}"),
            role: "assistant".into(),
            text: format!(
                "Created Version 1 ({slide_count} {slide_word}) on disk from your opening brief. Send a follow-up prompt in Chat to refine it with AI."
            ),
            timestamp: "Just now".into(),
            output_id: Some(v1.id),
        });
    }

    let record = ProjectRecord {
        schema_version: 1,
        id: format!("proj-{slug}-{stamp}"),
        title: trimmed_title.to_string(),
        audience: resolved_audience,
        theme: saved_theme,
        is_sample: false,
        updated_at: "Just now".into(),
        references: Vec::new(),
        messages,
    };
    save_project_record(&project_dir, &record)?;
    load_project_from_dir(&project_dir)
}

pub fn copy_references_into_project(
    project_dir: &Path,
    source_paths: &[PathBuf],
) -> io::Result<Project> {
    let raw = fs::read_to_string(project_dir.join("project.json"))?;
    let mut record: ProjectRecord = serde_json::from_str(&raw).map_err(io::Error::other)?;
    let refs_dir = project_dir.join("references");
    fs::create_dir_all(&refs_dir)?;

    let stamp = now_unix_seconds()?;
    for (idx, source) in source_paths.iter().enumerate() {
        if !source.is_file() {
            continue;
        }
        let original_name = source
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("reference.txt")
            .to_string();

        let safe_name: String = original_name
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | ' ') {
                    ch
                } else {
                    '_'
                }
            })
            .collect();
        let mut stored_name = safe_name.clone();
        let mut suffix = 2u32;
        while refs_dir.join(&stored_name).exists()
            && !record
                .references
                .iter()
                .any(|existing| existing.stored_name.as_deref() == Some(&stored_name))
        {
            stored_name = format!("{suffix}-{safe_name}");
            suffix += 1;
        }

        let destination = refs_dir.join(&stored_name);
        fs::copy(source, &destination)?;
        let size = fs::metadata(&destination)?.len();
        let file_type = mime_from_extension(&destination);
        let preview = extract_file_preview(&destination, &original_name, size, &file_type);

        // Replace existing reference entry with same stored name or append new one.
        record
            .references
            .retain(|existing| existing.stored_name.as_deref() != Some(&stored_name));
        let id = format!("ref-{stamp}-{idx}");
        let mut unique_id = id.clone();
        let mut suffix = 2;
        while record.references.iter().any(|reference| reference.id == unique_id) {
            unique_id = format!("{id}-{suffix}");
            suffix += 1;
        }
        record.references.push(ReferenceFile {
            id: unique_id,
            name: original_name,
            size,
            file_type,
            added_at: now_label(),
            preview,
            stored_name: Some(stored_name),
        });
    }

    record.updated_at = "Just now".into();
    save_project_record(project_dir, &record)?;
    load_project_from_dir(project_dir)
}

pub fn delete_reference_from_project(project_dir: &Path, ref_id: &str) -> io::Result<Project> {
    let raw = fs::read_to_string(project_dir.join("project.json"))?;
    let mut record: ProjectRecord = serde_json::from_str(&raw).map_err(io::Error::other)?;
    if let Some(pos) = record.references.iter().position(|item| item.id == ref_id) {
        let removed = record.references.remove(pos);
        let filename = removed.stored_name.unwrap_or(removed.name);
        let path = project_dir.join("references").join(filename);
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
        record.updated_at = "Just now".into();
        save_project_record(project_dir, &record)?;
    }
    load_project_from_dir(project_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_creates_versions_and_copies_references_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let seeded = load_all_projects(dir.path()).unwrap();
        assert_eq!(seeded.len(), 1);
        assert_eq!(seeded[0].title, "The next market");
        assert_eq!(seeded[0].outputs.len(), 1);

        let created = create_project_on_disk(
            dir.path(),
            "Q4 Board Update",
            "Board",
            "editorial",
            "Revenue momentum\nCustomer retention\nHiring plan",
            None,
        )
        .unwrap();
        assert_eq!(created.outputs.len(), 1);
        assert_eq!(created.outputs[0].label, "Version 1");
        assert_eq!(created.outputs[0].deck.theme, "editorial");

        let proj_dir = find_project_dir_by_id(dir.path(), &created.id).unwrap();
        assert!(proj_dir.join("v001/index.html").is_file());
        assert!(proj_dir.join("v001/deck.json").is_file());
        assert!(proj_dir.join("v001/version.json").is_file());

        let sample_ref = dir.path().join("notes.md");
        fs::write(&sample_ref, "# Notes\nKey metric: 99.9%").unwrap();
        let with_ref = copy_references_into_project(&proj_dir, &[sample_ref]).unwrap();
        assert_eq!(with_ref.references.len(), 1);
        assert!(with_ref.references[0].preview.contains("99.9%"));

        let after_remove =
            delete_reference_from_project(&proj_dir, &with_ref.references[0].id).unwrap();
        assert!(after_remove.references.is_empty());
    }
}
