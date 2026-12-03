# Product overview

Powerplay is a single-user Windows-first Tauri v2 desktop application for creating animated, offline-portable HTML presentations. Project metadata, chat history, copied reference files, and versioned HTML outputs live directly in a user-selected local workspace folder.

## Studio UI (Material Design 3)

The workspace uses a Material Design 3 (M3) 3-column layout in [index.html](../../web/index.html), styled with M3 color roles, surface container tiers, shape/elevation/motion tokens, and Light/Dark scheme support in [workspace.css](../../web/workspace.css), coordinated by [main.js](../../web/main.js):

- **Workspace side panel (M3 Navigation Drawer)**: Pill search bar, M3 Small FAB (`+`) opening the new-project dialog, pill-highlighted project browser, and a bottom bar with the **Settings** dialog trigger and active model badge.
- **Project panel (M3 secondary explorer pane)**: Scoped to the selected project. Includes the **Chat** entry, an **Outputs** list of generated deck versions (`Version 2`, `Version 1`, newest first), and a **References** section for adding, inspecting, and removing local reference files.
- **Main panel (M3 elevated pane)**: Switches dynamically between:
  - **Chat view**: Message thread with left-aligned assistant cards (including tonal output cards) and right-aligned `primary-container` user bubbles, design style selector, suggestion chips, error banner, and a docked pill composer.
  - **Presentation viewer**: Sandboxed 16:9 `<iframe sandbox="allow-scripts">` live preview using [render.js](../../web/deck/render.js) and [slides.js](../../web/deck/slides.js), slide navigation, synchronized storyboard strip, fullscreen mode, and **Export HTML**.
  - **Reference inspector**: Displays file metadata, local text preview for lightweight text formats, and quick actions to reference in chat or remove.
- **Workspace & Project panels**: Strict `min-width: 0` grid containment prevents column overlap across narrow and wide viewports, with topbar icon buttons to collapse or expand the Workspace rail and Project explorer on demand.
- **Visual Deck Style Picker & Custom Design System Designer**: Replaces plain dropdowns in Chat, New Project, and Settings with visual style cards showing each theme's 16:9 mini slide preview and 5-swatch color palette (`Alpine`, `Editorial`, `Midnight`, plus any user-created custom styles). Users can create, edit, and delete custom deck design systems (6 color tokens + `sans`/`serif`/`mono` heading typography with live Cover & Steps 16:9 previews), persisted in `settings.json` (desktop) or `localStorage` (browser) and rendered safely via sanitized CSS custom properties in both [render.js](../../web/deck/render.js) and [render.rs](../../src-tauri/src/render.rs).
- **Settings modal overlay (M3 Basic Dialog)**: Configures M3 Light/Dark appearance, default deck style & custom design systems, AI provider (`openai`, `anthropic`, `gemini`, `local` Ollama), free-text model ID, secure API key input (with clear/replace controls), Ollama base URL, workspace folder picker, and auto-versioning switch.

## Desktop Backend (Tauri v2 + Rust)

When running in the Tauri desktop app, [main.js](../../web/main.js) invokes scoped Rust commands defined in [main.rs](../../src-tauri/src/main.rs) and authorized in [workspace.json](../../src-tauri/capabilities/workspace.json) and [build.rs](../../src-tauri/build.rs):

- **Disk workspace storage** ([storage.rs](../../src-tauri/src/storage.rs)): Stores non-secret app settings in `app_config_dir()/settings.json` and stores each project under `<workspace>/<slug>/` with `project.json`, `references/`, and atomic versioned presentation folders (`v001/`, `v002/`, … containing `index.html`, `styles.css`, `slides.js`, `deck.json`, `version.json`, and `assets/summit.jpg` for Alpine). Seeds `The next market` automatically if the workspace is empty.
- **Secure API key storage** ([storage.rs](../../src-tauri/src/storage.rs)): Stores provider API keys in Windows Credential Manager via `keyring` (`service: com.powerplay.studio`, entry per provider). Keys are never written to `settings.json` and never echoed back to the frontend.
- **Live AI deck generation** ([ai.rs](../../src-tauri/src/ai.rs)): Calls OpenAI, Anthropic, Google Gemini (`x-goog-api-key`), or local Ollama over HTTPS/HTTP via `reqwest` using project metadata, recent conversation, current latest deck JSON, and extracted plain-text reference files (`.txt`, `.md`, `.csv`, `.json`, `.html`, `.xml`, `.yaml`, `.yml`). Validates and normalizes JSON output into a `schemaVersion: 1` deck rendered safely by [render.rs](../../src-tauri/src/render.rs).
- **Standalone browser preview**: When `window.__TAURI__` is absent (`npm run dev`), the studio seamlessly falls back to in-memory seed projects, `localStorage` settings, mock prompt generation, and single-file `.html` download.

## Security & Rendering

Both [render.js](../../web/deck/render.js) and [render.rs](../../src-tauri/src/render.rs) escape `& < > " '` before inserting slide text into HTML. The preview runs inside `<iframe sandbox="allow-scripts">` with an opaque `"null"` origin, validated `postMessage` handshake, and a CSP pinning `slides.js` by SHA-256 hash. [styles.css](../../web/deck/styles.css) supports Alpine, Editorial, and Midnight styles across `cover`, `statement`, and `steps` layouts and honors `prefers-reduced-motion`.

## Remaining Scope

Binary document ingestion (PDF/DOCX/PPTX), direct slide inline editing, project deletion/renaming UI, custom image uploads for slide backgrounds, and post-MVP MCP integration remain planned.

## Verification

- **JS tests**: `npm test` passes (5/5 in [render.test.js](../../tests/render.test.js)), verifying draft structure, prompt generation, HTML escaping, relative export asset paths, and CSP script SHA-256 integrity.
- **Rust compilation & tests**: `cargo test --offline --manifest-path src-tauri/Cargo.toml` compiles the full Tauri v2 Windows MSVC crate graph with zero warnings and passes 3/3 Rust unit tests (`render::tests::escapes_html_and_uses_relative_assets`, `ai::tests::parses_fenced_json_and_normalizes_layouts`, and `storage::tests::seeds_creates_versions_and_copies_references_on_disk`), and `cargo build --offline --manifest-path src-tauri/Cargo.toml` builds the Windows binary.
- **Needs interactive runtime check**: Launching the Windows desktop window (`cargo tauri dev` or running `src-tauri/target/debug/powerplay.exe` against `npm run dev`), storing a real provider API key in Windows Credential Manager, and completing an end-to-end live AI generation round-trip.
