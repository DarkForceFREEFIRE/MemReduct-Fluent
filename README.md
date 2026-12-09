# Mem Reduct Fluent (Windows Reactor Edition)

A native Windows 10/11 memory monitoring and cleaning utility built in Rust with **Windows Reactor** (`windows-reactor`, WinUI 3 for Rust) and the **Windows Native API**. Inspired by the original [Mem Reduct](https://github.com/henrypp/memreduct) by Henry++, this project brings real-time memory diagnostics, system cache/list cleaning, automatic triggers, and a customizable GDI+ system tray indicator into a modern Fluent Design interface.

## Features

- **Real-Time Memory Monitoring**
  - **Physical Memory** usage, available, and total via `GlobalMemoryStatusEx`
  - **Page File** usage, available, and total via `NtQuerySystemInformation` (`SystemPagefileInformation`)
  - **System Working Set** usage, available, and peak via `NtQuerySystemInformation` (`SystemFileCacheInformation`)
- **All 8 Memory Cleaning Regions**
  - Working Set (`MemoryEmptyWorkingSets`)
  - System File Cache (`SystemFileCacheInformationEx`)
  - Standby List (without priority / Priority 0) (`MemoryPurgeLowPriorityStandbyList`)
  - Standby List (`MemoryPurgeStandbyList`)
  - Modified Page List (`MemoryFlushModifiedList`)
  - Modified File Cache (`FlushFileBuffers` across fixed local volumes)
  - Registry Cache (Windows 8.1+, `SystemRegistryReconciliationInformation`)
  - Combine Memory Lists (Windows 10+, `SystemCombinePhysicalMemoryInformation`)
  - Clean all enabled regions at once or trigger any individual region from the **Clean memory** split-button flyout.
- **Automatic Cleaning**
  - Trigger cleaning automatically when physical RAM exceeds a configurable percentage threshold.
  - Trigger cleaning periodically on a configurable minute interval.
- **Modern Fluent UI & Themes**
  - Compact icon-only `SelectorBar` navigation with tooltips.
  - Live switching between **System default**, **Light**, and **Dark** themes.
  - Selectable window backdrops: **Mica**, **Mica Alt**, **Acrylic**, or **Solid (None)**.
  - **Always on top** toggle and optional confirmation prompt before cleaning.
- **Customizable GDI+ System Tray Icon**
  - Anti-aliased vector rendering via `gdiplus.dll` using **Segoe UI** across native DPI icon sizes (16px, 20px, 24px, 32px).
  - Selectable icon shapes: **Fluent Rounded**, **Soft Pill**, **Circle**, and **Classic Square**.
  - Configurable text size (`Compact`, `Medium`, `Large`), bold stroke toggle, border toggle, transparent background mode, and color presets.
  - Configurable **Warning** and **Danger** RAM thresholds with custom colors.
  - Tray context menu for opening the window, cleaning memory, switching themes, and exiting.
- **Windows Integration**
  - One-click UAC elevation (`Elevate (Admin) to Clean Memory`) when running without administrator privileges.
  - **Start with Windows** integration via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with optional `--minimized` launch.
  - **Portable Mode**: store `memreduct.json` beside the executable instead of `%APPDATA%\MemReduct\memreduct.json`.

## Screenshot
<img width="362" height="476" alt="image" src="https://github.com/user-attachments/assets/8a983233-d356-42d9-804d-e1079ee17797" /> <img width="228" height="259" alt="image" src="https://github.com/user-attachments/assets/6f964e31-a56a-4b7a-a7ff-c5f155b717e5" />



## Project Structure

```text
memreduct-reactor/
├── Cargo.toml
├── build.rs                 # Optional self-contained Windows App Runtime staging
├── README.md
└── src/
    ├── main.rs              # Application bootstrap
    ├── app.rs               # Root Application state, tray icon lifecycle, timer & background cleaner
    ├── config.rs            # Persistent JSON configuration (AppData & Portable mode)
    ├── memory.rs            # Windows memory queries, privilege elevation, NtSetSystemInformation
    ├── startup.rs           # Registry Run startup integration and UAC relaunch helper
    ├── tray_icon.rs         # GDI+ anti-aliased multi-size .ico renderer
    └── ui/
        ├── mod.rs           # MainWindow component, icon-only SelectorBar, WindowVisuals
        ├── overview_tab.rs  # Memory meters, elevation prompt, Clean memory SplitButton + flyout
        ├── regions_tab.rs   # Cleaning region checkboxes and descriptions
        ├── autoclean_tab.rs # Threshold and interval auto-clean settings
        ├── tray_tab.rs      # Live tray icon preview and customization controls
        └── settings_tab.rs  # Theme, backdrop, startup, portable mode, and general options
```

## Prerequisites

- **OS**: Windows 10 (1809+) or Windows 11 (x64 / ARM64)
- **Toolchain**: Rust MSVC toolchain (`stable-x86_64-pc-windows-msvc`)
- **Build Tools**: Visual Studio Build Tools with the *Desktop development with C++* workload
- **Runtime**: Windows App Runtime 2.6.4 installed globally (for fast framework-dependent builds), or use a self-contained build for redistribution.

## Building and Running

### Fast Development Build (Framework-Dependent)

Uses the Windows App Runtime installed on your machine and compiles quickly:

```powershell
cargo run
```

### Release Build (Self-Contained for Sharing)

Stages the Windows App Runtime alongside the compiled executable so it can run on machines without the runtime preinstalled. The first self-contained build downloads and caches the runtime under `%LOCALAPPDATA%`:

```powershell
$env:SELF_CONTAINED = "1"
cargo build --release
```

After building, clear the variable in your terminal session so subsequent development builds remain fast:

```powershell
$env:SELF_CONTAINED = $null
```

When sharing the release binary from `target\release\`, distribute `memreduct-reactor.exe` together with the staged runtime files in that directory.

## Administrator Privileges

Cleaning system working sets, standby lists, modified lists, and volume file caches via `NtSetSystemInformation` requires **Administrator privileges** (`SeProfileSingleProcessPrivilege` and `SeIncreaseQuotaPrivilege`).

- When launched as a standard user, memory monitoring works normally and the primary action button prompts **Elevate (Admin) to Clean Memory**.
- Clicking it triggers a UAC prompt and relaunches the application with elevated privileges.

## Portable Mode

- Toggle **Portable mode** in the **Settings** tab, or create a `memreduct.json` file in the same directory as `memreduct-reactor.exe`.
- When disabled, settings are stored at `%APPDATA%\MemReduct\memreduct.json`.

## Credits

- **Henry++ (`henrypp`)** — Creator of the original [Mem Reduct](https://github.com/henrypp/memreduct) (GPL-3.0), whose architecture, Windows Native API memory-cleaning techniques, and user experience inspired this Rust implementation.
- **Microsoft** — Authors and maintainers of [`windows-reactor`](https://crates.io/crates/windows-reactor), `windows-sys`, and the Windows App SDK / WinUI 3 framework.
- **Gemini Hydrogen (Google AI)** — Assisted with architecture, Windows Native API (`ntdll` / `gdiplus` / Win32) integration, `windows-reactor` UI implementation, and iterative debugging.

## License

This project is inspired by Mem Reduct, which is licensed under the GNU General Public License v3.0 (GPL-3.0). If you distribute binaries or modified source code, ensure compliance with the applicable licenses of upstream dependencies and reference projects.

```

          /\_/\
         ( ^.^ )
         (")_(")    ¡Meeeww! Thank you for taking some time to read this 🐾

```
