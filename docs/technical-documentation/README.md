# Technical documentation

## Start here

Read the [product overview](product-overview.md) for the implemented export and viewer flow, the native boundary, and the remaining MVP scope. See the [root README](../../README.md) for launch instructions.

| Area | Entry point |
| --- | --- |
| Workspace and preview | [Workspace HTML](../../web/index.html) and [workspace controller](../../web/main.js) |
| Brief and draft | [Draft creation](../../web/draft.js) |
| Deck format and playback | [Sample deck](../../web/sample.js), [renderer](../../web/deck/render.js), and [player](../../web/deck/slides.js) |
| Native folder export | [Tauri command](../../src-tauri/src/main.rs) and [workspace capability](../../src-tauri/capabilities/workspace.json) |
| Verification | [Renderer checks](../../tests/render.test.js) and the verification notes in the [product overview](product-overview.md) |

Update the overview with implementation changes and record which behavior was exercised and which still needs runtime verification.
