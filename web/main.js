import { renderDeck } from "./deck/render.js";
import {
  BUILTIN_DECK_STYLES,
  createSeedProjects,
  DEFAULT_SETTINGS,
  formatFileSize,
  generateVersionFromPrompt,
  getAllDeckStyles,
  headingFontFamily,
  PROVIDER_MODEL_PLACEHOLDERS,
  resolveDeckStyle,
} from "./prototype-data.js";

const SETTINGS_KEY = "powerplay.prototype.settings.v1";
const invoke = window.__TAURI__?.core.invoke;
const isDesktop = Boolean(invoke);

// Shell & Topbar
const shellBody = document.querySelector("#shell-body");
const toggleRailBtn = document.querySelector("#toggle-rail-btn");
const toggleExplorerBtn = document.querySelector("#toggle-explorer-btn");
const breadcrumbProject = document.querySelector("#breadcrumb-project");
const breadcrumbView = document.querySelector("#breadcrumb-view");
const openLatestBtn = document.querySelector("#open-latest-btn");
const openLatestLabel = document.querySelector("#open-latest-label");
const fullscreenButton = document.querySelector("#fullscreen");
const exportButton = document.querySelector("#export");

// Workspace side panel
const projectSearch = document.querySelector("#project-search");
const newProjectBtn = document.querySelector("#new-project-btn");
const projectList = document.querySelector("#project-list");
const openSettingsBtn = document.querySelector("#open-settings-btn");
const workspaceModelBadge = document.querySelector("#workspace-model-badge");

// Project side panel
const projectPanelTitle = document.querySelector("#project-panel-title");
const projectPanelMeta = document.querySelector("#project-panel-meta");
const navChatBtn = document.querySelector("#nav-chat");
const chatCountBadge = document.querySelector("#chat-count-badge");
const outputsCountBadge = document.querySelector("#outputs-count-badge");
const outputList = document.querySelector("#output-list");
const addFilesBtn = document.querySelector("#add-files");
const referenceInput = document.querySelector("#references");
const referenceList = document.querySelector("#reference-list");
const referenceEmptyHint = document.querySelector("#reference-empty-hint");

// Main panel views
const viewChat = document.querySelector("#view-chat");
const viewViewer = document.querySelector("#view-viewer");
const viewReference = document.querySelector("#view-reference");

// Chat view elements
const chatViewTitle = document.querySelector("#chat-view-title");
const chatStyleTrigger = document.querySelector("#chat-style-trigger");
const chatStyleSwatches = document.querySelector("#chat-style-swatches");
const chatStyleName = document.querySelector("#chat-style-name");
const chatMessages = document.querySelector("#chat-messages");
const chatErrorBanner = document.querySelector("#chat-error-banner");
const chatErrorText = document.querySelector("#chat-error-text");
const chatErrorSettingsBtn = document.querySelector("#chat-error-settings-btn");
const composerRefs = document.querySelector("#composer-refs");
const chatForm = document.querySelector("#chat-form");
const chatInput = document.querySelector("#chat-input");
const chatSendBtn = document.querySelector("#chat-send");
const chatSendLabel = document.querySelector("#chat-send-label");
const composerHint = document.querySelector("#composer-hint");
const promptSuggestions = document.querySelector("#prompt-suggestions");

// Viewer elements
const viewerKicker = document.querySelector("#viewer-kicker");
const viewerTitle = document.querySelector("#viewer-title");
const viewerThemePill = document.querySelector("#viewer-theme-pill");
const slideCount = document.querySelector("#slide-count");
const viewerSummary = document.querySelector("#viewer-summary");
const refineInChatBtn = document.querySelector("#refine-in-chat-btn");
const preview = document.querySelector("#preview");
const previous = document.querySelector("#previous");
const next = document.querySelector("#next");
const position = document.querySelector("#position");
const slideList = document.querySelector("#slide-list");
const status = document.querySelector("#status");

// Reference view elements
const refViewTitle = document.querySelector("#ref-view-title");
const refMetaType = document.querySelector("#ref-meta-type");
const refMetaSize = document.querySelector("#ref-meta-size");
const refMetaAdded = document.querySelector("#ref-meta-added");
const refPreviewContent = document.querySelector("#ref-preview-content");
const refUseInChatBtn = document.querySelector("#ref-use-in-chat");
const refRemoveBtn = document.querySelector("#ref-remove-btn");

// Settings Modal
const settingsModal = document.querySelector("#settings-modal");
const settingsForm = document.querySelector("#settings-form");
const settingsStyleGrid = document.querySelector("#settings-style-grid");
const settingProvider = document.querySelector("#setting-provider");
const settingModel = document.querySelector("#setting-model");
const apiKeyField = document.querySelector("#api-key-field");
const apiKeyStatusBadge = document.querySelector("#api-key-status-badge");
const settingApiKey = document.querySelector("#setting-api-key");
const toggleApiKeyBtn = document.querySelector("#toggle-api-key");
const clearApiKeyBtn = document.querySelector("#clear-api-key-btn");
const ollamaUrlField = document.querySelector("#ollama-url-field");
const settingOllamaUrl = document.querySelector("#setting-ollama-url");
const settingOutputFolder = document.querySelector("#setting-output-folder");
const browseWorkspaceBtn = document.querySelector("#browse-workspace-btn");
const settingAutoVersion = document.querySelector("#setting-auto-version");
const uiThemeButtons = [...document.querySelectorAll("[data-ui-theme-choice]")];
const resetSettingsBtn = document.querySelector("#reset-settings-btn");
const settingsStatus = document.querySelector("#settings-status");

// New Project Modal
const newProjectModal = document.querySelector("#new-project-modal");
const newProjectForm = document.querySelector("#new-project-form");
const newProjectName = document.querySelector("#new-project-name");
const newProjectAudience = document.querySelector("#new-project-audience");
const newProjectStyleGrid = document.querySelector("#new-project-style-grid");
const newProjectBrief = document.querySelector("#new-project-brief");

// Deck Style Picker Modal (for Chat)
const stylePickerModal = document.querySelector("#style-picker-modal");
const chatStyleGrid = document.querySelector("#chat-style-grid");

// Custom Deck Style Designer Modal
const customStyleModal = document.querySelector("#custom-style-modal");
const customStyleTitle = document.querySelector("#custom-style-title");
const customStyleForm = document.querySelector("#custom-style-form");
const customStyleName = document.querySelector("#custom-style-name");
const customStyleSubtitle = document.querySelector("#custom-style-subtitle");
const customPreviewCover = document.querySelector("#custom-preview-cover");
const customPreviewSteps = document.querySelector("#custom-preview-steps");
const headingFontButtons = [...document.querySelectorAll("[data-heading-font]")];
const starterButtons = [...document.querySelectorAll("[data-style-starter]")];
const tokenInputs = {
  bg: document.querySelector("#token-bg"),
  bgAccent: document.querySelector("#token-bg-accent"),
  surface: document.querySelector("#token-surface"),
  accent: document.querySelector("#token-accent"),
  ink: document.querySelector("#token-ink"),
  body: document.querySelector("#token-body"),
};
const hexReadouts = {
  bg: document.querySelector("#hex-bg"),
  bgAccent: document.querySelector("#hex-bg-accent"),
  surface: document.querySelector("#hex-surface"),
  accent: document.querySelector("#hex-accent"),
  ink: document.querySelector("#hex-ink"),
  body: document.querySelector("#hex-body"),
};

// Application state
let projects = isDesktop ? [] : createSeedProjects();
let settings = loadLocalSettings();
let hasApiKeys = { openai: false, anthropic: false, gemini: false, local: true };
let activeProjectId = projects[0]?.id ?? null;
let activeView = { type: "chat" };
let searchQuery = "";
let renderOptions = null;
let currentSlide = 0;
let slideButtons = [];
let activeStandaloneHtml = "";
const modalStack = [];
let pendingUiTheme = settings.uiTheme;
let pendingDefaultStyleId = settings.defaultTheme;
let pendingNewProjectStyleId = settings.defaultTheme;
let clearApiKeyRequested = false;
let isGenerating = false;

// Custom style designer state
let editingCustomStyleId = null;
let customStyleContext = "settings"; // "settings" | "chat" | "new-project"
let designerHeadingFont = "sans";

const ICON_PATHS = {
  file: "M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 1.99 2H18c1.1 0 2-.9 2-2V8l-6-6Zm2 16H8v-2h8v2Zm0-4H8v-2h8v2Zm-3-5V3.5L18.5 9H13Z",
  attach: "M16.5 6v11.5c0 2.21-1.79 4-4 4s-4-1.79-4-4V5a2.5 2.5 0 0 1 5 0v10.5c0 .55-.45 1-1 1s-1-.45-1-1V6H10v9.5a2.5 2.5 0 0 0 5 0V5c0-2.21-1.79-4-4-4S7 2.79 7 5v12.5c0 3.04 2.46 5.5 5.5 5.5s5.5-2.46 5.5-5.5V6h-1.5Z",
  arrowForward: "M12 4l-1.41 1.41L16.17 11H4v2h12.17l-5.58 5.59L12 20l8-8-8-8Z",
  edit: "M3 17.25V21h3.75L17.81 9.94l-3.75-3.75L3 17.25ZM20.71 7.04a1 1 0 0 0 0-1.41l-2.34-2.34a1 1 0 0 0-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83Z",
  delete: "M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12ZM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4Z",
  paletteAdd: "M12 2C6.49 2 2 6.49 2 12s4.49 10 10 10c1.38 0 2.5-1.12 2.5-2.5 0-.61-.23-1.2-.64-1.67a.528.528 0 0 1-.13-.33c0-.28.22-.5.5-.5H16c3.31 0 6-2.69 6-6 0-4.96-4.49-9-10-9Zm-5.5 9c-.83 0-1.5-.67-1.5-1.5S5.67 8 6.5 8 8 8.67 8 9.5 7.33 11 6.5 11Zm3-4C8.67 7 8 6.33 8 5.5S8.67 4 9.5 4s1.5.67 1.5 1.5S10.33 7 9.5 7Zm5 0c-.83 0-1.5-.67-1.5-1.5S13.67 4 14.5 4s1.5.67 1.5 1.5S15.33 7 14.5 7Zm3 4c-.83 0-1.5-.67-1.5-1.5S16.67 8 17.5 8s1.5.67 1.5 1.5-.67 1.5-1.5 1.5Z",
};

function createMaterialIcon(pathData, small = true) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("class", small ? "md-icon md-icon-sm" : "md-icon");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", pathData);
  svg.append(path);
  return svg;
}

function pluralize(count, singular, plural = `${singular}s`) {
  return `${count} ${count === 1 ? singular : plural}`;
}

function applyUiTheme(theme) {
  const normalized = theme === "dark" ? "dark" : "light";
  document.documentElement.dataset.uiTheme = normalized;
  uiThemeButtons.forEach((btn) => {
    btn.setAttribute("aria-pressed", String(btn.dataset.uiThemeChoice === normalized));
  });
}

function loadLocalSettings() {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS, customStyles: [] };
    const parsed = JSON.parse(raw);
    return {
      ...DEFAULT_SETTINGS,
      ...parsed,
      customStyles: Array.isArray(parsed.customStyles) ? parsed.customStyles : [],
    };
  } catch {
    return { ...DEFAULT_SETTINGS, customStyles: [] };
  }
}

function saveLocalSettings(nextSettings) {
  settings = {
    ...DEFAULT_SETTINGS,
    ...nextSettings,
    customStyles: Array.isArray(nextSettings.customStyles) ? nextSettings.customStyles : [],
  };
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    // Ignore storage errors.
  }
  workspaceModelBadge.textContent = settings.model;
  applyUiTheme(settings.uiTheme);
}

async function persistCustomStylesNow(nextCustomStyles, nextDefaultTheme = settings.defaultTheme) {
  if (isDesktop) {
    const state = await invoke("save_settings", {
      input: {
        uiTheme: settings.uiTheme,
        provider: settings.provider,
        model: settings.model,
        outputFolder: settings.outputFolder,
        defaultTheme: nextDefaultTheme,
        autoVersion: settings.autoVersion,
        ollamaUrl: settings.ollamaUrl || "http://127.0.0.1:11434",
        apiKey: null,
        clearApiKey: false,
        customStyles: nextCustomStyles,
      },
    });
    applyDesktopWorkspaceState(state);
  } else {
    saveLocalSettings({
      ...settings,
      defaultTheme: nextDefaultTheme,
      customStyles: nextCustomStyles,
    });
  }
}

function getStyleById(styleId) {
  return resolveDeckStyle(styleId, settings.customStyles);
}

function getCustomTokensForStyleId(styleId) {
  const style = getStyleById(styleId);
  return style.isCustom ? style.tokens : null;
}

function replaceProjectInList(updated) {
  const index = projects.findIndex((project) => project.id === updated.id);
  if (index === -1) projects.unshift(updated);
  else projects[index] = updated;
}

function getActiveProject() {
  return projects.find((project) => project.id === activeProjectId) ?? projects[0] ?? null;
}

function getActiveOutput() {
  if (activeView.type !== "output") return null;
  return getActiveProject()?.outputs.find((item) => item.id === activeView.outputId) ?? null;
}

function getActiveReference() {
  if (activeView.type !== "reference") return null;
  return getActiveProject()?.references.find((item) => item.id === activeView.refId) ?? null;
}

function showChatError(message) {
  if (!message) {
    chatErrorBanner.hidden = true;
    chatErrorText.textContent = "";
    return;
  }
  chatErrorText.textContent = message;
  chatErrorBanner.hidden = false;
}

function dataUrl(blob) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.addEventListener("load", () => resolve(reader.result));
    reader.addEventListener("error", () => reject(reader.error));
    reader.readAsDataURL(blob);
  });
}

function readTextPreview(file) {
  const isTextLike = /^text\/|json|xml|csv|markdown/i.test(file.type)
    || /\.(md|txt|csv|json|yaml|yml|html|css|js|ts)$/i.test(file.name);
  if (!isTextLike) {
    return Promise.resolve(
      `Local file attached: ${file.name}\nType: ${file.type || "Unknown binary"}\nSize: ${formatFileSize(file.size)}\n\nBinary document extraction is outside the lightweight text/Markdown/CSV/JSON/HTML scope.`,
    );
  }
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.addEventListener("load", () => {
      const content = String(reader.result ?? "");
      resolve(content.length > 6000 ? `${content.slice(0, 6000)}\n\n…(truncated preview)` : content || "(Empty file)");
    });
    reader.addEventListener("error", () => resolve("Could not read local file preview."));
    reader.readAsText(file.slice(0, 65536));
  });
}

async function loadResource(path) {
  const response = await fetch(new URL(path, import.meta.url));
  if (!response.ok) throw new Error(`Could not load ${path} (${response.status}).`);
  return response;
}

/* ---------- Collapsible Panel Controls ---------- */

toggleRailBtn.addEventListener("click", () => {
  const collapsed = shellBody.dataset.railCollapsed !== "true";
  shellBody.dataset.railCollapsed = String(collapsed);
  toggleRailBtn.setAttribute("aria-pressed", String(collapsed));
});

toggleExplorerBtn.addEventListener("click", () => {
  const collapsed = shellBody.dataset.explorerCollapsed !== "true";
  shellBody.dataset.explorerCollapsed = String(collapsed);
  toggleExplorerBtn.setAttribute("aria-pressed", String(collapsed));
});

/* ---------- Visual Deck Style Cards & Mini Preview Screens ---------- */

function buildMiniSlideScreen(style) {
  const { tokens } = style;
  const screen = document.createElement("div");
  screen.className = `mini-slide-screen${style.useCoverPhoto ? " with-cover-photo" : ""}`;
  if (!style.useCoverPhoto) {
    screen.style.background = `radial-gradient(ellipse at 86% 86%, ${tokens.bgAccent}, transparent 68%), ${tokens.bg}`;
  }
  screen.style.color = tokens.ink;

  const top = document.createElement("div");
  const kicker = document.createElement("div");
  kicker.className = "mini-slide-kicker";
  kicker.style.color = tokens.accent;
  kicker.textContent = style.isCustom ? "Custom" : style.name;

  const title = document.createElement("div");
  title.className = "mini-slide-title";
  title.style.fontFamily = headingFontFamily(tokens.headingFont);
  title.textContent = "Clear narrative";

  const body = document.createElement("div");
  body.className = "mini-slide-body";
  body.style.color = tokens.body;
  body.textContent = "Structured visual deck";

  top.append(kicker, title, body);

  const bars = document.createElement("div");
  bars.className = "mini-slide-bars";
  for (let i = 0; i < 3; i += 1) {
    const bar = document.createElement("span");
    bar.style.background = tokens.surface;
    bar.style.borderTopColor = tokens.accent;
    bars.append(bar);
  }

  screen.append(top, bars);
  return screen;
}

function renderDeckStyleGrid({ container, selectedId, onSelect, context, allowManage = true }) {
  container.replaceChildren();
  const styles = getAllDeckStyles(settings.customStyles);

  for (const style of styles) {
    const card = document.createElement("div");
    card.className = `deck-style-card${style.id === selectedId ? " selected" : ""}`;
    card.setAttribute("role", "button");
    card.setAttribute("tabindex", "0");
    card.setAttribute("aria-pressed", String(style.id === selectedId));

    const selectThis = () => onSelect(style.id);
    card.addEventListener("click", (event) => {
      if (event.target.closest(".style-card-actions")) return;
      selectThis();
    });
    card.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        selectThis();
      }
    });

    const screen = buildMiniSlideScreen(style);

    const footer = document.createElement("div");
    footer.className = "style-card-footer";

    const top = document.createElement("div");
    top.className = "style-card-top";
    const nameEl = document.createElement("span");
    nameEl.className = "style-card-name";
    nameEl.textContent = style.name;
    top.append(nameEl);

    const sub = document.createElement("div");
    sub.className = "style-card-sub";
    sub.textContent = style.subtitle || (style.isCustom ? "Custom design system" : "Built-in preset");

    const swatchRow = document.createElement("div");
    swatchRow.className = "style-card-swatches";

    const strip = document.createElement("div");
    strip.className = "swatch-strip";
    strip.setAttribute("aria-label", `${style.name} color palette`);
    const palette = [style.tokens.bg, style.tokens.bgAccent, style.tokens.surface, style.tokens.accent, style.tokens.ink];
    for (const color of palette) {
      const dot = document.createElement("span");
      dot.className = "swatch-dot";
      dot.style.background = color;
      dot.title = color;
      strip.append(dot);
    }
    swatchRow.append(strip);

    if (allowManage && style.isCustom) {
      const actions = document.createElement("div");
      actions.className = "style-card-actions";

      const editBtn = document.createElement("button");
      editBtn.type = "button";
      editBtn.className = "style-mini-icon-btn";
      editBtn.title = `Edit ${style.name}`;
      editBtn.setAttribute("aria-label", `Edit ${style.name}`);
      editBtn.append(createMaterialIcon(ICON_PATHS.edit, true));
      editBtn.addEventListener("click", (event) => {
        event.stopPropagation();
        openCustomStyleDesigner({ context, existingStyle: style, trigger: editBtn });
      });

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "style-mini-icon-btn danger";
      delBtn.title = `Delete ${style.name}`;
      delBtn.setAttribute("aria-label", `Delete ${style.name}`);
      delBtn.append(createMaterialIcon(ICON_PATHS.delete, true));
      delBtn.addEventListener("click", async (event) => {
        event.stopPropagation();
        await deleteCustomStyle(style.id);
      });

      actions.append(editBtn, delBtn);
      swatchRow.append(actions);
    }

    footer.append(top, sub, swatchRow);
    card.append(screen, footer);
    container.append(card);
  }

  // "+ Create custom style" card
  const addCard = document.createElement("button");
  addCard.type = "button";
  addCard.className = "deck-style-add-card";
  addCard.append(createMaterialIcon(ICON_PATHS.paletteAdd, false));
  const addLabel = document.createElement("span");
  addLabel.textContent = "Create custom style";
  addCard.append(addLabel);
  addCard.addEventListener("click", () => {
    openCustomStyleDesigner({ context, existingStyle: null, trigger: addCard });
  });
  container.append(addCard);
}

async function deleteCustomStyle(styleId) {
  const nextCustomStyles = settings.customStyles.filter((item) => item.id !== styleId);
  const nextDefault = settings.defaultTheme === styleId ? "alpine" : settings.defaultTheme;
  if (pendingDefaultStyleId === styleId) pendingDefaultStyleId = "alpine";
  if (pendingNewProjectStyleId === styleId) pendingNewProjectStyleId = "alpine";
  for (const project of projects) {
    if (project.theme === styleId) project.theme = "alpine";
  }
  try {
    await persistCustomStylesNow(nextCustomStyles, nextDefault);
  } catch (error) {
    showChatError(String(error));
  }
  refreshAllStylePickers();
  renderAll();
}

function refreshAllStylePickers() {
  if (!settingsModal.hidden) {
    renderDeckStyleGrid({
      container: settingsStyleGrid,
      selectedId: pendingDefaultStyleId,
      context: "settings",
      onSelect: (id) => {
        pendingDefaultStyleId = id;
        refreshAllStylePickers();
      },
    });
  }
  if (!newProjectModal.hidden) {
    renderDeckStyleGrid({
      container: newProjectStyleGrid,
      selectedId: pendingNewProjectStyleId,
      context: "new-project",
      allowManage: false,
      onSelect: (id) => {
        pendingNewProjectStyleId = id;
        refreshAllStylePickers();
      },
    });
  }
  if (!stylePickerModal.hidden) {
    const project = getActiveProject();
    if (project) {
      renderDeckStyleGrid({
        container: chatStyleGrid,
        selectedId: project.theme,
        context: "chat",
        onSelect: (id) => {
          project.theme = id;
          refreshAllStylePickers();
          renderWorkspaceRail();
          renderChatStyleTrigger();
        },
      });
    }
  }
}

function renderChatStyleTrigger() {
  const project = getActiveProject();
  if (!project) return;
  const style = getStyleById(project.theme);
  chatStyleName.textContent = style.name;
  chatStyleSwatches.replaceChildren();
  for (const color of [style.tokens.bg, style.tokens.accent, style.tokens.surface]) {
    const dot = document.createElement("i");
    dot.style.background = color;
    chatStyleSwatches.append(dot);
  }
}

/* ---------- Custom Deck Style Designer ---------- */

function readDesignerTokens() {
  return {
    bg: tokenInputs.bg.value,
    bgAccent: tokenInputs.bgAccent.value,
    surface: tokenInputs.surface.value,
    accent: tokenInputs.accent.value,
    ink: tokenInputs.ink.value,
    body: tokenInputs.body.value,
    headingFont: designerHeadingFont,
  };
}

function setDesignerTokens(tokens) {
  for (const key of Object.keys(tokenInputs)) {
    const val = tokens[key] || "#15201b";
    tokenInputs[key].value = val;
    hexReadouts[key].textContent = val.toLowerCase();
  }
  designerHeadingFont = tokens.headingFont || "sans";
  headingFontButtons.forEach((btn) => {
    btn.setAttribute("aria-pressed", String(btn.dataset.headingFont === designerHeadingFont));
  });
  updateCustomStylePreview();
}

function updateCustomStylePreview() {
  const t = readDesignerTokens();
  for (const key of Object.keys(tokenInputs)) {
    hexReadouts[key].textContent = t[key].toLowerCase();
  }
  const bgGradient = `radial-gradient(ellipse at 86% 86%, ${t.bgAccent}, transparent 68%), ${t.bg}`;
  const font = headingFontFamily(t.headingFont);

  for (const stage of [customPreviewCover, customPreviewSteps]) {
    stage.style.background = bgGradient;
    stage.style.color = t.ink;
    const kicker = stage.querySelector(".custom-preview-kicker");
    const title = stage.querySelector(".custom-preview-title");
    const body = stage.querySelector(".custom-preview-body");
    if (kicker) kicker.style.color = t.accent;
    if (title) title.style.fontFamily = font;
    if (body) body.style.color = t.body;
  }

  customPreviewSteps.querySelectorAll(".custom-preview-step-card").forEach((card) => {
    card.style.background = t.surface;
    card.style.borderTopColor = t.accent;
    const heading = card.querySelector("strong");
    const desc = card.querySelector("span");
    if (heading) heading.style.color = t.ink;
    if (desc) desc.style.color = t.body;
  });
}

function openCustomStyleDesigner({ context, existingStyle, trigger }) {
  customStyleContext = context;
  editingCustomStyleId = existingStyle?.id ?? null;
  customStyleTitle.textContent = existingStyle ? `Edit "${existingStyle.name}"` : "Create custom deck style";
  customStyleName.value = existingStyle?.name ?? "";
  customStyleSubtitle.value = existingStyle?.subtitle ?? "";

  const baseTokens = existingStyle?.tokens ?? BUILTIN_DECK_STYLES[0].tokens;
  setDesignerTokens(baseTokens);
  openModal(customStyleModal, trigger, customStyleName);
}

for (const key of Object.keys(tokenInputs)) {
  tokenInputs[key].addEventListener("input", updateCustomStylePreview);
}

headingFontButtons.forEach((btn) => {
  btn.addEventListener("click", () => {
    designerHeadingFont = btn.dataset.headingFont || "sans";
    headingFontButtons.forEach((item) => {
      item.setAttribute("aria-pressed", String(item.dataset.headingFont === designerHeadingFont));
    });
    updateCustomStylePreview();
  });
});

starterButtons.forEach((btn) => {
  btn.addEventListener("click", () => {
    const preset = BUILTIN_DECK_STYLES.find((item) => item.id === btn.dataset.styleStarter);
    if (preset) setDesignerTokens(preset.tokens);
  });
});

customStyleForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const name = customStyleName.value.trim();
  if (!name) return;
  const subtitle = customStyleSubtitle.value.trim() || "Custom design system";
  const tokens = readDesignerTokens();

  const styleId = editingCustomStyleId ?? `custom-${Date.now()}`;
  const savedStyle = { id: styleId, name, subtitle, tokens };
  const nextCustomStyles = [...settings.customStyles];
  const existingIndex = nextCustomStyles.findIndex((item) => item.id === styleId);
  if (existingIndex === -1) nextCustomStyles.push(savedStyle);
  else nextCustomStyles[existingIndex] = savedStyle;

  let nextDefaultTheme = settings.defaultTheme;
  if (customStyleContext === "settings") {
    pendingDefaultStyleId = styleId;
    nextDefaultTheme = styleId;
  } else if (customStyleContext === "new-project") {
    pendingNewProjectStyleId = styleId;
  } else if (customStyleContext === "chat") {
    const project = getActiveProject();
    if (project) project.theme = styleId;
  }

  try {
    await persistCustomStylesNow(nextCustomStyles, nextDefaultTheme);
  } catch (error) {
    showChatError(String(error));
  }

  closeModal(customStyleModal);
  refreshAllStylePickers();
  renderAll();
});

/* ---------- Preview / Slide Player Bridge ---------- */

function showSlide(index) {
  preview.contentWindow?.postMessage({ type: "powerplay:show", index }, "*");
}

function reflectPosition(index) {
  currentSlide = index;
  position.value = `${index + 1} / ${slideButtons.length}`;
  previous.disabled = index === 0;
  next.disabled = index === slideButtons.length - 1;
  fullscreenButton.disabled = !document.fullscreenEnabled;
  slideButtons.forEach((button, slideIndex) => {
    button.disabled = false;
    button.setAttribute("aria-current", String(slideIndex === index));
  });
}

window.addEventListener("message", (event) => {
  const { type, index } = event.data ?? {};
  if (
    event.source === preview.contentWindow
    && event.origin === "null"
    && type === "powerplay:position"
    && Number.isInteger(index)
    && index >= 0
    && index < slideButtons.length
  ) {
    reflectPosition(index);
  }
});

previous.addEventListener("click", () => showSlide(currentSlide - 1));
next.addEventListener("click", () => showSlide(currentSlide + 1));

fullscreenButton.addEventListener("click", async () => {
  try {
    await preview.parentElement.requestFullscreen();
    preview.focus();
  } catch (error) {
    status.textContent = `Could not enter fullscreen. ${error.message}`;
  }
});

function createSlideTile(slide, index, deck) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  const thumbnail = document.createElement("span");
  const thumbnailTitle = document.createElement("span");
  const caption = document.createElement("span");
  const number = document.createElement("span");
  const title = document.createElement("span");

  const slideTitle = (slide.title && slide.title.trim()) ? slide.title : `Slide ${index + 1}`;
  const theme = deck.customStyle ? "custom" : (deck.theme ?? "alpine");
  thumbnail.className = `tile ${slide.layout || "statement"} ${theme}`;
  if (deck.customStyle) {
    const t = deck.customStyle;
    thumbnail.style.background = `radial-gradient(ellipse at 85% 75%, ${t.bgAccent || "#2a4835"}, transparent 72%), ${t.bg || "#15201b"}`;
    thumbnail.style.color = t.ink || "#f4f8eb";
    thumbnail.style.fontFamily = headingFontFamily(t.headingFont);
  }
  thumbnail.setAttribute("aria-hidden", "true");
  thumbnailTitle.textContent = slideTitle;
  thumbnail.append(thumbnailTitle);

  caption.className = "tile-caption";
  number.textContent = String(index + 1).padStart(2, "0");
  title.textContent = slideTitle;
  caption.append(number, title);

  button.type = "button";
  button.setAttribute("aria-label", `Slide ${index + 1}, ${slideTitle}`);
  button.append(thumbnail, caption);
  button.disabled = true;
  button.addEventListener("click", () => showSlide(index));

  item.append(button);
  slideList.append(item);
  return button;
}

/* ---------- Rendering: Workspace Rail ---------- */

function renderStyleDot(styleId, customStyle = null) {
  const dot = document.createElement("span");
  dot.className = "theme-dot";
  dot.setAttribute("aria-hidden", "true");
  if (customStyle) {
    dot.style.background = customStyle.accent || customStyle.bgAccent || "#93d5ab";
  } else {
    const style = getStyleById(styleId);
    if (style.isCustom) {
      dot.style.background = style.tokens.accent;
    } else {
      dot.classList.add(style.id);
    }
  }
  return dot;
}

function renderWorkspaceRail() {
  const query = searchQuery.trim().toLowerCase();
  const visible = query
    ? projects.filter((project) =>
      project.title.toLowerCase().includes(query)
      || (project.audience ?? "").toLowerCase().includes(query))
    : projects;

  projectList.replaceChildren();
  if (visible.length === 0) {
    const empty = document.createElement("li");
    empty.className = "rail-empty";
    empty.textContent = projects.length === 0 ? "No projects yet. Click + to create one." : "No matching projects.";
    projectList.append(empty);
    return;
  }

  for (const project of visible) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "project-card-btn";
    button.setAttribute("aria-current", String(project.id === activeProjectId));
    button.title = project.title;

    const top = document.createElement("div");
    top.className = "project-card-top";
    const title = document.createElement("span");
    title.className = "project-card-title";
    title.textContent = project.title;
    top.append(title, renderStyleDot(project.theme));

    const meta = document.createElement("div");
    meta.className = "project-card-meta";
    const count = document.createElement("span");
    count.textContent = pluralize(project.outputs.length, "version");
    const updated = document.createElement("span");
    updated.textContent = project.updatedAt;
    meta.append(count, updated);

    button.append(top, meta);
    button.addEventListener("click", () => {
      activeProjectId = project.id;
      activeView = { type: "chat" };
      showChatError("");
      renderAll();
    });

    item.append(button);
    projectList.append(item);
  }
}

/* ---------- Rendering: Project Side Panel ---------- */

function renderProjectPanel() {
  const project = getActiveProject();
  if (!project) {
    projectPanelTitle.textContent = "No project selected";
    projectPanelMeta.textContent = "Create a project to begin";
    chatCountBadge.textContent = "0";
    outputsCountBadge.textContent = "0";
    outputList.replaceChildren();
    referenceList.replaceChildren();
    referenceEmptyHint.hidden = false;
    return;
  }

  projectPanelTitle.textContent = project.title;
  projectPanelTitle.title = project.title;
  projectPanelMeta.textContent = project.audience || "Presentation project";

  navChatBtn.setAttribute("aria-current", activeView.type === "chat" ? "page" : "false");
  chatCountBadge.textContent = String(project.messages.length);
  outputsCountBadge.textContent = String(project.outputs.length);

  outputList.replaceChildren();
  if (project.outputs.length === 0) {
    const empty = document.createElement("li");
    empty.className = "explorer-empty";
    empty.textContent = "Send a prompt in Chat to generate Version 1.";
    outputList.append(empty);
  } else {
    for (const output of project.outputs) {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "output-item-btn";
      const isSelected = activeView.type === "output" && activeView.outputId === output.id;
      button.setAttribute("aria-current", isSelected ? "page" : "false");

      const top = document.createElement("div");
      top.className = "output-item-top";
      const label = document.createElement("span");
      label.textContent = output.label;
      top.append(label, renderStyleDot(output.deck.theme, output.deck.customStyle));

      const sub = document.createElement("div");
      sub.className = "output-item-sub";
      const slides = document.createElement("span");
      slides.textContent = pluralize(output.deck.slides.length, "slide");
      const time = document.createElement("span");
      time.textContent = output.createdAt;
      sub.append(slides, time);

      button.append(top, sub);
      button.addEventListener("click", () => {
        activeView = { type: "output", outputId: output.id };
        renderAll();
      });

      item.append(button);
      outputList.append(item);
    }
  }

  referenceList.replaceChildren();
  referenceEmptyHint.hidden = project.references.length > 0;
  for (const ref of project.references) {
    const item = document.createElement("li");
    item.className = "ref-item-row";

    const button = document.createElement("button");
    button.type = "button";
    button.className = "ref-item-btn";
    const isSelected = activeView.type === "reference" && activeView.refId === ref.id;
    button.setAttribute("aria-current", isSelected ? "page" : "false");
    button.title = ref.name;

    const icon = createMaterialIcon(ICON_PATHS.file, true);
    const name = document.createElement("span");
    name.className = "ref-item-name";
    name.textContent = ref.name;
    button.append(icon, name);
    button.addEventListener("click", () => {
      activeView = { type: "reference", refId: ref.id };
      renderAll();
    });

    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "ref-remove-inline";
    removeBtn.textContent = "×";
    removeBtn.setAttribute("aria-label", `Remove ${ref.name}`);
    removeBtn.addEventListener("click", () => removeReference(ref.id));

    item.append(button, removeBtn);
    referenceList.append(item);
  }
}

async function removeReference(refId) {
  const project = getActiveProject();
  if (!project) return;
  if (isDesktop) {
    try {
      const updated = await invoke("remove_reference_file", {
        projectId: project.id,
        refId,
      });
      replaceProjectInList(updated);
      if (activeView.type === "reference" && activeView.refId === refId) {
        activeView = { type: "chat" };
      }
      renderAll();
    } catch (error) {
      showChatError(String(error));
    }
    return;
  }

  const index = project.references.findIndex((item) => item.id === refId);
  if (index === -1) return;
  project.references.splice(index, 1);
  if (activeView.type === "reference" && activeView.refId === refId) {
    activeView = { type: "chat" };
  }
  renderAll();
}

/* ---------- Rendering: Main Panel ---------- */

function renderTopbar() {
  const project = getActiveProject();
  if (!project) {
    breadcrumbProject.textContent = "Workspace";
    breadcrumbView.textContent = "Empty";
    openLatestBtn.hidden = true;
    fullscreenButton.hidden = true;
    exportButton.hidden = true;
    return;
  }

  breadcrumbProject.textContent = project.title;
  if (project.outputs[0]) {
    openLatestLabel.textContent = `Open ${project.outputs[0].label}`;
  }

  if (activeView.type === "chat") {
    breadcrumbView.textContent = "Chat";
    openLatestBtn.hidden = project.outputs.length === 0;
    fullscreenButton.hidden = true;
    exportButton.hidden = true;
  } else if (activeView.type === "output") {
    const output = getActiveOutput();
    breadcrumbView.textContent = output ? `Outputs / ${output.label}` : "Output";
    openLatestBtn.hidden = true;
    fullscreenButton.hidden = false;
    exportButton.hidden = false;
    exportButton.disabled = !renderOptions || !output;
  } else if (activeView.type === "reference") {
    const ref = getActiveReference();
    breadcrumbView.textContent = ref ? `References / ${ref.name}` : "Reference";
    openLatestBtn.hidden = project.outputs.length === 0;
    fullscreenButton.hidden = true;
    exportButton.hidden = true;
  }
}

function renderChatView() {
  const project = getActiveProject();
  if (!project) {
    chatViewTitle.textContent = "No project selected";
    chatMessages.replaceChildren();
    return;
  }

  chatViewTitle.textContent = project.title;
  chatViewTitle.title = project.title;
  renderChatStyleTrigger();

  chatMessages.replaceChildren();
  for (const message of project.messages) {
    const bubble = document.createElement("article");
    bubble.className = `chat-bubble ${message.role}`;

    const meta = document.createElement("div");
    meta.className = "chat-bubble-meta";
    const author = document.createElement("strong");
    author.textContent = message.role === "user" ? "You" : "Powerplay";
    const time = document.createElement("span");
    time.textContent = message.timestamp;
    meta.append(author, time);

    const text = document.createElement("p");
    text.className = "chat-bubble-text";
    text.textContent = message.text;

    bubble.append(meta, text);

    if (message.outputId) {
      const output = project.outputs.find((item) => item.id === message.outputId);
      if (output) {
        const card = document.createElement("div");
        card.className = "chat-output-card";
        const info = document.createElement("div");
        info.className = "chat-output-info";
        const heading = document.createElement("strong");
        heading.textContent = `${output.label} · ${output.deck.title}`;
        const detail = document.createElement("span");
        const styleInfo = output.deck.customStyle
          ? getStyleById(output.deck.theme).name
          : getStyleById(output.deck.theme ?? "alpine").name;
        detail.textContent = `${pluralize(output.deck.slides.length, "slide")} · ${styleInfo}`;
        info.append(heading, detail);

        const openBtn = document.createElement("button");
        openBtn.type = "button";
        openBtn.className = "md-btn md-btn-tonal md-btn-sm";
        openBtn.append(document.createTextNode("Open deck"), createMaterialIcon(ICON_PATHS.arrowForward, true));
        openBtn.addEventListener("click", () => {
          activeView = { type: "output", outputId: output.id };
          renderAll();
        });

        card.append(info, openBtn);
        bubble.append(card);
      }
    }

    chatMessages.append(bubble);
  }

  if (isGenerating) {
    const pending = document.createElement("article");
    pending.className = "chat-bubble assistant pending";
    const meta = document.createElement("div");
    meta.className = "chat-bubble-meta";
    const author = document.createElement("strong");
    author.textContent = "Powerplay";
    const state = document.createElement("span");
    state.textContent = settings.model;
    meta.append(author, state);
    const text = document.createElement("p");
    text.className = "chat-bubble-text";
    text.textContent = `Generating next presentation version with ${settings.provider} (${settings.model})…`;
    pending.append(meta, text);
    chatMessages.append(pending);
  }

  composerRefs.replaceChildren();
  if (project.references.length > 0) {
    composerRefs.hidden = false;
    for (const ref of project.references) {
      const tag = document.createElement("span");
      tag.className = "composer-ref-tag";
      tag.append(createMaterialIcon(ICON_PATHS.attach, true), document.createTextNode(ref.name));
      composerRefs.append(tag);
    }
  } else {
    composerRefs.hidden = true;
  }

  chatSendBtn.disabled = isGenerating;
  chatSendLabel.textContent = isGenerating ? "Generating…" : "Send";
  chatMessages.scrollTop = chatMessages.scrollHeight;
}

function renderViewerView() {
  const output = getActiveOutput();
  if (!output) {
    activeView = { type: "chat" };
    renderMainPanel();
    return;
  }

  const deck = output.deck;
  const style = getStyleById(deck.theme ?? "alpine");
  viewerKicker.textContent = `Output · ${output.label} · ${output.createdAt}`;
  viewerTitle.textContent = deck.title;
  viewerThemePill.textContent = deck.customStyle && !style.isCustom ? "Custom style" : style.name;
  slideCount.textContent = pluralize(deck.slides.length, "slide");
  viewerSummary.textContent = output.summary || "";

  currentSlide = 0;
  previous.disabled = true;
  next.disabled = true;
  fullscreenButton.disabled = true;
  position.value = "";
  status.textContent = output.folderPath ? `Saved in ${output.folderPath}` : "";

  slideList.replaceChildren();
  slideButtons = deck.slides.map((slide, index) => createSlideTile(slide, index, deck));

  if (renderOptions) {
    activeStandaloneHtml = renderDeck(deck, renderOptions);
    preview.srcdoc = activeStandaloneHtml;
  } else {
    status.textContent = "Loading presentation assets…";
  }
}

function renderReferenceView() {
  const ref = getActiveReference();
  if (!ref) {
    activeView = { type: "chat" };
    renderMainPanel();
    return;
  }
  refViewTitle.textContent = ref.name;
  refMetaType.textContent = ref.type || "Local file";
  refMetaSize.textContent = formatFileSize(ref.size);
  refMetaAdded.textContent = ref.addedAt;
  refPreviewContent.textContent = ref.preview;
}

function renderMainPanel() {
  viewChat.hidden = activeView.type !== "chat";
  viewViewer.hidden = activeView.type !== "output";
  viewReference.hidden = activeView.type !== "reference";

  if (activeView.type === "chat") renderChatView();
  else if (activeView.type === "output") renderViewerView();
  else if (activeView.type === "reference") renderReferenceView();
}

function renderAll() {
  renderWorkspaceRail();
  renderProjectPanel();
  renderTopbar();
  renderMainPanel();
}

/* ---------- Modal Stack Helpers ---------- */

function updateModelPlaceholder(provider) {
  settingModel.placeholder = PROVIDER_MODEL_PLACEHOLDERS[provider] ?? "Enter model ID…";
}

function refreshSettingsProviderFields() {
  const provider = settingProvider.value;
  const isLocal = provider === "local";
  apiKeyField.hidden = isLocal;
  ollamaUrlField.hidden = !isLocal;

  if (!isLocal) {
    const savedInKeyring = isDesktop && Boolean(hasApiKeys[provider]) && !clearApiKeyRequested;
    if (isDesktop) {
      apiKeyStatusBadge.textContent = savedInKeyring
        ? "Saved in Windows Credential Manager"
        : clearApiKeyRequested
          ? "Will be cleared on Save"
          : "Not saved";
      clearApiKeyBtn.hidden = !savedInKeyring;
      settingApiKey.placeholder = savedInKeyring
        ? "•••••••• (enter new key to replace)"
        : "Enter API key…";
    } else {
      apiKeyStatusBadge.textContent = "Browser preview only";
      clearApiKeyBtn.hidden = true;
      settingApiKey.placeholder = "sk-…";
    }
  }
}

function openModal(modal, triggerEl, focusEl) {
  modalStack.push({ modal, triggerEl: triggerEl ?? document.activeElement });
  modal.hidden = false;
  focusEl?.focus();
}

function closeModal(modal) {
  if (modal === settingsModal) {
    applyUiTheme(settings.uiTheme);
  }
  modal.hidden = true;
  const idx = modalStack.findLastIndex((entry) => entry.modal === modal);
  const removed = idx >= 0 ? modalStack.splice(idx, 1)[0] : null;
  if (removed?.triggerEl && typeof removed.triggerEl.focus === "function") {
    removed.triggerEl.focus();
  }
}

document.querySelectorAll("[data-close-modal]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const modal = document.getElementById(btn.dataset.closeModal);
    if (modal) closeModal(modal);
  });
});

[settingsModal, newProjectModal, stylePickerModal, customStyleModal].forEach((modal) => {
  modal.addEventListener("click", (event) => {
    if (event.target === modal) closeModal(modal);
  });
});

window.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  const top = modalStack[modalStack.length - 1];
  if (top && !top.modal.hidden) closeModal(top.modal);
});

/* ---------- Event Listeners ---------- */

projectSearch.addEventListener("input", () => {
  searchQuery = projectSearch.value;
  renderWorkspaceRail();
});

navChatBtn.addEventListener("click", () => {
  activeView = { type: "chat" };
  renderAll();
});

openLatestBtn.addEventListener("click", () => {
  const latest = getActiveProject()?.outputs[0];
  if (!latest) return;
  activeView = { type: "output", outputId: latest.id };
  renderAll();
});

refineInChatBtn.addEventListener("click", () => {
  const output = getActiveOutput();
  activeView = { type: "chat" };
  renderAll();
  if (output) {
    const draft = chatInput.value.replace(/^Update Version \d+:\s*/, "");
    chatInput.value = `Update ${output.label}: ${draft}`;
  }
  chatInput.focus();
});

chatStyleTrigger.addEventListener("click", () => {
  const project = getActiveProject();
  if (!project) return;
  openModal(stylePickerModal, chatStyleTrigger);
  refreshAllStylePickers();
});

promptSuggestions.addEventListener("click", (event) => {
  const chip = event.target.closest(".chip-btn");
  if (!chip) return;
  chatInput.value = chip.dataset.prompt ?? "";
  chatInput.focus();
});

chatInput.addEventListener("keydown", (event) => {
  if (event.key === "Enter" && !event.shiftKey) {
    event.preventDefault();
    chatForm.requestSubmit();
  }
});

chatErrorSettingsBtn.addEventListener("click", () => {
  openSettingsModal(chatErrorSettingsBtn);
});

chatForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const prompt = chatInput.value.trim();
  const project = getActiveProject();
  if (!prompt || !project || isGenerating) return;

  showChatError("");
  const customStyle = getCustomTokensForStyleId(project.theme);

  if (isDesktop) {
    const baseOutput = project.outputs.find((output) => prompt.startsWith(`Update ${output.label}:`));
    isGenerating = true;
    chatInput.value = "";
    renderChatView();
    try {
      const result = await invoke("send_chat_message", {
        input: {
          projectId: project.id,
          prompt,
          theme: project.theme,
          baseOutputId: baseOutput?.id,
          customStyle,
        },
      });
      replaceProjectInList(result.project);
    } catch (error) {
      chatInput.value = prompt;
      showChatError(String(error));
    } finally {
      isGenerating = false;
      renderAll();
    }
    return;
  }

  // Browser preview fallback
  const now = new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  project.messages.push({
    id: `msg-u-${Date.now()}`,
    role: "user",
    text: prompt,
    timestamp: now,
  });

  const { output, replyText, theme } = generateVersionFromPrompt({
    project,
    prompt,
    theme: project.theme,
    customStyle,
  });

  project.theme = theme;
  project.updatedAt = `Today, ${now}`;
  project.outputs.unshift(output);
  project.messages.push({
    id: `msg-a-${Date.now()}`,
    role: "assistant",
    text: replyText,
    timestamp: now,
    outputId: output.id,
  });

  chatInput.value = "";
  renderAll();
});

// References picker
addFilesBtn.addEventListener("click", async () => {
  const project = getActiveProject();
  if (!project) return;
  if (isDesktop) {
    try {
      const updated = await invoke("add_reference_files", { projectId: project.id });
      if (updated) {
        replaceProjectInList(updated);
        renderAll();
      }
    } catch (error) {
      showChatError(String(error));
    }
    return;
  }
  referenceInput.click();
});

referenceInput.addEventListener("change", async () => {
  const project = getActiveProject();
  if (!project) return;
  for (const file of referenceInput.files) {
    const duplicate = project.references.some(
      (item) => item.name === file.name && item.size === file.size,
    );
    if (duplicate) continue;
    const previewText = await readTextPreview(file);
    project.references.push({
      id: `ref-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      name: file.name,
      size: file.size,
      type: file.type || "Local file",
      addedAt: `Today, ${new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })}`,
      preview: previewText,
    });
  }
  referenceInput.value = "";
  renderAll();
});

refUseInChatBtn.addEventListener("click", () => {
  const ref = getActiveReference();
  if (!ref) return;
  activeView = { type: "chat" };
  renderAll();
  chatInput.value = /\.(png|jpe?g|webp|gif)$/i.test(ref.name)
    ? `Place the attached image "${ref.name}" in the presentation. `
    : `Use insights from ${ref.name} to update the next version of this deck: `;
  chatInput.focus();
});

refRemoveBtn.addEventListener("click", () => {
  const ref = getActiveReference();
  if (ref) removeReference(ref.id);
});

// New Project Modal
newProjectBtn.addEventListener("click", () => {
  newProjectForm.reset();
  pendingNewProjectStyleId = settings.defaultTheme;
  openModal(newProjectModal, newProjectBtn, newProjectName);
  refreshAllStylePickers();
});

newProjectForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const title = newProjectName.value.trim();
  if (!title) return;
  const audience = newProjectAudience.value.trim();
  const theme = pendingNewProjectStyleId;
  const customStyle = getCustomTokensForStyleId(theme);
  const brief = newProjectBrief.value.trim();

  if (isDesktop) {
    try {
      const created = await invoke("create_project", {
        input: { title, audience, theme, brief, customStyle },
      });
      projects.unshift(created);
      activeProjectId = created.id;
      activeView = { type: "chat" };
      searchQuery = "";
      projectSearch.value = "";
      closeModal(newProjectModal);
      renderAll();
    } catch (error) {
      showChatError(String(error));
    }
    return;
  }

  const now = new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  const project = {
    id: `proj-${Date.now()}`,
    title,
    audience: audience || "General audience",
    theme,
    isSample: false,
    updatedAt: `Today, ${now}`,
    outputs: [],
    references: [],
    messages: [
      {
        id: `msg-welcome-${Date.now()}`,
        role: "assistant",
        text: `Workspace ready for "${title}". Share your goals, paste an outline, or attach reference files in the project panel to build Version 1.`,
        timestamp: now,
      },
    ],
  };

  if (brief) {
    project.messages.push({
      id: `msg-init-u-${Date.now()}`,
      role: "user",
      text: brief,
      timestamp: now,
    });
    const { output, replyText, theme: resolvedTheme } = generateVersionFromPrompt({
      project,
      prompt: brief,
      theme,
      customStyle,
    });
    project.theme = resolvedTheme;
    project.outputs.unshift(output);
    project.messages.push({
      id: `msg-init-a-${Date.now()}`,
      role: "assistant",
      text: replyText,
      timestamp: now,
      outputId: output.id,
    });
  }

  projects.unshift(project);
  activeProjectId = project.id;
  activeView = { type: "chat" };
  searchQuery = "";
  projectSearch.value = "";
  closeModal(newProjectModal);
  renderAll();
});

// Settings Modal
function openSettingsModal(trigger) {
  pendingUiTheme = settings.uiTheme;
  pendingDefaultStyleId = settings.defaultTheme;
  clearApiKeyRequested = false;
  applyUiTheme(pendingUiTheme);
  settingProvider.value = settings.provider;
  settingModel.value = settings.model;
  updateModelPlaceholder(settings.provider);
  settingApiKey.value = isDesktop ? "" : (settings.apiKey ?? "");
  settingApiKey.type = "password";
  toggleApiKeyBtn.textContent = "Show";
  settingOllamaUrl.value = settings.ollamaUrl || "http://127.0.0.1:11434";
  settingOutputFolder.value = settings.outputFolder;
  browseWorkspaceBtn.hidden = !isDesktop;
  settingAutoVersion.checked = Boolean(settings.autoVersion);
  settingsStatus.textContent = "";
  refreshSettingsProviderFields();
  openModal(settingsModal, trigger, settingProvider);
  refreshAllStylePickers();
}

uiThemeButtons.forEach((btn) => {
  btn.addEventListener("click", () => {
    pendingUiTheme = btn.dataset.uiThemeChoice === "dark" ? "dark" : "light";
    applyUiTheme(pendingUiTheme);
  });
});

openSettingsBtn.addEventListener("click", () => openSettingsModal(openSettingsBtn));
workspaceModelBadge.addEventListener("click", () => openSettingsModal(workspaceModelBadge));

settingProvider.addEventListener("change", () => {
  clearApiKeyRequested = false;
  const provider = settingProvider.value;
  updateModelPlaceholder(provider);
  settingModel.value = provider === settings.provider ? settings.model : "";
  refreshSettingsProviderFields();
});

toggleApiKeyBtn.addEventListener("click", () => {
  const hidden = settingApiKey.type === "password";
  settingApiKey.type = hidden ? "text" : "password";
  toggleApiKeyBtn.textContent = hidden ? "Hide" : "Show";
});

clearApiKeyBtn.addEventListener("click", () => {
  clearApiKeyRequested = true;
  settingApiKey.value = "";
  refreshSettingsProviderFields();
});

browseWorkspaceBtn.addEventListener("click", async () => {
  if (!isDesktop) return;
  try {
    const selected = await invoke("pick_workspace_folder");
    if (selected) settingOutputFolder.value = selected;
  } catch (error) {
    settingsStatus.textContent = String(error);
  }
});

resetSettingsBtn.addEventListener("click", async () => {
  if (isDesktop) {
    try {
      const state = await invoke("save_settings", {
        input: {
          uiTheme: DEFAULT_SETTINGS.uiTheme,
          provider: DEFAULT_SETTINGS.provider,
          model: DEFAULT_SETTINGS.model,
          outputFolder: "",
          defaultTheme: DEFAULT_SETTINGS.defaultTheme,
          autoVersion: DEFAULT_SETTINGS.autoVersion,
          ollamaUrl: DEFAULT_SETTINGS.ollamaUrl,
          apiKey: null,
          clearApiKey: false,
          customStyles: settings.customStyles,
        },
      });
      applyDesktopWorkspaceState(state);
      openSettingsModal(openSettingsBtn);
      settingsStatus.textContent = "Defaults restored.";
    } catch (error) {
      settingsStatus.textContent = String(error);
    }
    return;
  }

  saveLocalSettings({ ...DEFAULT_SETTINGS, customStyles: settings.customStyles });
  openSettingsModal(openSettingsBtn);
  settingsStatus.textContent = "Defaults restored.";
});

settingsForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (isDesktop) {
    settingsStatus.textContent = "Saving…";
    try {
      const state = await invoke("save_settings", {
        input: {
          uiTheme: pendingUiTheme,
          provider: settingProvider.value,
          model: settingModel.value.trim(),
          outputFolder: settingOutputFolder.value.trim(),
          defaultTheme: pendingDefaultStyleId,
          autoVersion: settingAutoVersion.checked,
          ollamaUrl: settingOllamaUrl.value.trim() || "http://127.0.0.1:11434",
          apiKey: settingApiKey.value.trim() || null,
          clearApiKey: clearApiKeyRequested,
          customStyles: settings.customStyles,
        },
      });
      applyDesktopWorkspaceState(state);
      showChatError("");
      closeModal(settingsModal);
      renderAll();
    } catch (error) {
      settingsStatus.textContent = String(error);
    }
    return;
  }

  saveLocalSettings({
    uiTheme: pendingUiTheme,
    provider: settingProvider.value,
    model: settingModel.value.trim(),
    apiKey: settingApiKey.value,
    ollamaUrl: settingOllamaUrl.value.trim() || DEFAULT_SETTINGS.ollamaUrl,
    outputFolder: settingOutputFolder.value.trim() || DEFAULT_SETTINGS.outputFolder,
    defaultTheme: pendingDefaultStyleId,
    autoVersion: settingAutoVersion.checked,
    customStyles: settings.customStyles,
  });
  settingsStatus.textContent = "Saved.";
  closeModal(settingsModal);
});

function applyDesktopWorkspaceState(state) {
  settings = {
    ...DEFAULT_SETTINGS,
    ...state.settings,
    customStyles: Array.isArray(state.settings?.customStyles) ? state.settings.customStyles : [],
  };
  hasApiKeys = state.hasApiKeys ?? hasApiKeys;
  projects = state.projects ?? [];
  if (!projects.some((project) => project.id === activeProjectId)) {
    activeProjectId = projects[0]?.id ?? null;
    activeView = { type: "chat" };
  }
  workspaceModelBadge.textContent = settings.model;
  applyUiTheme(settings.uiTheme);
}

// Export HTML (Desktop Tauri folder export or Browser single-file download)
exportButton.addEventListener("click", async () => {
  const output = getActiveOutput();
  if (!output) return;
  exportButton.disabled = true;
  try {
    const activeDeck = output.deck;
    if (invoke) {
      const deck = {
        title: activeDeck.title,
        isSample: Boolean(output.isSample),
        includesCover: !activeDeck.customStyle && (activeDeck.theme ?? "alpine") === "alpine",
        html: renderDeck(activeDeck),
        sourceJson: JSON.stringify(activeDeck, null, 2),
      };
      const entry = await invoke("export_deck", { deck });
      status.textContent = entry ? `Saved ${entry}` : "Export canceled.";
    } else {
      const url = URL.createObjectURL(new Blob([activeStandaloneHtml], { type: "text/html" }));
      const link = document.createElement("a");
      link.href = url;
      const slug = activeDeck.title.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
      const versionTag = `v${String(output.number).padStart(3, "0")}`;
      link.download = `${slug || "presentation"}-${versionTag}.html`;
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      status.textContent = `Downloaded ${link.download}.`;
    }
  } catch (error) {
    status.textContent = `Export failed. ${error.message ?? error}`;
  } finally {
    exportButton.disabled = false;
  }
});

/* ---------- Startup ---------- */

async function start() {
  if (isDesktop) {
    composerHint.textContent =
      "Desktop mode: prompts call your configured AI provider and save each version to your workspace folder. Enter to send, Shift+Enter for a new line.";
    try {
      const state = await invoke("load_workspace");
      applyDesktopWorkspaceState(state);
    } catch (error) {
      showChatError(`Could not load desktop workspace: ${error}`);
    }
  } else {
    applyUiTheme(settings.uiTheme);
    workspaceModelBadge.textContent = settings.model;
  }

  renderAll();

  const [css, rawScript, coverSource] = await Promise.all([
    loadResource("./deck/styles.css").then((response) => response.text()),
    loadResource("./deck/slides.js").then((response) => response.text()),
    loadResource("./deck/assets/summit.jpg").then((response) => response.blob()).then(dataUrl),
  ]);
  renderOptions = { css, script: rawScript.replaceAll("\r\n", "\n"), coverSource };

  if (activeView.type === "output") {
    renderViewerView();
    renderTopbar();
  }
}

start().catch((error) => {
  status.textContent = error.message;
});
