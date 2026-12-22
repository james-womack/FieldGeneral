# Architecture

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Game design](../GAME_DESIGN.md) · [Implementation plan](plan.md)

Checked in the [Round 13 audit](../reviews/round-13-audit.md). One program part, the **host**, holds the truth. It runs inside the client for one device, on a player's computer online, or in the Dedicated Server. Everyone else, including AI, sees only filtered views.

```mermaid
flowchart LR
  P[Client screens] -- commands --> S
  A[AI] -- commands --> S
  S[session: clocks, votes, order] --> M[sim: true state]
  M -- events --> F[filter]
  F -- view for this seat --> P
  F -- view for this seat --> A
  S --> D[(saves, replays)]
```

Online, a relay sits between clients and host and cannot read what it carries.

## Topics

| Topic | Decisions |
| --- | --- |
| [Platforms, versions and workspace](platform.md) | 13.1–13.4 |
| [Simulation](simulation.md) | 13.5–13.15 |
| [Hidden information](information.md) | 13.16–13.20 |
| [Online play](online.md) | 13.21–13.27, 13.49 |
| [Saves, replays and maps](storage.md) | 13.28–13.33 |
| [AI](ai.md) | 13.34–13.37 |
| [Recovery and stalemate](endings.md) | 13.38–13.39 |
| [Data files and balance](content.md) | 13.40–13.41 |
| [Client and assets](client.md) | 13.42–13.46 |
| [Tests, targets and releases](delivery.md) | 13.47–13.48, 13.50–13.52 |

## Data ownership

Each item has one owner. Others receive copies.

| Data | Owner, the only part that changes it | Who may read it |
| --- | --- | --- |
| True match state, match seed | `sim` | `filter`, `session`, `store` |
| What each side knows | `sim` | `filter`, for that side only |
| Held events, frozen forecast | `filter`, stored by `session` | That viewer, on release |
| Clocks, pauses, seats and keys | `session` | Each player as the rules allow |
| Order of commands | `session` | `sim` |
| AI memory, plans and AI seeds | `session`, changed by that seat's `ai` | That AI |
| Shown view | `filter` | That client, `ai` seat |
| Camera, selection, speed, settings | `client` | Nobody else |
| Map files and versions | `maps` | Editor, `session` |
| Balance values | Data files through `rules` | All, read only |
| Sealed copy, takeover order, lobby code | Relay, which cannot open the copy | New host, only as [written](online.md#when-the-host-leaves) |
| Copy key | Host | Seats in the match, never the relay |

## Interfaces

Sketches of meaning, not code to copy.

| Interface | Takes | Gives |
| --- | --- | --- |
| `sim.start` | Map, balance values, seats, settings, seeds | State, events |
| `sim.apply` | State, one [match command](simulation.md#what-is-recorded) | New state and events, or a rejection from known facts |
| `sim.fingerprint` | State | One value for comparing computers |
| `filter.view` | State, viewer | Complete view, for joining and reconnecting |
| `filter.release` | New events, viewer's queue | Shown events now due |
| `rules.route`, `lines`, `damage`, `threat` | Any known or true board | Same calculation for simulation, previews, Rest and AI |
| `ai.plan`, `ai.choose` | Memory, view, level, seed, step budget | Plan, or one command |
| `session.submit` | Player key, command or session request | Accepted, or a reason they may know |
| `session.tick_clocks` | Real time passed | Closed groups, takeovers, votes ended |
| `store.save`, `load` | Match and session records | One checked file |
| `maps.check` | Map | [Errors and warnings](../rules/maps.md#validation) |

## Life of a move

1. The client previews a route from its view and sends it.
2. `session` checks the seat, group and number, and puts it in order.
3. `sim` moves the unit step by step on the true board, with every sighting, shot or contact, and records events.
4. In a player-hosted match the host sends a sealed record to the relay.
5. `filter` gives the mover and teammates the move now. Opponents' parts wait for commitment.
6. The client plays it with its pauses while `session` holds the turn timer.
7. At End, `sim` commits the group and checks results. `filter` releases what opponents saw, and `session` saves.
