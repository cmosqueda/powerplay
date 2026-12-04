use crate::models::{Deck, DeckStyleTokens, Slide};
use std::collections::HashMap;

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

fn strip_case_insensitive_pattern(input: &str, needle: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while !rest.is_empty() {
        let lower = rest.to_ascii_lowercase();
        if let Some(pos) = lower.find(needle) {
            result.push_str(&rest[..pos]);
            rest = &rest[pos + needle.len()..];
        } else {
            result.push_str(rest);
            break;
        }
    }
    result
}

fn strip_tag_block_ci(input: &str, tag_lower: &str) -> String {
    let open_needle = format!("<{tag_lower}");
    let close_needle = format!("</{tag_lower}");
    let mut result = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let rest_lower = input[i..].to_ascii_lowercase();
        if let Some(open_rel) = rest_lower.find(&open_needle) {
            result.push_str(&input[i..i + open_rel]);
            let after_open = i + open_rel + open_needle.len();
            let tail_lower = input[after_open..].to_ascii_lowercase();
            if let Some(close_rel) = tail_lower.find(&close_needle) {
                let after_close = after_open + close_rel + close_needle.len();
                if let Some(gt_rel) = input[after_close..].find('>') {
                    i = after_close + gt_rel + 1;
                    continue;
                }
            }
            break;
        } else {
            result.push_str(&input[i..]);
            break;
        }
    }
    result
}

pub fn sanitize_css(raw: &str) -> String {
    let mut css = strip_tag_block_ci(raw, "script");
    // Strip any </style...> closing tag and stray </ sequences to prevent tag breakout.
    let mut cleaned_tags = String::with_capacity(css.len());
    let mut k = 0;
    while k < css.len() {
        let rest = &css[k..];
        if rest.len() >= 7 && rest[..7].eq_ignore_ascii_case("</style") {
            if let Some(gt) = rest.find('>') {
                k += gt + 1;
                continue;
            }
            break;
        }
        if rest.starts_with("</") {
            k += 2;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        cleaned_tags.push(ch);
        k += ch.len_utf8();
    }
    css = cleaned_tags;
    css = strip_case_insensitive_pattern(&css, "javascript:");
    css = strip_case_insensitive_pattern(&css, "vbscript:");
    css = strip_case_insensitive_pattern(&css, "expression(");
    css = strip_case_insensitive_pattern(&css, "behavior:");
    css = strip_case_insensitive_pattern(&css, "-moz-binding");

    // Strip @import rules.
    let mut no_import = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@'
            && css[i..].len() >= 7
            && css[i..i + 7].eq_ignore_ascii_case("@import")
        {
            while i < bytes.len() && bytes[i] != b';' && bytes[i] != b'\n' {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            continue;
        }
        let ch = css[i..].chars().next().unwrap();
        no_import.push(ch);
        i += ch.len_utf8();
    }

    // Filter external url(...) references while preserving local SVG url(#id) references.
    let mut out = String::with_capacity(no_import.len());
    let mut cursor = 0;
    while cursor < no_import.len() {
        let slice = &no_import[cursor..];
        if slice.len() >= 4 && slice[..4].eq_ignore_ascii_case("url(") {
            if let Some(close_rel) = slice[4..].find(')') {
                let inner = slice[4..4 + close_rel].trim().trim_matches(['"', '\'']).trim();
                if inner.starts_with('#') {
                    out.push_str(&slice[..4 + close_rel + 1]);
                } else {
                    out.push_str("none");
                }
                cursor += 4 + close_rel + 1;
                continue;
            }
        }
        let ch = slice.chars().next().unwrap();
        out.push(ch);
        cursor += ch.len_utf8();
    }

    out.trim().to_string()
}

fn is_dangerous_container_tag(tag_lower: &str) -> bool {
    matches!(
        tag_lower,
        "script"
            | "style"
            | "iframe"
            | "object"
            | "embed"
            | "applet"
            | "noscript"
            | "foreignobject"
            | "template"
            | "form"
    )
}

fn is_allowed_tag(tag_lower: &str) -> bool {
    matches!(
        tag_lower,
        // Semantic & layout HTML
        "div"
            | "span"
            | "section"
            | "article"
            | "header"
            | "footer"
            | "main"
            | "aside"
            | "nav"
            | "figure"
            | "figcaption"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "p"
            | "strong"
            | "b"
            | "em"
            | "i"
            | "u"
            | "s"
            | "small"
            | "mark"
            | "sub"
            | "sup"
            | "code"
            | "pre"
            | "blockquote"
            | "cite"
            | "q"
            | "abbr"
            | "time"
            | "br"
            | "hr"
            | "ul"
            | "ol"
            | "li"
            | "dl"
            | "dt"
            | "dd"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "th"
            | "td"
            | "caption"
            | "colgroup"
            | "col"
            | "img"
            | "details"
            | "summary"
            // Inline SVG & vector graphics
            | "svg"
            | "g"
            | "defs"
            | "symbol"
            | "use"
            | "title"
            | "desc"
            | "path"
            | "circle"
            | "ellipse"
            | "rect"
            | "line"
            | "polyline"
            | "polygon"
            | "text"
            | "tspan"
            | "textpath"
            | "lineargradient"
            | "radialgradient"
            | "stop"
            | "clippath"
            | "mask"
            | "pattern"
            | "marker"
            | "filter"
            | "fegaussianblur"
            | "fedropshadow"
            | "feoffset"
            | "feblend"
            | "fecolormatrix"
            | "femerge"
            | "femergenode"
            | "animate"
            | "animatetransform"
            | "set"
    )
}

fn is_safe_url_value(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with('#') {
        return true;
    }
    if trimmed.get(..9).is_some_and(|prefix| prefix.eq_ignore_ascii_case("./assets/"))
        && !trimmed.contains("..")
    {
        return true;
    }
    trimmed.split_once(',').is_some_and(|(prefix, _)| {
        matches!(prefix.to_ascii_lowercase().as_str(),
            "data:image/png;base64" | "data:image/jpeg;base64" |
            "data:image/webp;base64" | "data:image/gif;base64")
    })
}

fn sanitize_attributes(raw_attrs: &str, tag: &str, images: &HashMap<String, String>) -> String {
    let bytes = raw_attrs.as_bytes();
    let mut i = 0;
    let mut out = String::new();

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
            && bytes[i] != b'>'
        {
            i += 1;
        }
        let attr_name = &raw_attrs[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }

        let mut attr_value: Option<&str> = None;
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                attr_value = Some(&raw_attrs[val_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let val_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                attr_value = Some(&raw_attrs[val_start..i]);
            }
        }

        if attr_name.is_empty()
            || !attr_name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.'))
        {
            continue;
        }

        let lower = attr_name.to_ascii_lowercase();
        if lower.starts_with("on")
            || matches!(lower.as_str(), "srcdoc" | "srcset" | "formaction" | "action" | "ping")
        {
            continue;
        }

        if matches!(lower.as_str(), "href" | "xlink:href" | "src") {
            let Some(val) = attr_value else {
                continue;
            };
            let val = val.trim();
            let val = match val.strip_prefix("asset:") {
                Some(id) if tag == "img" && lower == "src" => {
                    let Some(image) = images.get(id).filter(|image| image.starts_with("data:image/")) else {
                        continue;
                    };
                    image.as_str()
                }
                _ => val,
            };
            if !is_safe_url_value(val) {
                continue;
            }
            out.push(' ');
            out.push_str(attr_name);
            out.push_str("=\"");
            out.push_str(&escape_html(val.trim()));
            out.push('"');
            continue;
        }

        if lower == "style" {
            if let Some(val) = attr_value {
                let clean_style = sanitize_css(val);
                if !clean_style.is_empty() {
                    out.push(' ');
                    out.push_str("style=\"");
                    out.push_str(&escape_html(&clean_style));
                    out.push('"');
                }
            }
            continue;
        }

        out.push(' ');
        out.push_str(attr_name);
        if let Some(val) = attr_value {
            out.push_str("=\"");
            out.push_str(&escape_html(val));
            out.push('"');
        }
    }

    out
}

pub fn sanitize_rich_html(raw: &str, images: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            let ch = raw[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }

        // Skip HTML comments
        if raw[i..].starts_with("<!--") {
            if let Some(end_rel) = raw[i + 4..].find("-->") {
                i += 4 + end_rel + 3;
            } else {
                break;
            }
            continue;
        }

        // Find end of tag respecting quoted attributes
        let mut j = i + 1;
        let mut quote: Option<u8> = None;
        while j < bytes.len() {
            let b = bytes[j];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                break;
            }
            j += 1;
        }

        if j >= bytes.len() {
            // Unclosed tag, emit escaped literal
            out.push_str(&escape_html(&raw[i..]));
            break;
        }

        let tag_body = raw[i + 1..j].trim();
        i = j + 1;

        if tag_body.is_empty() || tag_body.starts_with('!') || tag_body.starts_with('?') {
            continue;
        }

        let is_closing = tag_body.starts_with('/');
        let after_slash = if is_closing {
            tag_body[1..].trim_start()
        } else {
            tag_body
        };

        let name_end = after_slash
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(after_slash.len());
        let tag_name = &after_slash[..name_end];
        let tag_lower = tag_name.to_ascii_lowercase();

        if tag_name.is_empty()
            || !tag_name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b':')
        {
            continue;
        }

        if !is_closing && is_dangerous_container_tag(&tag_lower) {
            let self_closing = tag_body.ends_with('/');
            if !self_closing {
                let close_needle = format!("</{tag_lower}");
                let rest_lower = raw[i..].to_ascii_lowercase();
                if let Some(close_pos) = rest_lower.find(&close_needle) {
                    let after_close = i + close_pos + close_needle.len();
                    if let Some(gt_rel) = raw[after_close..].find('>') {
                        i = after_close + gt_rel + 1;
                    } else {
                        break;
                    }
                }
            }
            continue;
        }

        if !is_allowed_tag(&tag_lower) {
            continue;
        }

        if is_closing {
            out.push_str("</");
            out.push_str(tag_name);
            out.push('>');
            continue;
        }

        let rest_attrs = &after_slash[name_end..];
        let self_closing = rest_attrs.trim_end().ends_with('/');
        let attr_slice = if self_closing {
            rest_attrs.trim_end().trim_end_matches('/')
        } else {
            rest_attrs
        };
        let clean_attrs = sanitize_attributes(attr_slice, &tag_lower, images);
        out.push('<');
        out.push_str(tag_name);
        out.push_str(&clean_attrs);
        if self_closing {
            out.push_str(" />");
        } else {
            out.push('>');
        }
    }

    out
}

fn safe_layout_class(layout: &str) -> String {
    let clean: String = layout
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-')
        .take(28)
        .collect();
    if clean.is_empty() {
        "statement".to_string()
    } else {
        clean
    }
}

fn safe_data_attr(name: &str, value: Option<&str>, allowed: &[&str]) -> String {
    let Some(raw) = value else {
        return String::new();
    };
    let lower = raw.trim().to_ascii_lowercase();
    if allowed.iter().any(|&a| a == lower) {
        format!(" data-{name}=\"{lower}\"")
    } else {
        String::new()
    }
}

fn render_slide(
    slide: &Slide,
    index: usize,
    cover_source: &str,
    images: &HashMap<String, String>,
) -> String {
    let slide_num = index + 1;
    let state_attrs = if index == 0 {
        "data-active"
    } else {
        "aria-hidden=\"true\" inert"
    };
    let transition_attr = safe_data_attr(
        "transition",
        slide.transition.as_deref(),
        &["slide", "fade", "zoom", "lift", "wipe", "none"],
    );
    let motion_attr = safe_data_attr(
        "motion",
        slide.motion.as_deref(),
        &["stagger", "dramatic", "crisp", "float", "none"],
    );
    let surface_attr = safe_data_attr(
        "surface",
        slide.surface.as_deref(),
        &["default", "deep", "accent", "contrast", "clean"],
    );

    // Freeform custom slide composition: unrestricted 16:9 HTML + inline SVG canvas
    if let Some(raw_html) = slide.html.as_deref().filter(|h| !h.trim().is_empty()) {
        let clean_html = sanitize_rich_html(raw_html, images);
        let layout_slug = safe_layout_class(&slide.layout);
        let extra = if layout_slug == "custom" {
            String::new()
        } else {
            format!(" {layout_slug}")
        };
        return format!(
            "<section class=\"slide custom{extra}\" data-slide=\"s{slide_num}\"{transition_attr}{motion_attr}{surface_attr} {state_attrs}>\n    <div class=\"slide-custom-root\">{clean_html}</div>\n  </section>"
        );
    }

    let heading = if index == 0 { "h1" } else { "h2" };
    let heading_class = if slide.title.chars().count() > 38 {
        " class=\"long-title\""
    } else {
        ""
    };
    let layout = safe_layout_class(&slide.layout);
    let is_cover = layout == "cover";
    let clean_visual = slide
        .visual
        .as_deref()
        .filter(|v| !v.trim().is_empty())
        .map(|visual| sanitize_rich_html(visual, images))
        .filter(|v| !v.trim().is_empty());
    let has_visual = clean_visual.is_some();
    let has_visual_attr = if has_visual { " data-has-visual" } else { "" };

    let image = if is_cover && !has_visual && !cover_source.is_empty() {
        format!(
            "<img class=\"cover-image\" src=\"{}\" alt=\"\">",
            escape_html(cover_source)
        )
    } else {
        String::new()
    };

    let mut content_parts = Vec::new();
    if let Some(body) = slide.body.as_deref().filter(|text| !text.trim().is_empty()) {
        content_parts.push(format!("<p class=\"body\">{}</p>", escape_html(body)));
    }

    if let Some(metrics) = slide.metrics.as_deref().filter(|list| !list.is_empty()) {
        let cards_html: String = metrics
            .iter()
            .map(|metric| {
                let detail = metric
                    .detail
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| format!("<span class=\"metric-detail\">{}</span>", escape_html(t)))
                    .unwrap_or_default();
                let trend = metric
                    .trend
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| format!("<span class=\"metric-trend\">{}</span>", escape_html(t)))
                    .unwrap_or_default();
                format!(
                    "<article class=\"metric-card\"><strong class=\"metric-value\">{}</strong><span class=\"metric-label\">{}</span>{detail}{trend}</article>",
                    escape_html(&metric.value),
                    escape_html(&metric.label),
                )
            })
            .collect();
        content_parts.push(format!("<div class=\"metrics-grid\">{cards_html}</div>"));
    }

    if let Some(items) = slide.items.as_deref().filter(|list| !list.is_empty()) {
        let items_html: String = items
            .iter()
            .map(|item| {
                let tag = item
                    .tag
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| format!("<span class=\"step-tag\">{}</span>", escape_html(t)))
                    .unwrap_or_default();
                let value = item
                    .value
                    .as_deref()
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| format!("<strong class=\"step-value\">{}</strong>", escape_html(t)))
                    .unwrap_or_default();
                format!(
                    "<li>{tag}<h3>{}</h3><p>{}</p>{value}</li>",
                    escape_html(&item.title),
                    escape_html(&item.body)
                )
            })
            .collect();
        content_parts.push(format!("<ol class=\"steps-list\">{items_html}</ol>"));
    }

    let kicker = slide
        .kicker
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| format!("<p class=\"kicker\">{}</p>", escape_html(text)))
        .unwrap_or_default();

    let visual_block = clean_visual
        .map(|v| format!("\n    <div class=\"slide-visual\">{v}</div>"))
        .unwrap_or_default();

    format!(
        "<section class=\"slide {layout}\" data-slide=\"s{slide_num}\"{has_visual_attr}{transition_attr}{motion_attr}{surface_attr} {state_attrs}>\n    {image}\n    <div class=\"slide-copy\">\n      {kicker}\n      <{heading}{heading_class}>{}</{heading}>\n      {}\n    </div>{visual_block}\n  </section>",
        escape_html(&slide.title),
        content_parts.join("\n      ")
    )
}

fn build_custom_css_tag(deck: &Deck) -> String {
    let mut chunks = Vec::new();
    if let Some(deck_css) = deck.custom_css.as_deref().filter(|c| !c.trim().is_empty()) {
        let clean = sanitize_css(deck_css);
        if !clean.is_empty() {
            chunks.push(clean);
        }
    }
    for slide in &deck.slides {
        if let Some(slide_css) = slide.css.as_deref().filter(|c| !c.trim().is_empty()) {
            let clean = sanitize_css(slide_css);
            if !clean.is_empty() {
                chunks.push(clean);
            }
        }
    }
    if chunks.is_empty() {
        String::new()
    } else {
        format!("\n  <style data-deck-custom>\n{}\n  </style>", chunks.join("\n"))
    }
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
        .map(|(index, slide)| render_slide(slide, index, cover_source, &deck.image_assets))
        .collect::<Vec<_>>()
        .join("\n");
    let custom_css_tag = build_custom_css_tag(deck);

    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>{}</title>\n  <link rel=\"stylesheet\" href=\"./styles.css\">{custom_css_tag}\n</head>\n<body>\n  <main class=\"stage\" data-theme=\"{theme}\"{stage_style} aria-label=\"{}\">\n    {slides_html}\n    <nav class=\"controls\" aria-label=\"Slide controls\">\n      <button type=\"button\" data-previous aria-label=\"Previous slide\">←</button>\n      <output data-progress aria-live=\"polite\"></output>\n      <button type=\"button\" data-next aria-label=\"Next slide\">→</button>\n    </nav>\n  </main>\n  <script src=\"./slides.js\"></script>\n</body>\n</html>",
        escape_html(&deck.title),
        escape_html(&deck.title)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SlideItem, SlideMetric};

    #[test]
    fn escapes_html_and_uses_relative_assets() {
        let deck = Deck {
            schema_version: 1,
            title: "A \"quoted\" & <unsafe> deck".into(),
            theme: "alpine".into(),
            custom_style: None,
            custom_css: None,
            image_assets: HashMap::new(),
            slides: vec![
                Slide {
                    layout: "cover".into(),
                    title: "<script>alert(1)</script>".into(),
                    kicker: Some("Audience & Team".into()),
                    body: Some("Body <img src=x>".into()),
                    ..Default::default()
                },
                Slide {
                    layout: "steps".into(),
                    title: "Plan".into(),
                    items: Some(vec![SlideItem {
                        title: "Step 1 & 2".into(),
                        body: "Safe <text>".into(),
                        ..Default::default()
                    }]),
                    ..Default::default()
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
            custom_css: None,
            image_assets: HashMap::new(),
            slides: vec![Slide {
                layout: "cover".into(),
                title: "Cover".into(),
                ..Default::default()
            }],
        };
        let html = render_deck_html(&deck);
        assert!(html.contains("data-theme=\"custom\""));
        assert!(html.contains("--deck-bg:#121826"));
        assert!(html.contains("--deck-accent:#ddf792"));
        assert!(!html.contains("evil"));
    }

    #[test]
    fn renders_and_sanitizes_custom_visual_svg_and_css() {
        let deck = Deck {
            schema_version: 2,
            title: "Visual deck".into(),
            theme: "midnight".into(),
            custom_style: None,
            custom_css: Some(
                "@import url(https://evil.test/x.css); @keyframes pulse { to { opacity: 1; } } .box { background: url(https://evil.test/a.png); filter: url(#glow); }</style><script>bad()</script>".into(),
            ),
            image_assets: HashMap::new(),
            slides: vec![
                Slide {
                    layout: "custom".into(),
                    title: "Hero SVG".into(),
                    transition: Some("zoom".into()),
                    motion: Some("stagger".into()),
                    surface: Some("deep".into()),
                    html: Some(
                        "<div class=\"box\" onclick=\"alert(1)\"><script>evil()</script><svg viewBox=\"0 0 200 100\" onload=\"bad()\"><defs><linearGradient id=\"g1\"></linearGradient></defs><path d=\"M0 80 L200 20\" stroke=\"var(--deck-accent)\" data-anim=\"draw\" /></svg></div>".into(),
                    ),
                    ..Default::default()
                },
                Slide {
                    layout: "metrics".into(),
                    title: "Results".into(),
                    metrics: Some(vec![SlideMetric {
                        value: "99.9%".into(),
                        label: "Uptime".into(),
                        detail: Some("Zero Sev-1".into()),
                        trend: Some("+0.4%".into()),
                    }]),
                    ..Default::default()
                },
            ],
        };

        let html = render_deck_html(&deck);
        assert!(html.contains("data-transition=\"zoom\""));
        assert!(html.contains("data-motion=\"stagger\""));
        assert!(html.contains("data-surface=\"deep\""));
        assert!(html.contains("<svg viewBox=\"0 0 200 100\">"));
        assert!(html.contains("<linearGradient id=\"g1\">"));
        assert!(html.contains("data-anim=\"draw\""));
        assert!(html.contains("@keyframes pulse"));
        assert!(html.contains("url(#glow)"));
        assert!(html.contains("99.9%"));
        assert!(!html.contains("onclick"));
        assert!(!html.contains("onload"));
        assert!(!html.contains("evil()"));
        assert!(!html.contains("evil.test"));
        assert!(!html.contains("bad()"));
    }
}
