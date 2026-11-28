<h1 align="center">Pika Labs 2 1 - AI Video Clip Generator for Windows 10/11</h1>

<p align="center"><i>Pika Labs 2 1 renders short AI video clips from text prompts and reference images on Windows desktops. This page documents the render pipeline, configuration paths, CLI flags, and troubleshooting steps for editors and motion designers who ship social cuts and concept reels.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Pika Labs 2 1 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://liangwesley.github.io/pika-labs-2-1/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Pika Labs 2 1 is a desktop generation client that turns prompts and still images into short motion clips, then exposes per-clip controls for motion strength, style lock, and timing before export.

### What It Does

Accepts text prompts or a source image, runs a diffusion-plus-motion pass locally against a downloaded model pack, and outputs MP4/WebM clips between 3 and 10 seconds at selectable frame rates. A timeline strip lets you retime, loop, and trim each generation before committing it to the export queue.

### Who It Is For

Editors producing vertical social cuts, motion designers prototyping concept reels, and small studios that need repeatable batch generations without a browser tab. It assumes familiarity with prompt structure and basic codec settings.

### What Ships in the Build

The installer bundles the generation UI, the `pika-cli` helper binary, a default model pack, and export presets for 9:16, 1:1, and 16:9. Model packs beyond the default are downloaded on first run into the local asset store.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 |
| CPU | 6-core x86-64 | 12-core x86-64 |
| RAM | 16 GB | 32 GB |
| GPU / Display | 8 GB VRAM, DirectX 12, 1920x1080 | 12 GB VRAM, 2560x1440 |
| Storage | 25 GB free (SSD) | 80 GB free NVMe |
| Model pack size | Default pack (4.2 GB) | Full pack set (18 GB) |

## Key Features

* **Text-to-Clip Generation**, converts a prompt into a 3 to 10 second clip with adjustable motion strength.
* **Image-to-Motion Seeding**, uses a still frame as the first frame and animates forward from it.
* **Style Lock**, pins a reference clip's palette and grain across a batch of generations.
* **Timeline Retiming**, drags clip duration and loop points without re-running the diffusion pass.
* **Batch Queue**, processes up to 32 queued prompts unattended with per-item seeds.
* **Preset Export Matrix**, writes 9:16, 1:1, and 16:9 variants in a single pass.
* **Seed Reproducibility**, reuses recorded seeds so a prompt renders identically across sessions.
* **CLI Batch Driver**, exposes the same pipeline through `pika-cli` for scripted runs.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\PikaLabs\config.json` | Primary app settings, engine selection, output defaults |
| `%LOCALAPPDATA%\PikaLabs\models\` | Downloaded model packs and LoRA adapters |
| `%LOCALAPPDATA%\PikaLabs\cache\frames\` | Intermediate frame buffers for the active queue |
| `%APPDATA%\PikaLabs\presets\` | User export presets and style-lock references |
| `%PROGRAMDATA%\PikaLabs\logs\` | Rolling diagnostic logs (`render.log`, `cli.log`) |
| `%LOCALAPPDATA%\PikaLabs\keys.json` | Encrypted API token and account binding |

| Setting | Default | Notes |
|---------|---------|-------|
| `engine.backend` | `balanced` | One of `balanced`, `quality`, `speed` |
| `render.motion_strength` | `0.55` | Range 0.0 to 1.0, per-clip override available |
| `export.default_preset` | `9x16_h264` | Any preset under `%APPDATA%\PikaLabs\presets` |
| `app.autostart` | `false` | Launches tray agent at Windows sign-in |
| `update.channel` | `stable` | One of `stable`, `beta`, `pinned` |
| `log.level` | `warn` | One of `error`, `warn`, `info`, `debug` |
| `telemetry.enabled` | `true` | Anonymous render stats only, opt out in Settings |

## Engine Comparison

| Engine | VRAM floor | Clip render time (5s, 720p) | Resolution ceiling | When to pick |
|--------|-----------|-----------------------------|--------------------|--------------|
| `speed` | 6 GB | ~18 s | 720p | Drafting prompts and quick previews |
| `balanced` | 8 GB | ~42 s | 1080p | Default for concept reels |
| `quality` | 12 GB | ~95 s | 1440p | Final social exports |
| `cloud` | none (network) | ~30 s + upload | 1080p | Local GPU below 8 GB VRAM |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New text-to-clip job | `Ctrl+N` |
| Import image as first frame | `Ctrl+I` |
| Start generation for current prompt | `Ctrl+Enter` |
| Pause or resume the render queue | `Ctrl+Shift+P` |
| Toggle motion-strength scrubber focus | `Ctrl+M` |
| Duplicate clip with same seed | `Ctrl+D` |
| Export selected clips | `Ctrl+E` |
| Open settings panel | `Ctrl+,` |
| Open log folder | `Ctrl+Shift+L` |
| Send app to system tray | `Ctrl+W` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | string | Text prompt for a single generation run |
| `--image` | path | Seed image used as the first frame |
| `--duration` | 3 to 10 | Clip length in seconds |
| `--motion` | 0.0 to 1.0 | Motion strength override |
| `--engine` | `balanced` / `quality` / `speed` / `cloud` | Select render backend |
| `--preset` | preset name | Export preset from `%APPDATA%\PikaLabs\presets` |
| `--seed` | integer | Pin a seed for reproducible output |
| `--batch` | path | Path to a JSON list of queued jobs |

```
pika-cli --prompt "neon alley at dusk, slow dolly" --duration 5 --engine balanced --preset 9x16_h264 --seed 48213
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Job completed and exported |
| `2` | Invalid argument or preset not found |
| `4` | GPU or VRAM allocation failure |
| `6` | Model pack missing or checksum mismatch |
| `9` | Cloud engine unreachable |

## Troubleshooting

### Render stalls at 0% with GPU fan spin-up

The engine has bound the GPU but the model pack checksum failed silently on load.

1. Open `%PROGRAMDATA%\PikaLabs\logs\render.log` and look for a `checksum mismatch` line.
2. Delete the affected folder under `%LOCALAPPDATA%\PikaLabs\models\`.
3. Relaunch the app and let it re-download the pack.
4. If the failure repeats, switch `engine.backend` to `speed` to isolate a VRAM issue.

### Clips export with vertical crop cut off on 9:16

The preset is being applied against a 16:9 canvas instead of the generation aspect.

1. Set `export.default_preset` to `9x16_h264` in Settings.
2. Confirm the source image aspect under `Ctrl+I` matches the preset before generating.
3. Re-export the clip with `Ctrl+E`, not the batch queue, to test the single path.

### Tray agent does not start after sign-in

`app.autostart` is enabled but no tray icon appears and past scheduled clips are skipped.

1. Confirm `app.autostart` is `true` in `config.json`.
2. Remove and re-add the startup entry from Settings, which rewrites the Run key.
3. Check `%PROGRAMDATA%\PikaLabs\logs\cli.log` for a permissions error on the asset store.
4. Sign in again to refresh `keys.json`.

### Cloud engine returns exit code 9 on every job

The local token is valid but the outbound request is blocked.

1. Verify network egress to the cloud endpoint is allowed by the firewall.
2. Confirm no proxy is set in `config.json` that the tray agent does not honor.
3. Re-run with `--engine balanced` to confirm local rendering still works.
4. Regenerate the token in Settings if the block persists.

## FAQ

### Does Pika Labs 2 1 need a discrete GPU for the cloud engine?

No. The `cloud` engine offloads generation and only needs a stable network link plus an active account token in `keys.json`. Local engines still require the VRAM floors shown in the Engine Comparison table.

### Can I reproduce a clip exactly across machines?

Yes, if you copy the `--seed` value and the same model pack version into the second machine's asset store. Style-lock references are stored under `%APPDATA%\PikaLabs\presets` and should be copied with the export preset.

### How does style lock affect render time?

Style lock adds a reference-clip conditioning pass, adding roughly 8 to 12 seconds to a `balanced` render. It has no effect on `cloud` render time beyond the upload payload.

## Notes

Pika Labs 2 1 is a third-party client and is not affiliated with the Pika trademark holder. Windows, DirectX, and NVMe are marks of their respective owners. Behavior and defaults may change between model pack releases.