# vcache-controller

AMD Ryzen X3D V-Cache optimization tool for Windows.

Automatically detects V-Cache CCD topology and assigns CPU affinity to ensure your games get the full benefit of 3D V-Cache.

## Features

- **Auto-detection:** Identifies V-Cache cores by L3 cache size (no manual configuration)
- **Auto-apply:** Registered games are monitored and optimized automatically on launch
- **Lightweight:** System tray resident, near-zero CPU usage
- **Simple:** Register a game once, forget about it
- **Priority control:** Reorder game list to set V-Cache priority
- **Free & open-source:** MIT license, no ads, no telemetry

## Supported CPUs

| CPU | Status |
|-----|--------|
| Ryzen 7 9800X3D | Tested |
| Ryzen 7 9850X3D | Supported (untested) |
| Ryzen 7 7800X3D | Supported |
| Ryzen 9 7950X3D | Supported |

## vs Process Lasso

| | vcache-controller | Process Lasso |
|---|---|---|
| Price | Free | $30+ |
| V-Cache auto-detect | Yes | No |
| Setup | Register game, done | Manual core configuration |
| Size | <5MB | ~50MB |

## Download

Download the latest `vcache-controller.exe` from [Releases](../../releases).

No installer needed - just run the exe.

## Usage

1. Launch `vcache-controller.exe` (admin rights required)
2. First run shows detected CPU and V-Cache configuration
3. Click "Add App" to register a game via file dialog
4. Play your game - V-Cache affinity is applied automatically
5. Tool runs in system tray - right-click for options

## Building from source

```bash
cargo build --release
```

Requires: Rust toolchain, Windows 10/11

## License

MIT
