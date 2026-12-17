<div align="center">

<img src="resources/logo.svg" width="112" height="112" alt="Argus 标志">

# Argus

**快速、现代、信息丰富的 Windows 任务管理器**

<!-- languages:start · node scripts/lang-bar.mjs -->
<p align="center">
  <a href="#argus"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/zh-CN-active-dark.svg"><img src="docs/images/languages/zh-CN-active-light.svg" alt="简体中文" height="32"></picture></a>
  <a href="readme/README.zh-TW.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/zh-TW-inactive-dark.svg"><img src="docs/images/languages/zh-TW-inactive-light.svg" alt="繁體中文" height="32"></picture></a>
  <a href="readme/README.en.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/en-inactive-dark.svg"><img src="docs/images/languages/en-inactive-light.svg" alt="English" height="32"></picture></a>
  <a href="readme/README.es.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/es-inactive-dark.svg"><img src="docs/images/languages/es-inactive-light.svg" alt="Español" height="32"></picture></a>
  <a href="readme/README.de.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/de-inactive-dark.svg"><img src="docs/images/languages/de-inactive-light.svg" alt="Deutsch" height="32"></picture></a>
  <a href="readme/README.ja.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/ja-inactive-dark.svg"><img src="docs/images/languages/ja-inactive-light.svg" alt="日本語" height="32"></picture></a>
  <a href="readme/README.ko.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/ko-inactive-dark.svg"><img src="docs/images/languages/ko-inactive-light.svg" alt="한국어" height="32"></picture></a>
  <br>
  <a href="readme/README.fr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/fr-inactive-dark.svg"><img src="docs/images/languages/fr-inactive-light.svg" alt="Français" height="32"></picture></a>
  <a href="readme/README.ru.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/ru-inactive-dark.svg"><img src="docs/images/languages/ru-inactive-light.svg" alt="Русский" height="32"></picture></a>
  <a href="readme/README.tr.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/tr-inactive-dark.svg"><img src="docs/images/languages/tr-inactive-light.svg" alt="Türkçe" height="32"></picture></a>
  <a href="readme/README.pt-BR.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/pt-BR-inactive-dark.svg"><img src="docs/images/languages/pt-BR-inactive-light.svg" alt="Português (Brasil)" height="32"></picture></a>
  <a href="readme/README.uk.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/uk-inactive-dark.svg"><img src="docs/images/languages/uk-inactive-light.svg" alt="Українська" height="32"></picture></a>
  <a href="readme/README.ar.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/languages/ar-inactive-dark.svg"><img src="docs/images/languages/ar-inactive-light.svg" alt="العربية" height="32"></picture></a>
</p>
<!-- languages:end -->

<a href="https://argustask.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/website/zh-CN-dark.svg"><img src="docs/images/website/zh-CN-light.svg" alt="官网与在线体验"></picture></a>

[![Fork 便携版](https://img.shields.io/badge/%E4%BE%BF%E6%90%BA%E7%89%88-0.8.0-2f80ed)](https://github.com/iceblyte/portable-releases/releases/tag/argus-v0.8.0)
[![发布资产](https://img.shields.io/badge/%E5%8F%91%E5%B8%83%E8%B5%84%E4%BA%A7-portable--releases-2ea44f)](https://github.com/iceblyte/portable-releases)
[![平台](https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Windows%2010%20%2F%2011%20(x64)-0078D4)](#-系统要求)
[![许可证](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-AGPL--3.0--or--later-A42E2B?logo=gnu&logoColor=white)](LICENSE)

<a href="https://trendshift.io/repositories/310031?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-310031" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/310031/daily" alt="Ray-lea/Argus | Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/310031?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-310031" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/310031/daily?language=Rust" alt="Ray-lea/Argus | Trendshift Rust" width="250" height="55"/></a>
<a href="https://upstar.dev/r/Ray-lea/Argus"><picture><source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/Ray-lea/Argus/day/windows-dark.svg"><img alt="Upstar: #1 Riser Of The Day in Windows, December 6, 2026" src="https://upstar.dev/badge/Ray-lea/Argus/day/windows.svg" width="250" height="55"></picture></a>

[特性](#-特性) · [对比](#-与系统任务管理器对比) · [下载](#-下载) · [文档](#-文档) · [交流与反馈](#-交流与反馈)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screenshot-dark.png">
  <img src="docs/images/screenshot-light.png" alt="Argus 进程页，按名称升序排列的应用及其资源占用。上方曲线展示最近一分钟的 CPU、内存、磁盘、网络与 GPU 负载。">
</picture>

<br>

Argus 采用 Rust 直接调用 Windows 原生接口，基于 GPUI Kit 原生组件构建界面，图表曲线随屏幕刷新率连续流动。项目名称取自希腊神话中的百眼巨人阿尔戈斯（Argus Panoptes）。

## ⚡ 与系统任务管理器对比

| | Argus | 系统任务管理器 |
| --- | --- | --- |
| 页面切换与排序 | 28–52 ms | 127–871 ms |
| 冷启动 | 739 ms | 2970 ms |
| 资源占用的历史 | 默认保留 30 天，可回看任一时刻最忙的进程 | 性能页曲线显示最近 60 秒 |
| 硬件读数 | CPU 温度（需开启内核传感器）与功耗、磁盘健康与 SMART 属性 | 不显示 CPU 温度与磁盘健康 |
| 排查 | 文件占用、端口与连接、资源泄漏提示 | 无；连接与文件句柄需借助资源监视器 |

表中耗时为空闲电脑上从单击（冷启动从启动程序）到窗口完整显示目标画面的中位数。电脑繁忙时差距更大：系统任务管理器排序要等 2.5 秒，Argus 仍在 100 ms 以内。完整对比与测量条件见[与系统任务管理器对比](docs/start/comparison.md)。

## ✨ 特性

<table>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/processes-zh-CN-dark.svg"><img src="docs/images/features/processes-zh-CN-light.svg" width="390" alt="进程页从按应用视图切换到进程树，再搜索 code，筛选出 Visual Studio Code 及其子进程"></picture><br><b>进程</b>：按应用、进程树或列表查看，支持搜索、排序与结束进程树。可多选进程并批量结束或调整优先级。可能泄漏句柄或进程的程序会单独标出。</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/performance-zh-CN-dark.svg"><img src="docs/images/features/performance-zh-CN-light.svg" width="390" alt="性能页显示 CPU 利用率、速度、温度与功耗，以及每个性能核与能效核的曲线"></picture><br><b>性能</b>：CPU 每核心、频率、温度与功耗，以及内存、磁盘（含健康状况与 SMART 属性）、网络与 GPU</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/history-zh-CN-dark.svg"><img src="docs/images/features/history-zh-CN-light.svg" width="390" alt="在历史页的时间范围列表中选择 3 天，再先后单击曲线上的两个时段，下方列出各时段最忙的进程"></picture><br><b>历史回溯</b>：选择时间范围后单击曲线上的任意时刻，查看当时最忙的进程</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/files-zh-CN-dark.svg"><img src="docs/images/features/files-zh-CN-light.svg" width="390" alt="将表格文件拖入窗口后，对话框列出占用它的 Excel 与资源管理器，并结束其中一个进程"></picture><br><b>文件占用</b>：将文件或文件夹拖入窗口，列出占用它的进程</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/rules-zh-CN-dark.svg"><img src="docs/images/features/rules-zh-CN-light.svg" width="390" alt="右键单击 HandBrake，将优先级设为低，再开启效率模式"></picture><br><b>右键调整</b>：设置优先级、开启效率模式，或添加规则在每次启动时应用</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/ports-zh-CN-dark.svg"><img src="docs/images/features/ports-zh-CN-light.svg" width="390" alt="在连接页搜索 8080，找到监听该端口与连接该端口的进程，并断开连接"></picture><br><b>连接与端口</b>：按端口查找连接及所属进程，可直接断开</td>
</tr>
<tr>
<td colspan="2" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/features/ai-zh-CN-dark.svg"><img src="docs/images/features/ai-zh-CN-light.svg" width="806" alt="AI 客户端询问昨天下午电脑为何变卡，经 MCP 调用 Argus 的两个工具后作答；旁边的 Argus 历史页标出 15:05–15:20，并列出这段时间最忙的进程"></picture><br><b>AI 访问</b>：本机的 AI 客户端可通过 MCP 只读查询进程、性能、历史记录、服务与启动项，默认关闭（<a href="docs/guide/settings/ai-access.md">使用说明</a>）</td>
</tr>
</table>

<table>
<tr>
<td width="50%" valign="top"><b>服务与启动项</b><br>启停、删除服务，修改启动类型；启用、禁用或删除启动项。启动页包含非系统计划任务，可按位置筛选。</td>
<td width="50%" valign="top"><b>托盘与监控</b><br>托盘图标实时显示 CPU 占用，桌面监控与任务栏监控常驻显示读数；<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> 随时显示或隐藏窗口</td>
</tr>
<tr>
<td width="50%" valign="top"><b>替换任务管理器</b><br>可<a href="docs/architecture/task-manager.md">替换系统任务管理器</a>并响应 <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd>；可运行新任务、重新启动资源管理器。运行新任务时可选择五种运行身份。</td>
<td width="50%" valign="top"><b>外观与语言</b><br>Mica 材质，跟随系统强调色与深浅主题；支持 14 种界面语言</td>
</tr>
<tr>
<td width="50%" valign="top"><b>应用内更新</b><br>便携版后台下载并校验 SHA-256，重启时替换；Scoop 版提示使用 <code>scoop update</code></td>
<td width="50%" valign="top"><b>权限与隐私</b><br>标准权限即可查看全部进程；特权服务与管理员运行可按需开启。不含使用遥测与自动崩溃上报（<a href="PRIVACY.md#简体中文">隐私策略</a>）</td>
</tr>
</table>

<sub>以上为示意动画，可在 [官方网站](https://argustask.com/) 直接交互体验。</sub>

## 📦 下载

本分支是 [Ray-lea/Argus](https://github.com/Ray-lea/Argus) 的 fork，以绿色便携版和 Scoop 方式分发，发布在 [portable-releases](https://github.com/iceblyte/portable-releases)。当前版本 0.8.0 见[发布页面](https://github.com/iceblyte/portable-releases/releases/tag/argus-v0.8.0)与[溯源说明](https://github.com/iceblyte/portable-releases/blob/main/apps/argus/PROVENANCE.md)。

- 绿色便携版：解压 `argus-v<版本>-windows-x64.zip` 即用，数据保存在程序旁的 `data` 文件夹，支持应用内更新（校验 `SHA256SUMS.txt`）；
- Scoop：

```powershell
scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket
scoop install iceblyte/argus
```

<a id="便携版说明"></a>
`SHA256SUMS.txt` 列出压缩包与对应源码归档 `argus-v<版本>-source.zip` 的 SHA-256。数据位置、开机自启快捷方式、更新方式、权限提示与卸载说明见[安装与更新](docs/start/install.md)。

## 💻 系统要求

- **操作系统**：Windows 10 22H2（内部版本 19045）及以上版本（含 Windows 11）；本分支发布的便携版仅提供 x64 构建（源码支持 x64 与 ARM64 架构）
- **图形**：支持 DirectX 11 的图形设备与驱动

已验证的系统版本、功能差异与权限要求详见[兼容范围](docs/guide/hardware-data.md#系统兼容范围)。

## 🔑 快捷键

| 操作 | 按键 |
| --- | --- |
| 切换页面 | <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>Ctrl</kbd>+<kbd>9</kbd> |
| 下一个 / 上一个页面 | <kbd>Ctrl</kbd>+<kbd>Tab</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd> |
| 搜索进程 | <kbd>Ctrl</kbd>+<kbd>F</kbd> |
| 临时暂停刷新 | 按住 <kbd>Ctrl</kbd>，松开后恢复（进程页、性能页） |
| 打开详细信息 | <kbd>Enter</kbd> |
| 结束进程 | <kbd>Alt</kbd>+<kbd>E</kbd> 或 <kbd>Delete</kbd>（<kbd>Shift</kbd>+<kbd>Delete</kbd> 跳过确认） |
| 显示或隐藏窗口（全局） | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> |

完整按键列表可在“设置 → 快捷键 → 查看快捷键”中查看，更多操作说明请参阅[使用指南](docs/guide/README.md)。

## 📚 文档

本分支的便携版与 Scoop 差异以仓库内文档为准，上游项目的[在线文档](https://argustask.com/docs/)（含稳定版与开发版）亦可参考。

| 文档 | 内容概览 |
| --- | --- |
| [入门](docs/start/quick-start.md) | 快速入门、Argus 简介、安装与更新、与系统任务管理器的对比 |
| [使用指南](docs/guide/README.md) | 界面与操作、后台常驻与快捷键、设置说明、硬件数据的来源与限制 |
| [开发指南](docs/development/README.md) | 开发环境与命令、构建与缓存机制、性能基线与测量方法 |
| [架构](docs/architecture/README.md) | 系统分层与数据流、技术栈选型、各模块职责 |
| [设计](docs/design/README.md) | 设计原则、曲线动画实现、窗口外观与材质 |
| [已知问题](docs/known-issues.md) | 当前版本的已知限制 |
| [更新日志](changelog/zh-CN.md) | 历次版本的详细变更 |

## 💬 交流与反馈

[![GitHub 讨论区](https://img.shields.io/badge/GitHub-%E8%AE%A8%E8%AE%BA%E5%8C%BA-181717?logo=github&logoColor=white)](https://github.com/Ray-lea/Argus/discussions) [![QQ 群 453803497](https://img.shields.io/badge/QQ%20%E7%BE%A4-453803497-12B7F5?logo=qq&logoColor=white)](https://qm.qq.com/q/97YqJAQRNK) [![Telegram 频道 @argustask](https://img.shields.io/badge/Telegram-%40argustask-26A5E4?logo=telegram&logoColor=white)](https://t.me/argustask)

使用问题可在 [GitHub 讨论区](https://github.com/Ray-lea/Argus/discussions/categories/q-a)提问。也欢迎加入 QQ 群反馈问题、提出建议或交流使用心得，或加入 Telegram 频道获取版本更新与项目动态。也可通过应用内“关于 → 加入 QQ 群”或“关于 → 加入频道”打开。

## 🔧 从源码构建

构建前需准备以下环境：

- Rust `stable-x86_64-pc-windows-msvc` 或 `stable-aarch64-pc-windows-msvc` 工具链（1.100.0 及以上）
- Node.js 26.15.0 及以上的 26.x 版本（亦支持 24.24.0 及以上的 24.x LTS）与 pnpm 12.29.0
- Visual Studio Build Tools（勾选“使用 C++ 的桌面开发”工作负载）

在仓库根目录下使用 PowerShell 运行：

```powershell
.\start.bat           # 开发模式：Rust 与资源文件修改后自动编译并重启，编译失败时保留当前实例
.\start.bat build     # 发布构建：生成 target\release\argus.exe
```

代码检查、打包便携版（`pnpm package:portable`）与清理缓存等更多命令，请参阅[开发指南](docs/development/README.md)。

## 🤝 参与贡献

欢迎提交问题与拉取请求，参与前请先阅读[贡献指南](.github/CONTRIBUTING.md)。安全漏洞请按[安全策略](.github/SECURITY.md)私下报告。

## 🧭 路线图

已发布的变化见[更新日志](changelog/zh-CN.md)，后续计划见[路线图](docs/roadmap.md)。当前工作包括以下两项。

- [ ] **硬件传感器扩展**：基于官方 PawnIO 驱动持续扩大消费级硬件的传感器覆盖范围（当前支持见[硬件支持范围](docs/guide/hardware-data.md)）
- [ ] **快捷键扩展**：区分左右修饰键，支持仅由修饰键或两个普通键组成的组合

<a id="code-signing-policy"></a>

## 🔐 代码签名策略（Code signing policy）

本分支发布的便携版未进行 Windows 代码签名，请使用发布页的 `SHA256SUMS.txt` 校验下载文件，或从源码构建。上游项目的签名策略见 [Ray-lea/Argus](https://github.com/Ray-lea/Argus#code-signing-policy)。

应用内更新校验发布页的 SHA-256 校验和（`SHA256SUMS.txt`），不使用上游的 Minisign 发布密钥；Windows Authenticode 仅用于识别可执行文件的签名者。

- **隐私策略（Privacy policy）**：[简体中文](PRIVACY.md#简体中文) · [English](PRIVACY.md#english)。说明默认开启的更新检查、代理回退、按需下载 PawnIO、主动反馈及第三方服务的数据处理。

## 🙏 致谢

Argus 构建于以下开源项目之上，谨致谢忱：

| 项目 | 用途 |
| --- | --- |
| [GPUI Kit](https://gpui-kit.com/) | 原生桌面组件、窗口、表格与曲线 |
| [windows-rs](https://github.com/microsoft/windows-rs) | Windows 原生接口的 Rust 绑定 |
| [Biome](https://biomejs.dev/)、[NSIS](https://nsis.sourceforge.io/) | 开发检查与 Windows 打包 |
| [serde](https://serde.rs/)、[reqwest](https://github.com/seanmonstar/reqwest) 等 Rust crate | 序列化、网络请求等基础功能 |
| [PawnIO](https://pawnio.eu/)、[PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) | 可选内核传感器所用的签名驱动与采集模块 |
| [ZenStates-Core](https://github.com/irusanov/ZenStates-Core)、[LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)、[GNR-SMU](https://github.com/Kyworn/gnr-smu) | AMD SMU 表等 CPU 寄存器布局参考 |
| [Intel IGCL](https://github.com/intel/drivers.gpu.control-library)、[AMD ADL](https://github.com/GPUOpen-LibrariesAndSDKs/display-library) | 显卡遥测接口 |

全部第三方组件及其许可证声明见 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)。

感谢 [LINUX DO](https://linux.do/) 社区的支持。

<!-- supporters:start · node scripts/supporters.mjs -->
<p align="center">
  <a href="https://github.com/bronyaicu" target="_blank" rel="noopener"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/supporters/bronyaicu-zh-CN-dark.svg"><img src="docs/images/supporters/bronyaicu-zh-CN-light.svg" width="720" alt="项目支持 &amp; 特别致谢：bronyaicu"></picture></a>
</p>
<!-- supporters:end -->

## ⭐ Star 趋势与认可

如果 Argus 对日常使用有所帮助，欢迎在 GitHub 上点亮 Star。这是对项目最直接的支持，也能让更多人发现它。

<a href="https://www.star-history.com/#Ray-lea/Argus&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Ray-lea/Argus&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Ray-lea/Argus&type=Date" alt="Argus 的 Star 数量变化">
  </picture>
</a>

入选 [GPUI Kit 官方精选应用](https://gpui-kit.com/zh-CN/apps/)，并收录于阮一峰[《科技爱好者周刊》第 422 期](https://www.ruanyifeng.com/blog/2026/12/weekly-issue-422.html)。

<a href="https://next.ossinsight.io/widgets/official/compose-recent-active-contributors?repo_id=1415551131&limit=30" target="_blank" style="display: block" align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://next.ossinsight.io/widgets/official/compose-recent-active-contributors/thumbnail.png?repo_id=1415551131&limit=30&image_size=auto&color_scheme=dark" width="655" height="auto">
    <img alt="Active Contributors of Ray-lea/Argus - Last 28 days" src="https://next.ossinsight.io/widgets/official/compose-recent-active-contributors/thumbnail.png?repo_id=1415551131&limit=30&image_size=auto&color_scheme=light" width="655" height="auto">
  </picture>
</a>

<!-- Made with [OSS Insight](https://ossinsight.io/) -->

## 📄 许可证

Argus 是自由软件，依据 [GNU Affero General Public License](LICENSE) 第 3 版或任何更高版本（`AGPL-3.0-or-later`）发布。

<div align="center">
<br>
<sub>Argus · Windows 任务管理器 · © 2026 Argus contributors</sub>
</div>
