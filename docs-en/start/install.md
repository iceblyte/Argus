# Installation and updates

This page covers Argus system requirements, the portable and Scoop editions, how to download, install, update, and uninstall Argus, and where data is stored.

## System requirements

Argus requires the following system and hardware environment:

- Operating system: Windows 10 22H2 (build 19045) or later, including Windows 11; supports both x64 and ARM64 architectures (this fork currently publishes Windows x64 portable builds only).
- Graphics: DirectX 11–capable graphics device and driver.

See [System compatibility](../guide/hardware-data.md#system-compatibility) for feature differences and permission requirements across Windows versions.

## Choosing a version

This branch provides a portable archive and the same archive through Scoop (Windows x64 only for now):

| Edition | Files | Highlights |
| --- | --- | --- |
| Green portable | `argus-v<version>-windows-x64.zip` | Unpack and run; data stays in the `data` folder beside the program; in-app updates from `portable-releases` |
| Scoop | Same archive | Data stays in Scoop's `persist\argus\data`; Scoop creates the Start menu shortcut; update with `scoop update argus` |

The green portable version does not write settings, history or logs outside the program folder; deleting the folder uninstalls it. The privileged service, Run as administrator, Task Manager replacement and kernel sensors are off by default in portable mode and are not promoted during onboarding: enabling one manually leaves persistent traces outside the program folder that deleting the portable folder will not remove, and Argus shows a confirmation dialog before enabling it. Start at sign-in uses `Argus.lnk` in the current account's Startup folder and writes no registry values.

> [!WARNING]
> Placing the green portable version in a folder writable by standard users still leaves a privilege-escalation risk via binary replacement when enabling the privileged service or Run as administrator; see [Risks of the portable version](../guide/settings/permissions.md#risks-of-the-portable-version).

## Download and verification

Releases are published in [portable-releases](https://github.com/iceblyte/portable-releases). Each release includes `SHA256SUMS.txt` with the SHA-256 checksums of the portable archive and the corresponding source archive.

Run the following command in PowerShell and compare the result with `SHA256SUMS.txt`:

```powershell
Get-FileHash .\argus-v<version>-windows-x64.zip -Algorithm SHA256
```

## Installing

Unzip the green portable archive into any folder and run `argus.exe`. The archive contains a single top-level folder `argus-v<version>-windows-x64`, plus the `portable` marker, `LICENSE` and `THIRD-PARTY-NOTICES.txt`.

Scoop install:

```powershell
scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket
scoop install iceblyte/argus
```

Scoop links the current version to `current` and creates `Argus.lnk` in `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Scoop Apps\`.

## Updating

The portable version upgrades through in-app updates:

- Automatic checks run about 1 minute after startup and once per day thereafter; you can also check manually in **Settings → Updates**.
- Argus fetches `argus-v<version>-windows-x64.zip` and `SHA256SUMS.txt` from the `argus-v<version>` release in `iceblyte/portable-releases`, verifies SHA-256, and downloads the archive to `data\updates`.
- Click **Restart and update**: Argus exits, replaces the program files and restarts; `data`, settings and history are kept.

Scoop installations are managed by Scoop: an in-app check only displays `scoop update argus` and never downloads or replaces files itself.

See [Updates](../guide/settings/updates.md) for update settings and download sources, and [Upgrading from older versions and data](../guide/settings/updates.md#upgrading-from-older-versions-and-data) for data handling when upgrading from 0.x releases.

## Uninstalling

To remove the green portable version, delete the whole program folder. If **Start when signing in to Windows** was enabled in Settings, also delete `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Argus.lnk` (manually enabled system features also leave data outside the program folder described below).

Scoop uninstall:

```powershell
scoop uninstall iceblyte/argus
```

Uninstalling removes `Scoop Apps\Argus.lnk` and `Argus.lnk` in Startup, and can also remove `%USERPROFILE%\scoop\persist\argus\data`.

## Data locations

| Data | Green portable | Scoop |
| --- | --- | --- |
| Settings and UI preferences | `<program folder>\data` | `%USERPROFILE%\scoop\persist\argus\data` |
| History records | `<program folder>\data\history` (changeable in Settings) | `%USERPROFILE%\scoop\persist\argus\data\history` |
| Diagnostic logs | `<program folder>\data\logs\diagnostics` | `%USERPROFILE%\scoop\persist\argus\data\logs\diagnostics` |

You can open the diagnostic logs folder from the **About** page and attach the relevant logs when reporting an issue.
