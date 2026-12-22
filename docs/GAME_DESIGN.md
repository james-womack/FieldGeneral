# Game design document

[Index](INDEX.md) · [Rules by topic](design-decisions.md) · [Architecture](architecture/overview.md) · [Implementation plan](architecture/plan.md)

Checked in the [Round 13 audit](reviews/round-13-audit.md). A short guide to the whole game. The linked rules decide every detail, and values are provisional.

## The game

Field General is a turn-based strategy game for one to eight players, alone, on a shared device or online. Players command ground, sea and air units on a cartoon-style 3D grid. Every unit and building has its own place in time, so speed and saved effort decide who acts next. Hills and valleys decide who sees whom.

**What should stand out**

- **Time is a resource.** Doing less now means [acting again sooner](rules/scheduling.md#delay).
- **Information is a weapon.** Fog hides units, orders and even that a turn took place. [Nothing leaks](rules/interface.md#cues-and-hidden-information) through sound, camera or timing beyond what the rules allow.
- **No dice.** [Damage is certain](rules/combat.md#damage). Surprise comes from what players cannot see.
- **AI plays fair.** It has the [same information and money](rules/ai.md#fairness) as a person.

## A turn

1. The next [group](rules/scheduling.md#groups) becomes active: one player's visible actors on the same tick, together.
2. Income arrives. Actors with nothing to do, or set to [Rest](rules/scheduling.md#rest), skip.
3. Units spend [1–3 AP](rules/activation.md) to move, attack, watch, capture, build, carry or repair. Buildings [order units](rules/production.md), upgrade, repair or scan.
4. Moves can be [undone](rules/commitment.md) until they reveal an enemy, draw fire or something permanent depends on them.
5. **End** or the timer commits the group. Each actor's delay follows from its speed and AP left.

## Systems

| System | In short | Rules |
| --- | --- | --- |
| Movement | Square tiles, three ground classes, contact with hidden blockers | [Movement](rules/movement.md) · [Terrain](rules/terrain.md) |
| Sight | Height, forests and ridges. Last seen map of everything out of view | [Lines](rules/lines.md) · [Fog](rules/visibility.md) |
| Combat | Eight damage types against six armor classes, cover, blasts | [Combat](rules/combat.md) · [Overwatch](rules/overwatch.md) · [Health](rules/health.md) |
| Domains | Aircraft and Carriers, ships and submarines, land, sea and air transport | [Air](rules/aircraft.md) · [Naval](rules/naval.md) · [Transport](rules/transport.md) |
| Economy | One currency from HQ, Refineries and held Oil Wells. Cities raise supply | [Economy](rules/economy.md) · [Supply](rules/supply.md) |
| Bases | Engineers build anywhere suitable. One advanced tier per producer | [Buildings](rules/buildings.md) · [Deployment](rules/deployment.md) |
| Units | 35 units across ground, air and sea | [Roster](rules/roster.md) |

## Winning

Capture an enemy's original HQ, or leave them with no units and no way to make one. The last side standing wins. Matches can also end by [surrender, agreed draw, tick limit or permanent stalemate](rules/victory.md).

## Ways to play

| Mode | First playtest | Rules |
| --- | --- | --- |
| Skirmish against AI, or watching AI only | Yes | [Single-player](rules/ai.md#single-player) |
| Shared device with a private handoff | Yes | [Handoff](rules/visibility.md#playback) |
| Online by invitation, hosted by a player or a Dedicated Server | Yes | [Multiplayer](rules/multiplayer.md) · [Hosting](architecture/online.md#who-runs-a-match) |
| Lessons | Yes, three | [Lessons](rules/ai.md#single-player) |
| Map editor, random maps and sharing | Yes | [Maps](rules/maps.md) |
| Scenarios and challenges | Full release | [Later](rules/ai.md#after-the-first-playtest) |
| Campaign | Later update | [Later](rules/ai.md#after-the-first-playtest) |

Free-for-all, duels and any [team split](rules/multiplayer.md#teams) of two to eight players.

## Look, sound and access

A mild perspective camera turns in quarter steps over a chunky, softly lit toy-like board. Eight player colors always come with an emblem. Mouse and keyboard, or a gamepad alone, can do everything. Sound and motion never carry information that has no still, visible form. See [interface](rules/interface.md), [presentation](rules/presentation.md), [screens](rules/screens.md) and the [model guide](../asset-src/MODEL_GUIDE.md).

## Open and deferred

- Playtesting must answer [P1–P20](GAMEPLAY_CALLBACKS.md).
- Shades for orange, yellow, pink and black teams ([M4](reviews/round-12-audit.md#decisions)).
- Deferred: [Electronic Warfare Platform](rules/roster.md#air), [special objectives](rules/maps.md#deferred), fuel, experience, more terrain types, [public lobbies](rules/multiplayer.md#joining), chat, touch and screen readers.
