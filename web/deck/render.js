const escapeHtml = (value = "") => value.replace(/[&<>"']/g, (character) => ({
  "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
})[character]);

function renderSlide(slide, index, coverSource) {
  const heading = index === 0 ? "h1" : "h2";
  const headingClass = slide.title.length > 33 ? ' class="long-title"' : "";
  const cover = slide.layout === "cover";
  const steps = slide.layout === "steps";
  const layout = cover ? "cover" : steps ? "steps" : "statement";
  const image = cover && coverSource ? `<img class="cover-image" src="${escapeHtml(coverSource)}" alt="">` : "";
  const content = steps
    ? `<ol class="steps-list">${slide.items.map((item) =>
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
  const theme = deck.theme === "editorial" || deck.theme === "midnight" ? deck.theme : "alpine";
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
  <main class="stage" data-theme="${theme}" aria-label="${escapeHtml(deck.title)}">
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
