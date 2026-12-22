# Attacks and damage

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R12](../rounds/12.md) · [Combat tests](../playtesting/combat.md)

## Targeting

- Single-target direct fire requires a currently spotted enemy unit or building. If both share a tile, check each separately, select one legal target and damage only it. A visible tile or marker alone is insufficient.
- Only area weapons can target visible empty ground. Indirect area fire can target any currently visible tile in range, including forest with undetected occupants. Require sight of the chosen [bridge surface](terrain.md#bridges). A marker alone never suffices.
- Distinguish weapon eligibility from damage-type immunity. A tank cannon cannot target airborne units, even if an eligible anti-air weapon uses the same damage type. Omit illegal attacks and explain the target restriction on inspection.
- Immune types contribute zero. Exclude and prevent attacks against a visible fully immune defender, naming the immune type. Preserve area targeting independently of occupants. Never leak concealed occupants through options, messages or previews.
- Ordinary direct attacks reveal the shooter to the defender during animation, then restore visibility and markers. Ordinary indirect fire keeps undetected shooters hidden, including position, identity and timeline. Show incoming fire and visible effects. [Overwatch](overwatch.md#reaction) has its own reveal. See [attack commitment](activation.md#actions).

## Damage

Deterministic, no hit roll, including overwatch. Use typed damage and corresponding armor, then intervening modifiers, then [occupant cover](terrain.md#ground) on the remainder. Retain full precision. Round once to nearest integer, halves up. Positive results deal at least 1. Zero, negative and immune damage deal 0. [Round 8](../rounds/08.md) defines formulas, values and weapon assignments.

## Blasts

Include center and every tile within diamond radius, clipped at map edges. Full base damage throughout. **Provisional** diamonds only. Revisit special patterns after playtesting.

- Blast domains are independent of targeting. Apply to eligible units and buildings regardless of owner, warning in preview about visible friendly hits. Resolve each target separately, including [building protection](buildings.md#damage-and-removal).
- From impact to target, halve remaining splash once per continuous barrier before cover. Ground above line and mountain rock with less than 2 levels clearance form one barrier where continuous. Separate stretches compound. Ignore incoming trajectory and intervening trees. At exact corners only two obstructed flanks count toward a barrier. See [decks](terrain.md#bridges).
- Resolve all damage to concealed enemies privately. Attacker sees the empty-ground explosion, no hit, damage, kill or log cues. Retain markers until normal observation clears them. Undo never depends on results.
