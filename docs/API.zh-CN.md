# API v1 开发导览

完整的字段、权限矩阵、消息编号、调用示例、响应格式与资源约束见 [API v1 参考](API.md)。Rust 类型位于 [arke-plugin-api](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1/crates/plugin-api)，JSON 操作和权限对应关系见 [request.rs](https://github.com/Nyapurasu/Arke-Plugin-Host/blob/source-v0.11.1-plugins.1/crates/plugin-api/src/request.rs)。

## 入口和请求流程

1. 选择运行时并创建 `plugin.json`。填写 ID、版本、入口文件、架构、`api_version: 1`、命令、设置和所需权限
2. 原生插件用标准输入和输出收发二进制帧。完成 `HELLO/READY` 握手后处理 `INIT`、`COMMAND`、`SETTINGS_CHANGED`、`RESPONSE` 和其他事件。使用 `arke_plugin_api::process` 编解码，标准输出用于协议
3. Wasm 插件按 [Wasm ABI](API.md#webassembly-abi) 导出内存、分配入口和事件处理入口，经宿主导入函数提交请求
4. 调用 `capabilities` 了解当前运行时和授权支持的操作，为请求分配会话内唯一 ID。请求入队状态和异步 `RESPONSE` 分开处理
5. 把清单和入口模块打成一个 ZIP，在宿主中按普通用户流程安装、启用并执行命令

## 接口按用途查阅

| 用途 | 接口或清单入口 |
| --- | --- |
| 命令和触发入口 | `commands`、托盘、文件右键、工具栏和全局快捷键 |
| 配置和宿主外观 | `preferences`、`get_state`、`set_state`、独立插件设置窗口、分组、可见条件和输入插入项 |
| 搜索和索引 | `index_status`、`index_enable`、`open_search_settings`、`search`、`cancel_search`、`open_index_picker` |
| 工作区状态 | `workspace_state`、`workspace_subscribe`、`workspace_unsubscribe` |
| 搜索弹窗和 Windows 目标 | `open_popup`、`update_popup`、`close_popup`、`displays`、`applications`，以及由用户选择触发的打开和系统动作 |
| 对话框、通知和视图 | `show_confirmation`、`prompt_text`、`show_notification`、`open_view`、`update_view`、`close_view` |
| 文件操作 | `file_operation`、`file_operation_status`、`rename_form_preview` |
| 文件转换 | `file_transform_begin`、`file_transform`、`file_transform_close` |
| 图标和缩略图 | 原生插件的 `media` 请求，搜索弹窗内的宿主预览见完整参考 |

## 权限和生命周期

权限由清单声明，用户在启用时一次审阅，宿主对每项请求再检查当前审批。文件操作和交互界面可以要求本次用户命令提供的 `invocation`。批量文件写入按选区、目标目录和操作 ID 约束，插件应处理取消、过期和部分结果。可用操作以 `capabilities` 返回值为准。

原生进程运行在 Windows AppContainer 中，宿主管控会话、资源限额和退出。Wasm 在解释器中执行，受内存、燃料和请求大小限制。两个运行时均支持按需启动。宿主渲染的 UI 会跟随 Arke 主题、材质和缩放。

## 示例

- [启动台](https://github.com/Nyapurasu/Arke-Launcher-Plugin) 演示原生帧协议、全局快捷键、索引、应用目录、搜索弹窗和预览
- [批量重命名](https://github.com/Nyapurasu/Arke-Batch-Rename) 演示 Wasm ABI、文件选区、宿主规则表单、预览版本和批量提交
