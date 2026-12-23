# Platforms, versions and workspace

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Match interface](../rules/interface.md)

**Default** items were settled without asking and approved for playtesting in the [Round 13 audit](../reviews/round-13-audit.md#decisions).

## Platforms

**13.1** Windows and Linux on 64-bit PCs for the first playtest, for [mouse, keyboard and gamepad](../rules/interface.md#inputs). macOS follows afterward. Keep all code portable meanwhile and add no Windows-only or Linux-only features.

- Steam Deck is expected to work through the Linux build and gamepad support, but is not a playtest target.
- No browser, phone or console version is planned.
- Declined for the playtest: macOS at once, which needs a Mac for testing and a yearly Apple developer membership. Linux only, which most testers could not play.

## Versions

**13.2 Default** Checked against official sources on 2026-12-22.

| Tool | Version | Reason |
| --- | --- | --- |
| [Bevy](https://crates.io/crates/bevy/0.20.1) | 0.20.1, released 2026-10-28 | Newest stable release, and already used by the [Abrams](../../asset-src/abrams/README.md) and other examples |
| [Rust](https://github.com/rust-lang/rust/blob/stable/RELEASES.md) | 1.100.1 stable, 2024 edition | Picked again at [stage 0](plan.md#stage-0--setup) on 2026-12-22 and still the newest stable release. 1.101 is announced for 2026-12-24. Bevy 0.20.1 needs at least 1.97.1 |
| [Blender](../../asset-src/abrams/README.md#edit-and-rebuild) | 5.3 | Used by the existing asset scripts |

- [`rust-toolchain.toml`](../../rust-toolchain.toml) pins the exact Rust version, and the lockfile is committed. Everyone and the build machine use the same ones.
- Bevy [warns](https://github.com/bevyengine/bevy/blob/v0.20.1/README.md) of breaking changes about every three months and expects a nearly current Rust. Update only between milestones, never during one, following its [migration guides](https://bevy.org/learn/migration-guides/). A bug fix release within 0.20 can be taken at any time.
- Only the client uses Bevy, so an engine update can never change match results.
- Add an outside crate only when it saves real work, and list the reason beside it. Avoid community Bevy plugins, since each one can delay an engine update.

| Outside crate | Used by | Reason |
| --- | --- | --- |
| `bevy` | `client` | The [engine](#versions). Its gamepad support is included |
| `bevy_hanabi` | `client` | Smoke, fire and dust as particles on the graphics card, which Bevy 0.20 lacks. The one community plugin, approved at stage 2. An engine update waits for its matching version |
| `ron` | `rules`, `maps`, `client` | Reads the [data files](content.md#data-files), [map files](storage.md#maps), the lists of models, the game's text and the player's settings |
| `serde` | All except `tools` | RON is built on it. Refuses unknown and missing fields without a hand-written reader. Approved at stage 0 |
| `postcard` | `store`, `session`, `net` | Turns saves and LAN messages into compact bytes through serde. Approved at stage 2 |
| `blake3` | `sim`, `store`, `session` | Also save checksums and new match seeds. The [tie priority](simulation.md#seeds) hash, also used for state fingerprints. Its `pure` setting leaves out assembly, so every computer runs the same code |

## One command

    cargo test --locked

This builds the workspace and runs every test and check, the same on Windows and Linux. The first run installs the pinned Rust through [rustup](https://rustup.rs). The [ban on hash maps, floating point, clocks, threads and system randomness](simulation.md#repeatable-results) is part of the build itself, so any build of `rules`, `sim`, `maps`, `view` or `filter` fails on them. It also refuses any dependency not listed for that crate. The code is in [`checks/banned.rs`](../../checks/banned.rs).

- [GitHub Actions](../../.github/workflows/check.yml) runs it on Windows and Linux for tags starting with `v`, as [decided at stage 0](delivery.md#tests). It is free while the repository is public.
- To check Windows between tags, install rustup and its C++ build tools on a Windows PC, clone the repository and run the command.
- To try more seeds, run `cargo run --release -p tools -- random 10000` for random matches or `twins 10000` for hidden twins.
- The asset examples are not part of it. Build each with `cargo build --locked` in its own folder.

## Workspace

**13.3 Default** One Cargo workspace, split so that the compiler enforces who may see what. Create each crate at the [milestone](../rounds/13.md) that first needs it. The asset examples keep their own separate workspaces.

| Crate | Contains | May use |
| --- | --- | --- |
| `rules` | IDs, exact numbers, unit and terrain definitions, **command types**, and shared calculations such as routes, lines, damage and threat | Nothing else here |
| `sim` | The true match state, checking and resolving commands, ticks and events | `rules` |
| `view` | What one player knows, the events shown to them, previews and overlays. Also the messages between a session and a device, which `session` and `net` share | `rules` |
| `filter` | Turns true state and events into each player's `view` | `rules`, `sim`, `view` |
| `ai` | AI decisions | `rules`, `view` |
| `maps` | Map files as text, checks, editing steps and the random generator | `rules` |
| `store` | Save and replay files, and the folder with the player's maps. Holds session and AI records as sealed blocks it does not read | `rules`, `sim`, `view`, `maps` |
| `session` | Runs one match: seats, clocks, votes, AI turns and saving | All above |
| `net` | Messages and connections | `rules`, `view`, `maps` |
| `server` | Online program without graphics | `session`, `net` |
| `client` | The Bevy game | `rules`, `session`, `net`, `view`, `maps` |
| `tools` | Command line for AI matches, replay checks, benchmarks and data checks | Any except `client` |

## Boundaries

**13.4 Default** The simulation is a plain Rust library with no Bevy, files, network, threads, clock or graphics. Given a state and a command it returns a new state and events, and nothing else affects it. This replaces the README's headless Bevy app.

- **Reason** Bevy may run systems in parallel, and its [0.20 notes](https://bevy.org/news/bevy-0-20/) describe the order of conflicting systems as "deterministically, but arbitrarily" chosen. Plain function calls remove that risk instead of managing it.
- `ai`, `net` and `client` all name commands, so the command types live in `rules` (**[N11](../reviews/round-13-audit.md#findings)**).
- `ai` cannot use `sim`, so it has no way to read hidden state. The compiler checks [fairness](../rules/ai.md#fairness) before any test does.
- A match on one device runs `session` on its own thread inside the client. The screens receive the same messages as online play, so there is one path to build and test.
- Client code that draws the board uses `view` only. Automated checks reject any use of `sim` there.
