# NoteGo 开发环境搭建

本文对应 Task 1（工程骨架与工具链），适用于桌面端（Windows / macOS / Linux）开发。移动端工具链在 Task 2 补充。

## 环境要求

| 工具      | 版本              | 说明                                              |
| --------- | ----------------- | ------------------------------------------------- |
| Rust      | 1.92+（stable）   | 通过 rustup 安装，并添加 `rustfmt`、`clippy` 组件 |
| Node.js   | 24+（最低 22.12） | Vite 8 要求                                       |
| pnpm      | 11.7              | 仓库已在 `package.json` 固定 `packageManager`     |
| Tauri CLI | 2.13+             | 已作为 devDependency 安装，使用 `pnpm tauri` 调用 |

各平台还需要：

- **Windows**：Visual Studio Build Tools（含 MSVC C++ 工具链）与 WebView2 Runtime（Windows 10/11 通常已自带）
- **macOS**：Xcode Command Line Tools（`xcode-select --install`）
- **Linux**：`libwebkit2gtk-4.1-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`libssl-dev`、`patchelf`、`build-essential`

## 初次设置

```bash
pnpm install
pnpm tauri dev
```

首次 `pnpm tauri dev` 会编译 Rust 依赖并启动 Vite 开发服务器，窗口标题为 `NoteGo`，显示后端 `notego-core` 的版本即表示前后端 IPC 已打通。

## 目录结构

```
.
├─ Cargo.toml                 # Cargo workspace
├─ crates/notego-core/        # 平台无关核心库（禁止依赖 Tauri）
├─ src-tauri/                 # Tauri 应用外壳：命令、事件、能力配置
├─ src/                       # React + TypeScript 前端
│  ├─ bindings.ts             # 由 tauri-specta 自动生成，禁止手改
│  └─ store/                  # zustand 状态
├─ plugins-sdk/               # 插件 SDK 占位（Task 16 实现）
├─ scripts/check-bindings.mjs # CI 用：检查 bindings.ts 是否过期
├─ docs/dev/                  # 开发者文档
└─ .github/workflows/ci.yml   # 三平台检查流水线
```

## 常用命令

| 命令                                                    | 作用                                        |
| ------------------------------------------------------- | ------------------------------------------- |
| `pnpm tauri dev`                                        | 启动桌面应用开发模式（自动探测/重建绑定）   |
| `pnpm dev`                                              | 只启动 Vite 前端（浏览器中无 Tauri 宿主）   |
| `pnpm build`                                            | 类型检查并构建前端到 `dist/`                |
| `pnpm typecheck`                                        | TypeScript strict 检查                      |
| `pnpm lint`                                             | ESLint（0 warning 容忍）                    |
| `pnpm format` / `pnpm format:check`                     | Prettier 格式化 / 检查                      |
| `pnpm test`                                             | Vitest 单元测试                             |
| `pnpm check`                                            | 前端 typecheck + lint + format:check + test |
| `cargo fmt --all`                                       | Rust 格式化                                 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Rust lint（警告视为错误）                   |
| `cargo test --workspace`                                | Rust 单元测试                               |
| `pnpm bindings:gen`                                     | 重新生成 `src/bindings.ts`                  |
| `pnpm bindings:check`                                   | 校验生成文件是否与 Rust 端一致              |

## IPC 类型绑定（tauri-specta）

- 命令和事件在 `src-tauri/src/commands.rs`、`src-tauri/src/events.rs` 定义，并在 `src-tauri/src/lib.rs` 的 `builder()` 中登记。
- `pnpm bindings:gen`（等价于 `cargo run -p notego-desktop --bin export_bindings`）生成 `src/bindings.ts`。
- debug 模式下运行应用也会刷新该文件；**修改 Rust 命令/事件签名后，记得提交更新后的 `src/bindings.ts`**。
- 前端只能从 `src/bindings.ts` 导入命令和事件类型，禁止手写重复的 IPC 类型定义。

## 安全基线

- `src-tauri/tauri.conf.json` 的生产 CSP 为：

  ```
  default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline';
  img-src 'self' asset: http://asset.localhost data: blob:; font-src 'self' data:;
  connect-src 'self' ipc: http://ipc.localhost; frame-src notego-plugin:;
  object-src 'none'; base-uri 'self'; form-action 'self'
  ```

  禁止内联脚本和远程脚本，`frame-src` 只允许 `notego-plugin:`。`devCsp` 仅因 Vite HMR 放宽，不用于生产构建。

- `src-tauri/capabilities/default.json` 只给 `main` 窗口授予 `core:default`，不授予 fs / shell / http / dialog 等插件权限。新增能力时必须逐项评估并补充到 PR 说明。

## CI

`.github/workflows/ci.yml` 在 Ubuntu 22.04、macOS、Windows 三个平台执行：

1. `pnpm format:check`、`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`
2. `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`
3. `pnpm bindings:check`

PR 必须全部通过才能合并。

## 常见问题

- 在受限环境（沙箱、只读用户配置目录）中，WebView2 可能因无法写入 `%LOCALAPPDATA%` 而在创建主窗口时报 `os error 5`。此时可用 `NOTEGO_WEBVIEW_DATA_DIR` 指定一个可写目录再启动：

  ```powershell
  $env:NOTEGO_WEBVIEW_DATA_DIR = "$PWD\target\webview2-data"
  pnpm tauri dev
  ```

  普通桌面环境不需要设置该变量。
