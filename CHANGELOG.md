# Changelog

## 0.1.3

- The villager trade list and the startup loading screen's lists now scroll smoothly.
- Fixed smooth scrolling being switched off on nine settings pages when the wheel-cycles-settings option was on.
- Fewer settings layout rebuilds while scrolling.
- Steps aside on mod pages that handle their own scrolling, such as GUI Tween 0.1.2.

Known limitation: scrolling long settings lists, Key Binds in particular, still lowers 1% low FPS, because Horizon rebuilds the page layout on every scrolled frame.

Checked in game on Windows x64, Nightly `11cd443`. The startup loading screen was not checked.

## 0.1.2

- Added a package for Horizon Nightly 2026-12-06 (`11cd443`, commit `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`), the build the Horizon mod registry is pinned to.
- The title-screen frame hook now targets `Game::hud_layers_into`: in that build `hud_layers` is `#[cfg(test)]`-only and the mixin engine rejects it (`E_MIXIN_NOT_REPLACEABLE`). No other source change.
- The `0.1.1` release keeps the `0b14f8a` package.

## 0.1.1

- Fixed shorter mouse-wheel steps on automatically supported settings pages, including GUI Tween and Horizon's graphics and controller screens. These pages now use the configured Entry List step in GUI pixels.
- Universal Speed is applied once. Wheel controls, controller input, touchpad gestures, and classic-list adapters retain their existing behavior.

## 0.1.0 — 2026-12-04

- Extended smooth scrolling to Horizon settings, mod pages, and more vanilla menus, including two-axis movement in Advancements.
- Added right-stick scrolling, smooth keyboard focus movement, and a bilingual settings section with per-group toggles, speed, and smoothness.
- Kept scrollbar dragging and touchpad gestures immediate and preserved existing configuration files.
- See the [screen coverage list](SCROLL_COVERAGE.md) for examples and limits.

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
