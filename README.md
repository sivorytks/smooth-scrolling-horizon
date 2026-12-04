# Smooth Scrolling for Horizon

An unofficial, client-side Rust port for Horizon Rust Edition. SmajloSlovakian (Smajslo) authored the original [Smooth Scrolling 3.0.2 Java mod](https://modrinth.com/mod/smooth-scroll/version/3.0.2). See the [original source](https://github.com/SmajloSlovakian/Minecraft-Smooth-Scrolling) and [attribution notice](NOTICE.md).

100% AI-written Rust port, developed using OpenAI Codex and Google Antigravity (Gemini), with human direction and testing.

The port is licensed under [GPL-3.0-only](LICENSE). You may use, modify, improve, fork and redistribute it, including commercially, under that license.

**Current release:** `0.1.0` for Minecraft 26.3 (`nightly-2026-11-22-f1bb66f` primary pin `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` and `nightly-2026-11-18-0b14f8a` variant `0b14f8acfd97fa2c750e42795249dcc981178ca4`), native API `0.2`. Tested on Windows x64 with Horizon Launcher 0.2.108.

The port animates the hotbar selector, chat history and expiry, command suggestions, Creative inventory, classic menu lists, and text fields, and extends Smooth Scrolling 3.0.2 with **Universal Smooth Scrolling** across Horizon's exclusive settings, native menus, remaining vanilla screens, and compatible third-party mod pages. It includes configurable smoothness and speed, touchpad inertia, controller right-stick scrolling, a mod icon, and a full graphical in-game configuration screen localized in English and Russian.

## What's in 0.1.0

- **Universal Smooth Scrolling ([SCROLL_COVERAGE.md](SCROLL_COVERAGE.md))**:
  - Smooths Horizon's **Graphics** (General, Quality, Performance, Advanced, HDR, presets, search), **Controller Settings & Bindings & Radial Menu**, **Shader Packs & Pack Settings**, **Horizon Extras**, **PvP & HUD**, **Music Settings**, **AI Agent**, **Replay Studio**, **Installed Mods** (independent dual panels), **Mod Browser**, **Online Pack Browser**, **Resource Pack Options / Polytone**, and third-party mod settings built on Horizon's shared `OptionsUi`.
  - Extends vanilla coverage to **Game Rules**, **Superflat**, **Single-Biome (Buffet)**, **Missing Mods**, **Realms**, **Debug Options**, **Social Interactions**, **World Options / LAN**, **Statistics**, **Advancements (2D)**, **Server Links**, **Server Dialogs + nested MultiLineEdit**, **Code of Conduct**, **Loom**, and **Stonecutter**.
  - Supports **controller right-stick** and **keyboard focus auto-scroll**, instant scrollbar drag cancellation, precision touchpad bypass, and zero measurable frame-time overhead.
- **Graphical Settings Screen (`Options → Mods → Smooth Scrolling → Config`)**:
  - Exposes all **33** implemented settings grouped into **8** categories (**Hotbar**, **Chat**, **Creative Screen**, **Entry List**, **Text Input Field**, **Touchpad**, **Universal Smooth Scrolling**, **Misc**), with smooth self-scrolling, native sliders, toggles, localized hover/focus tooltips, individual **Reset** buttons, **Exit without saving** / **Save and exit**, keyboard navigation, and responsive layout across GUI scales (`1×`–`4×`).
  - Full **English** and **Russian** localization matching the selected Horizon client language.
- **Mod Icon & Metadata**:
  - Includes `icon.png` (`512×512`) in the `.hmod` package root, the in-game **Options → Mods** list & details panel, and the configuration screen header.
- **Voluntary Developer Support Card**:
  - Compact footer card linking to `https://www.donationalerts.com/r/sivorytks` via a two-step confirmation dialog (**Open in Browser** using Horizon's system-browser helper, **Copy Link**, or **Cancel**). Strictly voluntary with zero telemetry, automatic network requests, embedded browser, payment crates, or feature gating.

## In-game demos

### Creative inventory scrolling

![Smooth scrolling through the Creative inventory in Horizon](docs/images/creative-scrolling.gif)

### Hotbar selection

![The hotbar selector slides between slots in Horizon](docs/images/hotbar-selection.gif)

## Install

1. Download the asset for your Horizon Nightly from [the v0.1.0 release](https://github.com/sivorytks/smooth-scrolling-horizon/releases/tag/v0.1.0). Use `smooth_scrolling-0.1.0.hmod` for `nightly-2026-11-22-f1bb66f` or `smooth_scrolling-0.1.0-horizon-0b14f8a.hmod` for `nightly-2026-11-18-0b14f8a`. Compare the digest with `Get-FileHash -Algorithm SHA256 .\<asset>.hmod` in PowerShell.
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
python scripts/package-source.py target/smooth_scrolling-0.1.0.hmod
```

Install the generated `.hmod` using the steps above. The packager puts `Cargo.native.toml` at the archive root as `Cargo.toml`, alongside `horizon-mod.toml`, `icon.png`, `src/`, the license and attribution. Native compilation requires the matching signed Horizon SDK and source. Launcher 0.2.108 was used for both builds. See the [Horizon native build guide](https://playhorizon.dev/docs/make-a-mod).

## Verification and limitations

- Passed all 81 Rust tests (`79` unit + `2` integration, `0` warnings) and `cargo-horizon-mod check --json` for both `f1bb66f` and `0b14f8a`.
- Verified native builds (`native-f1bb66f-8eb20822b159` and `native-0b14f8a-cd524dab26ad`) and live in-game checks across Horizon Graphics, Controller right-stick scrolling, Controller Bindings, Horizon Extras, PvP & HUD, Installed Mods dual-panel, EN & RU Config UI, Key Binds, Statistics, and core 3.0.2 regressions (hotbar rollover, chat arrival, Creative bevel clipping).
- See [SCROLL_COVERAGE.md](SCROLL_COVERAGE.md) for the complete UI coverage matrix, live `horizon-ctl bench` performance numbers, and known limitations.
- Compatibility is verified on the pinned Windows x64 Nightlies (`f1bb66f` and `0b14f8a`). Other Horizon revisions and platforms, physical precision-touchpad behaviour, and interactive OS IME composition remain unverified.

See the [changelog](CHANGELOG.md) for the full list of changes.
