# Changelog

## 0.1.0 — 2026-12-04

First stable release of Smooth Scrolling for Horizon, extending Smooth Scrolling 3.0.2 with Universal Smooth Scrolling across Horizon's exclusive settings, native menus, remaining vanilla screens, and compatible third-party mod screens.

- **Universal Scrolling Engine (`smooth_scrolling_core::universal_scroll`)**:
  - Added a reusable, frame-rate-independent `UniversalMotion` and zero-allocation fixed-capacity `UniversalScrollPool<24>` reusing Smooth Scrolling 3.0.2's exponential easing (`frame_retention`).
  - Supports independent per-container animation states, dual panels, nested scrollable areas, 2D (horizontal + vertical) panning, normalized (`0..1`) scrollers, rapid direction reversal, dynamic list clamping without overshoot, instant scrollbar drag cancellation, and precision touchpad bypass (zero double-smoothing).
- **Horizon-Exclusive UI Coverage**:
  - Added smooth scrolling to all 7 `settings_shell::Shell<S>` screens: **Graphics** (General, Quality, Performance, Advanced Graphics, HDR, presets, search results), **Controller Settings & Bindings**, **Radial Menu & Action Picker**, **Shader Packs & individual pack settings**, **Horizon Extras**, and **Resource Pack Options / Polytone**.
  - Added dual-panel independent smooth scrolling to **Installed Mods** (left list + right details panel), **Online Pack Browser**, **Replay Studio** browser, **Horizon Settings Hub**, **PvP & HUD**, **Music Settings**, **AI Agent**, **Mod Browser**, **Mod Project**, **Smooth Scrolling's own Config UI**, and third-party mod settings pages (`Page::NativeMod`, `Page::Added`).
  - Enabled smooth **controller right-stick** (`pad_stick_scroll`) and **keyboard/focus auto-scroll** across Horizon and vanilla menus.
- **Extended Vanilla Coverage**:
  - Added smooth scrolling to **Game Rules** (Create World & In-World), **Superflat** (Layers & Presets), **Single-Biome (Buffet)**, **Missing Mods**, **Realms** (main + sub-screens), **Debug Options (F3+F6)**, **Social Interactions**, **World Options / LAN**, **Statistics** (wheel + keyboard), **Advancements** (2D X+Y panning), **Server Links**, **Server Dialogs** (outer body + nested `MultiLineEdit`), **Code of Conduct**, **Loom**, **Stonecutter**, and remaining `OptionsUi` pages (`Main`, `Video`, `Online`, `Credits`).
  - Explicitly excluded non-scroll wheel bindings (`HudEditor` scaling, Ctrl+Wheel GUI scale, hovered sliders/cycle buttons).
- **Extended Configuration & Bilingual UI**:
  - Added the **Universal Smooth Scrolling** (`Универсальная плавная прокрутка`) category with 9 localized EN/RU controls (Master toggle, Horizon Graphics, Controller Menus, Shader Settings, Horizon Extras, Mod Interfaces, Controller Scrolling, Universal Smoothness, Animation Speed), bringing the Config UI to 33 controls across 8 categories while preserving `Format 2.7` backward compatibility and the existing DonationAlerts support card.
- **Verification & Documentation**:
  - Added `SCROLL_COVERAGE.md` with full interface classification and live `horizon-ctl bench` CPU/GPU/frame-time results showing zero measurable overhead (`60.01 fps`, CPU `2.72 ms` vs `2.88 ms` baseline).
  - Passed `81/81` Rust tests (`79` unit + `2` integration, `0` warnings), `cargo-horizon-mod check --json`, native build `native-f1bb66f-d62c5c832739`, and live EN (`1280×720`, `2×`) & RU (`960×540`, `3×`) gameplay verification.

## 0.1.0-rc.3 — 2026-12-03

- Completed the graphical in-game settings screen (**Options → Mods → Smooth Scrolling → Config**) supporting all 24 implemented port settings grouped across 7 categories, native sliders and toggles, localized tooltips, individual Reset buttons, Save/Exit without saving, mouse/keyboard/scrollbar navigation, and responsive GUI scaling (`1×`–`4×`).
- Added full English (`en_us`) and Russian (`ru_ru`) localization for the configuration UI and support confirmation dialog.
- Bundled the mod icon (`icon.png`, `512×512`) in `.hmod` packages, injected it into Horizon's in-game **Options → Mods** list and details panel (`mod_icon_info` return hook), and displayed it in the configuration screen header.
- Added a compact, voluntary developer support card for DonationAlerts (`https://www.donationalerts.com/r/sivorytks`) with a two-step confirmation dialog (system browser via Horizon's `desktop::open_uri`, copy-to-clipboard fallback, and Cancel; zero telemetry or automatic requests).
- Verified with 72 Rust tests, `cargo-horizon-mod check`, and live Windows x64 gameplay checks on both `nightly-2026-11-22-f1bb66f` and `nightly-2026-11-18-0b14f8a`.

## 0.1.0-rc.2

- Pin the native package to Horizon Nightly `nightly-2026-11-22-f1bb66f`, Minecraft 26.3.
- Use Horizon Launcher 0.2.108 to build the native function patch for this Nightly. This compatibility release keeps the RC 1 animation code.
- Keep RC 1 available for Horizon Nightly `0b14f8a`.


## 0.1.0-rc.1 — 2026-12-02

Candidate for the first public release of the unofficial Rust port of Smooth Scrolling 3.0.2 for Horizon.

- Smooth scrolling for the hotbar, chat, command suggestions, Creative inventory, supported menu lists, and text fields. Includes configurable speeds, touchpad inertia, and in-game settings.
- Fixed a flash immediately before a chat row expires. The mask stays in place until the disappearing text and background are fully clipped.
- Preserved the incoming chat row's animation through focus changes, including when a player submits a message from an open chat.
- Included the internal fixes for the settled chat scrollbar thumb and Creative slot bevel clipping.

Tested with Minecraft 26.3 on Windows x64 and Horizon Nightly `0b14f8a`. See [README.md](README.md) for compatibility and known limitations.

## Internal development

The alpha series and internal RC builds established native hooks, added support for additional screens, and tested selected behaviours against Java 3.0.2. The public RC incorporates that work and the later chat fixes.
