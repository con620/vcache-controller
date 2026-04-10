# vcache-controller

AMD Ryzen X3D V-Cache optimization tool for Windows.

Automatically assigns CPU affinity so your games run on V-Cache cores. On single-CCD X3D CPUs (7800X3D, 9800X3D), all cores have V-Cache. On dual-CCD X3D CPUs (7950X3D, 9950X3D), the tool restricts games to CCD0 where V-Cache resides.

## Why this tool?

- **Zero config:** Detects your X3D CPU and V-Cache CCD automatically. No manual core mask, no per-game CPU set editing. Register a game and forget about it.
- **Single exe, no runtime:** One portable `.exe` under 5MB. No .NET, no installer, no service. Drop it anywhere, run it, done.
- **X3D-focused:** Built specifically for 3D V-Cache. Knows which CCD has V-Cache on dual-CCD chips without you telling it.
- **Non-destructive:** Saves the original process affinity before applying V-Cache. On release or exit, the original state is restored — won't break your existing per-game settings.
- **Tray-resident:** Sits in the system tray. Green icon when V-Cache is active, gray when idle. Closes to tray, not to desktop.
- **Transparent:** MIT licensed, no telemetry, no ads, no update pings. SHA256 hash published with every release. Build from source if you prefer.

## Features

- **Auto-detection:** Detects V-Cache cores via Windows cache topology API (`GetLogicalProcessorInformation`), with heuristic fallback
- **Auto-apply:** Registered games are monitored and optimized automatically on launch
- **Priority control:** Reorder game list to set V-Cache priority when multiple games run
- **Multi-language:** English, Japanese, Chinese — auto-detected from system locale

## Supported CPUs

| CPU | CCD | V-Cache Cores | Status |
|-----|-----|--------------|--------|
| Ryzen 7 9800X3D | Single | All (8C/16T) | Tested |
| Ryzen 7 7800X3D | Single | All (8C/16T) | Supported |
| Ryzen 9 9950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 9 9900X3D | Dual | CCD0 (6C/12T) | Supported |
| Ryzen 9 7950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 7 9850X3D | Single | All (8C/16T) | Supported |

## Download

Download the latest `vcache-controller.exe` from [Releases](../../releases).

No installer needed — just run the exe.

## Usage

1. Launch `vcache-controller.exe` (admin rights required)
2. First run shows detected CPU and V-Cache configuration
3. Click "+ Add App" to register a game, or select from the running process list
4. Play your game — V-Cache affinity is applied automatically
5. The tool shows a tray icon: gray = idle, green = V-Cache active

## Note on CPU affinity

This tool uses `SetProcessAffinityMask` to pin games to V-Cache cores. This is a hard lock — the OS will not schedule the process on other cores. Most games work fine with this, but if you experience issues with a specific title, remove it from the list and the original affinity will be restored.

## Why admin rights?

Windows restricts `SetProcessAffinityMask` for processes owned by other users or elevated processes. Without admin rights, the tool cannot set CPU affinity for most games.

The executable is unsigned. You can verify the binary by checking the SHA256 hash published in each [Release](../../releases), or build from source (see below).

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
