<h1 align="center">Sketch 93 Windows - Vector Design and UI Prototyping on Windows 10/11</h1>

<p align="center"><i>Sketch 93 Windows is a vector design environment for product designers, UI engineers, and icon authors working on Windows 10/11. This page documents the build's requirements, settings, shortcuts, CLI flags, and known failure modes for administrators and power users evaluating or deploying it.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Sketch 93 Windows on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://patnguy01.github.io/sketch-93-windows/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Sketch 93 Windows is a desktop vector editor that runs on Windows 10/11 and produces artboards, symbols, and shared-style libraries used across web and mobile deliverables. The sections below describe the shipping build rather than a hosted service.

### What It Does

Draws vector shapes and paths on infinite artboards, links symbols across documents so a single edit propagates, and exports sliced assets to SVG, PDF, PNG, and WebP. Shared styles cover fills, borders, shadows, and text attributes.

### Who It Is For

Interface designers maintaining component libraries, icon set authors who need consistent symbol overrides, and design-ops users who need deterministic export presets for handoff. It assumes some familiarity with vector editing conventions.

### What Ships in the Build

The installer bundles the editor binary, a headless `sketch-cli` helper for export and inspection jobs, a default document template, and a symbol-library starter file. No cloud account is required to open or save local documents.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 build 1909 (x64) | Windows 11 22H2 or later |
| CPU | 2-core x64, SSE4.2 | 4-core x64, 3.0 GHz |
| RAM | 8 GB | 16 GB for multi-artboard libraries |
| GPU or display | 1280x800, DirectX 11 | 1920x1080 or higher, GPU-accelerated canvas |
| Storage | 4 GB free on system volume | 20 GB free, SSD, separate scratch drive |
| Document history | 250 MB autosave cache | 2 GB autosave cache for large symbol trees |

## Key Features

* **Artboards** , lay out multiple pages and screen sizes inside one document with per-artboard export presets.
* **Symbols and Overrides** , nest reusable components and override text, image, and nested-symbol values per instance.
* **Shared Styles** , apply a single fill, border, or text style token across layers and documents.
* **Vector Boolean Ops** , union, subtract, intersect, and difference paths while retaining editable geometry.
* **Slice Export** , mark layers as slices and batch-export to SVG, PDF, PNG, and WebP at named scale factors.
* **`sketch-cli` Helper** , run headless export and symbol-diff jobs from scripts and CI runners.
* **Autosave and Versions** , write rotating autosaves on an interval and restore prior document states from local history.
* **Color Variables** , bind fills and borders to document-level color swatches that survive export.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Sketch93\preferences.json` | User preferences, canvas rendering flags, autosave interval |
| `%LOCALAPPDATA%\Sketch93\Autosave\` | Rotating autosave snapshots and crash recovery files |
| `%APPDATA%\Sketch93\Libraries\` | Installed symbol libraries and shared-style bundles |
| `%APPDATA%\Sketch93\Plugins\` | User plugin bundles and their manifest files |
| `%PROGRAMDATA%\Sketch93\Presets\` | Machine-wide export presets and default document template |
| `%LOCALAPPDATA%\Sketch93\Logs\` | Rotating application and `sketch-cli` logs |

| Setting | Default | Notes |
|---------|---------|-------|
| `canvas.gpuAcceleration` | `true` | Disable if artifacts appear on older DirectX 11 drivers |
| `autosave.intervalSeconds` | `300` | Accepts 30 to 3600; lower for large symbol trees |
| `autosave.maxCacheMb` | `250` | Raise to 2048 for libraries over 50 MB |
| `update.channel` | `stable` | `stable`, `beta`, or `pinned` to block updates |
| `telemetry.usage` | `on` | Set to `off` to disable anonymous usage counters |
| `logging.level` | `warn` | `error`, `warn`, `info`, `debug`; `debug` grows logs fast |
| `startup.launchAtLogin` | `false` | Registered through the Run key when enabled |

## Format Comparison

| Format | Vector fidelity | Raster output | Export speed (50 slices) | When to pick |
|--------|-----------------|---------------|--------------------------|--------------|
| SVG | Full, editable | No | ~1.2 s | Web icons and inline graphics |
| PDF | Full, flattened text optional | No | ~2.8 s | Print and design handoff |
| PNG | None | Yes, lossless | ~4.1 s | UI assets at @1x, @2x, @3x |
| WebP | None | Yes, lossy or lossless | ~5.6 s | Smaller payloads for web assets |
| Sketch document | Full, editable | No | N/A | Source handoff to another Sketch user |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New document | `Ctrl+N` |
| New artboard | `A` then drag, or `Ctrl+Shift+A` |
| Create symbol from selection | `Ctrl+Alt+K` |
| Insert symbol instance | `Ctrl+Shift+K` |
| Group selection | `Ctrl+G` |
| Boolean union | `Ctrl+Alt+U` |
| Export selected slices | `Ctrl+Shift+E` |
| Toggle pixels grid | `Ctrl+'` |
| Open preferences | `Ctrl+,` |
| Pan canvas | Hold `Space` and drag |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--export` | `<path.sketch>` | Export a document using its stored presets |
| `--format` | `svg`, `pdf`, `png`, `webp` | Override the output format |
| `--scales` | `1,2,3` | Comma-separated scale factors for raster output |
| `--slice` | `<name>` | Limit export to a named slice; repeatable |
| `--out` | `<directory>` | Output directory, defaults to document folder |
| `--diff-symbols` | `<base.sketch>` | Report symbol and style drift against a base file |
| `--log-level` | `error`, `warn`, `info`, `debug` | Override logging for this invocation only |
| `--no-telemetry` | none | Disable telemetry for the run |

```bash
sketch-cli --export "C:\Design\icons.sketch" --format svg --slice nav --out "C:\Build\assets" --no-telemetry
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Export or inspection completed successfully |
| `2` | Document could not be parsed or is corrupt |
| `3` | Named slice or preset not found |
| `4` | Output directory not writable |
| `5` | License or activation check failed |

## Troubleshooting

### Canvas Renders Black or Flickers

The GPU canvas fails to composite, usually on outdated DirectX 11 drivers or hybrid-graphics laptops.
1. Set `canvas.gpuAcceleration` to `false` in `%LOCALAPPDATA%\Sketch93\preferences.json` and restart.
2. Update the integrated and discrete GPU drivers from the vendor site.
3. Force Sketch to launch on the discrete GPU using Windows Graphics Settings.
4. If the flicker persists, run `sketch-cli --log-level debug` to capture renderer output in `%LOCALAPPDATA%\Sketch93\Logs`.

### Autosave Recovery Not Offered After Crash

A crash occurs but no recovery prompt appears on next launch.
1. Confirm `%LOCALAPPDATA%\Sketch93\Autosave\` contains `.sketchautosave` files.
2. Check that `autosave.intervalSeconds` is set to a positive value.
3. Open the newest `.sketchautosave` file via File > Open to force a recovery.
4. If files are missing, verify disk free space exceeds `autosave.maxCacheMb`.

### Symbol Overrides Lost After Library Update

Updating a shared library resets text or image overrides on placed instances.
1. Close the document and back up the `.sketch` file first.
2. Run `sketch-cli --diff-symbols <base.sketch>` to list symbols whose IDs changed.
3. Restore the prior library from `%APPDATA%\Sketch93\Libraries\` versions.
4. Only update libraries whose symbol IDs match; rename-triggered ID changes drop overrides.

### `sketch-cli` Exits With Code 3 in CI

The export job fails on the build agent even though the document opens locally.
1. Verify the slice name exactly matches the layer name in the document, including case.
2. List available slices with `sketch-cli --export <file> --slice-dry-run`.
3. Ensure the `.sketch` file is committed as binary and not line-ending converted by git.
4. Run with `--log-level debug` to confirm which preset lookup failed.

## FAQ

### Does placing symbol instances increase document size significantly?

Symbol instances store only override deltas, so a document with hundreds of instances grows far more slowly than duplicating layers. Library-linked symbols keep the definition outside the document.

### Can `sketch-cli` run on a build agent without a display?

Yes. The helper runs in headless mode and does not require a rendered canvas for export or symbol diffing, provided the GPU acceleration flag is disabled.

### Are shared styles inherited across nested symbols?

Text and fill styles cascade into nested symbols only when the inner layer has no local style override. Set an override explicitly to break inheritance for a given instance.

## Notes

Sketch is a trademark of Sketch B.V. Sketch 93 Windows is an independent Windows build and is not published by Sketch B.V. File format behavior and preferences follow the documented build; verify vendor documentation before redistributing plugin bundles.