# Arke 插件宿主

**简体中文** · [English](README.en.md)

为 [Arke](https://github.com/Koimsurai/Arke) 增加插件支持的社区补丁。宿主支持原生子进程和 Wasm 两种运行时，统一使用 ZIP 安装包，在 Arke 内管理插件、审阅权限、更新和回滚。

[下载演示版](https://github.com/Nyapurasu/Arke-Plugin-Host/releases/tag/v0.11.1-plugins.1) · [完整使用说明](docs/USAGE.md) · [完整 API v1 参考](docs/API.zh-CN.md)

## 快速体验

1. 下载并完整解压 `Arke-Plugins-v0.11.1-Windows-x64-Portable.zip`，保留同级的 `arke.exe` 和 `portable.txt`
2. 启动 `arke.exe`，在「设置 → 插件」安装 `plugin-packages` 中想试用的 ZIP
3. 审阅权限并启用，根据提示重启 Arke
4. 用 `Alt+Space` 呼出启动台，或选中文件，从右键菜单或工具栏打开「批量重命名」

便携模式将设置、日志、索引和已安装插件写到程序同级的 `data` 目录。索引和插件均可按需启用。演示版面向 Windows x64。

## 两个示例插件

| 插件 | 运行时 | 功能 |
| --- | --- | --- |
| [Arke 启动台](https://github.com/Nyapurasu/Arke-Launcher-Plugin) | 原生 x64 子进程 | 全局快捷键、应用和文件搜索、索引和预览、系统操作 |
| [批量重命名](https://github.com/Nyapurasu/Arke-Batch-Rename) | Wasm | 模板变量、序号、查找替换、文件名实时预览和批量提交 |

两个项目各自提供完整源码、构建步骤和可导入的插件 ZIP。

## 补丁和对应源码

| 上游基线 | 补丁 | 已适配源码 |
| --- | --- | --- |
| [v0.11.1 正式版](https://github.com/Koimsurai/Arke/releases/tag/v0.11.1) | [arke-v0.11.1-plugins.patch](patches/arke-v0.11.1-plugins.patch) | [source-v0.11.1-plugins.1](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1) |
| [main 于 47c7c23](https://github.com/Koimsurai/Arke/commit/47c7c23815279641fbf6cb6a212b8baf2cb516b8) | [arke-main-47c7c23-plugins.patch](patches/arke-main-47c7c23-plugins.patch) | [source/upstream-main](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source/upstream-main) |

两个补丁均以表中对应上游提交为基线，应用后可复现对应源码。演示版由正式版基线构建。两个基线各通过 108 项相关回归测试，批量重命名插件另通过 4 项 Wasm 测试。

Arke 及本项目以 [AGPL-3.0](LICENSE) 发布。第三方许可见 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)。
