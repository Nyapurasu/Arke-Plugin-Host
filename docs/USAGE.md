# 安装、使用和从源码构建

**简体中文** · [English](USAGE.en.md) · [项目首页](../README.md) · [接口参考](API.zh-CN.md)

## 便携演示版

下载 [Windows x64 演示包](https://github.com/Nyapurasu/Arke-Plugin-Host/releases/download/v0.11.1-plugins.1/Arke-Plugins-v0.11.1-Windows-x64-Portable.zip)，解压到普通用户可写的目录。

```text
Arke-Plugins/
  arke.exe
  portable.txt
  plugin-packages/
    Arke-Launcher.zip
    Arke-Batch-Rename.zip
```

将 `portable.txt` 和 `arke.exe` 放在同一目录。Arke 会使用同级 `data` 目录，其中包括 `settings.json`、`arke.log` 和 `plugins`。备份配置和插件时请先退出 Arke，再复制整个 `data` 目录。演示版使用上游 `release-fast` 构建配置，包含 DirectX 着色器，可从解压目录运行。

若已有 Arke 在托盘常驻，请先通过托盘退出，再启动演示版。这样右键窗口或快捷键会交给本次启动的宿主。ZIP 中的示例插件需在设置中按需安装和启用。

## 插件管理

1. 打开「设置 → 插件」，选择 ZIP 安装。保留 ZIP 格式，包内的根目录应只有清单 `plugin.json` 和清单指明的入口模块
2. 在权限审阅框检查用途，确认后启用。若提示重启，选择立即重启或在之后退出并重新运行
3. 在「已安装插件」中，使用「设置」打开插件自己的设置窗口。插件的停用、后台运行、更新、回滚和卸载从 Arke 的插件页面管理
4. 正常使用时选择按需运行。需要插件在启动时运行时，可为该插件打开「后台运行」
5. 更新或回滚前先停用插件。切换包版本后重新审阅权限，按提示重启

安装时会检查包结构、插件 ID、目标架构、API 版本和入口文件。权限批准与已审核包的内容绑定。修改包或切换版本时，请重新核对授权。插件和审批记录与宿主配置一起留在本地。

### 启动台

从 [启动台 Releases](https://github.com/Nyapurasu/Arke-Launcher-Plugin/releases) 下载 `Arke-Launcher.zip`。安装并启用后按 `Alt+Space`，也可以从 Arke 托盘的插件命令打开。应用和系统工具可从启动台查找，文件和目录搜索依赖 Arke 索引。可在插件设置中更改快捷键、预览、显示位置和搜索来源。

### 批量重命名

从 [批量重命名 Releases](https://github.com/Nyapurasu/Arke-Batch-Rename/releases) 下载 `Arke-Batch-Rename.zip`。在同一目录选择文件，从右键或工具栏的「插件」入口打开「批量重命名」。在左侧选择规则，查看右侧预览，再在同一弹窗提交。每批最多 32 个文件。

## 应用补丁

需要 Git、Visual Studio 的 C++ 桌面开发组件、Windows SDK 和 Rust。使用 Visual Studio Developer PowerShell。Rust 版本跟随源码根目录的 `rust-toolchain.toml`。如果构建环境找不到 `fxc.exe`，用 `GPUI_FXC_PATH` 指向 Windows SDK 中对应的编译器。

以下命令以正式版为例。将补丁放在刚克隆的源码目录旁。主线补丁对应的基线是 `47c7c23815279641fbf6cb6a212b8baf2cb516b8`。

```powershell
git clone https://github.com/Koimsurai/Arke.git Arke
Set-Location Arke
git switch -c arke-plugins-v0.11.1 v0.11.1
git apply --check --whitespace=nowarn ..\arke-v0.11.1-plugins.patch
git apply --whitespace=nowarn ..\arke-v0.11.1-plugins.patch
cargo build --locked --profile release-fast -p arke-app --features plugins
```

也可直接从 [已适配源码标签](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1) 构建。上述命令生成 `target\release-fast\arke.exe`。在其同级新建空的 `portable.txt` 即可启用便携模式。构建优化版本时，可将 `--profile release-fast` 改为 `--release`。

```powershell
cargo check --locked -p arke-app
cargo test --locked -p arke-plugin-api
```

## 排查

- **没有插件页面**。使用本项目的演示版或构建时开启 `plugins` 功能的宿主
- **安装提示不兼容**。检查宿主 API 版本和 ZIP 中的运行时、入口文件及架构，启动台示例是 Windows x64
- **快捷键没有响应**。检查插件已启用且宿主已重启，尝试从托盘唤出，再在插件设置中改用空闲快捷键
- **文件搜索结果为空**。检查 Arke 的全局索引是否已启用并完成，应用目录和系统项也可单独查找
- **需要查看错误**。便携版诊断日志位于 `data/arke.log`。提交问题时可附配套宿主版本、插件版本和有关日志片段
