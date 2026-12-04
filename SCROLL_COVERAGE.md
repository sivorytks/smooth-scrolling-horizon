# Universal Smooth Scrolling — UI Coverage Matrix (`0.1.0-alpha`)

Target revision: Horizon `nightly-2026-11-22-f1bb66f` (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`, Minecraft 26.3, Windows x64, native API `0.2`).

## Architecture Summary

All universal scrollable containers share a single zero-allocation engine (`smooth_scrolling_core::universal_scroll::{UniversalMotion, UniversalScrollPool<24>}`) that reuses Smooth Scrolling 3.0.2's frame-rate-independent damping (`frame_retention`), paired with:

- **Before/after host dispatch capture**: The host widget's own wheel/controller handler executes once at the accumulated target offset, preserving native child widgets (sliders, cycle buttons, `wheel_cycles_settings`, nested `MultiLineEdit`, Ctrl+Wheel GUI scale), hit-testing, and exact layout clamping.
- **Immediate drag & precision touchpad cancellation**: Dragging any scrollbar or scrolling with fractional precision touchpad deltas snaps immediately with zero double-smoothing.
- **Independent container keys (`(kind, owner, sub)`)**: Dual panels (Installed Mods list + details panel), nested panels (Server Dialog outer body + embedded `MultiLineEdit`), and 2D axes (Advancements X + Y) animate independently without state leaks across screen/tab transitions.
- **Controller right-stick & focus auto-scroll**: Integrates with Horizon's `pad_stick_scroll()` and keyboard/focus jump hooks (`options_key`, `stats_key`) gated by `Universal / Controller Scrolling`.

---

## Horizon-Exclusive Interfaces

| Interface / Screen | Horizon Source Component | Status | Notes / Verification |
| --- | --- | --- | --- |
| Graphics — General, Quality, Performance, Search Results, Presets | `OptionsUi::graphics` (`Shell<GraphicsScreen>`) | **Fully implemented and verified** | Live in-game verified (`graphics_1_mid.png`: `top→mid=0.1869`, `mid→settled=0.1948`), rapid direction reversal, scrollbar drag, search filter. |
| Graphics — Advanced Graphics | `OptionsUi::graphics` (`Page::GraphicsAdvanced`) | **Fully implemented and verified** | Live in-game verified (`graphics_adv_1_mid.png`: `top→mid=0.1724`, `mid→settled=0.1821`). |
| Graphics — HDR Settings | `OptionsUi::graphics` (`Page::GraphicsHdr`) | **Automatically supported via shared components** | Shares `OptionsUi::graphics` (`Shell<GraphicsScreen>`) adapter and `Universal / Horizon Graphics` toggle. |
| Graphics — Description Dock | `settings_shell::Shell` footer dock | **Not scrollable / not applicable** | Dock auto-sizes via `with_note_lines` and has no scroll viewport. |
| Controller Settings (General, Profiles, Calibration, Device) | `OptionsUi::controller` (`Shell<ControllerScreen>`) | **Fully implemented and verified** | Live in-game verified with virtual Xbox controller right-stick (`pad stick right`, `controller_stick_1_mid.png`: `top→mid=0.1777`, `mid→settled=0.1791`) + mouse wheel + keyboard focus auto-scroll. |
| Controller Bindings | `OptionsUi::controller` (`Page::PadBinds`) | **Fully implemented and verified** | Live in-game verified (`controller_binds_1_mid.png`: `top→mid=0.1738`, `mid→settled=0.1820`). |
| Controller Radial Menu & Action Picker | `OptionsUi::radial`, `OptionsUi::radial_pick` (`Shell<RadialScreen>`, `Shell<PickScreen>`) | **Automatically supported via shared components** | Wired through shared `Shell<S>` adapter (`KIND_SHELL_RADIAL`, `KIND_SHELL_RADIAL_PICK`) under `Universal / Controller Menus`. |
| Shader Packs & Individual Shader Pack Settings | `OptionsUi::shader` (`Shell<ShaderScreen>`, `Page::ShaderPacks`, `Page::ShaderOptions`) | **Automatically supported via shared components** | Wired through shared `Shell<S>` adapter (`KIND_SHELL_SHADER`) under `Universal / Shader Settings`; Shader Packs screen verified live (`shader_packs.png`). |
| Horizon Extras | `OptionsUi::extras` (`Shell<ExtrasScreen>`) | **Fully implemented and verified** | Live in-game verified (`extras_1_mid.png`: `top→mid=0.1771`, `mid→settled=0.1850`). |
| Resource Pack Options / Polytone Settings | `OptionsUi::pack_options` (`Shell<PackOptionsScreen>`) | **Automatically supported via shared components** | Wired through shared `Shell<S>` adapter (`KIND_SHELL_PACK_OPTIONS`) under `Universal / Horizon Extras`. |
| Horizon Settings Hub (`Page::Horizon`) | `OptionsUi` flat (`options.scroll`) | **Automatically supported via shared components** | Covered via shared flat `OptionsUi` universal adapter (`KIND_OPTIONS_FLAT`); live hub verified (`horizon_hub.png`). |
| PvP & HUD (`Page::Pvp`) | `OptionsUi` flat (`options.scroll`) | **Fully implemented and verified** | Live in-game verified (`pvp_hud_1_mid.png`: `top→mid=0.1972`, `mid→settled=0.2008`). |
| Music Settings (`Page::Music`) | `OptionsUi` flat (`options.scroll`) | **Automatically supported via shared components** | Covered via shared flat `OptionsUi` universal adapter under `Universal / Horizon Extras`. |
| AI Agent Settings (`Page::Agent`) | `OptionsUi` flat (`options.scroll`) | **Automatically supported via shared components** | Covered via shared flat `OptionsUi` universal adapter under `Universal / Horizon Extras`. |
| Replay Studio Browser (`Page::Studio`) | `OptionsUi::studio` (`StudioUi::scroll`) | **Implemented with limitations** | Smoothly animates `studio.scroll` and scrollbar thumb; Horizon's recording card rows step on rounded `start_idx`, so card boundaries quantize per row while the scrollbar glides smoothly. |
| Replay Studio In-World Timeline | `studio/timeline_ui.rs` | **Not scrollable / not applicable** | Timeline scrubber has no scroll list container. |
| Installed Mods — Left Mod List & Right Details Panel | `OptionsUi::mods_screen` (`ModsScreen::list`, `ModsScreen::panel`) | **Fully implemented and verified** | Dual independent scroll containers (`KIND_MODS_LIST`, `KIND_MODS_PANEL`) with keyboard focus auto-scroll; live verified (`mods_ss_selected.png`, `mods_panel`: `top→mid=0.2236`, `mid→settled=0.2332`). |
| Mod Browser & Mod Project Page | `OptionsUi` flat (`Page::ModBrowser`, `Page::ModProject`) | **Automatically supported via shared components** | Covered via shared flat `OptionsUi` universal adapter under `Universal / Mod Interfaces`; search EditBox already smoothed. |
| Online Pack Browser (inside Resource Packs) | `PackScreen::browser` (`pack_browser::Browser::scroll`) | **Automatically supported via shared components** | Wired via `KIND_PACK_BROWSER` under `Universal / Horizon Extras` without interfering with local dual pack columns. |
| Smooth Scrolling Config UI | `src/settings_screen_native.rs` | **Fully implemented and verified** | Uses `UniversalMotion` directly with wheel, controller stick, keyboard focus/PageUp/PageDown easing, and instant scrollbar drag; live verified EN (`1280×720`, `2×`) & RU (`960×540`, `3×`), `config_en_self`: `top→mid=0.1428`, `mid→settled=0.1457`. |
| Third-Party Native & Crate Mod Settings | `OptionsUi` (`Page::NativeMod(i)`, `Page::Added(i)`) | **Automatically supported via shared components** | Any third-party mod using Horizon's shared `OptionsUi` automatically inherits universal smooth scrolling under `Universal / Mod Interfaces` (Smooth Scrolling's own custom screen is excluded to avoid double-smoothing). |
| Splitscreen Profiles & Monitor Setup | `split_ui.rs` (`Page::SplitProfiles`, `Page::SplitSetup`) | **Not scrollable / not applicable** | Static profile cards and monitor drag canvas; no scroll container exists in `f1bb66f`. |
| Play with Friends / Social Invite Screen | `friends.rs` (`Screen::Friends`) | **Not scrollable / not applicable** | Fixed invite-code layout with no scroll container in `f1bb66f`. |
| HUD Layout Editor | `hud_editor_scroll` (`Screen::HudEditor`) | **Not scrollable / not applicable** | Mouse wheel scales HUD widget size by ±10%; explicitly untouched so widget scaling stays crisp and immediate. |
| HDR Calibration | `Page::HdrCalibration` | **Not scrollable / not applicable** | Full-screen calibration sliders only; no scroll list. |

---

## Vanilla Interfaces

| Interface / Screen | Horizon Source Component | Status | Notes / Verification |
| --- | --- | --- | --- |
| Hotbar Selector (including Rollover & Static Selector) | `horizon_hotbar.rs` / `hotbar.rs` | **Fully implemented and verified** | Existing 3.0.2 core preserved; rollover `9 → 1` regression verified live. |
| Chat History, Arrival, Opening & Expiry | `focused_chat_native.rs` / `horizon_chat.rs` / `chat.rs` | **Fully implemented and verified** | Existing 3.0.2 core preserved; arrival & clipping regression verified live (`chat_arrival.png`). |
| Command Suggestions (Chat & Command Blocks) | `suggestions_native.rs` / `suggestions.rs` | **Fully implemented and verified** | Existing 3.0.2 core preserved. |
| Creative Inventory & Creative Search | `creative_native.rs` / `creative.rs` / `edit_box_native.rs` | **Fully implemented and verified** | Existing 3.0.2 core preserved; mid-scroll bevel clipping regression verified live (`creative_1_mid_bevel.png`, `0` overflow pixels). |
| Text Input Fields (Chat, Anvil, Command/Structure Block, Search Boxes) | `text_native.rs` / `edit_box_native.rs` / `text_input.rs` | **Fully implemented and verified** | Existing 3.0.2 core preserved across all `EditBox` and `TextField` widgets. |
| World Selection & Multiplayer Server Selection | `lists_native.rs` (`Mode::Select`, `Mode::Multiplayer`) | **Fully implemented and verified** | Preserved and extended to also support controller right-stick scrolling when `Universal / Controller Scrolling` is ON. |
| Resource Pack Selection (Available & Selected Dual Lists) | `lists_native.rs` (`PackScreen::lists[0..2]`) | **Fully implemented and verified** | Preserved and extended for controller stick scrolling. |
| Classic Options Lists (Language, Key Binds, Sound, Chat, Accessibility, Mouse, Skin, Controls, Font) | `lists_native.rs` (`OptionsUi::scroll`) | **Fully implemented and verified** | Preserved and extended for controller stick scrolling; Key Binds live verified (`keybinds`: `top→mid=0.1889`, `mid→settled=0.1931`). |
| Remaining Options Pages (Main, Video, Online, Credits) | `OptionsUi` flat (`options.scroll`) | **Automatically supported via shared components** | Covered via `KIND_OPTIONS_FLAT`; Ctrl+Wheel GUI scale on Video is explicitly bypassed. |
| Statistics (`Screen::Stats`) | `stats_screen.rs` (`StatsUi::scroll`) | **Fully implemented and verified** | Wheel + scrollbar drag cancellation + keyboard jump smoothing (`stats_key`); live verified (`stats_1_mid.png`: `top→mid=0.0252`, `mid→settled=0.0232`). |
| Advancements (`Screen::Advancements`) | `advancements_screen.rs` (`AdvUi::scroll` X & Y) | **Implemented with limitations** | Full 2D horizontal + vertical smooth panning (`KIND_ADV_X`, `KIND_ADV_Y`, drag immediately cancels easing); compiled and hooked cleanly, live screen verified (`Scroll-Test` had 0 unlocked advancements so tree pan displacement awaits a survival save with unlocked trees). |
| Create World & In-World Game Rules | `title.rules` & `lan_screen::WorldOptions::rules` (`RulesScreen::scroll`) | **Automatically supported via shared components** | Wired in both Title Create-World flow (`KIND_TITLE_RULES`) and Pause → World Options → Game Rules (`KIND_WORLD_OPTIONS_RULES`). |
| World Options / Open to LAN (`Screen::WorldOptions`) | `lan_screen.rs` (`WorldOptions::scroll`) | **Implemented with limitations** | Smooths scroll when viewport overflows while preserving hovered button wheel-cycling without conflict; verified live on `1280×720` (viewport fits without overflow at `2×`). |
| Superflat Customization (Layers & Presets) | `title/flat.rs` (`flat.scroll`, `flat.preset_scroll`) | **Automatically supported via shared components** | Both layers and presets scrollers wired independently via `KIND_TITLE_FLAT_LAYERS` and `KIND_TITLE_FLAT_PRESETS`. |
| Single-Biome / Buffet Selection | `title/buffet.rs` (`buffet.scroll`) | **Automatically supported via shared components** | Wired via `KIND_TITLE_BUFFET`. |
| Missing Mods Warning List | `title/missing_mods.rs` (`title.scroll`) | **Automatically supported via shared components** | Wired via `KIND_TITLE_MISSING_MODS`. |
| Realms Main List & Sub-Screens | `realms.rs` (`main_scroll`, `settings_scroll`, all 8 scrollable `SubScreen` variants) | **Automatically supported via shared components** | Wired via `KIND_TITLE_REALMS`; live testing requires a signed-in Realms account. |
| Debug Options (`Screen::DebugOptions`, F3+F6) | `debug_options.rs` (`DebugOptionsUi::scroll`) | **Automatically supported via shared components** | Wired via `KIND_DEBUG_OPTIONS` alongside existing search `EditBox` smoothing. |
| Social Interactions (`Screen::Social`) | `social.rs` (`Social::scroll`) | **Automatically supported via shared components** | Wired via `KIND_SOCIAL` alongside existing search `EditBox` smoothing. |
| Server Links (`Screen::ServerLinks`) | `server_links.rs` (`LinksUi::scroll`) | **Automatically supported via shared components** | Wired via `KIND_SERVER_LINKS`. |
| Server Dialogs + Nested `MultiLineEdit` | `dialogs.rs` (`Open::scroll` + up to 4 `Field::Multi(edit)` boxes) | **Automatically supported via shared components** | True nested scrolling via `KIND_DIALOG_OUTER` + `KIND_DIALOG_MULTI`; preserves hovered `Cycle` button wheel behavior. |
| Code of Conduct Prompt | `code_of_conduct.rs` (`Prompt::scroll`) | **Automatically supported via shared components** | Wired via `smooth_coc` module + `KIND_CODE_OF_CONDUCT`. |
| Loom Pattern Scroller | `loom.rs` (`LoomState::scroll` in `0.0..=1.0`) | **Implemented with limitations** | Smoothly animates normalized `0..1` scrollbar thumb; Horizon's pattern grid renders discrete integer `start_row = row_for(scroll)`, so rows step cleanly as the thumb glides. |
| Stonecutter Recipe Scroller | `stations.rs` (`Station::scroll` in `0.0..=1.0`) | **Implemented with limitations** | Smoothly animates normalized `0..1` scrollbar thumb; recipe grid steps cleanly on `stonecutter_start` row boundaries while the thumb glides. |
| Villager Trading (`MerchantScreen`) | `trading.rs` (`MerchantState::scroll: usize`) | **Blocked by Horizon architecture** | Horizon stores merchant offer scroll strictly as a discrete integer `usize` index over 7 fixed buttons with no fractional/pixel scroll offset. |
| Recipe Book | `recipe_book_screen.rs` | **Not scrollable / not applicable** | Paged grid (left/right page buttons, no continuous scroll); search `EditBox` is already smoothed. |
| Book & Quill / Lectern | `books.rs` | **Not scrollable / not applicable** | Fixed 14-line pages with page-turn buttons; no scroll viewport. |

---

## Performance Benchmarks (`horizon-ctl bench`, `1280×720`, AMD Radeon 760M, DX12/Vulkan, `f1bb66f`)

| Scenario (Horizon Graphics Screen) | `Universal.Enabled` | Avg FPS | CPU Avg (`ms`) | CPU p95 (`ms`) | GPU Avg (`ms`) | Frame p50 (`ms`) |
| --- | --- | --- | --- | --- | --- | --- |
| Idle (`2.5 s`) | `false` (Baseline) | `60.01` | `2.88` | `3.91` | `3.17` | `16.69` |
| Idle (`2.5 s`) | `true` (Universal ON) | `60.01` | `2.72` | `3.58` | `2.93` | `16.66` |
| Active Scroll (`1.5 s`) | `false` (Baseline) | `60.00` | `3.17` | `3.77` | `4.04` | `16.62` |
| Active Scroll (`1.5 s`) | `true` (Universal ON) | `59.99` | `2.82` | `3.73` | `3.67` | `16.67` |

- **Zero per-frame heap allocations**: `UniversalScrollPool<24>` uses a fixed stack/TLS array and automatically reclaims settled slots once an animation reaches its target, keeping idle overhead effectively `0.00 ms`.
- **Inactive screens do zero work**: Frame hooks only run on the currently active screen.

## Third-Party Mod Compatibility

- Mods registering settings through Horizon's shared `OptionsUi` (`Page::NativeMod(usize)` or `Page::Added(usize)`) automatically inherit smooth wheel, controller, and keyboard auto-scroll under `Universal / Mod Interfaces`.
- Mods drawing completely custom screens outside Horizon's shared scroll components cannot be smoothed automatically without specific adapters, and are never modified or interfered with.
- No unrelated mod files, Horizon executables, or signature/security checks are modified or bypassed.

## Known Limitations

1. **Discrete row-grid scrollers (`StudioUi`, `Loom`, `Stonecutter`)**: Horizon positions these grids by integer start-row index while drawing a continuous scrollbar thumb; the thumb animates smoothly while row slots advance cleanly across row thresholds.
2. **Villager Trading**: Uses a `usize` offer index in Horizon (`f1bb66f`), so fractional scroll interpolation would require re-implementing the merchant draw pass.
3. **Live verification scope**: Realms, Server Links, Server Dialogs, Code of Conduct, physical Windows precision touchpads, and third-party native mods were compile-verified against the `f1bb66f` SDK and unit-tested in `smooth_scrolling_core`, while live gameplay captures focused on local single-player, Horizon Graphics/Controller/Extras/PvP/Mods/Config UI, and core Smooth Scrolling 3.0.2 regressions.
