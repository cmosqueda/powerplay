# Product overview

Powerplay is a single-user presentation workspace. The MVP is designed to turn a brief, design direction, and user-selected references into a portable animated HTML deck. Project and revision data live in user-selected folders.

## Studio

The workspace opens the bundled sample from [sample.js](../../web/sample.js). The brief editor accepts a title, audience, content brief, theme, and outline. [Draft creation](../../web/draft.js) uses the brief for the cover and creates one slide per outline line in order. The sample and latest draft are selectable for the session. Files can be added and removed in the reference picker. The picker holds files for the session without reading their contents or including them in the export.

The renderer uses structured slide objects and escapes slide text before inserting it into HTML. [Workspace scripts](../../web/main.js) prepare a sandboxed preview using the renderer’s HTML and the shared player. The workspace and player exchange messages for slide position. The preview has an opaque origin, and the parent checks that messages come from its own preview frame.

The [workspace stylesheet](../../web/workspace.css) uses a dark green presentation rail, a light editing canvas, and lime primary actions. The storyboard follows the active slide in the viewer. The [deck stylesheet](../../web/deck/styles.css) provides Alpine, Editorial, and Midnight styles, scales content to a 16:9 frame, and honors the reduced-motion preference. The player owns keyboard navigation and progress.

In the browser, **Export HTML** downloads the active deck as a single file with inline styling, playback code, and the Alpine cover image when used. In the desktop app, the same action invokes [export_deck](../../src-tauri/src/main.rs). The command prompts for a destination using the native folder picker, writes `index.html`, `styles.css`, `slides.js`, `deck.json`, `version.json`, and any bundled cover asset into a temporary sibling, then renames that directory to the available version. Draft folders use the title with a `Draft -` prefix. Version metadata records the version number, timestamp, and whether the deck is a sample or draft. The [capability](../../src-tauri/capabilities/workspace.json) grants the export command to the local workspace.

## Remaining MVP scope

AI provider and model configuration, secure API key storage, saved output folder preferences, reference ingestion, generation, revision prompts, and library browsing are planned. MCP can follow the MVP.

## Verification

Node tests cover draft structure, escaping, relative asset paths, and the preview’s script integrity policy. The studio passed a Chrome smoke check covering sample navigation, fullscreen, adding and removing reference selections, themed draft preview, switching presentations, a narrow viewport, and opening the exported draft offline. The Tauri build and native folder picker still need a Windows runtime check with the Rust and MSVC toolchains installed.
