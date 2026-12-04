const escapeHtml = (value = "") => String(value).replace(/[&<>"']/g, (character) => ({
  "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
})[character]);

const HEX_COLOR = /^#[0-9a-fA-F]{6}$/;

const DANGEROUS_CONTAINER_TAGS = new Set([
  "script", "style", "iframe", "object", "embed", "applet", "noscript", "foreignobject", "template", "form",
]);

const ALLOWED_TAGS = new Set([
  // Semantic & layout HTML
  "div", "span", "section", "article", "header", "footer", "main", "aside", "nav", "figure", "figcaption",
  "h1", "h2", "h3", "h4", "h5", "h6", "p", "strong", "b", "em", "i", "u", "s", "small", "mark", "sub", "sup",
  "code", "pre", "blockquote", "cite", "q", "abbr", "time", "br", "hr", "ul", "ol", "li", "dl", "dt", "dd",
  "table", "thead", "tbody", "tfoot", "tr", "th", "td", "caption", "colgroup", "col", "img", "details", "summary",
  // Inline SVG & vector graphics
  "svg", "g", "defs", "symbol", "use", "title", "desc", "path", "circle", "ellipse", "rect", "line", "polyline",
  "polygon", "text", "tspan", "textpath", "lineargradient", "radialgradient", "stop", "clippath", "mask",
  "pattern", "marker", "filter", "fegaussianblur", "fedropshadow", "feoffset", "feblend", "fecolormatrix",
  "femerge", "femergenode", "animate", "animatetransform", "set",
]);

const ALLOWED_TRANSITIONS = new Set(["slide", "fade", "zoom", "lift", "wipe", "none"]);
const ALLOWED_MOTIONS = new Set(["stagger", "dramatic", "crisp", "float", "none"]);
const ALLOWED_SURFACES = new Set(["default", "deep", "accent", "contrast", "clean"]);

function safeColor(value, fallback) {
  return typeof value === "string" && HEX_COLOR.test(value.trim()) ? value.trim() : fallback;
}

function headingFontStack(headingFont) {
  if (headingFont === "serif") return "Georgia, 'Times New Roman', serif";
  if (headingFont === "mono") return "'Cascadia Code', Consolas, monospace";
  return "'Segoe UI', system-ui, sans-serif";
}

function customStageStyleAttr(customStyle) {
  if (!customStyle || typeof customStyle !== "object") return "";
  const vars = [
    `--deck-bg:${safeColor(customStyle.bg, "#15201b")}`,
    `--deck-bg-accent:${safeColor(customStyle.bgAccent, "#2a4835")}`,
    `--deck-surface:${safeColor(customStyle.surface, "#23342a")}`,
    `--deck-ink:${safeColor(customStyle.ink, "#f4f8eb")}`,
    `--deck-body:${safeColor(customStyle.body, "#d5e0d4")}`,
    `--deck-accent:${safeColor(customStyle.accent, "#ddf792")}`,
    `--deck-heading-font:${headingFontStack(customStyle.headingFont)}`,
  ].join(";");
  return ` style="${escapeHtml(vars)}"`;
}

export function sanitizeCss(raw = "") {
  if (typeof raw !== "string" || !raw.trim()) return "";
  let css = raw
    .replace(/<script\b[^>]*>[\s\S]*?<\/script\s*>/gi, "")
    .replace(/<script\b[^>]*>/gi, "")
    .replace(/<\/style[^>]*>/gi, "")
    .replace(/<\//g, "")
    .replace(/javascript\s*:/gi, "")
    .replace(/vbscript\s*:/gi, "")
    .replace(/expression\s*\(/gi, "")
    .replace(/behavior\s*:/gi, "")
    .replace(/-moz-binding/gi, "")
    .replace(/@import[^;\n]*[;\n]?/gi, "");

  css = css.replace(/url\(\s*([^)]*)\)/gi, (match, inner) => {
    const cleaned = String(inner).trim().replace(/^['"]|['"]$/g, "").trim();
    return cleaned.startsWith("#") ? match : "none";
  });

  return css.trim();
}

function isSafeUrlValue(value) {
  const trimmed = String(value ?? "").trim();
  if (!trimmed) return false;
  if (trimmed.startsWith("#")) return true;
  const lower = trimmed.slice(0, 24).toLowerCase();
  if (lower.startsWith("./assets/") && !trimmed.includes("..")) return true;
  if (
    lower.startsWith("data:image/png;base64,")
    || lower.startsWith("data:image/jpeg;base64,")
    || lower.startsWith("data:image/webp;base64,")
    || lower.startsWith("data:image/gif;base64,")
  ) {
    return true;
  }
  return false;
}

function sanitizeAttributes(rawAttrs, tag, images) {
  let i = 0;
  let out = "";
  const len = rawAttrs.length;

  while (i < len) {
    while (i < len && (/[\s/]/.test(rawAttrs[i]))) i += 1;
    if (i >= len) break;

    const nameStart = i;
    while (i < len && !/[\s=/>]/.test(rawAttrs[i])) i += 1;
    const attrName = rawAttrs.slice(nameStart, i);
    while (i < len && /\s/.test(rawAttrs[i])) i += 1;

    let attrValue = null;
    if (i < len && rawAttrs[i] === "=") {
      i += 1;
      while (i < len && /\s/.test(rawAttrs[i])) i += 1;
      if (i < len && (rawAttrs[i] === '"' || rawAttrs[i] === "'")) {
        const quote = rawAttrs[i];
        i += 1;
        const valStart = i;
        while (i < len && rawAttrs[i] !== quote) i += 1;
        attrValue = rawAttrs.slice(valStart, i);
        if (i < len) i += 1;
      } else {
        const valStart = i;
        while (i < len && !/[\s>]/.test(rawAttrs[i])) i += 1;
        attrValue = rawAttrs.slice(valStart, i);
      }
    }

    if (!attrName || !/^[a-zA-Z0-9_.:-]+$/.test(attrName)) continue;

    const lower = attrName.toLowerCase();
    if (lower.startsWith("on") || lower === "srcdoc" || lower === "srcset" || lower === "formaction" || lower === "action" || lower === "ping") {
      continue;
    }

    if (lower === "href" || lower === "xlink:href" || lower === "src") {
      attrValue = attrValue?.trim() ?? null;
      if (attrValue?.startsWith("asset:") && tag === "img" && lower === "src") {
        const id = attrValue.slice("asset:".length);
        attrValue = Object.hasOwn(images, id) && typeof images[id] === "string"
          && images[id].startsWith("data:image/") ? images[id] : null;
      }
      if (attrValue === null || !isSafeUrlValue(attrValue)) continue;
      out += ` ${attrName}="${escapeHtml(attrValue.trim())}"`;
      continue;
    }

    if (lower === "style") {
      if (attrValue !== null) {
        const cleanStyle = sanitizeCss(attrValue);
        if (cleanStyle) out += ` style="${escapeHtml(cleanStyle)}"`;
      }
      continue;
    }

    out += attrValue === null ? ` ${attrName}` : ` ${attrName}="${escapeHtml(attrValue)}"`;
  }

  return out;
}

export function sanitizeRichHtml(raw = "", images = {}) {
  if (typeof raw !== "string" || !raw) return "";
  let out = "";
  let i = 0;
  const len = raw.length;

  while (i < len) {
    if (raw[i] !== "<") {
      out += raw[i];
      i += 1;
      continue;
    }

    if (raw.startsWith("<!--", i)) {
      const end = raw.indexOf("-->", i + 4);
      if (end === -1) break;
      i = end + 3;
      continue;
    }

    let j = i + 1;
    let quote = null;
    while (j < len) {
      const ch = raw[j];
      if (quote) {
        if (ch === quote) quote = null;
      } else if (ch === '"' || ch === "'") {
        quote = ch;
      } else if (ch === ">") {
        break;
      }
      j += 1;
    }

    if (j >= len) {
      out += escapeHtml(raw.slice(i));
      break;
    }

    const tagBody = raw.slice(i + 1, j).trim();
    i = j + 1;

    if (!tagBody || tagBody.startsWith("!") || tagBody.startsWith("?")) continue;

    const isClosing = tagBody.startsWith("/");
    const afterSlash = isClosing ? tagBody.slice(1).trimStart() : tagBody;
    const nameMatch = afterSlash.match(/^([a-zA-Z0-9:-]+)/);
    if (!nameMatch) continue;
    const tagName = nameMatch[1];
    const tagLower = tagName.toLowerCase();

    if (!isClosing && DANGEROUS_CONTAINER_TAGS.has(tagLower)) {
      const selfClosing = tagBody.endsWith("/");
      if (!selfClosing) {
        const closeNeedle = `</${tagLower}`;
        const lowerRest = raw.slice(i).toLowerCase();
        const closePos = lowerRest.indexOf(closeNeedle);
        if (closePos !== -1) {
          const afterClose = i + closePos + closeNeedle.length;
          const gtPos = raw.indexOf(">", afterClose);
          if (gtPos !== -1) {
            i = gtPos + 1;
          } else {
            break;
          }
        }
      }
      continue;
    }

    if (!ALLOWED_TAGS.has(tagLower)) continue;

    if (isClosing) {
      out += `</${tagName}>`;
      continue;
    }

    const restAttrs = afterSlash.slice(tagName.length);
    const trimmedRest = restAttrs.trimEnd();
    const selfClosing = trimmedRest.endsWith("/");
    const attrSlice = selfClosing ? trimmedRest.slice(0, -1) : restAttrs;
    const cleanAttrs = sanitizeAttributes(attrSlice, tagLower, images);
    out += selfClosing ? `<${tagName}${cleanAttrs} />` : `<${tagName}${cleanAttrs}>`;
  }

  return out;
}

function safeLayoutClass(layout) {
  const clean = String(layout ?? "")
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9-]/g, "")
    .slice(0, 28);
  return clean || "statement";
}

function safeDataAttr(name, value, allowed) {
  const lower = String(value ?? "").trim().toLowerCase();
  return allowed.has(lower) ? ` data-${name}="${lower}"` : "";
}

function renderSlide(slide, index, coverSource, images) {
  const slideNum = index + 1;
  const stateAttrs = index === 0 ? "data-active" : 'aria-hidden="true" inert';
  const transitionAttr = safeDataAttr("transition", slide.transition, ALLOWED_TRANSITIONS);
  const motionAttr = safeDataAttr("motion", slide.motion, ALLOWED_MOTIONS);
  const surfaceAttr = safeDataAttr("surface", slide.surface, ALLOWED_SURFACES);

  // Freeform custom slide composition
  if (typeof slide.html === "string" && slide.html.trim()) {
    const cleanHtml = sanitizeRichHtml(slide.html, images);
    const layoutSlug = safeLayoutClass(slide.layout);
    const extra = layoutSlug === "custom" ? "" : ` ${layoutSlug}`;
    return `<section class="slide custom${extra}" data-slide="s${slideNum}"${transitionAttr}${motionAttr}${surfaceAttr} ${stateAttrs}>
    <div class="slide-custom-root">${cleanHtml}</div>
  </section>`;
  }

  const heading = index === 0 ? "h1" : "h2";
  const titleText = slide.title ?? "";
  const headingClass = titleText.length > 38 ? ' class="long-title"' : "";
  const layout = safeLayoutClass(slide.layout);
  const isCover = layout === "cover";
  const cleanVisual = typeof slide.visual === "string" && slide.visual.trim()
    ? sanitizeRichHtml(slide.visual, images).trim()
    : "";
  const hasVisual = Boolean(cleanVisual);
  const hasVisualAttr = hasVisual ? " data-has-visual" : "";

  const image = isCover && !hasVisual && coverSource
    ? `<img class="cover-image" src="${escapeHtml(coverSource)}" alt="">`
    : "";

  const contentParts = [];
  if (typeof slide.body === "string" && slide.body.trim()) {
    contentParts.push(`<p class="body">${escapeHtml(slide.body)}</p>`);
  }

  if (Array.isArray(slide.metrics) && slide.metrics.length > 0) {
    const cardsHtml = slide.metrics.map((metric) => {
      const detail = metric.detail ? `<span class="metric-detail">${escapeHtml(metric.detail)}</span>` : "";
      const trend = metric.trend ? `<span class="metric-trend">${escapeHtml(metric.trend)}</span>` : "";
      return `<article class="metric-card"><strong class="metric-value">${escapeHtml(metric.value ?? "")}</strong><span class="metric-label">${escapeHtml(metric.label ?? "")}</span>${detail}${trend}</article>`;
    }).join("");
    contentParts.push(`<div class="metrics-grid">${cardsHtml}</div>`);
  }

  if (Array.isArray(slide.items) && slide.items.length > 0) {
    const itemsHtml = slide.items.map((item) => {
      const tag = item.tag ? `<span class="step-tag">${escapeHtml(item.tag)}</span>` : "";
      const value = item.value ? `<strong class="step-value">${escapeHtml(item.value)}</strong>` : "";
      return `<li>${tag}<h3>${escapeHtml(item.title ?? "")}</h3><p>${escapeHtml(item.body ?? "")}</p>${value}</li>`;
    }).join("");
    contentParts.push(`<ol class="steps-list">${itemsHtml}</ol>`);
  }

  const kicker = slide.kicker ? `<p class="kicker">${escapeHtml(slide.kicker)}</p>` : "";
  const visualBlock = hasVisual ? `\n    <div class="slide-visual">${cleanVisual}</div>` : "";

  return `<section class="slide ${layout}" data-slide="s${slideNum}"${hasVisualAttr}${transitionAttr}${motionAttr}${surfaceAttr} ${stateAttrs}>
    ${image}
    <div class="slide-copy">
      ${kicker}
      <${heading}${headingClass}>${escapeHtml(titleText)}</${heading}>
      ${contentParts.join("\n      ")}
    </div>${visualBlock}
  </section>`;
}

function buildCustomCssTag(deck) {
  const chunks = [];
  if (typeof deck.customCss === "string" && deck.customCss.trim()) {
    const clean = sanitizeCss(deck.customCss);
    if (clean) chunks.push(clean);
  }
  for (const slide of deck.slides ?? []) {
    if (typeof slide.css === "string" && slide.css.trim()) {
      const clean = sanitizeCss(slide.css);
      if (clean) chunks.push(clean);
    }
  }
  return chunks.length > 0 ? `\n  <style data-deck-custom>\n${chunks.join("\n")}\n  </style>` : "";
}

export function renderDeck(deck, { css, script, coverSource = "./assets/summit.jpg" } = {}) {
  const hasCustom = Boolean(deck.customStyle);
  const theme = hasCustom
    ? "custom"
    : deck.theme === "editorial" || deck.theme === "midnight"
      ? deck.theme
      : "alpine";
  const stageStyle = hasCustom ? customStageStyleAttr(deck.customStyle) : "";
  const styles = css === undefined ? '<link rel="stylesheet" href="./styles.css">' : `<style>${css}</style>`;
  const customCssTag = buildCustomCssTag(deck);
  const player = script === undefined ? '<script src="./slides.js"></script>' : `<script>${script}</script>`;
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escapeHtml(deck.title)}</title>
  ${styles}${customCssTag}
</head>
<body>
  <main class="stage" data-theme="${theme}"${stageStyle} aria-label="${escapeHtml(deck.title)}">
    ${(deck.slides ?? []).map((slide, index) => renderSlide(slide, index, theme === "alpine" ? coverSource : "", deck.imageAssets ?? {})).join("\n")}
    <nav class="controls" aria-label="Slide controls">
      <button type="button" data-previous aria-label="Previous slide">←</button>
      <output data-progress aria-live="polite"></output>
      <button type="button" data-next aria-label="Next slide">→</button>
    </nav>
  </main>
  ${player}
</body>
</html>`;
}
