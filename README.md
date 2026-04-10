# vcache-controller

AMD Ryzen X3D V-Cache optimization tool for Windows.

Automatically assigns CPU affinity so your games run on V-Cache cores. On single-CCD X3D CPUs (7800X3D, 9800X3D), all cores have V-Cache. On dual-CCD X3D CPUs (7950X3D, 9950X3D), the tool restricts games to CCD0 where V-Cache resides.

## Features

- **Auto-detection:** Detects V-Cache cores via Windows cache topology API (`GetLogicalProcessorInformation`), with heuristic fallback
- **Auto-apply:** Registered games are monitored and optimized automatically on launch
- **System tray:** Runs in background with tray icon — green when V-Cache is active
- **Simple:** Register a game once, forget about it
- **Priority control:** Reorder game list to set V-Cache priority when multiple games run
- **Affinity-safe:** Saves original process affinity and restores it on release
- **Free & open-source:** MIT license, no ads, no telemetry

## Supported CPUs

| CPU | CCD | V-Cache Cores | Status |
|-----|-----|--------------|--------|
| Ryzen 7 9800X3D | Single | All (8C/16T) | Tested |
| Ryzen 7 7800X3D | Single | All (8C/16T) | Supported |
| Ryzen 9 9950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 9 9900X3D | Dual | CCD0 (6C/12T) | Supported |
| Ryzen 9 7950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 7 9850X3D | Single | All (8C/16T) | Supported |

## Why admin rights?

This tool requires administrator privileges because Windows restricts `SetProcessAffinityMask` for processes owned by other users or elevated processes. Without admin rights, the tool cannot set CPU affinity for most games.

The executable is unsigned. You can verify the binary by checking the SHA256 hash published in each [Release](../../releases), or build from source (see below).

## vs Process Lasso

| | vcache-controller | Process Lasso |
|---|---|---|
| Price | Free | $30+ |
| V-Cache aware | Yes (auto CCD detection) | Manual core selection |
| Setup | Register game, done | Per-game core configuration |
| Size | <5MB | ~50MB |

## Download

Download the latest `vcache-controller.exe` from [Releases](../../releases).

No installer needed — just run the exe.

## Usage

1. Launch `vcache-controller.exe` (admin rights required)
2. First run shows detected CPU and V-Cache configuration
3. Click "+ Add App" to register a game, or select from the running process list
4. Play your game — V-Cache affinity is applied automatically
5. The tool shows a tray icon: gray = idle, green = V-Cache active

## Configuration

- **Config file:** `%APPDATA%\vcache-controller\config.json`
- **Autostart:** Toggle via system tray menu or delete the registry key at `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\vcache-controller`
- **Uninstall:** Delete `vcache-controller.exe` and optionally remove `%APPDATA%\vcache-controller\` and the autostart registry key

## Building from source

```bash
cargo build --release
```

Requires: Rust toolchain, Windows 10/11

The binary is at `target/release/vcache-controller.exe`.

## License

MIT
