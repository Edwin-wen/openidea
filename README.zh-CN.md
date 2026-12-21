# OpenIDEA Slim（精简版）

OpenIDEA Slim 是 [OpenIDEA](https://github.com/l0ng-ai/openidea) 的社区精简分支。它保留了“打开目录、浏览和编辑所有类型文件、使用 Git、与右侧智能体协作”的完整主链路，并继续保留终端、手机端、远程开发和部署能力；移除了与这条主链路无关的大型独立工具及 IDE 插件系统。

本仓库的发布、自动更新和远程服务器下载均只指向当前 fork：

- 仓库：<https://github.com/Edwin-wen/openidea>
- 发布与下载：<https://github.com/Edwin-wen/openidea/releases>
- 问题反馈：<https://github.com/Edwin-wen/openidea/issues>

> 本项目与 JetBrains 无关。上游 OpenIDEA 及其贡献者保留各自权利，本项目遵循 Apache-2.0 许可证。

## 精简版保留了什么

- **打开与切换项目**：打开不同目录的本地项目、多项目工作区、最近项目、项目信任和设置。
- **完整编辑能力**：CodeMirror 编辑器、文件树和全部文件操作、内置语言定义与语法高亮、LSP 代码智能、搜索、书签、预览器、重构和编辑体验增强（Vim、模板/Emmet、宏、TODO、临时文件、颜色预览等）。
- **终端**：内置终端及其命令补全、通知等能力。
- **纯 Git**：Git 状态、暂存、提交、日志、分支、合并、变基、克隆、工作树、差异比较、冲突处理等全部原生 Git 操作。
- **右侧智能体**：Agent 面板、会话管理、模型服务、MCP、Agent Plugins、技能、记忆、自动化，以及跨项目 `@` 文件引用。
- **手机端、远程开发和部署**：手机配对与远程连接、SSH、远程开发、远程容器/WSL、端口转发和部署。
- **智能体附带的内部能力**：例如 GitHub PR/Issue 元信息查询和 `github_auth` 仍保留，仅用于智能体上下文和 Git 凭据，不包含独立的 GitHub PR/Review 工具窗口。

## 精简了哪些模块

以下用户功能、前后端实现及其专属测试、文案和依赖已从本分支删除：

| 类别 | 移除内容 |
| --- | --- |
| IDE 插件系统 | `features/plugins` 插件市场与运行时、`ide-plugin`（Wasmtime）、`ide-extension`、插件宿主与 `openidea-plugin` CLI、`wit/`、根 `sdk/`、`plugins/` 示例插件；插件主题/图标/语言/格式化器/运行目标/Hover Actions 等扩展钩子。`crates/ide-sdk` 是工具链发现服务，不属于插件系统，继续保留。 |
| 数据库工具 | Database 工具窗口、SQL 数据源管理、`ide-db`、MCP 数据库工具、JetBrains 设置导入中的数据库数据源。 |
| HTTP / GraphQL 工具 | HTTP Client、GraphQL 控制台及宿主相关命令。`.http/.rest` 语法高亮迁入编辑器核心；`ide-http` 作为共享网络库保留给智能体和远程连接。 |
| Notebook / Python 交互 | Notebook/Jupyter 内核与编辑器、Plots 绘图、Python Console、Python Packages、pytest 工具窗口，以及绘图相关的 matplotlib 后端注入。 |
| 代码分析与性能工具 | 独立 Analysis / Code Insight / Dependencies 服务、Coverage 覆盖率、Profiler 性能分析。 |
| 语言框架专属增强 | Django、Jinja、Rails、ASP.NET、Thymeleaf、Cucumber、JNI、Libraries（外部库提示）等独立工具/分析模块。这些语言的基础语法高亮仍由编辑器核心和 `languages/` 提供。 |
| Run / Debug / Build 工具窗口 | Run、Run Anything、Build、Build Tools（Maven/Gradle/sbt 工具窗口）、Debugger、Services、Logcat、Unity、.NET 等前端工具窗口。为保留的智能体、远程开发和 LSP 提供通用能力的底层 Rust crate 仍保留。 |
| 非 Git 版本控制 | SVN 前后端、Perforce 前后端、GitHub PR/Review 独立界面与设置。仅保留 Git 和上述智能体/Git 凭据共享能力。 |
| 其他工具 | 内嵌浏览器预览前端、Performance 面板、What's New 页面等；远程开发资源面板需要的通用格式化/轮询辅助代码保留。 |

更底层的 `ide-dap`、`ide-jdwp`、`ide-heap`、`ide-jvm-attach`、`ide-streams`、`ide-run`、`ide-build`、`ide-flutter` 等仍被保留的远程开发、智能体或 LSP 链路引用，因此不是用户可见的独立工具入口，但当前版本尚未把它们的共享运行时完全拆出。

## 本分支的改进

- **跨项目 `@` 文件引用**：多项目工作区中引用其他项目的文件时，发送给智能体的消息附带真实绝对路径；用户消息中的引用 chip 可点击打开真实文件、显示项目前缀，并在悬停时显示绝对路径。
- **三平台文件管理器集成**：发布版启动时为当前用户注册“以 OpenIDEA 打开”入口。
  - Windows：Explorer 中目录、磁盘根目录和目录空白背景的右键菜单。
  - macOS：Finder 快速操作“以 OpenIDEA 打开”和“以 OpenIDEA 打开当前文件夹”。
  - Linux：KDE Dolphin 服务菜单、Nemo/Caja 文件夹动作和 Nautilus 脚本。不同桌面环境和文件管理器对背景菜单的支持由其实现决定。
  - 可通过环境变量 `OPENIDEA_DISABLE_SHELL_INTEGRATION=1` 关闭自动注册；调试构建不会修改系统菜单。
- **独立更新源**：应用更新只读取当前 fork 的 `releases/latest/download/latest.json`，远程开发服务器也只从本 fork 的 Releases 下载；更新包使用本 fork 的签名密钥校验。

## 构建

需要 Node.js 22、pnpm 11、Rust stable 和对应平台的 Tauri 系统依赖。

```bash
pnpm install --frozen-lockfile
pnpm build
pnpm tauri build --no-bundle
```

- 独立可执行文件：`target/release/openidea.exe`（Windows）、`target/release/openidea`（macOS/Linux）。
- 需要安装包时去掉 `--no-bundle`，或直接使用 Releases 中由 GitHub Actions 构建的 Windows MSI/NSIS 与便携 ZIP、macOS `.app.tar.gz`/DMG、Linux AppImage/deb/rpm。
- 开发调试使用 `pnpm tauri dev`；`target/debug` 下的开发壳依赖 Vite，不可脱离开发服务器直接运行。

## 发布

推送形如 `v0.1.62` 的版本标签会触发 `.github/workflows/release.yml`：

1. 校验标签与 `src-tauri/tauri.conf.json` 中的版本一致，并创建草稿 Release。
2. 在 Windows、macOS、Linux 上构建桌面安装包、便携包和远程开发服务器。
3. 使用仓库 Secrets 中的 `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 签名桌面更新包与服务器包，并生成指向本 fork 的 `latest.json`。
4. 所有平台构建成功后发布 Release。

更新签名私钥与密码只保存在本地用户目录和 GitHub Actions Secrets 中，不要提交到仓库。

## 许可证

[Apache-2.0](LICENSE)。第三方组件许可见 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)。
