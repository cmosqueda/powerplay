const escapeHtml = (value = "") => value.replace(/[&<>"']/g, (character) => ({
  "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
})[character]);

const HEX_COLOR = /^#[0-9a-fA-F]{6}$/;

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

function renderSlide(slide, index, coverSource) {
  const heading = index === 0 ? "h1" : "h2";
  const headingClass = slide.title.length > 33 ? ' class="long-title"' : "";
  const cover = slide.layout === "cover";
  const steps = slide.layout === "steps";
  const layout = cover ? "cover" : steps ? "steps" : "statement";
  const image = cover && coverSource ? `<img class="cover-image" src="${escapeHtml(coverSource)}" alt="">` : "";
  const content = steps
    ? `<ol class="steps-list">${(slide.items ?? []).map((item) =>
      `<li><h3>${escapeHtml(item.title)}</h3><p>${escapeHtml(item.body)}</p></li>`).join("")}</ol>`
    : slide.body ? `<p class="body">${escapeHtml(slide.body)}</p>` : "";

  return `<section class="slide ${layout}" ${index === 0 ? 'data-active' : 'aria-hidden="true" inert'}>
    ${image}
    <div class="slide-copy">
      ${slide.kicker ? `<p class="kicker">${escapeHtml(slide.kicker)}</p>` : ""}
      <${heading}${headingClass}>${escapeHtml(slide.title)}</${heading}>
      ${content}
    </div>
  </section>`;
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
  const player = script === undefined ? '<script src="./slides.js"></script>' : `<script>${script}</script>`;
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escapeHtml(deck.title)}</title>
  ${styles}
</head>
<body>
  <main class="stage" data-theme="${theme}"${stageStyle} aria-label="${escapeHtml(deck.title)}">
    ${deck.slides.map((slide, index) => renderSlide(slide, index, theme === "alpine" ? coverSource : "")).join("\n")}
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
