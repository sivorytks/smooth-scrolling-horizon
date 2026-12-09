<p align="center"><img src="icon.png" width="96" alt="Smooth Scrolling icon"></p>

<h1 align="center">Smooth Scrolling for Horizon</h1>

<p align="center">Smooth scrolling and UI animations for Horizon Rust Edition.</p>

<p align="center">
  <a href="https://github.com/sivorytks/smooth-scrolling-horizon/releases/tag/v0.1.1">Download v0.1.1</a> ·
  <a href="#compatibility">Compatibility</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/sivorytks/smooth-scrolling-horizon/issues/new/choose">Report a bug</a>
</p>

## What's new in 0.1.1

- Fixed shorter mouse-wheel steps in automatically supported settings pages, including GUI Tween and Horizon graphics and controller settings. They now use the configured Entry List step.
- Kept the same easing, touchpad behavior, controller input, and classic-list scrolling.
- Verified on Horizon Nightly `0b14f8a` alongside GUI Tween `0.1.0-beta.1`.

The port also animates the hotbar, chat, command suggestions, Creative inventory, and text fields. See the [screen coverage list](SCROLL_COVERAGE.md) for details.

## In-game demos

### Creative inventory scrolling

![Smooth scrolling through the Creative inventory in Horizon](docs/images/creative-scrolling.gif)

### Hotbar selection

![The hotbar selector slides between slots in Horizon](docs/images/hotbar-selection.gif)

## Compatibility

These source packages target exact Horizon Nightlies. Verified on Windows x64 with Minecraft 26.3 and Horizon Launcher 0.2.108.

| Horizon Nightly | Download |
| --- | --- |
| Dec 6, `11cd443` | smooth_scrolling-0.1.1-horizon-11cd443.hmod (built from this repository; package with `scripts/package-source.py`) |
| Nov 22, `f1bb66f` | [smooth_scrolling-0.1.0.hmod](https://github.com/sivorytks/smooth-scrolling-horizon/releases/download/v0.1.0/smooth_scrolling-0.1.0.hmod) |
| Nov 18, `0b14f8a` | [smooth_scrolling-0.1.1-horizon-0b14f8a.hmod](https://github.com/sivorytks/smooth-scrolling-horizon/releases/download/v0.1.1/smooth_scrolling-0.1.1-horizon-0b14f8a.hmod) |

Full visual parity with the Java mod, other Horizon revisions and platforms, physical precision touchpads, and interactive OS IME remain unverified.

## Install

1. Download one `.hmod` matching your profile's Nightly. Compare its hash with the `SHA256SUMS` from the same release.
2. Put it in your profile's `horizon-native-mods/` folder and enable Smooth Scrolling in Horizon Launcher.
3. Choose **Build and play**. The launcher needs the matching signed Horizon SDK and source.

In-game settings are under **Options → Mods → Smooth Scrolling → Config** in English and Russian. They are saved to `config/smoothscroll.json`. Use **F3+T** to reload manual edits.

## Build from source

Use Rust with edition 2024 support and Python 3.11 or newer.

```powershell
cargo test --release --locked --offline
python scripts/package-source.py target/smooth_scrolling-0.1.1-horizon-0b14f8a.hmod
```

The packager uses the native manifest and the primary Horizon pin. See the [Horizon native mod guide](https://playhorizon.dev/docs/make-a-mod) for the build and installation workflow.

## Credits and license

An unofficial client-side Rust port of [Smooth Scrolling 3.0.2](https://modrinth.com/mod/smooth-scroll/version/3.0.2), originally written for Java by SmajloSlovakian (Smajslo). See the [original source](https://github.com/SmajloSlovakian/Minecraft-Smooth-Scrolling) and the [attribution notice](NOTICE.md). The port is licensed under [GPL-3.0-only](LICENSE).

100% AI-written Rust port, developed using OpenAI Codex and Google Antigravity (Gemini), with human direction and testing.
