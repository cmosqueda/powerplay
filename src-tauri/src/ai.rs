use crate::models::{
    AppSettings, Deck, DeckStyleTokens, OutputVersion, Project, Slide, SlideItem, SlideMetric,
};
use crate::render::{normalize_theme, sanitize_rich_html};
use crate::storage::{get_provider_api_key, is_text_extractable, mime_from_extension};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

const MAX_REF_CHARS_PER_FILE: usize = 6_000;
const MAX_TOTAL_REF_CHARS: usize = 18_000;
const MAX_SLIDES: usize = 24;
const MAX_CHAT_TURNS: usize = 8;
const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;
const MAX_TOTAL_IMAGE_BYTES: usize = 12 * 1024 * 1024;
const MAX_IMAGES: usize = 8;

struct ReferenceImage {
    id: String,
    name: String,
    media_type: String,
    data: String,
}

fn load_reference_images(project_dir: &Path, project: &Project) -> Vec<ReferenceImage> {
    let Ok(root) = project_dir.canonicalize() else {
        return Vec::new();
    };
    let directory = root.join("references");
    if !directory.canonicalize().is_ok_and(|path| path == directory) {
        return Vec::new();
    }

    let mut remaining = MAX_TOTAL_IMAGE_BYTES;
    let mut images = Vec::new();
    for reference in project.references.iter().rev() {
        if images.len() >= MAX_IMAGES || remaining == 0 {
            break;
        }
        let filename = reference.stored_name.as_deref().unwrap_or(&reference.name);
        let media_type = mime_from_extension(Path::new(filename));
        if !media_type.starts_with("image/") {
            continue;
        }
        let Ok(path) = directory.join(filename).canonicalize() else {
            continue;
        };
        if path.parent() != Some(directory.as_path()) || !path.is_file() {
            continue;
        }
        let limit = remaining.min(MAX_IMAGE_BYTES);
        let mut bytes = Vec::new();
        if std::fs::File::open(path)
            .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
            .is_err()
            || bytes.len() > limit
            || !match media_type.as_str() {
                "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                "image/jpeg" => bytes.starts_with(b"\xff\xd8\xff"),
                "image/gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
                "image/webp" => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
                _ => false,
            }
        {
            continue;
        }
        remaining -= bytes.len();
        images.push(ReferenceImage {
            id: reference.id.clone(),
            name: reference.name.clone(),
            media_type,
            data: STANDARD.encode(bytes),
        });
    }
    images
}

#[derive(Debug, Clone)]
pub struct GeneratedDeckOutput {
    pub deck: Deck,
    pub reply: String,
    pub summary: String,
    text_only_requested: bool,
}

#[derive(Debug, Clone)]
struct PromptMessage {
    role: &'static str,
    content: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAiPayload {
    #[serde(default)]
    text_only_requested: bool,
    #[serde(default)]
    reply: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    custom_css: Option<String>,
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
    #[serde(default)]
    metrics: Option<Vec<RawSlideMetric>>,
    #[serde(default)]
    visual: Option<String>,
    #[serde(default)]
    html: Option<String>,
    #[serde(default)]
    css: Option<String>,
    #[serde(default)]
    transition: Option<String>,
    #[serde(default)]
    motion: Option<String>,
    #[serde(default)]
    surface: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSlideItem {
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    tag: Option<String>,
    #[serde(default)]
    value: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSlideMetric {
    #[serde(default)]
    value: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    trend: Option<String>,
}

fn system_prompt() -> &'static str {
    r#"You are Powerplay, an award-winning presentation art director, visual storyteller, and motion designer creating animated, self-contained 16:9 HTML/CSS/SVG presentations.

Return ONLY valid JSON (no markdown fences, no commentary outside JSON) with this structure:
{
  "textOnlyRequested": false,
  "reply": "1-2 concise sentences explaining the narrative, visuals, and motion you crafted.",
  "summary": "One short line summarizing this version for the Outputs list.",
  "title": "Presentation title",
  "theme": "alpine" | "editorial" | "midnight" | "<active custom style id>",
  "customCss": "Optional deck-wide CSS (@keyframes, bespoke layout classes, visual accents) using var(--deck-*) tokens.",
  "slides": [
    {
      "layout": "cover" | "statement" | "steps" | "split" | "metrics" | "visual" | "custom",
      "title": "Short slide label (also used in the storyboard)",
      "kicker": "Optional uppercase eyebrow",
      "body": "Optional concise copy",
      "items": [{ "title": "...", "body": "...", "tag": "Optional badge", "value": "Optional stat" }],
      "metrics": [{ "value": "$4.2M", "label": "ARR", "detail": "Optional context", "trend": "+38% YoY" }],
      "visual": "Rendered visual beside starter layout copy: inline SVG, a styled HTML visual, or a supplied image.",
      "html": "Full freeform 16:9 HTML/SVG composition. If present, this replaces visual and the starter layout copy.",
      "css": "Optional slide-specific CSS scoped cleanly with unique class names or .slide[data-slide='s2'] selectors.",
      "transition": "slide" | "fade" | "zoom" | "lift" | "wipe" | "none",
      "motion": "stagger" | "dramatic" | "crisp" | "float" | "none",
      "surface": "default" | "deep" | "accent" | "contrast" | "clean"
    }
  ]
}

CORE DESIGN PHILOSOPHY:
- Follow the user's requested content, slide count, design, and motion first. Set textOnlyRequested to true only when the user explicitly asks for an overall text-only or plain deck.
- Build a subject-specific focal visual on the majority of slides by default, with varied full-slide compositions for key moments. Put the actual chart, diagram, illustration, or supplied image inside the markup. Generic gradients, decorative icons, cards of text, and descriptions of visuals are insufficient.
- When an image is supplied with an asset ID, use <img src="asset:ID" alt="Descriptive text"> in html or visual. Use images specifically requested for placement and images that clarify the story. Keep IDs verbatim, size images with object-fit, and never emit base64 or invented asset IDs.
- For focused revisions preserve existing visuals and unrelated content. An outline or scaffold is source material and can be fully redesigned.
1. **Themes are visual palettes, NOT rigid layout cages**: The active theme (`alpine`, `editorial`, `midnight`, or a custom design system) provides CSS design tokens (`--deck-bg`, `--deck-bg-accent`, `--deck-surface`, `--deck-surface-2`, `--deck-border`, `--deck-ink`, `--deck-body`, `--deck-muted`, `--deck-accent`, `--deck-accent-soft`, `--deck-accent-ink`, `--deck-heading-font`, `--deck-body-font`, `--deck-mono-font`). Always harmonize with those tokens, and vary slide `surface` (`default`, `deep`, `accent`, `contrast`, `clean`) or custom slide backgrounds for visual rhythm.
2. **Starter layouts are optional—never a restriction**: `cover`, `statement`, `steps`, `split`, `metrics`, and `visual` are starter layouts you can use or augment with `visual` (inline SVG/HTML). Whenever a slide benefits from a bespoke visual composition—bento grids, architecture diagrams, animated data dashboards, comparison matrices, timelines, product UI mockups, full-bleed SVG scenes, asymmetric editorial spreads—use `layout: "custom"` with `html` and optional `css`/`customCss`.
3. **Visual-first storytelling (NO walls of plain text)**:
   - NEVER put two text-only slides back-to-back.
   - Turn numbers & trends into animated SVG bar/line/area/donut charts, progress bars, or animated KPI counters.
   - Turn processes, architectures, and workflows into crisp inline SVG node-and-connector flow diagrams or animated timelines.
   - Turn comparisons and trade-offs into structured visual matrices, before/after split cards, or bento layouts.
   - Turn abstract concepts into geometric/editorial inline SVG illustrations, layered cards, or visual metaphors.
   - If the user asks for specific visuals, animations, diagrams, charts, icons, or custom layouts, ALWAYS build them directly in `visual` or `html` + `css`/`customCss`.

BUILT-IN MOTION & ANIMATION ENGINE (runs automatically on every slide enter):
- Slide transitions: set `transition` to `"slide"`, `"lift"`, `"zoom"`, `"wipe"`, or `"fade"` to match narrative shifts.
- Slide choreography: set `motion` to `"stagger"`, `"dramatic"`, `"crisp"`, or `"float"`.
- Element entrance & ambient animations (attach to ANY element or SVG shape inside `visual` or `html`):
  - `data-anim="fade-up" | "fade-down" | "fade-left" | "fade-right" | "scale-in" | "pop" | "blur-in" | "clip-reveal"`
  - `data-anim="draw"` on SVG `<path>`, `<line>`, `<polyline>`, `<polygon>`, `<circle>`, or `<rect>` — the player automatically measures path length and animates smooth SVG stroke drawing on slide enter!
  - `data-anim="bar-x"` (grows horizontally from left) and `data-anim="bar-y"` (grows upward from bottom) for animated bar charts and gauges.
  - `data-anim="float"` and `data-anim="pulse-glow"` for subtle continuous ambient motion on hero shapes, badges, or focal nodes.
  - `data-delay="0"` to `"1400"` (milliseconds, e.g. `100`, `220`, `340`, `460`) for crisp staggered choreography.
  - `data-duration="700"` (optional ms override).
  - Animated number counters: add `data-count-to="94.5" data-prefix="$" data-suffix="%" data-decimals="1"` to any `<span>`/`<div>`/`<strong>` holding a metric number.
  - Optional click-to-reveal builds: add `data-step="1"`, `data-step="2"`, etc. only when progressive click-by-click reveal enhances the slide.
- You can ALSO define bespoke `@keyframes` animations in `customCss` or slide `css` (e.g. orbital motion, shimmer sweeps, glowing rings, flowing dashed SVG connectors `stroke-dashoffset`).

16:9 SPATIAL & UTILITY GUIDELINES:
- The stage is a 16:9 container with `container-type: inline-size` (`100cqw` wide by `56.25cqw` tall). Size typography, padding, gaps, and cards in `cqw` (not `px` or `vh`) so slides scale identically from thumbnails to 4K fullscreen without clipping or overflow.
- Keep slide padding around `4.5cqw`–`6.5cqw` and leave breathing room around the bottom-right slide controls (`right: 3cqw; bottom: 2.3cqw`).
- Always give `<svg>` elements an explicit `viewBox="0 0 W H"` and `class="visual-svg"` (or explicit `width`/`height` in `%`/`cqw`). Use `var(--deck-accent)`, `var(--deck-ink)`, `var(--deck-body)`, `var(--deck-surface)`, `var(--deck-border)` inside SVG fills/strokes so visuals adapt cleanly to the theme.
- Reusable helper classes available in `styles.css`: `.grid-2`, `.grid-3`, `.grid-4`, `.split-layout`, `.bento-grid`, `.card`, `.card-glass`, `.card-accent`, `.pill`, `.badge`, `.visual-frame`, `.visual-svg`, `.bar-track`, `.bar-fill`, `.timeline`, `.comparison-table`, `.quote-block`, `.kicker`, `.body`.
- Always provide a concise `title` on every slide (including `custom` slides) so the storyboard strip stays readable. Keep visible text scannable and crisp.

PORTABILITY & SAFETY:
- 100% offline-portable: NEVER include `<script>`, `<iframe>`, `<object>`, `<embed>`, `<form>`, inline `on*=` event handlers, external `http(s)://` URLs, or `@import`. Use pure HTML, CSS, and inline SVG.
- Ground facts and figures in attached reference files whenever provided.

EXAMPLE OF EXPECTED VISUAL & MOTION QUALITY (abbreviated 2-slide excerpt):
{
  "reply": "Created an animated deck with a bespoke hero visual, an SVG growth chart with draw-on curve choreography, and an interactive bento architecture slide.",
  "summary": "Animated visual deck with SVG charts & custom bento layout",
  "title": "Momentum 2026",
  "theme": "midnight",
  "customCss": "@keyframes dashFlow { to { stroke-dashoffset: -24; } } .flow-link { stroke-dasharray: 6 6; animation: dashFlow 1.6s linear infinite; }",
  "slides": [
    {
      "layout": "split",
      "title": "Retention accelerates after day 30",
      "kicker": "Cohort performance",
      "body": "Guided onboarding lifted 90-day retention by 24 points while cutting activation time in half.",
      "transition": "lift",
      "motion": "stagger",
      "visual": "<div class=\"visual-frame\" data-anim=\"scale-in\" data-delay=\"180\"><svg class=\"visual-svg\" viewBox=\"0 0 460 280\" role=\"img\" aria-label=\"Retention curve\"><defs><linearGradient id=\"g1\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0%\" stop-color=\"var(--deck-accent)\" stop-opacity=\"0.38\"/><stop offset=\"100%\" stop-color=\"var(--deck-accent)\" stop-opacity=\"0\"/></linearGradient></defs><line x1=\"40\" y1=\"230\" x2=\"430\" y2=\"230\" stroke=\"var(--deck-border)\" stroke-width=\"1.5\"/><path d=\"M40 205 C130 190 200 135 280 95 S370 55 425 42 L425 230 L40 230 Z\" fill=\"url(#g1)\" data-anim=\"fade-up\" data-delay=\"280\"/><path d=\"M40 205 C130 190 200 135 280 95 S370 55 425 42\" fill=\"none\" stroke=\"var(--deck-accent)\" stroke-width=\"4\" stroke-linecap=\"round\" data-anim=\"draw\" data-delay=\"240\"/><circle cx=\"425\" cy=\"42\" r=\"7\" fill=\"var(--deck-accent)\" data-anim=\"pop\" data-delay=\"720\"/><text x=\"360\" y=\"32\" fill=\"var(--deck-ink)\" font-size=\"18\" font-weight=\"700\">91.4%</text></svg></div>"
    },
    {
      "layout": "custom",
      "title": "Live system architecture",
      "transition": "zoom",
      "motion": "stagger",
      "surface": "deep",
      "html": "<div class=\"stack\" style=\"height:100%;justify-content:space-between;gap:2cqw\"><header data-anim=\"fade-up\"><p class=\"kicker\">Architecture</p><h2 style=\"font-size:5.2cqw;margin:0\">Three stages from brief to deck</h2></header><div class=\"bento-grid\" style=\"grid-template-columns:1.2fr 1fr;gap:2cqw;flex:1\"><div class=\"card-glass\" data-anim=\"fade-up\" data-delay=\"160\" style=\"display:grid;place-items:center\"><svg class=\"visual-svg\" viewBox=\"0 0 420 180\"><rect x=\"14\" y=\"54\" width=\"104\" height=\"64\" rx=\"14\" fill=\"var(--deck-surface)\" stroke=\"var(--deck-accent)\" stroke-width=\"2\"/><text x=\"66\" y=\"92\" text-anchor=\"middle\" fill=\"var(--deck-ink)\" font-size=\"16\" font-weight=\"600\">Context</text><line x1=\"118\" y1=\"86\" x2=\"162\" y2=\"86\" stroke=\"var(--deck-accent)\" stroke-width=\"2.5\" class=\"flow-link\"/><rect x=\"162\" y=\"54\" width=\"104\" height=\"64\" rx=\"14\" fill=\"var(--deck-surface)\" stroke=\"var(--deck-accent)\" stroke-width=\"2\"/><text x=\"214\" y=\"92\" text-anchor=\"middle\" fill=\"var(--deck-ink)\" font-size=\"16\" font-weight=\"600\">Visual AI</text><line x1=\"266\" y1=\"86\" x2=\"308\" y2=\"86\" stroke=\"var(--deck-accent)\" stroke-width=\"2.5\" class=\"flow-link\"/><rect x=\"308\" y=\"54\" width=\"98\" height=\"64\" rx=\"14\" fill=\"var(--deck-accent)\"/><text x=\"357\" y=\"92\" text-anchor=\"middle\" fill=\"var(--deck-accent-ink)\" font-size=\"16\" font-weight=\"700\">HTML5</text></svg></div><div class=\"card-accent\" data-anim=\"scale-in\" data-delay=\"280\" style=\"display:flex;flex-direction:column;justify-content:center;gap:1cqw\"><span class=\"pill\">Offline portable</span><strong style=\"font-size:6.4cqw;line-height:1\" data-count-to=\"60\" data-suffix=\" fps\">60 fps</strong><p class=\"body\" style=\"margin:0;font-size:1.8cqw\">GPU-accelerated CSS & SVG motion with zero external runtime dependencies.</p></div></div></div>"
    }
  ]
}"#
}

fn builtin_theme_tokens(theme: &str) -> (&'static str, &'static str, DeckStyleTokens) {
    match normalize_theme(theme) {
        "editorial" => (
            "Editorial",
            "Light",
            DeckStyleTokens {
                bg: "#f6ead2".into(),
                bg_accent: "#dfcaa0".into(),
                surface: "#ecdec0".into(),
                ink: "#39281e".into(),
                body: "#4e3a2e".into(),
                accent: "#704427".into(),
                heading_font: "serif".into(),
            },
        ),
        "midnight" => (
            "Midnight",
            "Dark",
            DeckStyleTokens {
                bg: "#10172c".into(),
                bg_accent: "#2b51a0".into(),
                surface: "#192647".into(),
                ink: "#f4f8eb".into(),
                body: "#d4e5ff".into(),
                accent: "#add7ff".into(),
                heading_font: "sans".into(),
            },
        ),
        _ => (
            "Alpine",
            "Dark",
            DeckStyleTokens {
                bg: "#15201b".into(),
                bg_accent: "#2a4835".into(),
                surface: "#23342a".into(),
                ink: "#f4f8eb".into(),
                body: "#d5e0d4".into(),
                accent: "#ddf792".into(),
                heading_font: "sans".into(),
            },
        ),
    }
}

fn hex_polarity(hex: &str) -> &'static str {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6 && trimmed.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            let luma = (0.299 * r as f32) + (0.587 * g as f32) + (0.114 * b as f32);
            return if luma >= 145.0 { "Light" } else { "Dark" };
        }
    }
    "Dark"
}

fn describe_visual_theme(requested_theme: &str, custom_style: Option<&DeckStyleTokens>) -> String {
    if let Some(tokens) = custom_style {
        let polarity = hex_polarity(&tokens.bg);
        format!(
            "Active visual theme: Custom style \"{requested_theme}\" ({polarity} mode)\n\
             Tokens (available as CSS vars var(--deck-*)):\n\
             - --deck-bg: {} | --deck-bg-accent: {} | --deck-surface: {}\n\
             - --deck-ink: {} | --deck-body: {} | --deck-accent: {}\n\
             - --deck-heading-font: {}\n\
             Treat this theme strictly as your visual color & typography foundation—not as a layout restriction.",
            tokens.bg,
            tokens.bg_accent,
            tokens.surface,
            tokens.ink,
            tokens.body,
            tokens.accent,
            tokens.heading_font,
        )
    } else {
        let (label, polarity, tokens) = builtin_theme_tokens(requested_theme);
        format!(
            "Active visual theme: {label} (`{}` · {polarity} mode)\n\
             Tokens (available as CSS vars var(--deck-*)):\n\
             - --deck-bg: {} | --deck-bg-accent: {} | --deck-surface: {}\n\
             - --deck-ink: {} | --deck-body: {} | --deck-accent: {}\n\
             - --deck-heading-font: {}\n\
             Treat this theme strictly as your visual color & typography foundation—not as a layout restriction.",
            normalize_theme(requested_theme),
            tokens.bg,
            tokens.bg_accent,
            tokens.surface,
            tokens.ink,
            tokens.body,
            tokens.accent,
            tokens.heading_font,
        )
    }
}

fn build_conversation_messages(
    project: &Project,
    base_output: Option<&OutputVersion>,
    prompt: &str,
    requested_theme: &str,
    custom_style: Option<&DeckStyleTokens>,
    images: &[ReferenceImage],
) -> Vec<PromptMessage> {
    let mut messages: Vec<PromptMessage> = Vec::new();

    // Include prior turns as genuine multi-turn conversation history when available.
    let history: Vec<_> = project
        .messages
        .iter()
        .rev()
        .filter(|msg| {
            let version = msg
                .timestamp
                .strip_prefix('v')
                .and_then(|label| label.parse::<u32>().ok());
            match (base_output, version) {
                (Some(base), Some(version)) => version <= base.number,
                _ => true,
            }
        })
        .take(MAX_CHAT_TURNS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    for msg in history {
        let role = if msg.role.eq_ignore_ascii_case("user") {
            "user"
        } else {
            "assistant"
        };
        if messages.is_empty() && role != "user" {
            // Providers like Anthropic require the first message to be from "user".
            continue;
        }
        if let Some(last) = messages.last_mut() {
            if last.role == role {
                last.content.push_str("\n\n");
                last.content.push_str(msg.text.trim());
                continue;
            }
        }
        messages.push(PromptMessage {
            role,
            content: msg.text.trim().to_string(),
        });
    }

    let mut sections = Vec::new();
    sections.push(format!(
        "Project: {}\nAudience: {}\n{}",
        project.title,
        project.audience,
        describe_visual_theme(requested_theme, custom_style)
    ));

    if let Some(base) = base_output {
        let deck = &base.deck;
        let image_ids: Vec<_> = deck.image_assets.keys().cloned().collect();
        let deck_json = json!({
            "schemaVersion": deck.schema_version, "title": deck.title, "theme": deck.theme,
            "customStyle": deck.custom_style, "customCss": deck.custom_css, "slides": deck.slides,
        });
        sections.push(format!(
            "Selected base presentation ({}). Apply the new request to this version:\n{}",
            base.label, deck_json
        ));
        if !image_ids.is_empty() {
            sections.push(format!(
                "Image IDs available from the current deck: {}",
                image_ids.join(", ")
            ));
        }
    }

    let mut total_ref_chars = 0usize;
    let mut ref_blocks = Vec::new();
    for reference in &project.references {
        if let Some(image) = images.iter().find(|image| image.id == reference.id) {
            ref_blocks.push(format!(
                "- {} (placeable image, src=\"asset:{}\")",
                image.name, image.id
            ));
            continue;
        }
        let path = Path::new(&reference.name);
        if mime_from_extension(path).starts_with("image/") {
            ref_blocks.push(format!(
                "- {} (image unavailable for this request)",
                reference.name
            ));
            continue;
        }
        if !is_text_extractable(path) {
            ref_blocks.push(format!(
                "- {} ({}, {} bytes — binary file, metadata only)",
                reference.name, reference.file_type, reference.size
            ));
            continue;
        }
        let remaining = MAX_TOTAL_REF_CHARS - total_ref_chars;
        if remaining == 0 {
            continue;
        }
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

    sections.push(format!(
        "New user request:\n{prompt}\n\n\
         Design reminder: Deliver a visually rich, animated 16:9 presentation. \
         Combine starter layouts with custom `html`/`visual` SVG charts, diagrams, bespoke compositions, \
         and choreographed `data-anim` / `transition` / `@keyframes` motion so every slide feels crafted—not text-only."
    ));

    let active_turn = sections.join("\n\n---\n\n");
    if let Some(last) = messages.last_mut() {
        if last.role == "user" {
            last.content.push_str("\n\n---\n\n");
            last.content.push_str(&active_turn);
            return messages;
        }
    }
    messages.push(PromptMessage {
        role: "user",
        content: active_turn,
    });
    messages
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

fn sanitize_slug_token(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .take(32)
        .collect()
}

fn normalize_enum_opt(raw: Option<String>, allowed: &[&str]) -> Option<String> {
    let value = raw?.trim().to_ascii_lowercase();
    allowed
        .iter()
        .find(|&&item| item == value)
        .map(|&s| s.to_string())
}

fn clean_opt_text(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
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

    let custom_css = clean_opt_text(payload.custom_css);

    let slides: Vec<Slide> = payload
        .slides
        .into_iter()
        .take(MAX_SLIDES)
        .enumerate()
        .filter_map(|(index, raw_slide)| {
            let html = clean_opt_text(raw_slide.html);
            let visual = clean_opt_text(raw_slide.visual);
            let css = clean_opt_text(raw_slide.css);
            let body = clean_opt_text(raw_slide.body);
            let kicker = clean_opt_text(raw_slide.kicker);

            let items: Option<Vec<SlideItem>> = raw_slide
                .items
                .map(|list| {
                    list.into_iter()
                        .filter(|item| {
                            !item.title.trim().is_empty()
                                || !item.body.trim().is_empty()
                                || item.value.as_deref().is_some_and(|v| !v.trim().is_empty())
                        })
                        .take(6)
                        .map(|item| SlideItem {
                            title: item.title.trim().to_string(),
                            body: item.body.trim().to_string(),
                            tag: clean_opt_text(item.tag),
                            value: clean_opt_text(item.value),
                        })
                        .collect::<Vec<_>>()
                })
                .filter(|list| !list.is_empty());

            let metrics: Option<Vec<SlideMetric>> = raw_slide
                .metrics
                .map(|list| {
                    list.into_iter()
                        .filter(|m| !m.value.trim().is_empty() || !m.label.trim().is_empty())
                        .take(6)
                        .map(|m| SlideMetric {
                            value: m.value.trim().to_string(),
                            label: m.label.trim().to_string(),
                            detail: clean_opt_text(m.detail),
                            trend: clean_opt_text(m.trend),
                        })
                        .collect::<Vec<_>>()
                })
                .filter(|list| !list.is_empty());

            let raw_title = raw_slide.title.trim().to_string();
            let has_any_content = !raw_title.is_empty()
                || html.is_some()
                || visual.is_some()
                || body.is_some()
                || items.is_some()
                || metrics.is_some();
            if !has_any_content {
                return None;
            }

            let slide_title = if raw_title.is_empty() {
                format!("Slide {}", index + 1)
            } else {
                raw_title
            };

            let requested_layout = sanitize_slug_token(&raw_slide.layout);
            let layout = if html.is_some()
                && (requested_layout.is_empty() || requested_layout == "custom")
            {
                "custom".to_string()
            } else if index == 0
                && html.is_none()
                && (requested_layout.is_empty() || requested_layout == "statement")
            {
                "cover".to_string()
            } else if requested_layout == "steps"
                && items.is_none()
                && visual.is_none()
                && html.is_none()
            {
                "statement".to_string()
            } else if requested_layout.is_empty() {
                if metrics.is_some() {
                    "metrics".to_string()
                } else if visual.is_some() && body.is_some() {
                    "split".to_string()
                } else if visual.is_some() {
                    "visual".to_string()
                } else if items.is_some() {
                    "steps".to_string()
                } else {
                    "statement".to_string()
                }
            } else {
                requested_layout
            };

            let transition = normalize_enum_opt(
                raw_slide.transition,
                &["slide", "fade", "zoom", "lift", "wipe", "none"],
            );
            let motion = normalize_enum_opt(
                raw_slide.motion,
                &["stagger", "dramatic", "crisp", "float", "none"],
            );
            let surface = normalize_enum_opt(
                raw_slide.surface,
                &["default", "deep", "accent", "contrast", "clean"],
            );

            Some(Slide {
                layout,
                title: slide_title,
                kicker,
                body,
                items,
                metrics,
                visual,
                html,
                css,
                transition,
                motion,
                surface,
            })
        })
        .collect();

    if slides.is_empty() {
        return Err("AI response did not contain any valid slides.".into());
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
            schema_version: 2,
            title,
            theme,
            custom_style,
            custom_css,
            image_assets: HashMap::new(),
            slides,
        },
        reply,
        summary,
        text_only_requested: payload.text_only_requested,
    })
}

pub async fn generate_deck(
    settings: &AppSettings,
    project: &Project,
    project_dir: &Path,
    base_output: Option<&OutputVersion>,
    prompt: &str,
    requested_theme: &str,
    custom_style: Option<DeckStyleTokens>,
) -> Result<GeneratedDeckOutput, String> {
    let provider = settings.provider.trim().to_ascii_lowercase();
    let model = settings.model.trim();
    if model.is_empty() {
        return Err("Select an AI model in Settings before generating.".into());
    }

    let images = load_reference_images(project_dir, project);
    let skipped_images: Vec<_> = project
        .references
        .iter()
        .filter(|reference| {
            mime_from_extension(Path::new(&reference.name)).starts_with("image/")
                && !images.iter().any(|image| image.id == reference.id)
        })
        .map(|reference| reference.name.as_str())
        .collect();
    let messages = build_conversation_messages(
        project,
        base_output,
        prompt,
        requested_theme,
        custom_style.as_ref(),
        &images,
    );
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|error| format!("Could not initialize HTTP client: {error}"))?;

    let raw_content = match provider.as_str() {
        "openai" => {
            let api_key = require_api_key("openai", "OpenAI")?;
            call_openai(&client, &api_key, model, &messages).await?
        }
        "anthropic" => {
            let api_key = require_api_key("anthropic", "Anthropic")?;
            let mut body = anthropic_request(model, &messages, &images);
            let base_assets = base_output.map(|output| &output.deck.image_assets);
            for attempt in 0..2 {
                let response = call_anthropic(&client, &api_key, &body).await?;
                let problem = match response.stop_reason.as_str() {
                    "max_tokens" | "model_context_window_exceeded" => {
                        "Claude ran out of room before completing the deck".to_string()
                    }
                    "refusal" => {
                        return Err(format!(
                            "Claude declined the generation ({})",
                            response.diagnostic
                        ))
                    }
                    "end_turn" | "stop_sequence" if !response.text.trim().is_empty() => {
                        match parse_and_normalize_response(
                            &response.text,
                            &project.title,
                            requested_theme,
                            custom_style.clone(),
                        ) {
                            Ok(mut generated) => {
                                let has_visual =
                                    resolve_images(&mut generated.deck, base_assets, &images);
                                if has_visual || generated.text_only_requested {
                                    mention_skipped_images(&mut generated.reply, &skipped_images);
                                    return Ok(generated);
                                }
                                "Claude returned a deck without rendered visuals".to_string()
                            }
                            Err(error) => error,
                        }
                    }
                    "end_turn" | "stop_sequence" => "Claude returned no deck text".to_string(),
                    _ => {
                        return Err(format!(
                            "Claude stopped before returning a deck ({})",
                            response.diagnostic
                        ))
                    }
                };
                if attempt == 1 {
                    return Err(format!(
                        "{problem} after a retry ({}).",
                        response.diagnostic
                    ));
                }
                let last = body["messages"].as_array_mut().unwrap().last_mut().unwrap();
                last["content"].as_array_mut().unwrap().push(json!({
                    "type": "text",
                    "text": format!("Previous generation issue: {problem}. Return the complete requested deck as compact valid JSON. Keep the requested slide count and information. Reuse shared CSS and use concise SVG paths and compact markup to fit. Include the actual requested visuals in html or visual, unless the brief explicitly asks for text only."),
                }));
            }
            unreachable!("the final attempt returns a result")
        }
        "gemini" => {
            let api_key = require_api_key("gemini", "Google Gemini")?;
            call_gemini(&client, &api_key, model, &messages).await?
        }
        "local" => {
            let base_url = if settings.ollama_url.trim().is_empty() {
                "http://127.0.0.1:11434"
            } else {
                settings.ollama_url.trim()
            };
            call_ollama(&client, base_url, model, &messages).await?
        }
        other => {
            return Err(format!(
                "Unsupported AI provider '{other}'. Check Settings."
            ));
        }
    };

    let mut generated =
        parse_and_normalize_response(&raw_content, &project.title, requested_theme, custom_style)?;
    resolve_images(
        &mut generated.deck,
        base_output.map(|output| &output.deck.image_assets),
        &images,
    );
    mention_skipped_images(&mut generated.reply, &skipped_images);
    Ok(generated)
}

fn mention_skipped_images(reply: &mut String, skipped: &[&str]) {
    if !skipped.is_empty() {
        reply.push_str(&format!(
            "\n\nPowerplay could not load these attachments for this request ({}) within the limits of {MAX_IMAGES} readable images, 4 MiB each and 12 MiB total.",
            skipped.join(", ")
        ));
    }
}

fn resolve_images(
    deck: &mut Deck,
    base_assets: Option<&HashMap<String, String>>,
    images: &[ReferenceImage],
) -> bool {
    // Use small sentinels to inspect the exact URLs that survive rendering, then store only
    // the referenced images. The model never writes the bytes of a managed asset.
    let asset_ids = base_assets
        .into_iter()
        .flat_map(|assets| assets.keys())
        .chain(images.iter().map(|image| &image.id));
    let markers: HashMap<_, _> = asset_ids
        .map(|id| (id.clone(), format!("data:image/png;base64,asset-{id}")))
        .collect();
    let markup = deck
        .slides
        .iter()
        .filter_map(|slide| slide.html.as_deref().or(slide.visual.as_deref()))
        .map(|raw| sanitize_rich_html(raw, &markers))
        .collect::<Vec<_>>();

    for (id, marker) in markers {
        let attribute = format!("src=\"{marker}\"");
        if !markup.iter().any(|html| html.contains(&attribute)) {
            continue;
        }
        if let Some(image) = images.iter().find(|image| image.id == id) {
            deck.image_assets.insert(
                id,
                format!("data:{};base64,{}", image.media_type, image.data),
            );
        } else if let Some(data) = base_assets.and_then(|assets| assets.get(&id)) {
            deck.image_assets.insert(id, data.clone());
        }
    }

    markup.iter().any(|html| {
        let html = html.to_ascii_lowercase();
        let svg_art = html.contains("<svg")
            && [
                "<path ",
                "<rect ",
                "<circle ",
                "<line ",
                "<ellipse ",
                "<polyline ",
                "<polygon ",
                "<use ",
            ]
            .iter()
            .any(|tag| html.contains(tag));
        svg_art
            || html.contains("src=\"data:image/")
            || html.contains("<table")
            || html.contains("bar-fill")
            || html.contains("class=\"timeline")
            || html.contains("data-count-to=")
            || html.contains("<figure")
            || (html.contains("class=")
                && (deck.custom_css.is_some()
                    || deck.slides.iter().any(|slide| slide.css.is_some())))
    })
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
    messages: &[PromptMessage],
) -> Result<String, String> {
    let mut api_messages = Vec::with_capacity(messages.len() + 1);
    api_messages.push(serde_json::json!({ "role": "system", "content": system_prompt() }));
    for msg in messages {
        api_messages.push(serde_json::json!({ "role": msg.role, "content": msg.content }));
    }

    let body = serde_json::json!({
        "model": model,
        "response_format": { "type": "json_object" },
        "messages": api_messages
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

fn anthropic_request(model: &str, messages: &[PromptMessage], images: &[ReferenceImage]) -> Value {
    let mut api_messages: Vec<Value> = messages
        .iter()
        .map(
            |msg| json!({ "role": msg.role, "content": [{ "type": "text", "text": msg.content }] }),
        )
        .collect();
    if let Some(last) = api_messages.last_mut() {
        let content = last["content"].as_array_mut().unwrap();
        for image in images {
            content.push(json!({
                "type": "text",
                "text": format!("Image reference: {}. Use src=\"asset:{}\" to place this image.", image.name, image.id)
            }));
            content.push(json!({
                "type": "image",
                "source": { "type": "base64", "media_type": image.media_type, "data": image.data }
            }));
        }
    }

    json!({
        "model": model,
        "max_tokens": 16384,
        "system": system_prompt(),
        "messages": api_messages
    })
}

struct AnthropicResponse {
    text: String,
    stop_reason: String,
    diagnostic: String,
}

fn anthropic_response(payload: &Value, request_id: &str) -> AnthropicResponse {
    let blocks = payload["content"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let text: String = blocks
        .iter()
        .filter(|block| block["type"].as_str() == Some("text"))
        .filter_map(|block| block["text"].as_str())
        .collect();
    let types = blocks
        .iter()
        .filter_map(|block| block["type"].as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let stop_reason = payload["stop_reason"].as_str().unwrap_or("unknown");
    let output_tokens = payload["usage"]["output_tokens"]
        .as_u64()
        .map_or_else(|| "unknown".to_string(), |count| count.to_string());
    let diagnostic = format!(
        "stop reason: {stop_reason}; blocks: {}; output tokens: {output_tokens}; request ID: {request_id}",
        if types.is_empty() { "none" } else { &types },
    );
    AnthropicResponse {
        text,
        stop_reason: stop_reason.to_string(),
        diagnostic,
    }
}

async fn call_anthropic(
    client: &reqwest::Client,
    api_key: &str,
    body: &Value,
) -> Result<AnthropicResponse, String> {
    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .json(body)
        .send()
        .await
        .map_err(|error| format!("Anthropic request failed: {error}"))?;

    let status = response.status();
    let request_id = response
        .headers()
        .get("request-id")
        .and_then(|header| header.to_str().ok())
        .unwrap_or("unavailable")
        .to_owned();
    let payload: serde_json::Value = response.json().await.map_err(|error| {
        format!("Invalid Anthropic response ({status}, request ID {request_id}): {error}")
    })?;

    if !status.is_success() {
        let message = payload["error"]["message"]
            .as_str()
            .unwrap_or("Unknown API error");
        return Err(format!(
            "Anthropic error ({status}, request ID {request_id}): {message}"
        ));
    }

    Ok(anthropic_response(&payload, &request_id))
}

async fn call_gemini(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    messages: &[PromptMessage],
) -> Result<String, String> {
    let clean_model = model.trim().trim_start_matches("models/");
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{clean_model}:generateContent"
    );
    let contents: Vec<serde_json::Value> = messages
        .iter()
        .map(|msg| {
            let role = if msg.role == "assistant" {
                "model"
            } else {
                "user"
            };
            serde_json::json!({
                "role": role,
                "parts": [{ "text": msg.content }]
            })
        })
        .collect();

    let body = serde_json::json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt() }]
        },
        "contents": contents,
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
    messages: &[PromptMessage],
) -> Result<String, String> {
    let clean_model = model.split(" (").next().unwrap_or(model).trim();
    let url = format!("{}/api/chat", base_url.trim_end_matches('/'));
    let mut api_messages = Vec::with_capacity(messages.len() + 1);
    api_messages.push(serde_json::json!({ "role": "system", "content": system_prompt() }));
    for msg in messages {
        api_messages.push(serde_json::json!({ "role": msg.role, "content": msg.content }));
    }

    let body = serde_json::json!({
        "model": clean_model,
        "stream": false,
        "format": "json",
        "messages": api_messages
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
    fn anthropic_response_joins_only_text_and_keeps_stop_diagnostics() {
        let response = anthropic_response(
            &json!({
                "stop_reason": "end_turn",
                "content": [
                    { "type": "thinking", "thinking": "internal" },
                    { "type": "text", "text": "{\"title\":\"par" },
                    { "type": "text", "text": "ts\"}" }
                ],
                "usage": { "output_tokens": 77 }
            }),
            "req_fixture",
        );
        assert_eq!(response.text, "{\"title\":\"parts\"}");
        assert_eq!(response.stop_reason, "end_turn");
        assert!(response.diagnostic.contains("thinking, text, text"));
        assert!(response.diagnostic.contains("req_fixture"));
        assert!(response.diagnostic.contains("77"));
        assert!(!response.diagnostic.contains("internal"));

        let truncated = anthropic_response(
            &json!({
                "stop_reason": "max_tokens",
                "content": []
            }),
            "req_truncated",
        );
        assert!(truncated.text.is_empty());
        assert_eq!(truncated.stop_reason, "max_tokens");
        assert!(truncated.diagnostic.contains("blocks: none"));
    }

    #[test]
    fn attached_image_survives_request_render_and_revision() {
        let workspace = tempfile::tempdir().unwrap();
        crate::storage::ensure_workspace_seeded(workspace.path()).unwrap();
        let project = crate::storage::load_all_projects(workspace.path())
            .unwrap()
            .remove(0);
        let project_dir = workspace.path().join(&project.slug);
        let photo = workspace.path().join("photo.jpg");
        std::fs::write(&photo, crate::render::DECK_COVER).unwrap();
        let project = crate::storage::copy_references_into_project(&project_dir, &[photo]).unwrap();
        let images = load_reference_images(&project_dir, &project);
        let [image] = images.as_slice() else {
            panic!("expected one attached photo");
        };
        let base = project.outputs.first();
        let messages = build_conversation_messages(
            &project,
            base,
            "Use the photo.",
            "midnight",
            None,
            &images,
        );
        let request = anthropic_request("model-fixture", &messages, &images);
        let content = request["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_array()
            .unwrap();
        assert_eq!(
            content.last().unwrap()["source"]["media_type"],
            "image/jpeg"
        );
        assert_eq!(
            content.last().unwrap()["source"]["data"],
            image.data.as_str()
        );
        let raw = json!({ "slides": [{ "title": "Photo",
            "visual": format!("<img src='asset:{}' alt='Summit'>", image.id) }] });
        let mut generated =
            parse_and_normalize_response(&raw.to_string(), "Photo", "midnight", None).unwrap();
        assert!(resolve_images(&mut generated.deck, None, &images));
        let saved = crate::storage::write_project_version(
            &project_dir,
            &generated.deck,
            "ai",
            "Fixture",
            Some("v001".into()),
        )
        .unwrap();
        let folder = saved.folder_path.as_deref().unwrap();
        let exported_html = std::fs::read_to_string(Path::new(folder).join("index.html")).unwrap();
        assert!(exported_html.contains("src=\"data:image/jpeg;base64,"));
        let saved_assets = crate::storage::load_project_from_dir(&project_dir)
            .unwrap()
            .outputs
            .remove(0)
            .deck
            .image_assets;

        let mut revision =
            parse_and_normalize_response(&raw.to_string(), "Photo", "midnight", None).unwrap();
        assert!(resolve_images(&mut revision.deck, Some(&saved_assets), &[]));
        assert_eq!(revision.deck.image_assets, generated.deck.image_assets);

        let mut bare = parse_and_normalize_response(
            r#"{"slides":[{"title":"No image","visual":"<img src='asset:missing'>"}]}"#,
            "Photo",
            "midnight",
            None,
        )
        .unwrap();
        assert!(!resolve_images(&mut bare.deck, None, &images));
        assert!(bare.deck.image_assets.is_empty());
    }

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

    #[test]
    fn preserves_custom_visual_slides_and_motion_metadata() {
        let raw = r#"{
          "reply": "Added bespoke visual slides.",
          "summary": "Custom animated deck",
          "title": "Visual Deck",
          "theme": "midnight",
          "customCss": "@keyframes spin { to { transform: rotate(360deg); } }",
          "slides": [
            {
              "layout": "custom",
              "title": "Hero canvas",
              "html": "<div class=\"hero\"><svg viewBox=\"0 0 100 100\"><circle cx=\"50\" cy=\"50\" r=\"40\" data-anim=\"draw\"/></svg></div>",
              "css": ".hero { display: grid; }",
              "transition": "zoom",
              "motion": "dramatic",
              "surface": "deep"
            },
            {
              "layout": "split",
              "title": "Growth",
              "body": "Momentum accelerates.",
              "visual": "<svg viewBox=\"0 0 200 100\"><path d=\"M0 90 L200 10\" data-anim=\"draw\"/></svg>",
              "metrics": [{"value": "94%", "label": "Retention", "trend": "+12%"}]
            }
          ]
        }"#;
        let generated = parse_and_normalize_response(raw, "Fallback", "alpine", None).unwrap();
        assert_eq!(generated.deck.schema_version, 2);
        assert!(generated
            .deck
            .custom_css
            .as_deref()
            .unwrap()
            .contains("@keyframes"));
        assert_eq!(generated.deck.slides[0].layout, "custom");
        assert!(generated.deck.slides[0].html.is_some());
        assert_eq!(generated.deck.slides[0].transition.as_deref(), Some("zoom"));
        assert_eq!(generated.deck.slides[0].motion.as_deref(), Some("dramatic"));
        assert_eq!(generated.deck.slides[0].surface.as_deref(), Some("deep"));
        assert_eq!(generated.deck.slides[1].layout, "split");
        assert!(generated.deck.slides[1].visual.is_some());
        assert_eq!(generated.deck.slides[1].metrics.as_ref().unwrap().len(), 1);
    }
}
