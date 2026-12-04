use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SlideItem {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SlideMetric {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trend: Option<String>,
}

fn default_slide_layout() -> String {
    "statement".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    #[serde(default = "default_slide_layout")]
    pub layout: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kicker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<SlideItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<SlideMetric>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeckStyleTokens {
    pub bg: String,
    pub bg_accent: String,
    pub surface: String,
    pub ink: String,
    pub body: String,
    pub accent: String,
    #[serde(default = "default_heading_font")]
    pub heading_font: String,
}

fn default_heading_font() -> String {
    "sans".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SavedDeckStyle {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub subtitle: String,
    pub tokens: DeckStyleTokens,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Deck {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub title: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_style: Option<DeckStyleTokens>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_css: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub image_assets: HashMap<String, String>,
    pub slides: Vec<Slide>,
}

fn default_schema_version() -> u32 {
    1
}

fn default_theme() -> String {
    "alpine".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputVersion {
    pub id: String,
    pub number: u32,
    pub label: String,
    pub created_at: String,
    #[serde(default)]
    pub summary: String,
    pub deck: Deck,
    #[serde(default)]
    pub is_sample: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceFile {
    pub id: String,
    pub name: String,
    pub size: u64,
    #[serde(rename = "type")]
    pub file_type: String,
    pub added_at: String,
    pub preview: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub role: String,
    pub text: String,
    pub timestamp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub audience: String,
    pub theme: String,
    #[serde(default)]
    pub is_sample: bool,
    pub updated_at: String,
    #[serde(default)]
    pub outputs: Vec<OutputVersion>,
    #[serde(default)]
    pub references: Vec<ReferenceFile>,
    #[serde(default)]
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRecord {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub audience: String,
    pub theme: String,
    #[serde(default)]
    pub is_sample: bool,
    pub updated_at: String,
    #[serde(default)]
    pub references: Vec<ReferenceFile>,
    #[serde(default)]
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_ui_theme")]
    pub ui_theme: String,
    #[serde(default = "default_provider")]
    pub provider: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default)]
    pub output_folder: String,
    #[serde(default = "default_theme")]
    pub default_theme: String,
    #[serde(default = "default_true")]
    pub auto_version: bool,
    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,
    #[serde(default)]
    pub custom_styles: Vec<SavedDeckStyle>,
}

fn default_ui_theme() -> String {
    "light".to_string()
}

fn default_provider() -> String {
    "openai".to_string()
}

fn default_model() -> String {
    "gpt-4.1".to_string()
}

fn default_true() -> bool {
    true
}

fn default_ollama_url() -> String {
    "http://127.0.0.1:11434".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ui_theme: default_ui_theme(),
            provider: default_provider(),
            model: default_model(),
            output_folder: String::new(),
            default_theme: default_theme(),
            auto_version: true,
            ollama_url: default_ollama_url(),
            custom_styles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceState {
    pub settings: AppSettings,
    pub projects: Vec<Project>,
    pub has_api_keys: HashMap<String, bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSettingsInput {
    pub ui_theme: String,
    pub provider: String,
    pub model: String,
    pub output_folder: String,
    pub default_theme: String,
    pub auto_version: bool,
    #[serde(default)]
    pub ollama_url: Option<String>,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
    #[serde(default)]
    pub custom_styles: Option<Vec<SavedDeckStyle>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub title: String,
    #[serde(default)]
    pub audience: String,
    pub theme: String,
    #[serde(default)]
    pub brief: String,
    #[serde(default)]
    pub custom_style: Option<DeckStyleTokens>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendChatInput {
    pub project_id: String,
    pub prompt: String,
    pub theme: String,
    #[serde(default)]
    pub base_output_id: Option<String>,
    #[serde(default)]
    pub custom_style: Option<DeckStyleTokens>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendChatResult {
    pub project: Project,
    pub output: OutputVersion,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDeckInput {
    pub title: String,
    pub is_sample: bool,
    pub includes_cover: bool,
    pub html: String,
    pub source_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionMetadata {
    pub schema_version: u32,
    pub version: String,
    pub number: u32,
    pub source: String,
    pub created_at_unix_seconds: u64,
    #[serde(default)]
    pub created_at_label: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub parent_version: Option<String>,
}
