import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import test from "node:test";

import { renderDeck } from "../web/deck/render.js";
import { createDraft } from "../web/draft.js";
import { createSeedProjects, generateVersionFromPrompt } from "../web/prototype-data.js";
import { sampleDeck } from "../web/sample.js";

test("a brief becomes a themed cover and one slide per nonblank outline line", () => {
  const deck = createDraft({
    title: "  Planning review ",
    audience: "Leadership",
    summary: "Confirm the pilot scope.",
    theme: "editorial",
    outline: "Opportunity\r\n\r\n  Pilot plan  \r\nNext steps",
  });
  const html = renderDeck(deck);
  assert.deepEqual(deck.slides.map(({ title }) => title), ["Planning review", "Opportunity", "Pilot plan", "Next steps"]);
  assert.match(html, /data-theme="editorial"/);
  assert.match(html, /Confirm the pilot scope\./);
  assert.doesNotMatch(html, /summit\.jpg/);
});

test("the folder export uses relative paths to its offline resources", async () => {
  const html = renderDeck(sampleDeck);
  const references = [...html.matchAll(/(?:src|href)="(\.\/[^"]+)"/g)].map((match) => match[1]);
  assert.deepEqual(references, ["./styles.css", "./assets/summit.jpg", "./slides.js"]);
  await Promise.all(references.map((path) => readFile(new URL(path, new URL("../web/deck/", import.meta.url)))));
});

test("slide content is rendered as escaped text", () => {
  const html = renderDeck({
    title: 'A "quoted" & <unsafe> title',
    slides: [{
      layout: "steps",
      title: "<script>alert(1)</script>",
      items: [{ title: "A & B", body: "<img src=x onerror=alert(1)>" }],
    }],
  });
  assert.match(html, /A &quot;quoted&quot; &amp; &lt;unsafe&gt; title/);
  assert.match(html, /&lt;script&gt;alert\(1\)&lt;\/script&gt;/);
  assert.match(html, /&lt;img src=x onerror=alert\(1\)&gt;/);
  assert.doesNotMatch(html, /<script>alert|<img src=x/);
});

test("the sandboxed preview inlines the player script allowed by the app CSP", async () => {
  const script = (await readFile(new URL("../web/deck/slides.js", import.meta.url), "utf8")).replaceAll("\r\n", "\n");
  const config = JSON.parse(await readFile(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  const html = renderDeck(sampleDeck, { script });
  const hash = createHash("sha256").update(script).digest("base64");
  assert.ok(html.includes(`<script>${script}</script>`));
  assert.ok(config.app.security.csp.includes(`'sha256-${hash}'`));
});

test("prototype chat prompt generation produces a valid renderable next version", () => {
  const [project] = createSeedProjects();
  const { output, theme } = generateVersionFromPrompt({
    project,
    prompt: "Switch to Editorial warm paper style\nHighlight buyer retention\nClose with Q3 milestones",
    theme: "alpine",
  });
  assert.equal(output.number, 3);
  assert.equal(output.label, "Version 3");
  assert.equal(theme, "editorial");
  const html = renderDeck(output.deck);
  assert.match(html, /data-theme="editorial"/);
  assert.match(html, /Highlight buyer retention/);
});

test("custom deck style renders sanitized CSS variables without breaking escaping", () => {
  const html = renderDeck({
    title: "Custom brand deck",
    theme: "custom-1",
    customStyle: {
      bg: "#121826",
      bgAccent: "#3344aa",
      surface: "#1e273d",
      ink: "#ffffff",
      body: "#cbd5e1",
      accent: "red; background:url(x)",
      headingFont: "serif",
    },
    slides: [{ layout: "cover", title: "Hello custom style" }],
  });
  assert.match(html, /data-theme="custom"/);
  assert.match(html, /--deck-bg:#121826/);
  assert.match(html, /--deck-accent:#ddf792/);
  assert.doesNotMatch(html, /background:url/);
  assert.doesNotMatch(html, /summit\.jpg/);
});
