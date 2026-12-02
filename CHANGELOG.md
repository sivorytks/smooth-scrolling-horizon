# Changelog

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
