use crate::models::{AppSettings, Deck, DeckStyleTokens, Project, Slide, SlideItem};
use crate::render::normalize_theme;
use crate::storage::{get_provider_api_key, is_text_extractable};
use serde::Deserialize;
use std::path::Path;
use std::time::Duration;

const MAX_REF_CHARS_PER_FILE: usize = 6_000;
const MAX_TOTAL_REF_CHARS: usize = 18_000;

#[derive(Debug, Clone)]
pub struct GeneratedDeckOutput {
    pub deck: Deck,
    pub reply: String,
    pub summary: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAiPayload {
    #[serde(default)]
    reply: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    slides: Vec<RawSlide>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSlide {
    #[serde(default)]
    layout: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    kicker: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    items: Option<Vec<RawSlideItem>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSlideItem {
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
}

fn system_prompt() -> &'static str {
    "You are Powerplay, an expert presentation designer and writer.
Return ONLY valid JSON (no markdown fences, no commentary outside JSON) with this exact shape:
{
  \"reply\": \"1-2 concise sentences explaining what you created or changed.\",
  \"summary\": \"One short line summarizing this version for the Outputs list.\",
  \"title\": \"Presentation title\",
  \"theme\": \"alpine\" | \"editorial\" | \"midnight\",
  \"slides\": [
    { \"layout\": \"cover\", \"title\": \"...\", \"kicker\": \"...\", \"body\": \"...\" },
    { \"layout\": \"statement\", \"title\": \"...\", \"kicker\": \"...\", \"body\": \"...\" },
    { \"layout\": \"steps\", \"title\": \"...\", \"kicker\": \"...\", \"items\": [
      { \"title\": \"...\", \"body\": \"...\" },
      { \"title\": \"...\", \"body\": \"...\" },
      { \"title\": \"...\", \"body\": \"...\" }
    ]}
  ]
}
Rules:
- First slide MUST have layout \"cover\".
- Allowed layouts are ONLY \"cover\", \"statement\", and \"steps\".
- \"steps\" slides MUST include 2 to 4 concise items with \"title\" and \"body\".
- Keep slide titles punchy (ideally <= 60 chars), body copy scannable (<= 220 chars), and produce 3 to 10 slides unless the user asks for more.
- Ground claims in the user's attached reference files whenever provided.
- Never output raw HTML or scripts inside text fields."
}

fn build_user_prompt(project: &Project, prompt: &str, requested_theme: &str) -> String {
    let mut sections = Vec::new();
    sections.push(format!(
        "Project: {}\nAudience: {}\nPreferred theme: {}",
        project.title,
        project.audience,
        normalize_theme(requested_theme)
    ));

    if let Some(latest) = project.outputs.first() {
        if let Ok(deck_json) = serde_json::to_string_pretty(&latest.deck) {
            sections.push(format!(
                "Current latest presentation ({}):\n{}",
                latest.label, deck_json
            ));
        }
    }

    let mut total_ref_chars = 0usize;
    let mut ref_blocks = Vec::new();
    for reference in &project.references {
        if total_ref_chars >= MAX_TOTAL_REF_CHARS {
            break;
        }
        let path = Path::new(&reference.name);
        if !is_text_extractable(path) {
            ref_blocks.push(format!(
                "- {} ({}, {} bytes — binary file, metadata only)",
                reference.name, reference.file_type, reference.size
            ));
            continue;
        }
        let remaining = MAX_TOTAL_REF_CHARS - total_ref_chars;
        let limit = remaining.min(MAX_REF_CHARS_PER_FILE);
        let excerpt: String = reference.preview.chars().take(limit).collect();
        total_ref_chars += excerpt.chars().count();
        ref_blocks.push(format!("### {}\n{}", reference.name, excerpt));
    }
    if !ref_blocks.is_empty() {
        sections.push(format!(
            "Attached reference files:\n{}",
            ref_blocks.join("\n\n")
        ));
    }

    let recent_chat: Vec<String> = project
        .messages
        .iter()
        .rev()
        .take(6)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|msg| format!("{}: {}", msg.role.to_uppercase(), msg.text))
        .collect();
    if !recent_chat.is_empty() {
        sections.push(format!("Recent conversation:\n{}", recent_chat.join("\n")));
    }

    sections.push(format!("New user request:\n{prompt}"));
    sections.join("\n\n---\n\n")
}

pub fn extract_json_object(raw: &str) -> &str {
    let trimmed = raw.trim();
    let without_fence = if let Some(rest) = trimmed.strip_prefix("```") {
        let rest = rest
            .strip_prefix("json")
            .or_else(|| rest.strip_prefix("JSON"))
            .unwrap_or(rest)
            .trim_start();
        rest.strip_suffix("```").unwrap_or(rest).trim()
    } else {
        trimmed
    };

    if let (Some(start), Some(end)) = (without_fence.find('{'), without_fence.rfind('}')) {
        if end >= start {
            return &without_fence[start..=end];
        }
    }
    without_fence
}

pub fn parse_and_normalize_response(
    raw_text: &str,
    fallback_title: &str,
    fallback_theme: &str,
    custom_style: Option<DeckStyleTokens>,
) -> Result<GeneratedDeckOutput, String> {
    let json_slice = extract_json_object(raw_text);
    let payload: RawAiPayload = serde_json::from_str(json_slice)
        .map_err(|error| format!("AI returned invalid JSON deck format: {error}"))?;

    let title = if payload.title.trim().is_empty() {
        fallback_title.to_string()
    } else {
        payload.title.trim().chars().take(120).collect()
    };
    let theme = if custom_style.is_some() {
        fallback_theme.to_string()
    } else if payload.theme.trim().is_empty() {
        normalize_theme(fallback_theme).to_string()
    } else {
        normalize_theme(payload.theme.trim()).to_string()
    };

    let mut slides: Vec<Slide> = payload
        .slides
        .into_iter()
        .take(18)
        .enumerate()
        .filter_map(|(index, raw_slide)| {
            let slide_title = raw_slide.title.trim().to_string();
            if slide_title.is_empty() {
                return None;
            }
            let layout = if index == 0 {
                "cover".to_string()
            } else if raw_slide.layout == "steps" {
                "steps".to_string()
            } else {
                "statement".to_string()
            };

            let items = if layout == "steps" {
                let valid_items: Vec<SlideItem> = raw_slide
                    .items
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|item| !item.title.trim().is_empty() || !item.body.trim().is_empty())
                    .take(4)
                    .map(|item| SlideItem {
                        title: item.title.trim().to_string(),
                        body: item.body.trim().to_string(),
                    })
                    .collect();
                if valid_items.is_empty() {
                    None
                } else {
                    Some(valid_items)
                }
            } else {
                None
            };

            let final_layout = if layout == "steps" && items.is_none() {
                "statement".to_string()
            } else {
                layout
            };

            Some(Slide {
                layout: final_layout,
                title: slide_title,
                kicker: raw_slide
                    .kicker
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty()),
                body: raw_slide
                    .body
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty()),
                items,
            })
        })
        .collect();

    if slides.is_empty() {
        return Err("AI response did not contain any valid slides.".into());
    }
    if slides[0].layout != "cover" {
        slides[0].layout = "cover".into();
    }

    let slide_count = slides.len();
    let reply = if payload.reply.trim().is_empty() {
        format!("Generated a {slide_count}-slide {theme} presentation.")
    } else {
        payload.reply.trim().to_string()
    };
    let summary = if payload.summary.trim().is_empty() {
        format!("{slide_count} slides · {theme} theme")
    } else {
        payload.summary.trim().to_string()
    };

    Ok(GeneratedDeckOutput {
        deck: Deck {
            schema_version: 1,
            title,
            theme,
            custom_style,
            slides,
        },
        reply,
        summary,
    })
}

pub async fn generate_deck(
    settings: &AppSettings,
    project: &Project,
    prompt: &str,
    requested_theme: &str,
    custom_style: Option<DeckStyleTokens>,
) -> Result<GeneratedDeckOutput, String> {
    let provider = settings.provider.trim().to_ascii_lowercase();
    let model = settings.model.trim();
    if model.is_empty() {
        return Err("Select an AI model in Settings before generating.".into());
    }

    let user_prompt = build_user_prompt(project, prompt, requested_theme);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|error| format!("Could not initialize HTTP client: {error}"))?;

    let raw_content = match provider.as_str() {
        "openai" => {
            let api_key = require_api_key("openai", "OpenAI")?;
            call_openai(&client, &api_key, model, &user_prompt).await?
        }
        "anthropic" => {
            let api_key = require_api_key("anthropic", "Anthropic")?;
            call_anthropic(&client, &api_key, model, &user_prompt).await?
        }
        "gemini" => {
            let api_key = require_api_key("gemini", "Google Gemini")?;
            call_gemini(&client, &api_key, model, &user_prompt).await?
        }
        "local" => {
            let base_url = if settings.ollama_url.trim().is_empty() {
                "http://127.0.0.1:11434"
            } else {
                settings.ollama_url.trim()
            };
            call_ollama(&client, base_url, model, &user_prompt).await?
        }
        other => {
            return Err(format!("Unsupported AI provider '{other}'. Check Settings."));
        }
    };

    parse_and_normalize_response(&raw_content, &project.title, requested_theme, custom_style)
}

fn require_api_key(provider: &str, label: &str) -> Result<String, String> {
    get_provider_api_key(provider)?.ok_or_else(|| {
        format!(
            "No {label} API key saved. Open Settings to store your {label} API key in Windows Credential Manager."
        )
    })
}

async fn call_openai(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let body = serde_json::json!({
        "model": model,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": system_prompt() },
            { "role": "user", "content": user_prompt }
        ]
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("OpenAI request failed: {error}"))?;

    let status = response.status();
    let payload: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Invalid OpenAI response ({status}): {error}"))?;

    if !status.is_success() {
        let message = payload["error"]["message"]
            .as_str()
            .unwrap_or("Unknown API error");
        return Err(format!("OpenAI error ({status}): {message}"));
    }

    payload["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "OpenAI returned an empty message.".into())
}

async fn call_anthropic(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let body = serde_json::json!({
        "model": model,
        "max_tokens": 4096,
        "system": system_prompt(),
        "messages": [
            { "role": "user", "content": user_prompt }
        ]
    });

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("Anthropic request failed: {error}"))?;

    let status = response.status();
    let payload: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Invalid Anthropic response ({status}): {error}"))?;

    if !status.is_success() {
        let message = payload["error"]["message"]
            .as_str()
            .unwrap_or("Unknown API error");
        return Err(format!("Anthropic error ({status}): {message}"));
    }

    payload["content"]
        .as_array()
        .and_then(|blocks| {
            blocks
                .iter()
                .find(|block| block["type"].as_str() == Some("text"))
                .and_then(|block| block["text"].as_str())
        })
        .map(str::to_string)
        .ok_or_else(|| "Anthropic returned an empty response.".into())
}

async fn call_gemini(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let clean_model = model.trim().trim_start_matches("models/");
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{clean_model}:generateContent"
    );
    let body = serde_json::json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt() }]
        },
        "contents": [{
            "role": "user",
            "parts": [{ "text": user_prompt }]
        }],
        "generationConfig": {
            "responseMimeType": "application/json"
        }
    });

    let response = client
        .post(url)
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("Gemini request failed: {error}"))?;

    let status = response.status();
    let payload: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Invalid Gemini response ({status}): {error}"))?;

    if !status.is_success() {
        let message = payload["error"]["message"]
            .as_str()
            .unwrap_or("Unknown API error");
        return Err(format!("Gemini error ({status}): {message}"));
    }

    payload["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "Gemini returned an empty response.".into())
}

async fn call_ollama(
    client: &reqwest::Client,
    base_url: &str,
    model: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let clean_model = model.split(" (").next().unwrap_or(model).trim();
    let url = format!("{}/api/chat", base_url.trim_end_matches('/'));
    let body = serde_json::json!({
        "model": clean_model,
        "stream": false,
        "format": "json",
        "messages": [
            { "role": "system", "content": system_prompt() },
            { "role": "user", "content": user_prompt }
        ]
    });

    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|error| {
            format!("Ollama request to {url} failed (is Ollama running locally?): {error}")
        })?;

    let status = response.status();
    let payload: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Invalid Ollama response ({status}): {error}"))?;

    if !status.is_success() {
        let message = payload["error"].as_str().unwrap_or("Unknown Ollama error");
        return Err(format!("Ollama error ({status}): {message}"));
    }

    payload["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "Ollama returned an empty response.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fenced_json_and_normalizes_layouts() {
        let raw = "```json\n{\"reply\":\"Done.\",\"summary\":\"Updated pitch\",\"title\":\"Launch\",\"theme\":\"editorial\",\"slides\":[{\"layout\":\"statement\",\"title\":\"Launch\",\"body\":\"Intro\"},{\"layout\":\"steps\",\"title\":\"Rollout\",\"items\":[{\"title\":\"Phase 1\",\"body\":\"Alpha\"}]}]}\n```";
        let generated = parse_and_normalize_response(raw, "Fallback", "alpine", None).unwrap();
        assert_eq!(generated.deck.title, "Launch");
        assert_eq!(generated.deck.theme, "editorial");
        assert_eq!(generated.deck.slides[0].layout, "cover");
        assert_eq!(generated.deck.slides[1].layout, "steps");
        assert_eq!(generated.deck.slides[1].items.as_ref().unwrap().len(), 1);
    }
}
