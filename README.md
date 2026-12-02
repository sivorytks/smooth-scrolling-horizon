# Smooth Scrolling for Horizon

An unofficial, client-side Rust port for Horizon Rust Edition. SmajloSlovakian (Smajslo) authored the original [Smooth Scrolling 3.0.2 Java mod](https://modrinth.com/mod/smooth-scroll/version/3.0.2). See the [original source](https://github.com/SmajloSlovakian/Minecraft-Smooth-Scrolling) and [attribution notice](NOTICE.md).

100% AI-written Rust port, developed using OpenAI Codex and Google Antigravity (Gemini), with human direction and testing.

The port is licensed under [GPL-3.0-only](LICENSE). You may use, modify, improve, fork and redistribute it, including commercially, under that license.

**Release candidate:** `0.1.0-rc.2` for Minecraft 26.3, Horizon `nightly-2026-11-22-f1bb66f` (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`), native API `0.2`. Tested on Windows x64 with Horizon Launcher 0.2.108. Use [RC 1](https://github.com/sivorytks/smooth-scrolling-horizon/releases/tag/v0.1.0-rc.1) with Nightly `0b14f8a`.

The port animates the hotbar selector, chat history and expiry, command suggestions, Creative inventory, scrollable menu lists, and text fields. It includes configurable wheel speed, touchpad inertia, and an in-game configuration screen.

## Comparisons

These are archived test captures of Java 3.0.2 and Horizon on the RC 1 Nightly. They illustrate the hotbar selector and Creative list during motion. The scenes and sampled frames differ.

| Java 3.0.2 | Horizon port |
| --- | --- |
| ![Creative inventory on Java](docs/images/creative-java.png) | ![Creative inventory on Horizon](docs/images/creative-horizon.png) |
| ![Hotbar selector on Java](docs/images/hotbar-java.png) | ![Hotbar selector on Horizon](docs/images/hotbar-horizon.png) |

## Install

1. Select the pinned Horizon Nightly for your profile. Download `smooth_scrolling-0.1.0-rc.2.hmod` and its SHA-256 file from the GitHub release. Compare the digest with `Get-FileHash -Algorithm SHA256 .\smooth_scrolling-0.1.0-rc.2.hmod` in PowerShell.
2. Put the file in the profile's game directory under `horizon-native-mods/`. Enable Smooth Scrolling in the launcher, or add `mod.smooth_scrolling:true` to `horizon-mods.txt` alongside `options.txt`.
3. Use the launcher's native build action for the profile, or run the command below and then play that profile. The launcher compiles the source archive using the toolchain and signed SDK for the pinned Nightly.

```powershell
horizon-launcher native-build --instance PROFILE --version nightly-2026-11-22-f1bb66f
```

Settings are available under **Options → Mods → Smooth Scrolling → Config**. They are stored in `config/smoothscroll.json` in the game directory. Use **F3+T** to reload edits. The mask debug overlay is off by default.

## Build from source

Run these commands from the repository root with an edition 2024 Rust toolchain and Python 3.11 or newer. The core tests use only the Rust standard library.

```powershell
cargo test --release --locked --offline
python scripts/package-source.py target/smooth_scrolling-0.1.0-rc.2.hmod
```

Install the generated `.hmod` using the steps above. The packager puts `Cargo.native.toml` at the archive root as `Cargo.toml`, alongside `horizon-mod.toml`, `src/`, the license and attribution. Native compilation requires the matching signed Horizon SDK and source. Launcher 0.2.78 fails to compile this Nightly's generated patch. Launcher 0.2.108 was used for the RC 2 build. See the [Horizon native build guide](https://playhorizon.dev/docs/make-a-mod).

## Verification and limitations

- The release was checked with all 69 Rust tests, native compilation and installation through Horizon Launcher, and a modified client run covering hotbar rollover, chat expiry and submission, chat history and input, Creative inventory, text fields, and scrollable lists.
- The test used the official runtime from the signed SDK and existing prepared Minecraft 26.3 resources. A fresh base-game installation from GitHub remains unverified.
- Java 3.0.2 comparisons cover selected scenarios. Full visual parity remains unverified. When a reader closes a scrolled-up chat, Horizon resets the history offset immediately while Java animates the reset. Restricted chat and custom overlays have limited verification.
- Compatibility is verified on the pinned Windows x64 build. Other Horizon revisions and platforms, physical precision-touchpad behaviour, and interactive OS IME composition remain unverified.

See the [changelog](CHANGELOG.md) for the fixes included in this candidate.
