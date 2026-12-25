# AGENTS.md — Gamma Utils development guide

**Read this file before touching anything in this repository.** It is the
single source of truth for the mod's design, the SDK facts it was built
against (with verification paths), and the rules agents must follow here.
Update it whenever the design, the SDK usage, or the verification status
changes.

## 1. What this mod is

A native Rust Horizon mod (`horizon-mod.toml` id `gamma_utils`, side `client`)
that adjusts the client's graphics brightness/gamma (`Options.gamma`, 0 to 2)
and toggles Horizon's extra fullbright mode. Both are client-side video
settings — nothing about the player is changed or spoofed, and nothing a
server can see is touched. One rebindable key (default F7) toggles fullbright.
An on-screen tag shows the current brightness and fullbright state.

## 2. Module map

| File | Role |
| --- | --- |
| `src/lib.rs` | The `Hooks` impl: registration, translations, tick heartbeat, toggle key, brightness/fullbright apply, lifecycle re-apply, HUD. Thin — all logic lives elsewhere. |
| `src/state.rs` | `ModState` + the per-tick logic (toggle edge, settings refresh, HUD text caching). Unit-tested. |
| `src/config.rs` | Every constant: setting keys/defaults/ranges, key names, translation keys. |
| `src/hud.rs` | The bottom-right "Gamma Utils …" tag (two rows, `Corners::place`-stacked). |
| `horizon-mod.toml` | Manifest: id `gamma_utils`, api `0.2`, side client, pinned `game`/`horizon`/`mixins` revs. |
| `.github/workflows/build.yml` | CI: SDK check, fmt, clippy `-D warnings`, tests, release build, auto-release + tag publish (modeled on Visible barriers / Freecam). |

## 3. The brightness mechanism (the core design)

**Brightness is applied through [`ClientHost::set_client_option`] with
[`ClientOption::Brightness`] and a [`ClientOptionValue::Float`]** — the same
code path the Options screen uses to change `Options.gamma`. It validates
range/choice and returns a `Result`; a refused value leaves the option
unchanged.

**Fullbright is Horizon's extra**, applied through
[`ClientHost::set_fullbright`]. It draws the world at full light regardless of
block light, unless the server holds it off (`settings.fullbright_held`).

Both methods are `#[access(ClientSetup)]` — they are only available during
`client_setup`. The mod therefore:

- Reads current settings at `client_setup` and applies brightness + fullbright
  so the next frame draws them.
- Re-applies brightness + fullbright on `client_level_load` and
  `client_player_clone` (new world / respawn / dimension change), so the
  player's preference carries into the new context.
- Toggles fullbright at runtime via the keybinding calling `set_fullbright` in
  `client_tick_pre` (this is a runtime phase call — if the SDK restricts it,
  the toggle degrades to only taking effect at the next setup).

`set_fullbright` is client-local, sends no packet, and is a no-op where the
server holds fullbright off. It is genuinely client-side.

## 4. Toggle key and settings

- **Toggle**: `host.is_down(MOD_ID, KEY_ID)` polled in `client_tick_pre` with
  edge detection (`is_down && !was_down` — one press flips, a hold never
  double-fires). Registered with `KeyConflictContext::InGame`, so it is inert
  while any screen is open (never fires while typing in chat). This respects
  the player's rebind.
- **Settings**: brightness (range 0.0–2.0, default 1.0) and fullbright
  (toggle, default false), refreshed each tick via typed reads
  (`setting_f64`/`setting_bool`). The game caches typed reads per key, so one
  read per tick is cheap and always current.

## 5. Lifecycle

- `client_level_load`: re-apply brightness + fullbright for the new world.
- `client_level_unload`: nothing to clean up — brightness is a client
  preference.
- `client_player_clone`: re-apply brightness + fullbright (respawn, dimension
  change, rejoin).
- `client_player_logging_in`: reset the toggle edge state.
- `client_player_logging_out`: nothing to clean up.

Active state is runtime-only: never persisted, never auto-enabled on login
(every lifecycle hook preserves settings but doesn't force-enable).

## 6. HUD

`render_gui_post` fires every frame the HUD shows while a player exists (also
with in-game screens open; not on the title screen; not under F1). The tag is
drawn bottom-right via `Corners::place` (stacks below other overlays, so no
overlap) + `draw.text` in GUI pixels, white with shadow, and is **skipped when
`host.native_corner_shown(Corner::BottomRight)`** (e.g. F3 occupying the
corner). The status line is rebuilt only when the rounded brightness (tenths)
or the fullbright flag changes — the per-frame path allocates nothing.

## 7. Verified SDK facts (and where they were verified)

All facts below were read from the pinned SDK/generated API, not guessed.
SDK root: `.horizon/sdk/` (fetched by `cargo horizon-mod check`, gitignored).

| Fact | Verified at |
| --- | --- |
| `set_client_option(&mut self, option: ClientOption, value: ClientOptionValue) -> Result<(), ClientOptionError>` — applies one validated vanilla option change, ClientSetup phase | `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/client_options.rs` (line 76), `generated/mod_api_generated_host.rs` |
| `ClientOption::Brightness` — "Brightness, 0 to 1" | `.horizon/sdk/api/crates/horizon-mod-vocab/src/client/types.rs` (line 408) |
| `ClientOptionValue::Float(f64)` — a decimal number | `.horizon/sdk/api/crates/horizon-mod-vocab/src/client/types.rs` (line 480) |
| `set_fullbright(&mut self, on: bool) -> bool` — turns fullbright on/off, ClientSetup phase | `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/client_options.rs` (line 120) |
| `graphics_options() -> ClientGraphicsOptions` — snapshot of graphics preferences, ClientSetup phase | `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/client_options.rs` (line 14) |
| `ClientGraphicsOptions.brightness: f32` — brightness, 0 to 1 | `.horizon/sdk/api/crates/horizon-mod-vocab/src/client/types.rs` (line 269) |
| `setting_f64(key) -> Option<f64>` / `setting_bool(key) -> Option<bool>` — typed setting reads, cached per key | `src/host/config.rs` |
| `is_down(mod_id, id)` respects rebinds; `KeyConflictContext::InGame` inert in screens | `src/host/client_input.rs` |
| `set_translations(code, &[(String,String)])` — runtime entries overlay packs | `src/host/config.rs` |
| HUD: `draw.text`, `text_width`, `Corners::place`, `native_corner_shown(Corner)` | `src/host/draw.rs`; `src/host/client_view.rs` |
| `#[access(ClientSetup)]` is a runtime phase check: only available during client setup | `horizon-mod-api-macros/src/lib.rs` (`host_area`); `src/world/phase.rs` |

**If you change any of this usage, re-verify and update this table.**

## 8. Threading and state

One `Mutex<ModState>` behind `&self` hooks; `lock()` recovers from poisoning
(`unwrap_or_else(PoisonError::into_inner)`) because the state holds no
invariants beyond itself. Hooks never nest and never call each other, so the
lock is never contended or held across hooks. Do not introduce locks inside
state, channels, or background tasks — the design is single-lock, synchronous.

## 9. Performance rules

- **No `unsafe`.** Ever.
- **No allocations in tick/render hot paths.** The only sanctioned allocation:
  the HUD status-line rebuild (only when the displayed value or fullbright
  flag changes). Everything else in `client_tick_pre`, `render_gui_post` is
  allocation-free.
- No blocking calls in render hooks; host reads are cheap lookups.
- Handle API `Result`/`Option` without panicking (`let _ = ...` on
  registration/translation results; `unwrap_or(default)` on setting reads).

## 10. Build, test, verify

```sh
cargo horizon-mod check                        # fetch pinned SDK (.horizon/), validate manifest + API usage
cargo fmt && cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test                                     # unit tests: toggle edge, HUD text caching
cargo horizon-mod build                        # target/horizon-mod/gamma_utils.hmod
```

All five pass as of the current tree.

## 11. Agent delegation rules

- **SDK/game-source questions** (does hook X exist, what does field Y mean,
  where is Z implemented): delegate to the `horizon-explorer` subagent with
  the question and the constraint "report verified facts with file paths and
  line numbers; do not guess". Its reports feed the §7 table.
- **Reviews of actual changes**: delegate to the `rust-reviewer` subagent on
  the real diff, asking for concrete findings with file:line, severity and
  fixes; fix confirmed issues before claiming done.
- Do not re-derive facts already in §7; if §7 and the SDK disagree, the SDK
  wins and §7 gets corrected.

## 12. Repository rules

- **Isolation**: everything lives in this directory. Never modify the Freecam
  mod or the Visible barriers mod (reference only), the Horizon checkout, or
  global OpenCode config/auth/MCP/plugins/workflows.
- **No commits or pushes without explicit user permission.**
- Keep `horizon-mod.toml`'s pinned revs untouched unless the user asks; the
  CI installs `cargo-horizon-mod` for exactly the pinned `native.horizon` rev.
- Manifest `capabilities = ["registries"]` is required by the manifest gate.
- Style: match the reference mod's conventions (doc comments explain *why*,
  constants in `config.rs`, `let _ =` on ignored Results, tests beside the
  code in `#[cfg(test)] mod tests`).
