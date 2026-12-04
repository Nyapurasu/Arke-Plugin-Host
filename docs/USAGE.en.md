# Install, use, and build the plugin host

[简体中文](USAGE.md) · **English** · [Project home](../README.en.md) · [API reference](API.md)

## Portable demo

Download the [Windows x64 demo](https://github.com/Nyapurasu/Arke-Plugin-Host/releases/download/v0.11.1-plugins.1/Arke-Plugins-v0.11.1-Windows-x64-Portable.zip) and extract it into a directory writable by your Windows account.

```text
Arke-Plugins/
  arke.exe
  portable.txt
  plugin-packages/
    Arke-Launcher.zip
    Arke-Batch-Rename.zip
```

Keep `portable.txt` next to `arke.exe`. This enables portable mode and Arke creates a sibling `data` directory for `settings.json`, `arke.log`, and `plugins`. To back up the portable profile, exit Arke and copy the entire `data` directory. The demo uses the upstream `release-fast` profile with the DirectX shaders included.

If another copy of Arke is running in the notification area, exit it from the tray before launching the demo so that commands and shortcuts reach this copy. Install and enable either bundled example through Settings.

## Manage plugins

1. Open **Settings → Plugins**, select **Install**, and choose a ZIP. The ZIP root contains `plugin.json` and the entry file specified in that manifest.
2. Review the requested permissions and decide whether to enable the plugin. When prompted, select **Restart now** or restart Arke later.
3. Under **Installed plugins**, select **Settings** on a plugin's row to open its own settings window. Manage disabling, background execution, updates, rollback, and removal from the host's Plugins page.
4. Plugins start on demand by default. Enable **Run in background** for a plugin you want to start with Arke.
5. Disable the plugin before updating or rolling back. Review the replacement package's permissions and restart when prompted.

Arke checks the ZIP structure, plugin ID, target architecture, API version, and entry file. Approval is tied to the reviewed package's contents. Review permissions again when switching to a different package. Plugin packages and approvals stay in the local Arke profile.

### Arke Launcher

Download `Arke-Launcher.zip` from [Launcher Releases](https://github.com/Nyapurasu/Arke-Launcher-Plugin/releases). After installation and enablement, press `Alt+Space` or invoke the Launcher command from Arke's tray menu. Search applications and Windows actions from the popup. File and folder results use Arke's index. The plugin's settings window controls the shortcut, previews, placement, and search sources.

### Batch Rename

Download `Arke-Batch-Rename.zip` from [Batch Rename Releases](https://github.com/Nyapurasu/Arke-Batch-Rename/releases). Select files in one folder and open **Plugins → Batch Rename** from the context menu or toolbar. Set the rule on the left, check the preview on the right, and submit in the same dialog. Each batch supports up to 32 files.

## Apply the patch

Install Git, Visual Studio's Desktop development with C++ workload, a Windows SDK, and Rust. Use Visual Studio Developer PowerShell. The selected Rust toolchain comes from the source tree's `rust-toolchain.toml`. If the build cannot find `fxc.exe`, point `GPUI_FXC_PATH` at the compiler in your Windows SDK.

The example uses v0.11.1. Save the patch next to the new source directory. For the main-branch patch, use upstream commit `47c7c23815279641fbf6cb6a212b8baf2cb516b8` as the base.

```powershell
git clone https://github.com/Koimsurai/Arke.git Arke
Set-Location Arke
git switch -c arke-plugins-v0.11.1 v0.11.1
git apply --check --whitespace=nowarn ..\arke-v0.11.1-plugins.patch
git apply --whitespace=nowarn ..\arke-v0.11.1-plugins.patch
cargo build --locked --profile release-fast -p arke-app --features plugins
```

You can also build from the [patched source tag](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1). The command creates `target\release-fast\arke.exe`. Add an empty `portable.txt` beside it to enable portable mode. For the upstream optimized build profile, replace `--profile release-fast` with `--release`.

```powershell
cargo check --locked -p arke-app
cargo test --locked -p arke-plugin-api
```

## Troubleshooting

- **Plugins page is missing**. Use the demo or build Arke with the `plugins` feature.
- **Package is incompatible**. Check the host's API version and the ZIP's runtime, entry filename, and architecture. The Launcher example targets Windows x64.
- **Shortcut does not open the Launcher**. Check that the plugin is enabled and Arke has restarted. Try the tray command, then select a free shortcut in the plugin's settings.
- **File search has no results**. Check that Arke's global index is enabled and ready. Applications and system actions have their own search sources.
- **Check the log**. The portable demo writes to `data/arke.log`. Include the host and plugin versions and the relevant log excerpt when reporting an issue.
