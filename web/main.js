import { renderDeck } from "./deck/render.js";
import { createDraft } from "./draft.js";
import { sampleDeck } from "./sample.js";

const preview = document.querySelector("#preview");
const previous = document.querySelector("#previous");
const next = document.querySelector("#next");
const fullscreen = document.querySelector("#fullscreen");
const exportButton = document.querySelector("#export");
const position = document.querySelector("#position");
const status = document.querySelector("#status");
const invoke = window.__TAURI__?.core.invoke;
const form = document.querySelector("#brief-form");
const draftStatus = document.querySelector("#draft-status");
const draftButton = document.querySelector("#preview-draft");
const sampleProject = document.querySelector("#sample-project");
const draftProject = document.querySelector("#draft-project");
const slideList = document.querySelector("#slide-list");
let current = 0;
let slideButtons = [];

function slideButton(slide, index, theme) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  const thumbnail = document.createElement("span");
  const thumbnailTitle = document.createElement("span");
  const caption = document.createElement("span");
  const number = document.createElement("span");
  const title = document.createElement("span");
  thumbnail.className = `tile ${slide.layout} ${theme}`;
  thumbnail.setAttribute("aria-hidden", "true");
  thumbnailTitle.textContent = slide.title;
  thumbnail.append(thumbnailTitle);
  caption.className = "tile-caption";
  number.textContent = String(index + 1).padStart(2, "0");
  title.textContent = slide.title;
  caption.append(number, title);
  button.setAttribute("aria-label", `Slide ${index + 1}, ${slide.title}`);
  button.append(thumbnail, caption);
  button.disabled = true;
  button.addEventListener("click", () => showSlide(index));
  item.append(button);
  slideList.append(item);
  return button;
}

function showSlide(index) {
  preview.contentWindow.postMessage({ type: "powerplay:show", index }, "*");
}

function reflectPosition(index) {
  current = index;
  position.value = `${index + 1} / ${slideButtons.length}`;
  previous.disabled = index === 0;
  next.disabled = index === slideButtons.length - 1;
  fullscreen.disabled = !document.fullscreenEnabled;
  slideButtons.forEach((button, slideIndex) => {
    button.disabled = false;
    button.setAttribute("aria-current", String(slideIndex === index));
  });
}

window.addEventListener("message", (event) => {
  const { type, index } = event.data ?? {};
  if (event.source === preview.contentWindow && event.origin === "null"
      && type === "powerplay:position" && Number.isInteger(index)
      && index >= 0 && index < slideButtons.length) {
    reflectPosition(index);
  }
});

previous.addEventListener("click", () => showSlide(current - 1));
next.addEventListener("click", () => showSlide(current + 1));
fullscreen.addEventListener("click", async () => {
  try {
    await preview.parentElement.requestFullscreen();
    preview.focus();
  } catch (error) {
    status.textContent = `Could not enter fullscreen. ${error.message}`;
  }
});

function dataUrl(blob) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.addEventListener("load", () => resolve(reader.result));
    reader.addEventListener("error", () => reject(reader.error));
    reader.readAsDataURL(blob);
  });
}

async function loadResource(path) {
  const response = await fetch(new URL(path, import.meta.url));
  if (!response.ok) throw new Error(`Could not load ${path} (${response.status}).`);
  return response;
}

async function start() {
  status.textContent = "Loading presentation…";
  const [css, rawScript, coverSource] = await Promise.all([
    loadResource("./deck/styles.css").then((response) => response.text()),
    loadResource("./deck/slides.js").then((response) => response.text()),
    loadResource("./deck/assets/summit.jpg").then((response) => response.blob()).then(dataUrl),
  ]);
  const renderOptions = { css, script: rawScript.replaceAll("\r\n", "\n"), coverSource };
  let activeDeck = sampleDeck;
  let draft;
  let standaloneHtml;

  function openDeck(deck) {
    activeDeck = deck;
    const isSample = deck === sampleDeck;
    const theme = deck.theme ?? "alpine";
    current = 0;
    previous.disabled = next.disabled = fullscreen.disabled = true;
    position.value = "";
    status.textContent = "";
    slideList.replaceChildren();
    slideButtons = deck.slides.map((slide, index) => slideButton(slide, index, theme));
    document.querySelector("#deck-title").textContent = deck.title;
    document.querySelector("#breadcrumb-title").textContent = deck.title;
    document.querySelector("#deck-label").textContent = isSample ? "Example deck" : "Draft";
    document.querySelector("#slide-count").textContent = `${deck.slides.length} ${deck.slides.length === 1 ? "slide" : "slides"}`;
    sampleProject.setAttribute("aria-current", String(isSample));
    draftProject.setAttribute("aria-current", String(!isSample));
    standaloneHtml = renderDeck(deck, renderOptions);
    preview.srcdoc = standaloneHtml;
  }

  sampleProject.addEventListener("click", () => openDeck(sampleDeck));
  draftProject.addEventListener("click", () => {
    if (draft) openDeck(draft);
    else form.elements.title.focus();
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    try {
      draft = createDraft(Object.fromEntries(new FormData(form)));
      draftProject.firstChild.textContent = draft.title;
      openDeck(draft);
      draftStatus.textContent = "Draft preview updated.";
      if (matchMedia("(max-width: 650px)").matches) {
        document.querySelector("#deck-title").scrollIntoView({ block: "start" });
      }
    } catch (error) {
      draftStatus.textContent = error.message;
    }
  });

  openDeck(sampleDeck);
  exportButton.disabled = false;
  draftButton.disabled = false;

  exportButton.addEventListener("click", async () => {
    exportButton.disabled = true;
    try {
      if (invoke) {
        const deck = {
          title: activeDeck.title,
          isSample: activeDeck === sampleDeck,
          includesCover: (activeDeck.theme ?? "alpine") === "alpine",
          html: renderDeck(activeDeck),
          sourceJson: JSON.stringify(activeDeck, null, 2),
        };
        const entry = await invoke("export_deck", { deck });
        status.textContent = entry ? `Saved ${entry}` : "Export canceled.";
      } else {
        const url = URL.createObjectURL(new Blob([standaloneHtml], { type: "text/html" }));
        const link = document.createElement("a");
        link.href = url;
        const slug = activeDeck.title.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
        link.download = `${slug || "presentation"}.html`;
        link.click();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
        status.textContent = "Downloaded a standalone HTML file.";
      }
    } catch (error) {
      status.textContent = `Export failed. ${error.message ?? error}`;
    } finally {
      exportButton.disabled = false;
    }
  });
}

const referenceInput = document.querySelector("#references");
const referenceList = document.querySelector("#reference-list");
const references = new Map();

document.querySelector("#add-files").addEventListener("click", () => referenceInput.click());
referenceInput.addEventListener("change", () => {
  for (const file of referenceInput.files) {
    const key = JSON.stringify([file.name, file.size, file.lastModified]);
    if (references.has(key)) continue;
    const item = document.createElement("li");
    const name = document.createElement("span");
    const remove = document.createElement("button");
    name.textContent = file.name;
    remove.type = "button";
    remove.className = "icon-button";
    remove.textContent = "×";
    remove.setAttribute("aria-label", `Remove ${file.name}`);
    remove.addEventListener("click", () => {
      references.delete(key);
      item.remove();
      document.querySelector("#add-files").focus();
    });
    item.append(name, remove);
    referenceList.append(item);
    references.set(key, file);
  }
  referenceInput.value = "";
});

start().catch((error) => { status.textContent = error.message; });
