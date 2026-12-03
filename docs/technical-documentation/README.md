# Technical documentation

## Start here

Read the [product overview](product-overview.md) for the implemented Material Design 3 workspace, disk-backed project storage, live AI provider generation, Windows Credential Manager API key storage, export/viewer flow, and remaining scope. See the [root README](../../README.md) for launch instructions.

| Area | Entry point |
| --- | --- |
| M3 workspace UI & controller | [Workspace HTML](../../web/index.html), [workspace controller](../../web/main.js), and [M3 stylesheet](../../web/workspace.css) |
| Browser fallback data & drafts | [Prototype data](../../web/prototype-data.js) and [draft creation](../../web/draft.js) |
| Deck format, renderer & playback | [Sample deck](../../web/sample.js), [JS renderer](../../web/deck/render.js), [Rust renderer](../../src-tauri/src/render.rs), [deck styles](../../web/deck/styles.css), and [player](../../web/deck/slides.js) |
| Desktop backend, disk storage & AI | [Tauri commands](../../src-tauri/src/main.rs), [models](../../src-tauri/src/models.rs), [disk & keyring storage](../../src-tauri/src/storage.rs), [AI provider client](../../src-tauri/src/ai.rs), and [workspace capability](../../src-tauri/capabilities/workspace.json) |
| Verification | [JS tests](../../tests/render.test.js), Rust unit tests in [src-tauri/src/](../../src-tauri/src/main.rs), and the verification notes in the [product overview](product-overview.md) |

Update the overview with implementation changes and record which behavior was exercised and which still needs runtime verification.
