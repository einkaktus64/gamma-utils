# Gamma Utils

A native Horizon mod that adjusts the game's brightness/gamma with fullbright
support and an on-screen display.

The mod scales the world's gamma (`Options.gamma`, 0 to 2) and can toggle
Horizon's extra fullbright mode, which draws the world at full light regardless
of block light. Both are client-side video settings — nothing about the player
is changed or spoofed, and nothing a server can see is touched.

## Install

Install through the Horizon launcher, or copy `gamma_utils.hmod` into your
`horizon-native-mods/` directory and enable it. The launcher builds the mod
against its own pinned Horizon build, so no manual toolchain setup is needed.

To build from source instead, see [Building](#building) below.

## Controls

| Key | Action |
| --- | --- |
| **F7** (default, rebindable) | Toggle fullbright on/off |

While fullbright or a non-vanilla brightness is active, a small **Gamma Utils**
tag showing the current brightness appears in the bottom-right corner of the
screen (hidden by F1 like the rest of the HUD, and skipped when F3's debug
overlay occupies that corner).

## Settings

Under **Options → Mod Settings → Gamma Utils**:

| Setting | Default | Range | What it does |
| --- | --- | --- | --- |
| Brightness | 1.0 | 0.0–2.0 | World brightness multiplier. 1.0 is vanilla, 0.0 is dark, above 1.0 brightens. |
| Fullbright | off | — | Draw the world at full light regardless of block light. |

The toggle key is under **Options → Controls → Gamma Utils** and is fully
rebindable. It stays inert while any screen is open, so it never fires while
typing in chat.

## Behavior notes (by design)

- **Brightness is a client video setting.** It changes how the world is drawn,
  not what is in the world. Other players see you and the world normally.
- **Fullbright is Horizon's extra.** It draws the world at full light unless
  the server holds it off (`settings.fullbright_held`). In single player and
  LAN it is fully client-controlled.
- **Client-side only.** No movement packet spoofing, no server position
  manipulation, nothing anti-cheat-adjacent.
- **Lifecycle-safe.** Brightness and fullbright are re-applied when a new
  world loads or the player respawns/changes dimension.

## Building

Requires Rust and the Horizon tooling; the pinned SDK is fetched automatically
into `.horizon/` (gitignored) by any `cargo horizon-mod` command:

```sh
cargo horizon-mod check   # fetch the pinned SDK, validate manifest + API usage
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test                # unit tests for the toggle/HUD logic
cargo horizon-mod build   # produces target/horizon-mod/gamma_utils.hmod
```

The mod is pure Rust with no `unsafe` and no runtime dependencies beyond the
pinned SDK's API crate. See `AGENTS.md` for the full development guide.
