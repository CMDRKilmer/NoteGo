# NoteGo — 本地优先的 Markdown 知识库 Spec (v2)

> 状态：**v2 已确认（2026-12-31）**，推倒重来，取代 `archive/v1/`
> 已确认的取舍：v1.0 不做 Live Preview / 冲突自动合并 / 本地磁盘加密；插件不能直接操作主界面 DOM 或注入编辑器扩展；移动端 Vault 放在应用自己的存储空间，主要靠 S3 同步导入；R19 的性能指标和参考硬件按本文执行。
> 需求编号 `R<n>.<m>` 是 tasks.md 与 checklist.md 的唯一追溯键，修改需求时三份文档同步更新。

## Why
打造一个跨平台（桌面 + 移动）、本地优先、基于纯 Markdown 文件的笔记软件：具备 Obsidian 的核心生产力特性（双向链接、反向链接、知识图谱、插件），通过用户自有的 S3 兼容对象存储实现多端同步（可选端到端加密），让知识资产完全自主可控、不被任何服务商锁定。

## 目标与非目标

### v1.0 目标
- 桌面：Windows 10+ / macOS 12+ / Linux (x64)；移动：iOS 15+ / Android 8.0 (API 26)+
- 纯 `.md` 文件即数据，脱离 NoteGo 也能被任何编辑器使用
- 双向链接、标签、属性、全文搜索（含中文）、知识图谱
- S3 兼容同步（三方对比 + 冲突副本），可选端到端加密
- iframe 沙箱插件系统（桌面与移动通用）

### 非目标（v1.0 明确不做）
| 项目 | 说明 |
|---|---|
| 实时多人协作 | 无 CRDT / OT |
| Live Preview（所见即所得行内渲染） | v1.0 提供“源码 / 阅读 / 分屏”，Live Preview 留 v1.1 |
| 冲突自动三方合并 | v1.0 只生成冲突副本，v1.1 再做基于 base 的文本合并 |
| 本地磁盘加密 | 交给操作系统（BitLocker / FileVault / 设备加密），E2EE 只作用于同步数据 |
| Web 版、发布服务、Canvas 白板、社区主题市场 | 后续版本 |

## What Changes
- 新建 Tauri 2.x 应用（桌面 + iOS + Android），**现有 `src/`、`src-tauri/` 原型代码整体废弃**（归档到 git 分支 `prototype-v0`）
- 新建平台无关的 Rust 核心库 `crates/notego-core`（Vault / 解析 / 索引 / 链接解析 / 同步 / 加密），不依赖 Tauri
- 前端 React + TypeScript，IPC 类型由 Rust 自动生成（`tauri-specta`）

## Impact
- Affected specs：取代 v1 spec（见 `archive/v1/`）
- Affected code：仓库全部重建
  - `crates/notego-core/`：核心逻辑 + 单元测试 / 基准测试
  - `src-tauri/`：应用外壳（命令、事件、平台适配）
  - `src/`：前端
  - `plugins-sdk/`：插件 SDK 与示例插件
  - `docs/`：用户 / 开发者文档（VitePress）

---

## 术语
| 术语 | 定义 |
|---|---|
| Vault | 用户选择的一个笔记库目录，是数据的唯一真相 |
| Note | Vault 内的 `.md` 文件 |
| Attachment | Vault 内的非 `.md` 文件（图片、PDF 等） |
| 索引 (Index) | 根据 Vault 内容推导出来的 SQLite 缓存，随时可以删掉重建 |
| Base 快照 | 每个文件上次同步成功时的本地 hash 与远端 ETag，用来做三方对比 |
| 设备 (Device) | 一个安装实例，拥有唯一的 `device_id` 和用户可读的设备名 |

## 架构

```
┌───────────────────────── 前端 (React + TS + Vite) ─────────────────────────┐
│ Editor(CodeMirror 6)  Reader(unified/remark/rehype)  Graph(Sigma.js+graphology)│
│ FileTree / Tags / Properties   Search / QuickSwitcher / CommandPalette       │
│ Settings   PluginHost(iframe 沙箱 + postMessage RPC)   CommandRegistry        │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │ Tauri IPC：tauri-specta 生成的类型化 commands / events
┌──────────────────────────────▼──────────────────────────────────────────────┐
│ src-tauri（应用外壳）                                                        │
│  commands / events / notego-plugin:// 协议处理                               │
│  平台适配：Watcher(桌面 notify) | ResumeScan(移动) | SecretStore | Dialog    │
└──────────────────────────────┬──────────────────────────────────────────────┘
┌──────────────────────────────▼──────────────────────────────────────────────┐
│ crates/notego-core（无 Tauri 依赖，可单测 / 基准测试）                        │
│  vault(VaultWriter)  parser  resolver  index(SQLite+FTS5)  search            │
│  sync(planner 纯函数 + executor + RemoteStore trait)  crypto  config         │
└─────────────────────────────────────────────────────────────────────────────┘
存储：<Vault>/（用户数据，同步）   <AppData>/vaults/<vault-id>/（index.db、sync.db、logs，不同步）
```

### 架构原则
1. **文件即真相**：索引、同步状态都是缓存；删掉 `<AppData>` 不会丢任何笔记。
2. **核心与平台解耦**：所有业务逻辑放在 `notego-core`，`src-tauri` 只负责适配。
3. **IPC 契约只有一个来源**：Rust 类型 → 自动生成 TS 绑定，禁止手写重复的类型定义。
4. **写操作只有一个入口**：所有文件写入都经过 `VaultWriter`（原子写 → 登记自写抑制 → 增量更新索引 → 发事件）。
5. **纯函数决策**：同步计划、链接解析、重命名改写都是纯函数，靠表驱动测试覆盖。

### 技术选型（已定）
| 领域 | 选型 | 放弃的方案及原因 |
|---|---|---|
| 应用框架 | Tauri 2.x | Electron：包体积大、移动端没有 |
| 编辑器 | CodeMirror 6 | Monaco：移动端不可用、太重 |
| 阅读渲染 | unified（remark-gfm / remark-math / 自定义 wikilink、callout 插件）+ rehype-sanitize + rehype-katex + 代码高亮（lowlight，按需加载语言）+ Mermaid（懒加载） | — |
| 图谱 | Sigma.js（WebGL）+ graphology + ForceAtlas2（Web Worker） | Cytoscape：万级节点性能不足 |
| 解析 | pulldown-cmark（offset 迭代器，用来跳过代码块 / 行内代码）+ 自定义 wikilink / tag 扫描 + serde_yaml | 纯正则：代码块误判 |
| 索引 | rusqlite (bundled) + FTS5 `trigram` 分词器 | 默认 unicode61：中文无法分词 |
| S3 | `aws-sdk-s3`（rustls、path-style 可配），外面包一层 `RemoteStore` trait | rusoto：已停止维护 |
| 加密 | `aes-gcm` + `argon2` + `hkdf` + `hmac`/`sha2` | — |
| 凭据 | `SecretStore` 抽象：桌面 `keyring`（Windows Credential Manager / macOS Keychain / Secret Service），iOS Keychain，Android Keystore | — |
| 前端状态 | zustand | — |
| IPC 类型 | tauri-specta | 手写：容易与 Rust 端不一致 |
| 测试 | cargo test + proptest、criterion、vitest、WebdriverIO + tauri-driver（桌面 E2E）、MinIO（同步集成测试） | — |

---

## 数据与存储

### 目录布局
```
<Vault>/
├─ **/*.md, 附件...
└─ .notego/
   ├─ vault.json        # { "id": "<uuid>", "format": 1 }        同步
   ├─ config.json       # 共享设置（附件目录、链接格式等）         同步
   ├─ appearance.css    # 用户自定义 CSS                          同步
   ├─ plugins.json      # 已启用插件 [{id, version}]              同步
   ├─ plugins/<id>/     # 插件代码                                不同步（各设备按 plugins.json 自己安装）
   └─ workspace.json    # 本设备布局 / 打开的标签页               不同步

<AppData>/
├─ vaults.json          # 本机已知的 Vault：id → 路径、最近打开时间
├─ device.json          # device_id、设备名
└─ vaults/<vault-id>/
   ├─ index.db          # 索引（可重建）
   ├─ sync.db           # Base 快照 + 待同步队列
   └─ logs/
```

### 索引表结构（index.db）
| 表 | 字段 |
|---|---|
| `meta` | key, value（含 `schema_version`、`parser_version`） |
| `notes` | id INTEGER PK, path UNIQUE, title, mtime, size, hash, frontmatter_json |
| `aliases` | note_id, alias |
| `tags` | note_id, tag（小写规范化，保留原始写法 display） |
| `headings` | note_id, level, text, line |
| `links` | src_id, raw, target_text, anchor, display, is_embed, resolved_id NULL, line, col |
| `attachments` | id, path, mtime, size, hash |
| `notes_fts` | FTS5(title, body, tags, tokenize='trigram') |

- `schema_version` 或 `parser_version` 不匹配 → 自动全量重建。
- `links.resolved_id` 为 NULL 表示未解析链接；新建 / 重命名笔记时只重新解析受影响的那些链接。

---

## ADDED Requirements

### Requirement: R1 应用骨架与平台支持
系统 SHALL 用同一套代码在 Windows / macOS / Linux / iOS / Android 上构建运行。

#### Scenario: R1.1 首次启动
- **WHEN** 用户首次启动 NoteGo
- **THEN** 显示欢迎页，提供“打开文件夹作为 Vault”“新建 Vault”“从 S3 同步已有 Vault”三个入口
- **AND** 生成 `device_id`，默认设备名取系统主机名（可修改）

#### Scenario: R1.2 再次启动
- **WHEN** 用户再次启动
- **THEN** 自动打开上次的 Vault，恢复本设备的 `workspace.json` 布局

#### Scenario: R1.3 构建
- **WHEN** CI 执行发布流水线
- **THEN** 产出 Windows (MSI + NSIS)、macOS (DMG, universal)、Linux (AppImage + deb)、Android (AAB + APK)、iOS (IPA) 安装包

### Requirement: R2 Vault 管理
#### Scenario: R2.1 打开 / 新建
- **WHEN** 用户选择一个目录
- **THEN** 检查目录可读写；没有 `.notego/vault.json` 就创建（生成 uuid）
- **AND** 登记到 `<AppData>/vaults.json`，并在 `<AppData>/vaults/<id>/` 初始化索引

#### Scenario: R2.2 多 Vault
- **WHEN** 用户通过 Vault 切换器选择另一个 Vault
- **THEN** 关闭当前 Vault（停止监听 / 同步，刷写待写入内容），再打开目标 Vault
- **AND** 桌面端支持“在新窗口中打开”

#### Scenario: R2.3 Vault 不可用
- **WHEN** 上次的 Vault 路径不存在或没有权限
- **THEN** 回到欢迎页并提示原因，提供“重新定位”和“从列表移除”

### Requirement: R3 笔记与附件文件操作
#### Scenario: R3.1 新建笔记
- **WHEN** 用户按 `Ctrl/Cmd+N` 或点击“新建笔记”
- **THEN** 在当前文件夹创建 `未命名.md`（重名时依次用 `未命名 1.md`、`未命名 2.md`……）
- **AND** 进入编辑态，并选中标题让用户直接改名

#### Scenario: R3.2 保存
- **WHEN** 编辑停止 1 秒，或切换笔记、窗口失焦、按 `Ctrl/Cmd+S`
- **THEN** `VaultWriter` 原子写入（先写临时文件再 rename），并增量更新索引
- **AND** 写失败时保留编辑内容并报错，不丢数据

#### Scenario: R3.3 文件名规则
- **WHEN** 用户把笔记重命名为含 `\ / : * ? " < > |` 或首尾空格的名字
- **THEN** 拒绝并说明原因（各平台统一用最严格的规则，保证跨端同步不出问题）

#### Scenario: R3.4 删除
- **WHEN** 用户删除文件或文件夹
- **THEN** 移入系统回收站；平台不支持回收站时移到 `<Vault>/.trash/`
- **AND** 删除前提示“有 N 个链接引用了它”

#### Scenario: R3.5 附件
- **WHEN** 用户在编辑器中粘贴或拖入图片 / 文件
- **THEN** 存到附件目录（默认 `attachments/`，可配置），文件名重复时加序号
- **AND** 在光标处插入 `![[文件名]]`

#### Scenario: R3.6 路径安全
- **WHEN** 任何 IPC 或插件请求带有绝对路径、`..` 或指向 Vault 外的符号链接
- **THEN** core 直接拒绝

### Requirement: R4 外部变更检测与索引一致性
#### Scenario: R4.1 桌面实时监听
- **WHEN** 外部程序修改了 Vault 内的文件（桌面端）
- **THEN** 通过 notify 检测，300ms 防抖后增量更新索引，并在 1 秒内刷新 UI

#### Scenario: R4.2 自写抑制
- **WHEN** `VaultWriter` 自己写了文件
- **THEN** 收到的对应 notify 事件按 (path, hash) 判断为自写并忽略，不会重复解析或循环触发

#### Scenario: R4.3 打开时一致性校验
- **WHEN** 打开 Vault，或移动端从后台回到前台
- **THEN** 遍历比较 (path, mtime, size) 和索引：新增 / 变化的重新解析，消失的从索引删除
- **AND** 校验期间 UI 可以使用，顶栏显示进度

#### Scenario: R4.4 编辑中被外部修改
- **WHEN** 当前打开的笔记有未保存修改，同时磁盘上的文件被外部改了
- **THEN** 提示“磁盘版本已变化”，让用户选“载入磁盘版本 / 保留我的版本 / 对比”

### Requirement: R5 Markdown 解析
系统 SHALL 在 Rust 端用一个解析器统一提取结构信息（前端渲染另有一套，但两边的语法规则必须一致，由共享测试用例约束）。

#### Scenario: R5.1 提取内容
- **WHEN** 解析一篇笔记
- **THEN** 提取：front matter（YAML）、标题层级、wikilink / 嵌入、Markdown 内部链接 `[x](note.md)`、标签、正文纯文本（给 FTS 用）

#### Scenario: R5.2 跳过代码
- **WHEN** `[[x]]` 或 `#tag` 出现在 fenced 代码块、缩进代码块、行内代码或数学块里
- **THEN** 不识别为链接或标签

#### Scenario: R5.3 front matter 容错
- **WHEN** front matter 的 YAML 不合法
- **THEN** 把它当正文处理，记一条警告，笔记的其他部分照常索引

### Requirement: R6 链接解析与双向链接
支持语法：`[[目标]]`、`[[目标|显示文本]]`、`[[目标#标题]]`、`[[目标#^块ID]]`、`[[路径/目标]]`、`![[嵌入]]`，以及标准链接 `[文本](相对路径.md)`。

#### Scenario: R6.1 解析规则
- **WHEN** 解析链接目标 `target_text`
- **THEN** 按下面的顺序匹配（大小写不敏感、Unicode NFC 规范化）：
  1. 含 `/`：按 Vault 相对路径精确匹配，再按路径后缀匹配
  2. 按文件名（不含 `.md`）匹配
  3. 按 front matter 的 `aliases` 匹配
- **AND** 匹配到多个时：同一文件夹优先 → 路径最短优先 → 字典序
- **AND** 都没匹配到：记为未解析链接，渲染成“未创建”样式，点击就以该名称新建笔记

#### Scenario: R6.2 自动补全
- **WHEN** 用户输入 `[[`
- **THEN** 弹出补全，按文件名 / 别名模糊匹配（支持拼音首字母），显示路径用来区分同名笔记
- **AND** 输入 `[[目标#` 时补全该笔记的标题，输入 `[[目标#^` 时补全块 ID

#### Scenario: R6.3 反向链接面板
- **WHEN** 打开一篇笔记
- **THEN** 面板分两组：“已链接提及”（按来源笔记分组，显示所在行上下文）和“未链接提及”（正文出现了标题 / 别名、但没有加链接）
- **AND** 点击跳到来源笔记的对应行；“未链接提及”可以一键转成链接

#### Scenario: R6.4 出链与未解析列表
- **WHEN** 用户打开“出链”面板或“未解析链接”视图
- **THEN** 列出当前笔记的所有出链 / 全库未解析链接及引用次数

#### Scenario: R6.5 悬停预览
- **WHEN** 鼠标在链接上悬停 500ms（桌面），或长按链接（移动）
- **THEN** 弹出预览卡片：标题、标签、前 500 字（渲染后的内容）；带 `#标题` 时从该标题处开始预览

#### Scenario: R6.6 嵌入
- **WHEN** 阅读模式遇到 `![[笔记]]`、`![[笔记#标题]]` 或 `![[图片.png]]`
- **THEN** 行内渲染嵌入内容；笔记嵌入最多 3 层，检测到循环嵌入时显示提示而不渲染

### Requirement: R7 重命名 / 移动时更新链接
#### Scenario: R7.1 自动改写
- **WHEN** 用户在 NoteGo 里重命名或移动笔记 / 附件 / 文件夹（设置“自动更新链接”默认开启）
- **THEN** 先计算受影响的笔记和链接，超过 10 处时先预览确认
- **AND** 改写所有引用的正文文本，保留显示文本、`#标题`、`^块ID`、嵌入前缀 `!`
- **AND** 尽量保持原来的书写形式（原来写短名就还写短名；改名后短名有歧义时改成路径形式）
- **AND** 整批操作可以通过“撤销重命名”一次性回退

#### Scenario: R7.2 外部重命名
- **WHEN** 文件在 NoteGo 之外被重命名
- **THEN** 不改写正文，只重新解析链接（原来的链接会变成未解析，在“未解析链接”视图里可见）

### Requirement: R8 标签与属性
#### Scenario: R8.1 标签语法
- **WHEN** 正文出现 `#标签`
- **THEN** 满足以下条件才识别为标签：`#` 前面是行首或空白；后面是 Unicode 字母 / 数字 / `_` `-` `/`；不全是数字；不是标题（`# ` 后面带空格）
- **AND** `#父/子` 是嵌套标签；front matter 里的 `tags:`（列表或逗号分隔的字符串）同样有效
- **AND** 标签匹配大小写不敏感

#### Scenario: R8.2 标签视图
- **WHEN** 打开标签面板
- **THEN** 以树形显示嵌套标签及笔记数（父标签的数字包含子标签），点击后进入该标签的搜索结果

#### Scenario: R8.3 属性面板
- **WHEN** 笔记有 front matter
- **THEN** 编辑器顶部显示属性面板（键值表格），可以直接编辑，写回的 YAML 尽量保持原有格式

### Requirement: R9 编辑器
#### Scenario: R9.1 视图模式
- **WHEN** 用户按 `Ctrl/Cmd+E`
- **THEN** 在“源码”和“阅读”之间切换；桌面端还可以开“分屏”（左右同步滚动）

#### Scenario: R9.2 编辑能力
- **THEN** 支持 Markdown 语法高亮、`Ctrl/Cmd+B/I/K`（加粗 / 斜体 / 链接）、多光标、查找替换、撤销重做、列表自动续行、Tab 缩进、`#` 标签补全

#### Scenario: R9.3 标签页
- **WHEN** 桌面端用户中键点击或 `Ctrl/Cmd+点击` 链接
- **THEN** 在新标签页打开；标签页状态保存到 `workspace.json`

#### Scenario: R9.4 快捷键
- **THEN** 所有命令都通过 CommandRegistry 注册，快捷键可以在设置里改（检测冲突）；默认值见附录 A

### Requirement: R10 阅读模式渲染
#### Scenario: R10.1 语法支持
- **THEN** 渲染 GFM（表格、任务列表、删除线、自动链接）、脚注、代码高亮、Mermaid、KaTeX（`$..$` / `$$..$$`）、Callout（`> [!note]` 等 12 种类型，支持 `+`/`-` 折叠）、wikilink、嵌入、标签（可点击）

#### Scenario: R10.2 HTML 安全
- **WHEN** 笔记包含原始 HTML
- **THEN** 处理顺序固定为：解析原始 HTML → `rehype-sanitize`（自定义白名单）→ KaTeX / 高亮 / Mermaid
- **AND** `<script>`、`on*` 事件属性、`javascript:` URL 一律去掉

#### Scenario: R10.3 任务列表交互
- **WHEN** 用户在阅读模式点击任务复选框
- **THEN** 回写源文件对应行的 `[ ]` / `[x]`

#### Scenario: R10.4 外部链接与图片
- **WHEN** 点击 http(s) 链接
- **THEN** 用系统浏览器打开；远程图片可以在设置里关闭加载（隐私选项）

### Requirement: R11 搜索、快速切换与命令面板
| 入口 | 桌面快捷键 | 用途 |
|---|---|---|
| 快速切换 | `Ctrl/Cmd+O` | 按文件名 / 别名 / 拼音模糊跳转，没有匹配时可以直接新建 |
| 命令面板 | `Ctrl/Cmd+P` | 搜索并执行已注册的命令（含插件命令），显示快捷键 |
| 全文搜索 | `Ctrl/Cmd+Shift+F` | 侧边栏搜索面板 |

#### Scenario: R11.1 全文搜索
- **WHEN** 用户输入查询
- **THEN** 走 FTS5 trigram，按相关度（bm25）排序，结果按笔记分组并高亮命中片段
- **AND** 查询少于 3 个字符（比如两个汉字）时退化为 `LIKE` 扫描，结果一致

#### Scenario: R11.2 查询语法
- **THEN** 支持：多词默认 AND、`"短语"`、`-排除`、`OR`、`tag:x`、`path:dir/`、`title:x`、`[属性:值]`、`line:(a b)`（同一行同时出现）
- **AND** 语法错误时按纯文本搜索，不报错

#### Scenario: R11.3 搜索替换（桌面）
- **WHEN** 用户在搜索面板执行“全部替换”
- **THEN** 先预览受影响的文件和行，确认后通过 `VaultWriter` 批量写入，可以撤销

### Requirement: R12 知识图谱
#### Scenario: R12.1 全局图谱
- **WHEN** 用户打开图谱
- **THEN** 用 WebGL 渲染全库：节点是笔记（可选显示附件、未解析链接、标签节点），边是链接
- **AND** 节点大小按 log(度数+1) 缩放；颜色分组规则由用户定义（按路径 / 标签 / 查询）
- **AND** 布局在 Web Worker 里计算，不卡主线程；支持缩放、平移、拖拽、点击跳转、悬停高亮邻居

#### Scenario: R12.2 局部图谱
- **WHEN** 在笔记侧边栏打开局部图谱
- **THEN** 显示以当前笔记为中心、深度 1–3（可调）的子图，切换笔记时跟着更新

#### Scenario: R12.3 过滤
- **WHEN** 用户在过滤框输入 R11.2 的查询语法
- **THEN** 只显示匹配的节点及它们之间的边；可以切换“孤立节点”显示

### Requirement: R13 S3 兼容同步
目标服务：AWS S3、Cloudflare R2、MinIO、阿里云 OSS、腾讯云 COS（以及其他兼容 S3 V4 签名的服务）。

#### Scenario: R13.1 配置与测试连接
- **WHEN** 用户填写 Endpoint、Region、Bucket、路径前缀、Access Key、Secret Key、Path-style 开关，然后点“测试连接”
- **THEN** 依次执行 HeadBucket → 往前缀下 PUT / GET / DELETE 一个探测对象，逐项报告结果
- **AND** 检测是否支持条件写入（`If-Match` / `If-None-Match`），结果记入配置
- **AND** 凭据存进 SecretStore，不写入任何文件和日志

#### Scenario: R13.2 远端布局
```
<prefix>/
├─ files/<vault 相对路径>        # 明文模式；加密模式下为 files/<HMAC(path)>
├─ .notego-sync/format.json      # 格式版本、是否加密、KDF 参数、keycheck
├─ .notego-sync/head.json        # 每次同步提交后更新：{seq, device, time}
├─ .notego-sync/lock.json        # 租约锁（仅在不支持条件写入时使用）
└─ trash/<YYYY-MM-DD>/<...>      # 被删除对象保留 30 天
```

#### Scenario: R13.3 同步范围
- **THEN** 同步 Vault 内的所有文件，但排除：`.notego/workspace.json`、`.notego/plugins/`、`.trash/`、系统垃圾文件（`.DS_Store`、`Thumbs.db`、`desktop.ini`）、用户自定义的 glob、超过大小上限的文件（默认 100 MB）
- **AND** 超过 16 MB 的文件用分片上传

#### Scenario: R13.4 三方对比决策
- **WHEN** 执行同步
- **THEN** 对每个路径比较“本地 vs Base”和“远端 vs Base”，按下表决定动作（planner 是纯函数）：

| 本地 vs Base | 远端 vs Base | 动作 |
|---|---|---|
| 未变 | 未变 | 无 |
| 新增 / 修改 | 未变 | 上传（条件写：`If-Match: base_etag` 或 `If-None-Match: *`） |
| 未变 | 新增 / 修改 | 下载 |
| 删除 | 未变 | 远端复制到 `trash/` 后删除 |
| 未变 | 删除 | 本地移入回收站 |
| 修改 | 删除 | 重新上传（修改优先） |
| 删除 | 修改 | 重新下载（修改优先） |
| 修改 / 新增 | 修改 / 新增，内容 hash 相同 | 只更新 Base |
| 修改 / 新增 | 修改 / 新增，内容不同 | **冲突**（见 R13.5） |
| 删除 | 删除 | 清除 Base 记录 |

- **AND** “远端是否变化”的判断：ETag 和 Base 不同 → 用 HEAD 读对象元数据 `x-amz-meta-notego-hash` 确认内容是否真的变了（避免分片上传的 ETag 带来误判）
- **AND** 本地重命名会被识别（同一 hash 一边消失一边出现），上传时用 CopyObject 代替重新上传

#### Scenario: R13.5 冲突处理
- **WHEN** 发生冲突
- **THEN** 远端版本保留原路径（写入本地），本地版本另存为 `原名 (conflict <设备名> <YYYY-MM-DD HHmmss>).ext` 并上传
- **AND** 两个版本都不丢；全程不依赖设备时钟的先后
- **AND** 冲突加入“冲突列表”，提供“对比 / 保留此版本 / 保留另一版本 / 都保留”

#### Scenario: R13.6 执行顺序与原子性
- **THEN** 一次同步的流程：获取锁（或使用条件写）→ 列出远端 + 扫描本地 + 读取 Base → 生成计划 → 按 下载 → 冲突副本 → 上传 → 删除 的顺序执行 → 更新 `head.json` → 释放锁
- **AND** 每完成一个文件就提交它的 Base；中途断开后可以重跑，结果一致（幂等）
- **AND** 条件写返回 412 时，重新拉取该文件并重新决策，不覆盖

#### Scenario: R13.7 触发时机
| 触发 | 行为 |
|---|---|
| 打开 Vault / 回到前台 | 完整同步 |
| 本地保存 | 防抖 5 秒后推送，并顺带拉取 |
| 定时轮询（默认 60 秒，可设 15 秒–30 分钟） | 先 GET `head.json`（带 ETag）；没变化就跳过 List |
| 手动“立即同步” | 完整同步 |

- **AND** 验收：A 端保存后，B 端（前台运行）在“轮询间隔 + 同步耗时”内收到，默认 ≤ 90 秒

#### Scenario: R13.8 离线与重试
- **WHEN** 网络不可用或请求失败
- **THEN** 待同步变更持久化在 `sync.db`，用指数退避重试（1 秒起，上限 5 分钟）；网络恢复或回到前台时立即重试
- **AND** 凭据错误（403）不重试，直接提示用户修改

#### Scenario: R13.9 状态 UI
- **THEN** 顶栏 / 状态栏显示同步状态（已同步 / 同步中 x/y / 离线 / 错误 / 有冲突），点开后显示最近同步日志、待同步列表和冲突列表

#### Scenario: R13.10 从 S3 恢复 Vault
- **WHEN** 新设备在欢迎页选择“从 S3 同步已有 Vault”
- **THEN** 填配置（加密时还要输入密码）后，选一个本地空目录全量下载，完成后作为 Vault 打开

### Requirement: R14 端到端加密（可选）
#### Scenario: R14.1 启用
- **WHEN** 用户在首次配置同步（远端前缀为空）时勾选“端到端加密”并设置密码
- **THEN** 生成随机 salt，用 Argon2id（m=64 MiB, t=3, p=1）派生主密钥，再用 HKDF 分出 `content_key` 和 `name_key`
- **AND** 把 KDF 参数和 keycheck（加密的固定明文）写入 `format.json`
- **AND** 明确提示“忘记密码 = 数据无法恢复”，并提供导出恢复密钥（Base32）

#### Scenario: R14.2 加密格式
- **THEN** 文件内容：AES-256-GCM，每个文件随机 96-bit nonce，AAD 为对象 key；格式头为 `magic | version | nonce`，后面是密文（内含原始路径和内容）
- **AND** 对象名：`files/<hex(HMAC-SHA256(name_key, 规范化路径))>`，远端看不到明文文件名
- **AND** `x-amz-meta-notego-hash` 用 HMAC(content_key, 明文 hash)，不泄露内容 hash

#### Scenario: R14.3 新设备接入
- **WHEN** 新设备连接到一个加密的远端
- **THEN** 要求输入密码或恢复密钥，用 keycheck 验证后把密钥存进 SecretStore

#### Scenario: R14.4 切换加密状态
- **WHEN** 远端已有数据时用户想开启 / 关闭加密或修改密码
- **THEN** 通过“重新上传”向导：上传到新前缀 → 校验 → 切换 → 可选删除旧前缀；不支持原地转换

### Requirement: R15 插件系统
#### Scenario: R15.1 插件包与 manifest
- **THEN** 插件目录包含 `manifest.json` 和 `main.js`（可选 `styles.css`、`assets/`）
- **AND** manifest 字段：`id`、`name`、`version`（semver）、`minAppVersion`、`author`、`description`、`permissions[]`、`isDesktopOnly`

#### Scenario: R15.2 隔离模型
- **THEN** 每个插件跑在独立的 `<iframe sandbox="allow-scripts">`（不加 `allow-same-origin`，所以是 opaque origin），从自定义协议 `notego-plugin://<id>/` 加载
- **AND** 协议处理器给插件页面加 CSP：`default-src 'none'; script-src notego-plugin:; style-src notego-plugin: 'unsafe-inline'; img-src notego-plugin: data:`，因此插件不能直接联网
- **AND** 插件和宿主之间只通过 postMessage RPC 通信；宿主在前端和 Rust 两层都校验权限

#### Scenario: R15.3 权限与 API
| 权限 | 对应 API |
|---|---|
| （默认） | `commands.register`、`notice.show`、`settings.get/set`（插件自己的命名空间）、`events.on('note-open' / 'note-change' / 'vault-ready')` |
| `vault:read` | `vault.list`、`vault.read`、`metadata.get`（链接 / 标签 / 属性）、`search.query` |
| `vault:write` | `vault.create/modify/rename/delete`（经过 VaultWriter，可撤销） |
| `editor` | `editor.getSelection/replaceSelection/insert/getCursor/getActiveNote` |
| `ui` | `statusBar.addItem`、`ribbon.addIcon`、`views.registerSidebar`、`settingsTab.register`（这些视图都由插件自己的 iframe 渲染） |
| `markdown` | `markdown.registerCodeBlock(lang)`：在阅读模式下用沙箱 iframe 渲染指定语言的代码块 |
| `network:<域名列表>` | `net.fetch`，由 Rust 代理请求，只允许声明过的域名，仅 https |

- **AND** 安装时列出所需权限让用户确认；权限变多的升级需要重新确认
- **AND** 插件**不能**直接操作主界面 DOM 或注入 CodeMirror 扩展（这是有意为之的取舍，v1.x 再评估受控的编辑器扩展点）

#### Scenario: R15.4 插件市场
- **WHEN** 用户打开“社区插件”
- **THEN** 拉取官方 registry（GitHub 仓库里的 `registry.json`，用官方 ed25519 私钥签名），浏览、搜索、查看权限和 README
- **WHEN** 点击安装
- **THEN** 从插件的 GitHub Release 下载 zip，校验 registry 里登记的 sha256，解压到 `.notego/plugins/<id>/`，在 `plugins.json` 里登记
- **AND** 其他设备同步到 `plugins.json` 后，提示“有 N 个插件待安装”，确认后从 registry 安装（同样校验 hash）

#### Scenario: R15.5 启用 / 禁用 / 卸载 / 开发者模式
- **WHEN** 用户禁用插件
- **THEN** 立即销毁它的 iframe，撤销它注册的命令和视图，保留文件
- **WHEN** 卸载
- **THEN** 删除插件目录，从 `plugins.json` 移除
- **AND** 开发者模式下可以从本地文件夹加载插件、热重载，并打开插件 iframe 的 DevTools（桌面）

#### Scenario: R15.6 故障隔离
- **WHEN** 插件出错、RPC 超时（默认 5 秒）或连续 3 次崩溃
- **THEN** 只影响这个插件；连续崩溃后自动禁用并通知用户

### Requirement: R16 主题与外观
#### Scenario: R16.1 主题
- **THEN** 内置亮色 / 暗色两套主题，全部样式用 CSS 变量定义；可选“跟随系统”，系统切换时立即生效

#### Scenario: R16.2 自定义 CSS
- **WHEN** `.notego/appearance.css` 存在
- **THEN** 加在内置主题之后；文件改动后热加载；设置里可以一键禁用（用于排查样式问题）

#### Scenario: R16.3 排版
- **THEN** 可以设置界面字体、正文字体、等宽字体、字号、行高、可读行宽

### Requirement: R17 移动端体验
#### Scenario: R17.1 Vault 存储位置
- **THEN** iOS：Vault 放在 App Documents 目录（在“文件”App 里可见）；Android：放在 App 专属存储
- **AND** 往移动端导入数据主要靠 S3 同步，另外支持导入 / 导出 zip

#### Scenario: R17.2 界面
- **THEN** 单栏布局：抽屉里放文件树 / 标签 / 搜索；底部弹层放反向链接、出链、局部图谱
- **AND** 键盘上方有编辑工具栏：`[[`、`#`、列表、任务、缩进、撤销 / 重做、切换阅读模式
- **AND** 支持手势：右滑打开抽屉、左滑打开反向链接
- **AND** 适配安全区、横竖屏和系统字体缩放

#### Scenario: R17.3 生命周期
- **WHEN** App 进入后台
- **THEN** 立即保存，并尽量把待推送的变更推上去（不承诺后台同步）
- **WHEN** App 回到前台
- **THEN** 执行 R4.3 一致性校验，然后同步

#### Scenario: R17.4 能力降级
- **THEN** 全局图谱默认最多显示 2,000 个节点（可以调高）；搜索替换、多窗口、插件开发者模式只在桌面提供；`isDesktopOnly` 的插件在移动端不加载

### Requirement: R18 分发与更新
#### Scenario: R18.1 代码签名
- **THEN** Windows 用 Azure Trusted Signing 或 OV 证书签名；macOS 用 Developer ID 签名并公证；Linux 产物附带 SHA256SUMS 和签名
- **AND** iOS 走 App Store / TestFlight，Android 走 Google Play，同时提供签名 APK

#### Scenario: R18.2 桌面自动更新
- **WHEN** 桌面端启动后每 24 小时检查一次（可以关闭）
- **THEN** 通过 `tauri-plugin-updater` 读取 GitHub Releases 的 `latest.json`（ed25519 签名），有新版本时提示下载、重启后安装
- **AND** 移动端不内置更新器，交给应用商店

#### Scenario: R18.3 版本与发布
- **THEN** 版本号按 semver；打 tag 触发 CI：构建 → 签名 → 生成 changelog（Conventional Commits）→ 发布 Release

### Requirement: R19 性能
参考硬件：桌面为 4 核 CPU / 16 GB / SSD；移动为 2021 年中端机（如 Pixel 6a / iPhone 12）。用 `bench` 工具生成样本库：10,000 篇笔记、50,000 条链接、平均每篇 2 KB、500 个附件。

| 指标 | 桌面目标 | 移动目标（5,000 篇） |
|---|---|---|
| 冷启动首次全量索引 | ≤ 30 s | ≤ 60 s |
| 已有索引的 Vault 打开到可编辑 | ≤ 2 s | ≤ 3 s |
| 保存 → 索引更新 → 反向链接刷新 | P95 ≤ 200 ms | P95 ≤ 400 ms |
| 全文搜索 | P95 ≤ 100 ms | P95 ≤ 250 ms |
| 快速切换模糊匹配 | P95 ≤ 30 ms | P95 ≤ 60 ms |
| 全局图谱首帧 | ≤ 2 s，交互 ≥ 30 fps | 2,000 节点 ≤ 2 s |
| 10,000 篇无变更时的同步检查 | ≤ 3 s（head.json 没变化时 ≤ 300 ms） | 同左 |
| 空闲内存 | ≤ 300 MB | ≤ 200 MB |

### Requirement: R20 安全与隐私
- **R20.1** 主窗口 CSP 禁止内联脚本和远程脚本；`frame-src` 只允许 `notego-plugin:`
- **R20.2** 笔记内容只会发送到用户配置的 S3 端点；插件联网需要显式授权（R15.3）
- **R20.3** 凭据和 E2EE 密钥只放在 SecretStore；日志里对 Key / Secret / 预签名 URL 做脱敏
- **R20.4** 同步只允许 HTTPS（只有 localhost / 局域网 MinIO 可以手动允许 HTTP，并显示警告）
- **R20.5** 没有遥测；崩溃报告只在用户主动导出时生成
- **R20.6** 所有 IPC 命令都经过 Tauri capability 白名单；core 层再做一次路径校验（R3.6）

### Requirement: R21 日志与诊断
- **R21.1** 日志写到 `<AppData>/vaults/<id>/logs/`，按天滚动，保留 7 天，日志里不含笔记正文
- **R21.2** “导出诊断包”：版本、平台、配置（已脱敏）、最近日志、索引统计
- **R21.3** 索引损坏（SQLite 校验失败）时自动删除并重建，提示用户但不阻塞使用

## MODIFIED Requirements
无（v2 整体取代 v1）。

## REMOVED Requirements（相对 v1）
- v1 的“Vault 级本地加密”：改为 R14 同步端到端加密，本地加密交给操作系统
- v1 的“插件运行于 WASM / JS 子进程”：统一为 R15 iframe 沙箱
- v1 的“新建笔记文件名 = 标题 + 时间戳”：改为 R3.1“未命名 N”
- v1 的“冲突时保留较新版本”（依赖时钟）：改为 R13.5 远端保留原路径、本地另存副本

---

## 里程碑
| 里程碑 | 内容 | 对应 Task | 退出标准 |
|---|---|---|---|
| M1 本地核心 | 工程、平台冒烟、Vault、解析、索引、链接 | T1–T6 | core 测试全绿；10k 样本库索引达到 R19 |
| M2 桌面可用 | 外壳、主题、编辑器、阅读渲染 | T7–T9 | 内部 Alpha：可以日常写作 |
| M3 检索与导航 | 搜索、切换、命令面板、标签、图谱 | T10–T11 | R11 / R12 验收通过 |
| M4 同步 | S3 引擎、同步 UI、E2EE | T12–T14 | MinIO 集成测试 + 双设备手动验收 |
| M5 移动端 | iOS / Android 完整体验 | T15 | 真机验收 R17 |
| M6 插件 | 宿主、API、市场、示例插件 | T16 | 示例插件在桌面和移动端都能运行，越权测试通过 |
| M7 发布 v1.0 | 打包签名更新、性能回归、文档 | T17–T18 | checklist 全部勾选 |

## 附录 A：默认快捷键（桌面，可修改）
| 操作 | 快捷键 |
|---|---|
| 新建笔记 | `Ctrl/Cmd+N` |
| 快速切换 | `Ctrl/Cmd+O` |
| 命令面板 | `Ctrl/Cmd+P` |
| 全文搜索 | `Ctrl/Cmd+Shift+F` |
| 切换源码 / 阅读 | `Ctrl/Cmd+E` |
| 保存（同时有自动保存） | `Ctrl/Cmd+S` |
| 加粗 / 斜体 / 插入链接 | `Ctrl/Cmd+B` / `I` / `K` |
| 打开图谱 | `Ctrl/Cmd+G` |
| 后退 / 前进 | `Ctrl/Cmd+Alt+←/→` |
| 立即同步 | 命令面板 →“立即同步” |
