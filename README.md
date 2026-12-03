# Smooth Scrolling for Horizon

An unofficial, client-side Rust port for Horizon Rust Edition. SmajloSlovakian (Smajslo) authored the original [Smooth Scrolling 3.0.2 Java mod](https://modrinth.com/mod/smooth-scroll/version/3.0.2). See the [original source](https://github.com/SmajloSlovakian/Minecraft-Smooth-Scrolling) and [attribution notice](NOTICE.md).

100% AI-written Rust port, developed using OpenAI Codex and Google Antigravity (Gemini), with human direction and testing.

The port is licensed under [GPL-3.0-only](LICENSE). You may use, modify, improve, fork and redistribute it, including commercially, under that license.

**Release candidate:** `0.1.0-rc.3` for Minecraft 26.3 (`nightly-2026-11-22-f1bb66f` primary pin `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` and `nightly-2026-11-18-0b14f8a` variant `0b14f8acfd97fa2c750e42795249dcc981178ca4`), native API `0.2`. Tested on Windows x64 with Horizon Launcher 0.2.108 (`f1bb66f`) and Launcher 0.2.78 (`0b14f8a`).

The port animates the hotbar selector, chat history and expiry, command suggestions, Creative inventory, scrollable menu lists, and text fields. It includes configurable wheel speed, touchpad inertia, a mod icon, and a full graphical in-game configuration screen localized in English and Russian.

## What's in 0.1.0-rc.3

- **Graphical Settings Screen (`Options → Mods → Smooth Scrolling → Config`)**:
  - Exposes all 24 implemented settings grouped into 7 categories (**Hotbar**, **Chat**, **Creative Screen**, **Entry List**, **Text Input Field**, **Touchpad**, **Misc**).
  - Native sliders, toggles, localized hover/focus tooltips, individual **Reset** buttons, **Save and exit** / **Exit without saving**, mouse-wheel + draggable scrollbar scrolling, keyboard navigation, and responsive layout across GUI scales (`1×`–`4×`).
  - Full **English** and **Russian** localization matching the selected Horizon client language.
- **Mod Icon & Metadata**:
  - Includes `icon.png` (`512×512`) in the `.hmod` package root, the in-game **Options → Mods** list & details panel, and the configuration screen header.
- **Voluntary Developer Support Card**:
  - Compact footer card linking to `https://www.donationalerts.com/r/sivorytks` via a two-step confirmation dialog (**Open in Browser** using Horizon's system-browser helper, **Copy Link**, or **Cancel**). Strictly voluntary with zero telemetry, automatic network requests, embedded browser, payment crates, or feature gating.

## Comparisons

These are archived test captures of Java 3.0.2 and Horizon on the RC 1 Nightly. They illustrate the hotbar selector and Creative list during motion. The scenes and sampled frames differ.

| Java 3.0.2 | Horizon port |
| --- | --- |
| ![Creative inventory on Java](docs/images/creative-java.png) | ![Creative inventory on Horizon](docs/images/creative-horizon.png) |
| ![Hotbar selector on Java](docs/images/hotbar-java.png) | ![Hotbar selector on Horizon](docs/images/hotbar-horizon.png) |

## Install

1. Select the asset matching your Horizon Nightly (`smooth_scrolling-0.1.0-rc.3.hmod` for `nightly-2026-11-22-f1bb66f`, or `smooth_scrolling-0.1.0-rc.3-horizon-0b14f8a.hmod` for `nightly-2026-11-18-0b14f8a`). Compare the digest with `Get-FileHash -Algorithm SHA256 .\<asset>.hmod` in PowerShell.
2. Put the `.hmod` in the profile's `horizon-native-mods/` folder. Enable Smooth Scrolling in the launcher, or add `mod.smooth_scrolling:true` to `horizon-mods.txt` alongside `options.txt`.
3. Use the launcher's **Build and play** / `native-build` action for your pinned Nightly:

```powershell
horizon-launcher native-build --instance PROFILE --version nightly-2026-11-22-f1bb66f
```

Settings are available under **Options → Mods → Smooth Scrolling → Config**. They are stored in `config/smoothscroll.json` in the game directory. Use **F3+T** to reload manual JSON edits. The mask debug overlay is off by default.

## Build from source

Run these commands from the repository root with an edition 2024 Rust toolchain and Python 3.11 or newer. The core tests use only the Rust standard library.

```powershell
cargo test --release --locked --offline
python scripts/package-source.py target/smooth_scrolling-0.1.0-rc.3.hmod
```

Install the generated `.hmod` using the steps above. The packager puts `Cargo.native.toml` at the archive root as `Cargo.toml`, alongside `horizon-mod.toml`, `icon.png`, `src/`, the license and attribution. Native compilation requires the matching signed Horizon SDK and source. Launcher 0.2.108 was used for the `f1bb66f` build and Launcher 0.2.78 for the `0b14f8a` build. See the [Horizon native build guide](https://playhorizon.dev/docs/make-a-mod).

## Verification and limitations

- Passed all 72 Rust tests (`70` unit + `2` integration, `0` warnings) and `cargo-horizon-mod check` for both `f1bb66f` and `0b14f8a`.
- Verified native builds (`native-f1bb66f-551a68eb6014` and `native-0b14f8a-5ffadeb99d05`) and live in-game execution covering the Mods icon, EN/RU Config UI (`1×` and `3×` GUI scales), Reset/Save/Cancel, DonationAlerts confirmation modal + clipboard copy, Hotbar rollover, Chat arrival, Creative mid-scroll bevel clipping (`0` overwritten bevel pixels), and Options → Language scrolling/search.
- The test used the official runtime from the signed SDK and existing prepared Minecraft 26.3 resources. A fresh base-game installation from GitHub remains unverified.
- Java 3.0.2 comparisons cover selected scenarios. Full visual parity remains unverified. When a reader closes a scrolled-up chat, Horizon resets the history offset immediately while Java animates the reset. Restricted chat and custom overlays have limited verification.
- Compatibility is verified on the pinned Windows x64 Nightlies (`f1bb66f` and `0b14f8a`). Other Horizon revisions and platforms, physical precision-touchpad behaviour, and interactive OS IME composition remain unverified.

See the [changelog](CHANGELOG.md) for the fixes included in this candidate.
