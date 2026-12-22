# Data files and balance

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Roster](../rules/roster.md) · [Terrain](../rules/terrain.md) · [Buildings](../rules/buildings.md#prices) · [Economy](../rules/economy.md#provisional-and-deferred) · [Aircraft](../rules/aircraft.md) · [Health](../rules/health.md) · [Naval](../rules/naval.md) · [Transport](../rules/transport.md)

All items are **Default**.

## Data files

**13.40** Readable [RON](https://crates.io/crates/ron) files hold every value likely to change in balancing. Rules themselves stay in code.

| File | Holds |
| --- | --- |
| `units` | Movement class, movement, speed, AP, health, sight, weapons, price, supply, build time, producer, tier and abilities |
| `weapons` | Damage type, base damage, range, blast, direct or indirect, targets, overwatch range |
| `damage` | [Damage type table](../rules/combat.md#damage-types) |
| `terrain` | Movement costs, cover, line height and concealment |
| `buildings` | Health, price, AP, functions, supply and income |
| `match` | Cooldown, discounts, repair, rest and vote ticks, [presets](../rules/multiplayer.md#match-settings) and starting packages |
| `ai` | Levels and personalities |
| `text/en` | Every name and message, so other languages can follow |

- Units name abilities from a fixed list in code, such as capture, sonar or carry. A new ability needs code. A new unit using existing ones does not.
- Loading refuses unknown fields, missing names, values that do not fit [exact numbers](simulation.md#numbers), and broken links between files. Error messages name the file and line.
- Presentation values, such as models, sounds and animation lengths, sit in separate client files that cannot affect a match.
- The files are in [`crates/rules/data`](../../crates/rules/data). `units`, `weapons`, `damage`, `terrain` and the names for them in `text/en` exist since [stage 0](plan.md#stage-0--setup). `match` holds the cooldown, discounts and Rest limit since [stage 1](plan.md#stage-1--turn-order), and for now also the speed, AP and sight every building shares. For the other files the rules tables stay the only values. A [check](../../crates/rules/tests/docs.rs) compares `units`, `weapons`, `damage`, `terrain` and `match` with the tables in the [roster](../rules/roster.md), [combat](../rules/combat.md), [terrain](../rules/terrain.md) and [scheduling](../rules/scheduling.md) and fails on any difference. It also covers [AP](../rules/activation.md#provisional-roster) and [overwatch](../rules/overwatch.md#stance). Both change together, with approval.

## Changing balance

**13.41** The files ship inside the game. Playtest builds can load a replacement folder, and the lobby then shows **Custom values** to everyone.

- A fingerprint of all rules data is part of the lobby check, saves and replays. Everyone must match.
- A running or saved match [keeps its values](storage.md#versions). A change applies to new matches.
- Record each change with build and reason in the [testing register](../GAMEPLAY_CALLBACKS.md).
