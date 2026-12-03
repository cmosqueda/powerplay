use crate::models::{Deck, DeckStyleTokens, Slide};

pub const DECK_STYLES: &str = include_str!("../../web/deck/styles.css");
pub const DECK_PLAYER: &str = include_str!("../../web/deck/slides.js");
pub const DECK_COVER: &[u8] = include_bytes!("../../web/deck/assets/summit.jpg");

pub fn normalize_theme(theme: &str) -> &'static str {
    match theme {
        "editorial" => "editorial",
        "midnight" => "midnight",
        "alpine" => "alpine",
        _ => "alpine",
    }
}

fn safe_hex_color<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
    {
        trimmed
    } else {
        fallback
    }
}

fn heading_font_stack(font: &str) -> &'static str {
    match font {
        "serif" => "Georgia, 'Times New Roman', serif",
        "mono" => "'Cascadia Code', Consolas, monospace",
        _ => "'Segoe UI', system-ui, sans-serif",
    }
}

fn custom_stage_style_attr(tokens: &DeckStyleTokens) -> String {
    let vars = format!(
        "--deck-bg:{};--deck-bg-accent:{};--deck-surface:{};--deck-ink:{};--deck-body:{};--deck-accent:{};--deck-heading-font:{}",
        safe_hex_color(&tokens.bg, "#15201b"),
        safe_hex_color(&tokens.bg_accent, "#2a4835"),
        safe_hex_color(&tokens.surface, "#23342a"),
        safe_hex_color(&tokens.ink, "#f4f8eb"),
        safe_hex_color(&tokens.body, "#d5e0d4"),
        safe_hex_color(&tokens.accent, "#ddf792"),
        heading_font_stack(&tokens.heading_font),
    );
    format!(" style=\"{}\"", escape_html(&vars))
}

pub fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn render_slide(slide: &Slide, index: usize, cover_source: &str) -> String {
    let heading = if index == 0 { "h1" } else { "h2" };
    let heading_class = if slide.title.chars().count() > 33 {
        " class=\"long-title\""
    } else {
        ""
    };
    let is_cover = slide.layout == "cover";
    let is_steps = slide.layout == "steps";
    let layout = if is_cover {
        "cover"
    } else if is_steps {
        "steps"
    } else {
        "statement"
    };

    let image = if is_cover && !cover_source.is_empty() {
        format!(
            "<img class=\"cover-image\" src=\"{}\" alt=\"\">",
            escape_html(cover_source)
        )
    } else {
        String::new()
    };

    let content = if is_steps {
        let items_html: String = slide
            .items
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|item| {
                format!(
                    "<li><h3>{}</h3><p>{}</p></li>",
                    escape_html(&item.title),
                    escape_html(&item.body)
                )
            })
            .collect();
        format!("<ol class=\"steps-list\">{items_html}</ol>")
    } else if let Some(body) = slide.body.as_deref().filter(|text| !text.trim().is_empty()) {
        format!("<p class=\"body\">{}</p>", escape_html(body))
    } else {
        String::new()
    };

    let kicker = slide
        .kicker
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| format!("<p class=\"kicker\">{}</p>", escape_html(text)))
        .unwrap_or_default();

    let state_attrs = if index == 0 {
        "data-active"
    } else {
        "aria-hidden=\"true\" inert"
    };

    format!(
        "<section class=\"slide {layout}\" {state_attrs}>\n    {image}\n    <div class=\"slide-copy\">\n      {kicker}\n      <{heading}{heading_class}>{}</{heading}>\n      {content}\n    </div>\n  </section>",
        escape_html(&slide.title)
    )
}

pub fn render_deck_html(deck: &Deck) -> String {
    let (theme, stage_style) = match deck.custom_style.as_ref() {
        Some(tokens) => ("custom", custom_stage_style_attr(tokens)),
        None => (normalize_theme(&deck.theme), String::new()),
    };
    let cover_source = if theme == "alpine" {
        "./assets/summit.jpg"
    } else {
        ""
    };
    let slides_html: String = deck
        .slides
        .iter()
        .enumerate()
        .map(|(index, slide)| render_slide(slide, index, cover_source))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>{}</title>\n  <link rel=\"stylesheet\" href=\"./styles.css\">\n</head>\n<body>\n  <main class=\"stage\" data-theme=\"{theme}\"{stage_style} aria-label=\"{}\">\n    {slides_html}\n    <nav class=\"controls\" aria-label=\"Slide controls\">\n      <button type=\"button\" data-previous aria-label=\"Previous slide\">←</button>\n      <output data-progress aria-live=\"polite\"></output>\n      <button type=\"button\" data-next aria-label=\"Next slide\">→</button>\n    </nav>\n  </main>\n  <script src=\"./slides.js\"></script>\n</body>\n</html>",
        escape_html(&deck.title),
        escape_html(&deck.title)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SlideItem;

    #[test]
    fn escapes_html_and_uses_relative_assets() {
        let deck = Deck {
            schema_version: 1,
            title: "A \"quoted\" & <unsafe> deck".into(),
            theme: "alpine".into(),
            custom_style: None,
            slides: vec![
                Slide {
                    layout: "cover".into(),
                    title: "<script>alert(1)</script>".into(),
                    kicker: Some("Audience & Team".into()),
                    body: Some("Body <img src=x>".into()),
                    items: None,
                },
                Slide {
                    layout: "steps".into(),
                    title: "Plan".into(),
                    kicker: None,
                    body: None,
                    items: Some(vec![SlideItem {
                        title: "Step 1 & 2".into(),
                        body: "Safe <text>".into(),
                    }]),
                },
            ],
        };
        let html = render_deck_html(&deck);
        assert!(html.contains("./styles.css"));
        assert!(html.contains("./slides.js"));
        assert!(html.contains("./assets/summit.jpg"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!html.contains("<script>alert"));
    }

    #[test]
    fn renders_custom_style_with_sanitized_hex_tokens() {
        let deck = Deck {
            schema_version: 1,
            title: "Brand deck".into(),
            theme: "custom-1".into(),
            custom_style: Some(DeckStyleTokens {
                bg: "#121826".into(),
                bg_accent: "#3344aa".into(),
                surface: "#1e273d".into(),
                ink: "#ffffff".into(),
                body: "#cbd5e1".into(),
                accent: "evil;url(x)".into(),
                heading_font: "serif".into(),
            }),
            slides: vec![Slide {
                layout: "cover".into(),
                title: "Cover".into(),
                kicker: None,
                body: None,
                items: None,
            }],
        };
        let html = render_deck_html(&deck);
        assert!(html.contains("data-theme=\"custom\""));
        assert!(html.contains("--deck-bg:#121826"));
        assert!(html.contains("--deck-accent:#ddf792"));
        assert!(!html.contains("evil"));
    }
}
