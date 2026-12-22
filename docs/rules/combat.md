# Attacks and damage

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Combat tests](../playtesting/combat.md) · Built by [Simulation](../architecture/simulation.md), [Data files](../architecture/content.md)

## Targeting

- Single-target direct fire requires a currently spotted enemy unit or building. If both share a tile, check each separately, select one legal target and damage only it. A visible tile or marker alone is insufficient.
- Only area weapons can target visible empty ground. Indirect area fire can target any currently visible tile in range, including forest with undetected occupants. Require sight of the chosen [bridge surface](terrain.md#bridges). A marker alone never suffices.
- Distinguish weapon eligibility from damage-type immunity. A tank cannon cannot target airborne units, even if an eligible anti-air weapon uses the same damage type. Omit illegal attacks and explain the target restriction on inspection.
- Immune types contribute zero. Exclude and prevent attacks against a visible fully immune defender, naming the immune type. Preserve area targeting independently of occupants. Never leak concealed occupants through options, messages or previews.
- **8.11** See each unit's [weapons, ranges and blasts](roster.md#weapons-and-health). Direct weapons with minimum range 1 also reach range 0 against a legal target in another layer of the same tile, such as an aircraft overhead. [Bridge decks](terrain.md#bridges) still block. Indirect minimum ranges always apply.
- Ordinary direct attacks reveal the shooter to the defender during animation, then restore visibility and markers. Ordinary indirect fire keeps undetected shooters hidden, including position, identity and timeline. Show incoming fire and visible effects. [Overwatch](overwatch.md#reaction) has its own reveal. See [attack commitment](activation.md#actions).

## Damage

Deterministic, no hit roll, including overwatch. Use typed damage and corresponding armor, then intervening modifiers, then [occupant cover](terrain.md#ground) on the remainder. Retain full precision. Round once to nearest integer, halves up. Positive results deal at least 1. Zero, negative and immune damage deal 0. See [damage types](#damage-types). Each unit has its own [weapons](roster.md#weapons-and-health).

## Damage types

**8.10 provisional** Each weapon has a base damage, one type and a list of legal targets. Start from base damage × the percentage below, then apply the modifiers above. 0 is immune.

| Damage type | Foot | Light vehicle | Heavy armor | Aircraft | Vessel | Structure |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bullets | 100 | 50 | 10 | 50 | 10 | 10 |
| Anti-air gun | 100 | 50 | 10 | 100 | 5 | 10 |
| Rotary cannon | 100 | 100 | 90 | 75 | 60 | 60 |
| Cannon | 50 | 100 | 75 | 100 | 50 | 50 |
| Rocket | 25 | 100 | 100 | 100 | 75 | 75 |
| Explosive | 100 | 75 | 50 | 100 | 75 | 100 |
| Air-defense missile | 0 | 0 | 0 | 100 | 0 | 0 |
| Torpedo | 0 | 0 | 0 | 0 | 100 | 0 |

- **Heavy armor** Tank, Battle Tank and Howitzer. **Light vehicle** all other ground vehicles. **Aircraft** in flight or parked. **Vessel** ships and submarines.
- Percentages never grant a target. Cannon, Rocket and Explosive reach only parked aircraft unless a weapon states otherwise.
- A unit may carry two weapons where its role needs both. Each attack uses one and [ends the activation](activation.md#actions).

## Blasts

Include center and every tile within diamond radius, clipped at map edges. Full base damage throughout. **Provisional** diamonds only. Revisit special patterns after playtesting.

- **[F2](../reviews/round-8-audit.md#findings)** A blast reaches the domains in its weapon's [target list](roster.md#weapons-and-health), whatever occupant or empty tile was aimed at. No current blast reaches airborne aircraft or submerged submarines. Apply to eligible units and buildings regardless of owner, warning in preview about visible friendly hits. Resolve each target separately, including [building protection](buildings.md#damage-and-removal).
- From impact to target, halve remaining splash once per continuous barrier before cover. Ground above line and mountain rock with less than 2 levels clearance form one barrier where continuous. Separate stretches compound. Ignore incoming trajectory and intervening trees. At exact corners only two obstructed flanks count toward a barrier. See [decks](terrain.md#bridges).
- Resolve all damage to concealed enemies privately. Attacker sees the empty-ground explosion, no hit, damage, kill or log cues. Retain markers until normal observation clears them. Undo never depends on results.
