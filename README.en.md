# Arke Plugin Host

[简体中文](README.md) · **English**

Community patches that add plugin support to [Arke](https://github.com/Koimsurai/Arke). Arke runs native subprocess and WebAssembly plugins, installs both from ZIP packages, and manages permission review, updates, and rollbacks in Settings.

[Download the demo](https://github.com/Nyapurasu/Arke-Plugin-Host/releases/tag/v0.11.1-plugins.1) · [User and build guide](docs/USAGE.en.md) · [Complete API v1 reference](docs/API.md)

## Quick start

1. Download and extract `Arke-Plugins-v0.11.1-Windows-x64-Portable.zip`. Keep `arke.exe` and `portable.txt` together.
2. Run `arke.exe` and install a ZIP from `plugin-packages` under **Settings → Plugins**.
3. Review the requested permissions, enable the plugin, and restart Arke if prompted.
4. Press `Alt+Space` to open the Launcher, or select files and open **Batch Rename** from the context menu or toolbar.

Portable mode stores settings, logs, the index, and installed plugins in the `data` directory next to the executable. Enable the index and plugins as needed. The demo targets Windows x64.

## Example plugins

| Plugin | Runtime | Features |
| --- | --- | --- |
| [Arke Launcher](https://github.com/Nyapurasu/Arke-Launcher-Plugin/blob/main/README.en.md) | Native x64 subprocess | Global shortcut, application and file search, previews, and system actions |
| [Batch Rename](https://github.com/Nyapurasu/Arke-Batch-Rename/blob/main/README.en.md) | Wasm | Templates, numbering, find and replace, live previews, and batch submission |

Each repository provides source code, build instructions, and an installable ZIP.

## Patches and corresponding source

| Upstream base | Patch | Patched source |
| --- | --- | --- |
| [Arke v0.11.1](https://github.com/Koimsurai/Arke/releases/tag/v0.11.1) | [arke-v0.11.1-plugins.patch](patches/arke-v0.11.1-plugins.patch) | [source-v0.11.1-plugins.1](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1) |
| [main at 47c7c23](https://github.com/Koimsurai/Arke/commit/47c7c23815279641fbf6cb6a212b8baf2cb516b8) | [arke-main-47c7c23-plugins.patch](patches/arke-main-47c7c23-plugins.patch) | [source/upstream-main](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source/upstream-main) |

Apply each patch to its listed base to reproduce the corresponding source. The demo uses the v0.11.1 base. Both bases passed 108 targeted regression tests. Batch Rename also passed four Wasm tests.

Arke and these patches are distributed under the [AGPL-3.0](LICENSE). See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for third-party notices.
