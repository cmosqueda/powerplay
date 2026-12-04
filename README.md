# Powerplay

Powerplay is a Windows-first Tauri desktop app for creating animated HTML presentations.

The studio includes project chat, a reference picker, a storyboard, an interactive preview, and offline HTML export. Desktop export saves a complete deck folder under a new version number. The browser preview downloads a single portable HTML file.

## Browser preview

Run the following command from the project root with Node 22 or later installed.

```powershell
npm run dev
```

Open the local workspace to explore the sample, create a draft, or try simulated generation in Chat. Use the storyboard or arrow buttons to navigate. In fullscreen or in the exported file, use the arrow keys, Page Up and Page Down, or Home and End. [Local workspace](http://127.0.0.1:1420)

## Windows desktop development

Install the Windows prerequisites for Tauri, including the stable MSVC Rust toolchain, Microsoft C++ Build Tools, and WebView2. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

Run both commands from a fresh terminal in the project root.

```powershell
cargo install tauri-cli --version '^2' --locked
cargo tauri dev
```

The desktop command starts its own frontend server. Stop any browser-preview server on port 1420 before running it. Set a provider, model ID, and API key in **Settings** and send your brief in **Chat** for live generation. Attach images under **References** and specify which ones to place in your deck. With Anthropic selected, Claude can inspect attached PNG, JPEG, GIF, and WebP images.

Choose **Export HTML** to select an output folder, then open `index.html` inside the exported version folder. Keep the files in that folder together when copying it.

Run `npm test` to check the deck renderer, relative asset paths, and the preview’s script integrity policy.

See the [technical documentation](docs/technical-documentation/README.md) for the current implementation and remaining MVP scope.
