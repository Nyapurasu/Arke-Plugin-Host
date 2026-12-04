# Arke 插件 API v1 参考

**简体中文** · [English](API.md) · [项目首页](../README.md) · [使用说明](USAGE.md)

在 Windows 上用 `cargo build --locked -p arke-app --features plugins` 构建插件宿主。在「设置 → 插件」安装 ZIP、检查状态和管理插件。点击插件行的「设置」可打开使用 Arke 当前外观的独立设置窗口。安装后审阅权限，决定是否启用。宿主需要重启时，可选择立即重启，或在下次启动后加载。宿主依据已保存的审批检查每次请求，权限不足时返回 `permission_denied`。

包校验和插件执行在 UI 线程之外进行。原生和 WebAssembly 插件默认按需启动。用户可在「已安装插件」开启「后台运行」，让已审核的插件随 Arke 启动并保持运行。更新和回滚均需重新审核替换后的包。原生插件在 Windows AppContainer 中运行，Wasm 插件在解释器中运行。

Rust 类型位于 [arke-plugin-api](https://github.com/Nyapurasu/Arke-Plugin-Host/tree/source-v0.11.1-plugins.1/crates/plugin-api)，操作与权限的对应关系见 [request.rs](https://github.com/Nyapurasu/Arke-Plugin-Host/blob/source-v0.11.1-plugins.1/crates/plugin-api/src/request.rs)。

## 安装包

两个运行时共用 ZIP 格式。ZIP 根目录放置 `plugin.json` 和 `library` 指定的单个入口文件。使用 Store 或 Deflate 压缩，保持两个条目为普通文件。安装、切换版本或卸载后，Arke 会刷新列表。

Arke 把验证后的文件放到 `%LOCALAPPDATA%\Arke\plugins\<id>`。便携模式使用 `arke.exe` 同级的 `data\plugins\<id>`。插件 ID 使用小写 ASCII 字母、数字、点、连字符和下划线。入口使用单个文件名。Wasm 清单填写 `runtime: "wasm"`、`architecture: "wasm32"` 和 `.wasm` 入口。原生清单填写 `runtime: "native"`、对应的 Windows 架构、`api_version: 1` 和 `.exe` 入口。可把适用的运行库静态链接到可执行文件。

```json
{
  "id": "org.example.launcher",
  "name": "Launcher",
  "version": "0.1.0",
  "author": "Example",
  "architecture": "x86_64",
  "runtime": "native",
  "api_version": 1,
  "library": "launcher.exe",
  "permissions": ["selection", "search", "enable_index", "open_search_settings", "file_media"],
  "commands": [
    { "id": "toggle", "label": "Open launcher", "tray": true },
    { "id": "inspect", "label": "Inspect selection", "context_menu": true, "toolbar": true }
  ],
  "settings": [
    { "id": "preview", "label": "Show preview", "type": "toggle", "default": true },
    {
      "id": "position",
      "label": "Position",
      "type": "choice",
      "default": "center",
      "choices": [
        { "value": "center", "label": "Center" },
        { "value": "top", "label": "Top" }
      ]
    },
    { "id": "prefix", "label": "Query prefix", "type": "text", "default": "" },
    { "id": "limit", "label": "Result limit", "type": "integer", "default": 40, "min": 1, "max": 1024 },
    { "id": "excluded", "label": "Excluded paths", "type": "path_list" },
    { "id": "show", "label": "Show launcher", "type": "button", "command": "toggle" }
  ]
}
```

Arke 按插件 ID 和设置项 ID 保存配置，初始化时传给插件。设置项可带 `description`。从 Arke 的设置搜索中打开命中项时，宿主会定位到对应的独立设置窗口。安装、更新、回滚和卸载重置包的权限审批，配置值与插件 ID 关联。

### 设置布局与命令表单

插件名称、命令标题、选项名称与描述、选项值的标签、分组标题和按钮文字都可使用普通字符串，也可使用 `{"en":"Search results","zh-CN":"搜索结果"}` 这样的语言映射。映射需要含 `en`。Arke 依次查询当前语言、基础语言和英语。

- `settings_groups` 决定分组与顺序。组含 `id`、可选的 `title` 和设置项 ID 数组 `rows`。未列入分组的设置随后按声明顺序显示。
- `icon` 的可选值为 `bolt`、`clock`、`eye_off`、`file`、`folder`、`font`、`open`、`plus`、`power`、`preview`、`restore`、`search`、`settings`、`sort`、`theme`、`view_list`、`window`、`window_start`。默认使用 `settings`。
- `visible_when` 的所有条件满足时显示设置项，例如 `{"another_setting": true}`。隐藏设置项时保留其值。
- 文本和整数支持本地化的 `placeholder`。默认的文本提示使用字段标签，数字提示要求输入整数。
- 文本还支持至多 8 个 `insertions`，例如 `[{"label":"原文件名","text":"{name}"}]`。点击按钮会在光标处插入字面内容，或替换已选的文字。标签和内容各限单行 80 字符。
- 按钮可填写 `caption`。路径列表支持 `picker`（`any`、`file` 或 `folder`）和 `remove_label`。分组行也可用对象表示，含 `label`、可选的 `description` 和 `icon`，以及至多 3 项的 `actions`。动作可引用按钮或有单一选择器的路径列表。
- `integer` 接受有符号 32 位整数，包含 `min` 和 `max` 两端。默认值须在范围内。普通设置用 Enter 或「保存」应用。`path_list` 保存有序的 Windows 绝对路径数组，默认空数组。每项最多 4096 个 UTF-8 字节，最多 64 个不同路径。

清单可设置 `"command_form": {"command":"preview","title":"重命名规则","submit":"预览"}`，为右键或工具栏文件命令提供规则窗口。表单支持开关、选项、文本和整数，分组和显隐规则与设置一致。普通表单提交时校验并保存草稿，再使用捕获的选区发送带 `form_values` 的 `COMMAND`。取消会丢弃草稿。

批量重命名表单绑定声明了 `"file_operation":"rename","batch":true` 的命令。打开表单和通过校验的编辑会触发 `COMMAND`，载荷含 `form_values` 和 `rename_preview: {"window_id": …, "revision": …}`。此预览事件只提供预览范围。用 `rename_form_preview` 返回相同的窗口 ID 和版本号，以及与选区同序的 `rows`。每行提供建议 `name`，可标记 `issue` 为 `invalid`、`conflict` 或 `unchanged`。可用本地化的 `message` 解释预览不完整或无法提交的原因。Arke 在最终提交时重新校验权限和选区，使用最新的完整预览执行重命名。编辑草稿会使前一版预览失效。

### 更新和回滚

停用插件后，在其设置行使用「更新插件包」选择替换用的 ZIP。Arke 检查 ID、运行时、目标架构和 API 版本，验证暂存文件摘要后切换活动和上一版本。更新失败时活动版本仍可使用。「恢复上一版本」会选择此前验证过的内容。原生握手或新版首次初始化失败会触发自动回滚。恢复的包保持停用，重新审阅并启用后按提示重启即可注册命令。

### 权限

启用框列出清单声明且运行时支持的权限。审批绑定清单和入口的 SHA-256。包内容改变需重新审批。插件配置和审批保存在本地配置中，Arke 的设置导出排除它们。停用会拒绝新请求并释放插件视图。宿主在交付搜索和媒体结果前再次检查权限，并使旧授权下等待的 Wasm 事件失效。已完成的文件操作由宿主的文件操作历史处理。

| 清单权限 | 允许的操作 |
| --- | --- |
| `selection` | 注册文件命令，获取调用时的目录和选区路径 |
| `search` | 用 `search` 和 `cancel_search` 查询文件索引 |
| `enable_index` | 用 `index_enable` 持久开启全局索引 |
| `open_search_settings` | 打开 Arke 的搜索设置 |
| `file_media` | 原生插件请求文件图标和缩略图 |
| `workspace_state` | 读取或订阅当前窗口、标签页和文件夹。选区还需要 `selection` |
| `file_rename` | 重命名通过文件命令选定的文件 |
| `file_copy` | 将明确选定的文件复制到另一窗格 |
| `file_move` | 将明确选定的文件移动到另一窗格 |
| `file_read` | 读取通过转换命令选定的文件 |
| `file_export` | 在用户为转换任务选择的目录中创建文件 |
| `show_confirmation` | 在用户调用命令后显示确认框 |
| `prompt_text` | 在用户调用命令后显示单行文本输入框 |
| `show_notification` | 显示不抢焦点的短通知 |
| `plugin_views` | 打开和更新插件侧栏面板及工作区标签页 |
| `index_picker` | 打开使用 Arke 索引的文件或目录选择器 |
| `global_shortcut` | 为清单中的命令注册用户可修改的全局快捷键 |
| `search_popup` | 打开搜索弹窗并接收输入、选择及其他弹窗事件 |
| `application_catalog` | 列出已安装应用及其启动标识 |
| `open_target` | 在用户选择弹窗结果后打开或定位文件或应用 |
| `desktop_actions` | 在弹窗中提供受支持的 Windows 工具和系统操作 |

## 运行时和消息

### 原生子进程协议

用 `arke_plugin_api::process` 在标准输入和输出上传输帧。每帧以小端 `u32` 表示随后标签字节和载荷的总长度。宿主帧上限 1 MiB，子进程 JSON 请求上限 64 KiB。

| 方向 | 标签 | 载荷 |
| --- | ---: | --- |
| Arke → 插件 | 1 | HELLO，协议版本，小端 `u32` |
| 插件 → Arke | 1 | READY，返回相同版本 |
| Arke → 插件 | 2 | EVENT，小端 `u32` 事件编号和事件载荷 |
| 插件 → Arke | 2 | REQUEST，UTF-8 JSON 请求 |
| Arke → 插件 | 3 | REQUEST_STATUS，小端 `i32` 入队状态 |
| 插件 → Arke | 3 | DONE，小端 `i32` 事件处理状态 |

握手后 Arke 发出带 `request_id_base` 的 `INIT`。用该基数加唯一的正 32 位计数值生成请求 ID。每次处理一个事件。对每个 REQUEST 先读 REQUEST_STATUS，完成时发 DONE，成功状态为 0。结果在之后的事件中返回。标准输出专供协议。

握手和单个事件的限时各 5 秒。每事件最多 16 个请求。每个原生 Job 仅允许一个进程，提交内存上限 128 MiB，CPU 配额约 20%。宿主最多并行运行 4 个原生插件。按需进程空闲约 30 秒后收到 `SHUTDOWN`。停用插件或退出 Arke 会关闭对应 Job。请求和异步响应绑定发起它们的运行时会话。

### WebAssembly ABI

使用二进制 Wasm 模块，导出一个 32 位线性内存 `memory` 和以下函数。宿主分配内存，写入事件字节，调用事件函数，再释放内存。事件编号、JSON 和状态码与原生协议一致。

```text
arke_plugin_alloc_v1(len: i32) -> i32
arke_plugin_event_v1(event: i32, ptr: i32, len: i32) -> i32
arke_plugin_free_v1(ptr: i32, len: i32)
```

可选导入 `arke.request(ptr: i32, len: i32) -> i32` 接受相同的 UTF-8 JSON。`INIT`、`COMMAND` 和 `SETTINGS_CHANGED` 的回调各可发出至多 8 次请求，响应随后交付。确认框获准或文字输入提交后，其响应回调允许一次受当前授权和调用范围限制的后续请求。转换任务的响应回调也可在同一转换接口内发出一次后续请求。入口文件上限 1 MiB，实例线性内存上限 8 MiB。分配、事件处理和释放均计入 Wasm 燃料预算。

按需实例在约 30 秒无事件后退出，打开的弹窗和活动转换任务可延长其寿命。使用宿主设置或状态接口保存要保留的数据。

### 公共事件和请求队列

| 事件 | 载荷 |
| --- | --- |
| `INIT` | `id`、`settings`、`preferences`。原生另收 `request_id_base`，初始化成功返回 `OK` |
| `COMMAND` | 清单中的命令 `id`。文件命令带 `source`、`context`，按能力附带 `file_operation`、`file_transform` 或一次性 `ui_invocation` |
| `SETTINGS_CHANGED` | 变化的设置项 `id` 和新的 `value` |
| `RESPONSE` | 请求 `id`，以及 `result` 或 `error` |
| `SHUTDOWN` | JSON `null`。结束回调和任务，释放窗口和快捷键。初始化失败也可能收到 |
| `MEDIA_RESPONSE` | 二进制图像，布局见后文 |
| `WORKSPACE_CHANGED` | 结构与 `workspace_state` 一致的最新工作区快照 |
| `POPUP_EVENT` | 查询、分页、激活、菜单动作、索引状态变化或关闭弹窗 |

API v1 可增加操作名与事件类型。先用 `capabilities` 查询能力。较早的 v1 宿主可能对它返回 `INVALID`，该宿主提供原始的 `ui_dispatch`、`preferences`、`index_status`、`search` 和 `cancel_search`。

一个实例中的请求使用唯一无符号 ID。`OK` 表示请求已复制并入队，`INVALID` 表示请求无效或宿主不可用，`BUSY` 表示请求队列或响应容量不足。每个插件最多 8 个待处理请求，全局 64 个。已接收、等待最终响应的请求上限分别为 16 和 64。超过响应大小或队列字节预算时返回 `response_too_large` 或 `response_busy`。写入请求在重试前先查询操作回执。关闭会话会丢弃关联的未交付响应。

取消搜索、关闭预览或视图、解除工作区订阅拥有每插件 1 个和全局 8 个保留槽。宿主保持同一插件内部请求顺序。已排到插件队首的清理请求可与普通调度交替优先执行。连续搜索或同一视图的更新可设置 `replace_pending: true`，双方均标记时可用后一条替换等待中的前一条。旧请求仍以原 ID 收到 `superseded`，已开始的工作遵循各接口的取消规则。

### 操作速查

下表列出 `id` 和 `op` 之外的请求字段。对应用法和限制见后文。

| `op` | 字段 | 响应 |
| --- | --- | --- |
| `capabilities` | | `operations`、`granted_operations`、`request_options`。文件操作仍检查调用范围 |
| `ui_dispatch` | | `null`，可用作宿主确认 |
| `preferences` | | `dark`、`language`、`font`、`ui_scale`、`open_folders_in_arke` 和 `appearance` |
| `index_status` | | `status` 为 `disabled`、`building` 或 `ready` |
| `index_enable` | | `accepted: true`。在用户操作后请求持久启用索引 |
| `open_search_settings` | | `opened: true`，需要时新开工作区 |
| `search` | `query`、`limit`（1–1024）、可选 `similar`（默认 false）、`use_history`（默认 true） | 索引就绪时返回 `status`、`exact`、`similar`、`may_have_more`，否则返回当前状态 |
| `cancel_search` | `request_id` | `cancelled`，被取消的搜索停止交付响应 |
| `media` | `kind`（`icon` 或 `thumbnail`）、`target`、`size`（1–256 物理像素） | 成功交付 `MEDIA_RESPONSE`，失败交付 JSON `RESPONSE` |
| `workspace_state` | | 工作区快照 |
| `workspace_subscribe` | | 初始快照，后续变化通过 `WORKSPACE_CHANGED` 交付 |
| `workspace_unsubscribe` | | `unsubscribed`，表示此前是否有订阅 |
| `file_operation` | `invocation`、可选 `operation_id`，重命名用 `new_name` 或 `new_names` | `operation_id`、`status`、`undo_available`，批量命令另有 `items` |
| `file_operation_status` | `operation_id` | 当前阶段或已保存回执 |
| `file_transform_begin` | `invocation` 来自 `COMMAND.file_transform` | 用户选择输出目录后，返回 `session`、输入名称和大小 |
| `file_transform` | `session`、`action` 和对应字段 | 对选定文件分块读取，对单个暂存输出写入或提交 |
| `file_transform_close` | `session` | 关闭转换并丢弃未提交输出 |
| `show_confirmation` | `invocation`、`title`、`body`、可选 `confirm_label`、`danger` | 对话框关闭后返回 `confirmed` |
| `prompt_text` | `invocation`、`title`、`body`、可选 `confirm_label`、`initial_value`、`placeholder`、`max_length` | `text`，提交时为字符串，取消时为 `null` |
| `rename_form_preview` | `window_id`、`revision`、`rows`、可选 `message` | 当前打开表单接受预览时返回 `accepted: true` |
| `show_notification` | `message` | 放置通知后返回 `accepted: true` |
| `open_view` | `invocation`、`placement`（`sidebar` 或 `tab`）、`title`、`rows` | `window_id`、`view_id` |
| `update_view` | `window_id`、`view_id`、`title`、`rows` | `updated: true` |
| `close_view` | `window_id`、`view_id` | `closed: true` |
| `open_index_picker` | `invocation`、`limit`（1–40）、可选 `similar`、`excluded_files_setting`、`excluded_folders_setting` | `opened`，再次调用切换为关闭 |
| `open_popup` | `invocation`、`options`、可选 `toggle` | `opened`，打开时另有 `view_id` |
| `update_popup` | `view_id`、`revision`、`rows`、可选 `append`、`has_more`、`status` | `accepted`，替换或追加最多 64 行 |
| `close_popup` | `view_id` | `accepted` |
| `applications` | | `applications` 数组，每项含 `id`、`label` 和可为空的 `path` |
| `displays` | | `displays` 数组，每项含 `id`、`name`、`number`、`width`、`height` |
| `get_state` | | 插件自有 JSON 对象或 `null` |
| `set_state` | `state`，最多 48 KiB 的 JSON 对象，`null` 清除 | `saved` |

## 界面、搜索和工作区

### 外观

`INIT.preferences` 和 `preferences` 都提供外观快照。绘制插件自带窗口前可再查询一次，以获取初始化之后的变化。Arke 渲染的设置和视图自动跟随宿主外观。

| 字段 | 值 |
| --- | --- |
| `dark` | 已解析的亮色或暗色模式 |
| `appearance.theme` | `system`、`light` 或 `dark` |
| `appearance.material` | 用户选定的 `solid`、`mica`、`mica_alt` 或 `acrylic` |
| `appearance.effective_material` | 当前 Windows 和进程实际可用的材质，回退值为 `solid` |
| `appearance.accent` | 已解析的强调色，格式 `#rrggbb` |
| `appearance.density` | `compact`、`standard` 或 `comfortable` |

较早宿主缺少 `appearance` 时可使用实色背景和已有的 `dark` 值。

### 索引文件选择器

声明 `index_picker`，传入用户命令的 `ui_invocation`。只剩托盘时也可打开。Arke 渲染选择器、查询索引并处理选中的文件或目录，插件收到打开或关闭状态。文件和目录排除项可引用插件自己的 `path_list`，宿主把它们应用于有限的排序候选。

Enter 或点击打开。Shift+Enter 定位到所在目录。打开和定位遵循用户的文件夹打开偏好。选择器可在按需运行的原生进程退出后继续打开。停用插件会关闭选择器。索引未启用时，可选的 `open_search_settings` 权限提供打开搜索设置的按钮。

### 搜索弹窗与全局快捷键

声明 `search_popup`，传入用户命令的 `ui_invocation`。在 `options` 中定义标题、提示文字、位置、显示行数和外观。设置 `follow_material: false` 使用实色材质，设置 `selection_only: true` 将选择结果交给插件处理。

`POPUP_EVENT` 包含 `kind`、`view_id`、`revision`、`query` 及可选的行 ID `row`。初始行用版本 0，之后使用对应 `query` 事件的版本号。收到 `more` 后追加一页，收到 `index_changed` 后刷新索引结果，收到 `closed` 后丢弃弹窗状态。按需运行的原生进程在弹窗打开时保持运行。进程退出或权限撤销会关闭弹窗。

每一行使用在本次查询中唯一的 32 位无符号 ID，提供标签、详情、可选的文件元数据和带类型的目标。目标可以是回调、文件、目录中的应用或允许的 Windows 操作。菜单项使用插件定义的 ID。宿主在用户与可见行交互后检查授权，再打开目标。电源和退出会话操作使用宿主动作名称显示确认框。`file_media` 提供预览。字段见 [弹窗协议类型](https://github.com/Nyapurasu/Arke-Plugin-Host/blob/source-v0.11.1-plugins.1/crates/plugin-api/src/popup.rs)。

例如 `global_shortcut: {"command":"toggle","setting":"shortcut"}` 把用户可配置的全局快捷键绑定到清单命令。相应设置用 `type: "shortcut"`，默认值可为快捷键或表示停用的空字符串。可选的 `enabled_setting` 引用控制注册的开关。Arke 发送 `source: "hotkey"` 和 `ui_invocation`。`display` 设置提供当前显示器、主显示器和已连接的显示器。[启动台示例](https://github.com/Nyapurasu/Arke-Launcher-Plugin) 使用这些能力实现搜索、排序、历史与设置。

### 确认框

声明并获准 `show_confirmation`。用户调用工具栏、右键菜单、托盘或设置按钮上的命令时，Arke 在 `COMMAND` 中提供 `ui_invocation`。在 10 秒内把它作为 `invocation` 传入，单次使用，绑定到对应插件和工作区窗口。新命令会替换尚未使用的调用凭证。

```json
{
  "id": 12,
  "op": "show_confirmation",
  "invocation": 42,
  "title": "Apply changes?",
  "body": "Apply the selected naming rule to this item.",
  "confirm_label": "Apply"
}
```

对话框使用宿主主题和缩放，显示插件 ID。初始焦点在取消按钮。标题、正文和自定义确认标签分别最多 80、1024 和 32 个 Unicode 字符，仅正文可换行。默认确认按钮使用本地化名称，`danger` 使用危险操作样式。

确认返回 `{"confirmed":true}`，取消、Escape、点外部或关闭窗口返回 `{"confirmed":false}`。撤销授权会关闭对话框并丢弃等待中的应答。应答表示用户选择，文件操作仍须获得自己的授权。无可用窗口时返回 `window_unavailable`。有其他对话框时可能返回 `dialog_busy`。其他错误包括 `invalid_ui_invocation`、`invalid_confirmation` 和 `permission_denied`。

### 文本输入和通知

`prompt_text` 有独立权限，与确认框共用调用凭证、窗口和取消规则。每次命令可呈现一个对话框。文本编辑器默认选中初始值，支持标准编辑与输入法。默认长度上限为 256 个 Unicode 字符，可设为 1–1024。提示文字最多 80 个字符。可提交空字符串，正文的空白原样保留。插件只收到提交值或取消时的 `null`。无效的请求内容返回 `invalid_text_prompt`，用户输入不合法时保留弹窗以便更正。此接口适用于名称、标签和筛选词。

```json
{ "id": 13, "op": "prompt_text", "invocation": 42, "title": "Name the filter", "body": "Choose a label for this filter.", "initial_value": "Reports", "max_length": 40 }
```

`show_notification` 使用独立权限，无需对话框调用凭证。Arke 在最近使用的工作区显示至多 180 字符的纯文本消息，标明插件 ID，保留焦点，5 秒后关闭。用户也可手动关闭。每个工作区同时显示一条，单插件冷却 10 秒。对应错误为 `notification_busy`、`notification_rate_limited`、`invalid_notification`、`window_unavailable`。关闭窗口或撤销授权会移除通知。

### 侧栏面板与工作区标签页

获准 `plugin_views` 后，用命令的一次性 `ui_invocation` 调用 `open_view`。用返回的窗口 ID 和视图 ID 更新或关闭自己创建的视图。撤销授权会关闭它们。视图只在当前工作区会话中有效。

```json
{
  "id": 14,
  "op": "open_view",
  "invocation": 43,
  "placement": "sidebar",
  "title": "Inspector",
  "rows": [
    { "kind": "text", "text": "Report is ready." },
    { "kind": "button", "label": "Refresh", "command": "refresh" }
  ]
}
```

Arke 用当前主题渲染纯文本行和命令按钮。按钮指定清单命令，触发的 `COMMAND` 带 `source: "view"`、`window_id`、`view_id`。每个工作区最多 4 个插件面板和 4 个插件标签页。每个视图最多 40 行，标题最多 80 字符，文本行最多 600 字符，按钮标签最多 48 字符。用户可直接关闭。

打开错误包括 `invalid_ui_invocation`、`window_unavailable`、`dialog_busy`、`view_limit`、`invalid_plugin_view` 和 `unknown_view_command`。在有效窗口中尝试更新或关闭未知视图会返回 `view_not_found`。

### 文件右键菜单与工具栏

在清单中声明 `context_menu: true` 或 `toolbar: true`，并申请 `selection`。Arke 在「插件」菜单下按插件显示命令。每个清单最多 32 条文件命令，每个菜单最多 128 条。

用户选择命令时，插件收到 `COMMAND`。其 `source` 为 `context_menu` 或 `toolbar`，`context` 含：

- `window_id` 为本次 Arke 会话中窗口的不透明 ID
- `directory` 为当前目录，搜索结果使用 `null`
- `selection` 为有序数组，每项含字符串 `path` 和布尔型 `directory`，空白处菜单使用空数组

宿主在打开菜单时捕获快照，在用户调用时复查启用状态。适用于 Windows 绝对路径，包括 UNC。虚拟位置、无法无损编码为 JSON 的路径、超过 256 项或合计超过 256 KiB UTF-8 的路径不会提供此入口。事件只包含路径和类型。

### 工作区状态与订阅

经 `workspace_state` 授权可读最近使用的工作区窗口、活动标签页和窗格。请求和事件使用相同结构：

```json
{
  "workspace": {
    "window_id": 31,
    "active_tab": 0,
    "tab_count": 2,
    "active_pane": 1,
    "location": { "kind": "folder", "path": "C:\\Work" },
    "selection": ["C:\\Work\\notes.txt"],
    "selection_truncated": false
  }
}
```

索引从 0 开始。无符合条件的工作区时，`workspace` 为 `null`。位置类型有 `folder`、`search`、`remote`、`home`、`recycle_bin`、`other`。无可公开的 Windows 路径时，包括远程 URL 和全盘搜索，`path` 为 `null`。宿主排除窗口句柄和搜索词。选区还需要 `selection`，剔除不支持的路径，最多 256 条且 UTF-8 合计不超过 64 KiB。

每个插件可保留一个订阅。宿主合并 50 毫秒内的变化，按实际变化交付最新快照。Wasm 交付走限额事件队列。可用 `workspace_state` 按需读取。停用插件或撤销工作区权限会解除订阅。选区权限变化反映在后续快照中。

## 文件操作和转换

### 宿主管理的复制、移动和重命名

清单声明 `file_operation: "rename"`、`"copy"` 或 `"move"`，申请 `selection` 加对应的 `file_rename`、`file_copy` 或 `file_move`。宿主为菜单项显示操作类型。Arke 以验证过的普通用户进程令牌运行时才提供接口。

```json
{
  "permissions": ["selection", "file_rename"],
  "commands": [
    { "id": "normalize", "label": "Normalize filename", "toolbar": true, "file_operation": "rename" }
  ]
}
```

对当前盘符目录中直接选定的单个普通文件执行命令时，Arke 在 `COMMAND.file_operation` 发送 `invocation`、`operation_id`、`kind` 和 `destination`。重命名接受一个 Windows 文件名，目的地为 `null`。复制和移动以另一窗格打开的盘符目录为目标。在 10 秒内调用 `file_operation`。凭证仅授权一次写入，新命令会替换同一插件的旧凭证。受理后用操作 ID 重查状态，包括重启后。宿主再次验证授权、文件和目的地。

```json
{ "id": 1, "op": "file_operation", "invocation": 42, "new_name": "notes.txt" }
```

复制和移动省略 `new_name`。常见错误为 `invalid_file_invocation`、`permission_denied`、`file_context_changed`、`invalid_file_operation`。

在清单声明 `batch: true` 可接受同一盘符目录下的 1–32 个普通文件，事件包含 `file_operation.batch: true`。批量重命名传入与 `context.selection` 同序的 `new_names`，每项为一个新的文件名。宿主拒绝重复目标和占用同批其他源文件名的目标。批量复制和移动使用整个捕获选区，并共用另一窗格作为目标。

```json
{ "id": 2, "op": "file_operation", "invocation": 51, "new_names": ["January.txt", "February.txt"] }
```

批量回复的 `items` 按选区排序，每项含 `source`、`status`、`destination`。Windows 报告实际目标路径时将原样返回，包括冲突处理改名后的路径，未知用 `null`。条目状态为 `done`、`failed`、`skipped`、`cancelled`、启动前取消的 `not_processed` 或引擎缺少最终报告的 `not_reported`。回复还包含整体状态与撤销可用性。

文件引擎负责进度、冲突对话框、扩展名警告和可用的撤销。整体状态为 `done`、`cancelled`、`failed` 或 `no_recorded_change`。跳过冲突可返回最后一种。宿主在执行前记录写入意图，在完成通知前保存结果。回执绑定获准的包和文件操作权限。单插件同时最多 1 个活动写入，宿主同时最多 2 个。

状态查询可能返回 `awaiting_commit`、`committing`、`published` 或 `needs_reconciliation`。暂存复制在发布附近中断时，宿主用已记录的文件 ID 核对临时和目标路径。能确认每个目标均已发布时返回 `published`。待核查的写入保留且需手动处理。日志最多保留 512 张回执，已验证的记录可清理。「设置 → 插件」里的待核查文件操作可定位并标为 `reviewed`，此标记只记录核查结果。写入任务在执行时持有独占回执。无法建立日志状态时返回 `file_journal_unavailable` 或 `journal_unavailable`。

普通本地文件复制到空闲目标时，宿主先暂存、刷新，再通过同卷重命名发布。若发布时目标被其他操作占用，保留占用者的文件。「保留两者」选择的空闲名称也走该流程。替换与移动仍由 Arke 文件引擎处理，保留项目结果和撤销支持。

### 文件转换

原生和 Wasm 插件可分块读取选定文件，自行转换，并由 Arke 写入新文件与回执。示例为读 PNG 然后导出 WebP。

```json
{
  "permissions": ["selection", "file_read", "file_export"],
  "commands": [
    { "id": "convert", "label": "Convert to WebP", "context_menu": true,
      "file_operation": "transform", "batch": true }
  ]
}
```

在 10 秒内使用一次性 `file_transform.invocation`。Arke 提供文件夹选择并重新核对选区。返回 `session`，`sources` 按捕获顺序列出已固定的文件 `name` 和字节 `size`。用从 0 开始的索引表示源文件。输出目录固定到本次会话。取消文件夹选择返回 `status: "cancelled"`。

```json
{ "id": 1, "op": "file_transform_begin", "invocation": 42 }
```

每次发出一条请求，等待回复。以下动作统一用 `op: "file_transform"`、当前 `session` 和请求 `id`。

| `action` | 其他字段 | 结果 |
| --- | --- | --- |
| `read` | `source`、`offset`、`length`（字节） | `hex`、下一 `offset`、`eof` |
| `output` | `source`、`name`（单个文件名） | 暂存输出的 `operation_id`。填写与输出最相关的已选源文件 |
| `write` | `operation_id`、`offset`、`hex` | 下一 `offset`，写入必须追加在当前偏移 |
| `commit` | `operation_id`、预期的最终字节 `size` | `operation_id`、`status`，结果确定时还有 `destination`、`size` |
| `discard` | `operation_id` | 释放暂存输出和占用空间 |

发布前核对长度，刷新暂存文件并记录文件标识，最后在所选卷原子发布。成功返回 `done`。目标被占用时返回 `destination_exists`，原有文件保留，可另选文件名。丢失应答时用 `file_operation_status` 查询 `operation_id`。同一会话可发布多个文件，各有独立回执。

初始限额为 32 个本地普通源文件、同时 1 个暂存输出、总计 32 个输出。会话读写各累计 64 MiB。每个数据块解码后最多 24 KiB（SDK 的 `MAX_TRANSFORM_CHUNK`）。Wasm 可用更小分块控制燃料。写入与转换共用单插件 1 个、全局 2 个并发限额。发送命令间隔超过 30 秒、工作时间达到 10 分钟、关闭所属窗口或撤销授权会终止会话，丢弃暂存输出并保留已发布文件。原生和 Wasm 的各自限额同时适用。

## 搜索与媒体结果

### 索引搜索

命中项含 `path`、`directory`、按字节计的 `size` 和 `modified_unix_seconds`（未知时为 `null`）。查询替换同插件此前等待的搜索。复用 Arke 当前本地和已配置的网络索引，以及文件管理器的匹配规则。未运行模糊匹配时 `similar` 为 `null`。用较大 `limit` 重新查询以获取更多候选。响应序列化后限 256 KiB，达到上限会设置 `may_have_more`。搜索限时 2 秒。

### 图标、缩略图和预览范围

媒体目标可用绝对文件路径 `{"kind":"path","path":"C:\\Work\\cover.png"}` 或 Shell 项 `{"kind":"shell","name":"shell:RecycleBinFolder"}`。Shell 项可取图标。路径支持相应图像、PDF 和视频的缩略图。路径请求遵守网络缩略图设置并跳过纯云占位项。图标最长边上限 64 像素。缩略图复用现有缓存尺寸档，小于档位的请求可能收到更大的图。

媒体请求和嵌入式预览读取限时 3 秒。自动预览限制一次性全文件读取至 64 MiB。文本、可定位的视频和音频有专用读取器。排队中的搜索、媒体和非空预览选区超过 250 毫秒时返回 `deadline_exceeded`。需要解码器的视频和 PDF 缩略图使用单独限额的辅助进程。

`MEDIA_RESPONSE` 开头为 16 字节小端头部，包含请求 ID（`u64`）、宽（`u32`）、高（`u32`）。余下像素为紧密排列的 BGRA8、直通 Alpha，首行在前。用 `MediaResponse::decode` 解析。位图只在本次回调期间有效。

Arke 复用已解码缓存和支持文件的压缩缩略图缓存。按可见行需要请求媒体。每插件最多 3 条在途请求，全局最多 4 条。超出时返回 `media_busy`，有结果后可重试。其他错误为 `invalid_media`、`media_unavailable`、`media_policy`、`media_placeholder` 和 `media_unsupported`。

原生插件可主动请求图标和缩略图。搜索弹窗可显示宿主只读文件预览，继续遵守网络缩略图设置并跳过云占位项。外部程序打开和定位文件见 [Integration API](https://github.com/Nyapurasu/Arke-Plugin-Host/blob/source-v0.11.1-plugins.1/docs/integration.md)。

## 宿主验收与移植

分别构建默认配置和 `plugins` 配置。用测试配置关闭插件加载，检查启动时的插件目录访问。安装并批准匹配架构的原生包，关闭最后的窗口，验证托盘调用。修改插件设置后检查事件和重启后的持久性。验证原生握手、请求应答、空闲退出、崩溃和超时。性能对照使用同一上游提交和相同构建配置，分别记录空宿主及加载插件后的托盘 CPU、私有工作集和线程数。

以下边界测试从完整宿主源码的工作区根目录运行，需要 x64 Visual Studio Developer PowerShell 和普通 Windows 用户会话。

```powershell
New-Item -ItemType Directory -Force target | Out-Null
cl /nologo /O2 /MT crates\app\tests\fixtures\native_plugin.c /Fotarget\native-plugin.obj /Fetarget\native-plugin.exe /link advapi32.lib ws2_32.lib
$env:ARKE_PLUGIN_SANDBOX_FIXTURE = (Resolve-Path target\native-plugin.exe).Path
$env:ARKE_PLUGIN_OUTSIDE = "parent-environment-probe"
cargo nextest run -p arke-app --features plugins --run-ignored ignored-only -E "test(native_process_isolated_handshake_idle_crash_and_timeout)"
```

移植时复用 `arke_plugin_api::request` 的信封、权限元数据与错误类型。资源预算位于 `plugins/limits.rs`。将新版本的文件操作回调接到 `plugins/file_operations` 的日志与暂存适配器，版本缓存位于 `plugins/package/runtime_image.rs`。Windows 句柄固定、会话 ACL、Job 和单文件发布位于 `crates/platform/src/windows/plugins`。接入层还需对齐上游的 Explorer 对话框、搜索、预览、设置和托盘入口。

调度器在空闲时等待，有请求时每轮处理最多 8 条或在累计处理达 2 毫秒后让出主线程，预算在请求之间检查。宿主给关闭和取消留出队列容量。Wasm 线性内存为每实例 8 MiB、共享预留 32 MiB。两个方向的队列字节预算各为每插件 4 MiB、共享 16 MiB。原生进程和独立缩略图辅助进程共享 40% CPU Job 配额，各子 Job 为父级配额的一半。每插件同时最多一个独立缩略图辅助进程，全局最多两个，每个辅助进程提交内存最多 128 MiB。

排队超时会移除请求，读取超时或窗口关闭会丢弃晚到结果，同步读取仍占用容量直至退出。失去响应的缩略图辅助进程由独立 Job 终止，原生回调超时会结束对应插件会话。参与提交的写入由宿主按其实际结果核查。暂存复制连续 30 秒无进展时请求协作取消。替换和跨卷移动的进一步提交恢复、性能验收和后续工作详见 [英文开发计划](API.md#development-plan)。

## 开发计划与实现边界

1. 文件命令可出现在右键菜单和工具栏。工作区读取器及可选事件覆盖活动窗口、标签、位置和获准的选区。插件确有需要时，再增加主题、语言、缩放和索引状态事件。
2. 重命名、复制和移动支持普通文件，并分别保存授权；调用需由用户明确发起，批量结果为可选能力。插件需要访问更广泛的目标位置时，再定义相应授权。
3. 插件可使用搜索弹窗和快捷键录制。独立发布的启动台负责自己的结果、排序和设置。对大型索引评估游标分页和候选端过滤。
4. 声明式侧栏和标签页支持文本及命令按钮。应结合实际第三方插件设计其他控件和预览提供器。当插件确需枚举和读取现有文件系统无法表示的数据时，再考虑虚拟目录提供器。
5. 插件包更新与分发渠道分开规划。检查包与宿主兼容性，等插件停止后暂存并替换，保留一个版本以便回滚。暂不整合商店。

每项功能分开迭代，优先复用宿主服务和带版本的接口。分别测试启用与关闭插件功能的构建，并确认宿主会拒绝不支持的清单版本。

### 调度与原生进程隔离

- 共享请求调度器空闲时等待工作。请求突发期间，每轮最多处理 8 个请求，或累计处理器时间达到 2 毫秒时让出，两者以先到者为准；预算在请求之间检查。
- 取消和关闭请求跨插件保留队列容量并享有优先级。搜索和视图更新可选择替换尚未处理的旧请求。
- 原生运行时在需要时启动，并受 Windows AppContainer 监督。插件可单独选择保持进程常驻。包校验、请求授权和声明式界面由 Arke 管理。
- 通过宿主接口在插件间共享快捷键、弹窗绘制和文件预览。使用发布构建测量冷启动、仅托盘运行时的资源占用和响应速度。

### 资源预算与待验证项

计入插件自身工作，以及宿主代插件执行的工作。开始请求前先占用配额；只有工作线程实际停止且临时资源已回收后，才释放配额。前台命令与后台工作使用不同配额，并为关闭、取消和退出保留容量。

| 资源 | 初始默认值（需验证） |
| --- | --- |
| 原生插件 | 每个会话一个进程，最多同时运行 4 个插件，每个插件提交内存上限 128 MiB。原生插件和隔离缩略图辅助进程共用 Windows Job 的可用 CPU 40% 配额，每个子 Job 的上限为父配额的一半。 |
| Wasm 插件 | 每个实例线性内存上限 8 MiB，共享准入预算 32 MiB；按每个实例最大值预留。解释器和模块本身的额外开销仍需单独测量。 |
| 请求与应答 | 每插件最多排队 8 个请求，全局 64 个，并为清理保留容量。每个插件、每个消息方向的排队载荷上限为 4 MiB，全局上限为 16 MiB。搜索应答在线程池中序列化，大小上限为 256 KiB。 |
| 宿主文件和媒体任务 | 每插件最多运行一个隔离缩略图辅助进程和一个文件写入任务；两类任务全局各最多两个。每个隔离辅助进程提交内存上限 128 MiB。增量读取、临时空间的共享字节预算和传输限速仍待确定。 |

在发布构建及 Arke 支持的 Windows 启动环境下验证这些默认值。嵌套 Job 的 CPU 速率相对于父 Job 计算。Arke UI 进程不加入插件或辅助进程的 Job。

### 超时和取消约定

请求会通过现有路由关联到发起请求的插件会话和视图。搜索和媒体任务使用入队时间计算截止时间。宿主打开的提示框、选择器、弹窗和正在进行的文件任务持有范围限定的租约，在任务完成前暂停空闲超时。选区或窗口变化时取消内嵌预览。原生回调有独立的 5 秒截止时间。暂存复制连续 30 秒没有进展时会请求协作取消；通过 Windows Shell 引擎传输时是否延长该截止时间仍待确定。

- 请求仍在队列中时超时，则在执行前移除。
- 读取超时或窗口关闭后，丢弃已取消读取的迟到结果。同步工作线程在实际退出前一直占用配额。
- 视频或 PDF 缩略图辅助进程无响应时，通过其专属 Job 终止。每个辅助进程一次只处理一个请求。进一步隔离解码器以及统一的协作取消宽限期仍待实现。
- 原生协议回调无响应时，只结束对应插件会话；作废该会话待处理的事件和界面调用，并依据具体操作的取消规则处理宿主请求。
- 写入进入提交阶段后由宿主核对实际结果。即使截止时间已到、调用方不再等待应答，宿主仍会记录真实提交结果。

### 其他文件提交工作

将暂存和文件身份恢复机制扩展到替换及跨卷移动。替换时，在发布文件前将冲突决定绑定到已验证的目标文件。跨卷移动时，先确认目标端提交完成，再删除源文件；如果删除源文件失败，记录部分完成结果。为每个提交阶段设计并测试中断恢复。

### 已验证的原生映像缓存

获准包版本首次启动时，根据清单和可执行文件摘要生成已验证的执行映像。后续启动直接运行缓存映像。启动前检查已安装包和受保护的缓存文件。校验与暂存使用有上限的摘要锁；只有目录注册、淘汰和发布操作才持有全局目录锁。缓存命中时的启动无需获取全局锁。

每次启动使用独立的 AppContainer、内部 Job 和工作目录。宿主仅在该次启动期间向沙箱授予映像读取和执行权限，并在进程退出时撤销。运行中的映像由句柄固定；闲置映像按最近最少使用策略淘汰，缓存上限为 1 GiB 或 128 项。缓存项无效时，从已获准的安装包重新生成。

### 移植宿主接口

请求和响应信封、操作名、权限元数据及错误代码使用 `arke_plugin_api::request` 中的类型。宿主调度和能力发现也复用这些类型。Windows CI 分别检查默认工作区构建和可选插件宿主构建。Explorer 文件传输回调把常规文件引擎接入插件模块中的操作日志。

移植时复用 `plugins/limits.rs` 的准入及截止时间策略、`plugins/file_operations` 的收据与暂存适配器，以及 `plugins/package/runtime_image.rs` 的版本映像缓存。Windows 句柄固定、会话 ACL、Job 和单文件发布逻辑放在 `crates/platform/src/windows/plugins`。`plugins/file_operations/transform` 下的转换会话负责作用域、配额和收据；平台适配器负责输入句柄和暂存发布。移植到其他 Arke 版本时，将宿主接入该版本的 Explorer 提示框与工作线程钩子、搜索和预览服务、设置页面及托盘入口。基础应用应可在关闭插件功能时构建。

验收需要覆盖每个阶段的截止时间、某个辅助进程故障时其他插件仍可工作、文件提交前后的中断，以及同一获准包再次启动时无需重新复制可执行文件。还要测试更新、回滚和取消启动后的重复使用，并在同一台机器上使用发布构建测量冷启动和空闲资源占用。

## 安全边界

- Wasm 在 Arke 进程内的解释器中使用独立线性内存，只访问显式链接的宿主服务。解释器、宿主解析器和宿主操作属于可信代码。
- 原生子进程使用无附加能力的 Windows AppContainer。宿主验证私有执行映像，传入最小环境和指定的标准 I/O 句柄，在恢复执行前应用随关闭终止的 Job。Windows 管理系统资源，Arke 按包审批管理宿主服务。
- 安装与加载拒绝相关的重解析点。原生启动需要已验证的非提升权限宿主，隔离准备失败时拒绝启动。
- 审批以清单和入口的 SHA-256 标识精确包内容，分发方负责出版者验证。
- 文件命令只在明确调用时发送有界选区。持续关注需单独授权并订阅。写入绑定到已选文件、目标窗格和操作专属授权。
- 已验证原生映像按清单和入口摘要复用。每次启动有独立 AppContainer、内部 Job 和工作目录，退出时撤销临时读和执行授权。活跃映像保持锁定，最近最少使用的空闲映像在 1 GiB 或 128 项上限内淘汰。

## 示例源码

- [Arke 启动台](https://github.com/Nyapurasu/Arke-Launcher-Plugin) 覆盖原生帧、全局快捷键、索引和搜索弹窗。
- [批量重命名](https://github.com/Nyapurasu/Arke-Batch-Rename) 覆盖 Wasm、文件选区、宿主表单、预览版本和批量提交。
