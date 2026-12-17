# 安装与更新

本页说明 Argus 的系统要求、绿色便携版与 Scoop 版的区别，以及下载、安装、更新与卸载的方法和数据的保存位置。

## 系统要求

Argus 对系统与硬件的要求如下：

- 操作系统：Windows 10 22H2（内部版本 19045）及以上版本，包括 Windows 11；支持 x64 与 ARM64 架构。
- 图形：支持 DirectX 11 的图形设备与驱动。

各系统版本的功能差异与权限要求见[系统兼容范围](../guide/hardware-data.md#系统兼容范围)。

## 选择版本

本分支提供便携版压缩包，以及同一压缩包对应的 Scoop 安装方式（当前仅支持 Windows x64）：

| 版本 | 文件 | 特点 |
| --- | --- | --- |
| 绿色便携版 | `argus-v<版本>-windows-x64.zip` | 解压即用，数据保存在程序旁的 `data` 文件夹，应用内从 `portable-releases` 更新 |
| Scoop 版 | 同一压缩包 | 数据保存在 Scoop `persist\argus\data`，开始菜单快捷方式由 Scoop 创建，使用 `scoop update argus` 更新 |

绿色便携版不会在程序目录外写入设置、历史或日志；Delete 程序目录即卸载。特权服务、管理员运行、系统任务管理器替换与内核传感器在便携模式下默认关闭且不主动引导：手动启用会在程序目录外留下持久痕迹，删除便携目录不会清除，应用会在启用前弹出确认提示。开机自启使用当前账户 Startup 文件夹中的 `Argus.lnk`，不写注册表。

> [!WARNING]
> 绿色便携版放在标准用户可写的文件夹中时，启用特权服务或管理员运行仍存在被替换提权的风险，原因见[免安装版的风险](../guide/settings/permissions.md#免安装版的风险)。

## 下载与校验

版本发布在 [portable-releases](https://github.com/iceblyte/portable-releases)。每个版本附带 `SHA256SUMS.txt`，列出压缩包与对应源码归档的 SHA-256 校验值。

在 PowerShell 中运行命令计算 SHA-256，再与 `SHA256SUMS.txt` 中的值比较：

```powershell
Get-FileHash .\argus-v<版本>-windows-x64.zip -Algorithm SHA256
```

## 安装

绿色便携版直接解压到任意文件夹，运行其中的 `argus.exe`。压缩包包含单一顶层文件夹 `argus-v<版本>-windows-x64`，以及 `portable` 标记、`LICENSE` 与 `THIRD-PARTY-NOTICES.txt`。

Scoop 安装：

```powershell
scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket
scoop install iceblyte/argus
```

Scoop 会把当前版本链接到 `current`，并在 `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Scoop Apps\` 创建 `Argus.lnk`。

## 更新

便携版通过应用内更新升级到新版本：

- 自动检查在启动约 1 分钟后进行一次，此后每天一次，也可在**设置 → 更新**中手动检查。
- 从 `iceblyte/portable-releases` 的 `argus-v<版本>` 发布获取 `argus-v<版本>-windows-x64.zip` 与 `SHA256SUMS.txt`，校验 SHA-256 后下载到 `data\updates`。
- 单击**重启并更新**后 Argus 退出，替换程序文件并重新启动，`data`、设置与历史记录保留。

Scoop 安装由 Scoop 管理：应用内检查到新版本时只提示并展示 `scoop update argus`，不会自行下载或替换文件。

更新的设置与下载线路见[更新](../guide/settings/updates.md)，从 0.x 版本升级时的数据处理见[旧版升级与数据](../guide/settings/updates.md#旧版升级与数据)。

## 卸载

绿色便携版删除整个程序文件夹即可。若曾在设置中开启**登录 Windows 时启动**，同时删除 `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Argus.lnk`（手动启用过系统功能时还会留下下文所述的程序目录外数据）。

Scoop 卸载：

```powershell
scoop uninstall iceblyte/argus
```

卸载时会删除 `Scoop Apps\Argus.lnk` 与 Startup 中的 `Argus.lnk`，并可一并删除 `%USERPROFILE%\scoop\persist\argus\data`。

## 数据的位置

| 内容 | 绿色便携版 | Scoop 版 |
| --- | --- | --- |
| 设置与界面偏好 | `<程序目录>\data` | `%USERPROFILE%\scoop\persist\argus\data` |
| 历史记录 | `<程序目录>\data\history`，可在设置中更改 | `%USERPROFILE%\scoop\persist\argus\data\history` |
| 诊断日志 | `<程序目录>\data\logs\diagnostics` | `%USERPROFILE%\scoop\persist\argus\data\logs\diagnostics` |

诊断日志可在**关于**页打开所在的文件夹，报告问题时附上相关的日志。
