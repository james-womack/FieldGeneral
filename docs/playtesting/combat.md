# Combat, health and status effects

[Testing register](../GAMEPLAY_CALLBACKS.md) · [Index](../INDEX.md)

## [Sight and direct fire](../rules/lines.md)

| Concern | Compare or observe |
| --- | --- |
| Corners | Reverse all diagonals with zero, one or two solid flanks. Compare bank, cliff and mountain, then layered partial corners. Check sight, damage preview and avoidance of diagonal shots. |
| Forest | Approach a concealed occupant diagonally then orthogonally with a farther visible unit. Test marker persistence. Shoot through up to two trees with and without a scout. Compare overwatch, direct and indirect fire, target cover and long-range viability. |
| Scouting | Sight 4 from +3 to −3 reaches 10, reverse reaches 1. Test just inside and outside both limits. Compare routes and lookout dominance. |
| Scout vehicles | Humvee and Armored Personnel Carrier [see 5](../rules/roster.md#sight), other ground vehicles at most 4. Watch whether they replace the Sniper as a lookout, whether 50 more is a fair price, and whether players still escort them. |
| Clearance | Raise sight and shots across two forests and mountains to respective thresholds. Keep scout vision. Reverse a sloped forest crossing from 1.5 to 0.5 clearance, then lower midpoint. Check prediction and high-ground dominance. |
| Elevated corners | Mountains at 0 and +1 flank a corner. Shots at +1/+2/+3 should block, incur partial cover, then clear. Reverse direction. |

## [Damage and blasts](../rules/combat.md)

| Concern | Compare or observe |
| --- | --- |
| Armor order | Explicitly revisit armor before terrain after testing. Compare identical targets in open and half cover with reversed order. Track hits to dislodge. |
| Weak hits | Test zero and small positive fractions. Track repeated minimum damage through heavy protection. |
| Eligibility | Inspect immune vs vulnerable targets and ineligible tank vs eligible anti-air weapons sharing damage type. Check distinct messages, suggested targets and identical area previews over empty or hidden immune occupants. |
| Barriers | Compare equal distances across one broad ridge vs two separated barriers, raised mountain overlap, trees, one vs two solid corner sides and forest occupants. Move impact across ridge. Check incoming path ignored and reductions predictable. |
| Patterns | Compare tight and dispersed groups with two radii and empty-center aiming. Include friendly outer-ring targets, buildings and aircraft overhead. Vary domains and hidden occupants. Check warnings, full edge damage and total output. After testing compare line barrage on convoys. |
| Fog feedback | Blast empty forest, hidden survivor and hidden casualty. Compare sounds, animations, logs, markers and defender feedback. Check camera and trails protect indirect shooter versus temporary direct reveal. |
| Commitment | Cancel preview then fire each trial, switch units, End or time out. Check identical controls, retained AP only for recovery, one cooldown, no undo. Track mistaken shots. |
| Dependencies | Move sole scout, ally out of blast and unrelated tank before firing. Only tank remains reversible. Repeat with independent sight and hidden casualties. Compare controls and explanations. |

## [Health and repairs](../rules/health.md)

| Concern | Compare or observe |
| --- | --- |
| Durability | Compare infantry and tank survival in open and urban terrain. Finish a weak threat versus damaging a healthy one. Track focus fire and full-strength comebacks. |
| Destruction | Kill an occupier before activation or clear a bridge then advance immediately. Check schedule, released countdown, no wreck, predictable vacancy and concealed casualty privacy. |
| Attrition | Compare withdrawal vs fighting on and rear facility vs mobile repairs under sustained pressure. Measure downtime, repeat returns, resource disadvantage, provider targeting and match stalls. |
| [Structure](../rules/buildings.md#damage-and-removal) | Test 200 HP vs sustained fire and multiple Engineers. Track siege stalls, repair positioning, capture at low HP, preservation through neutralization and separate blast outcomes for structures and occupants. |
| Initiative and AP | Swap support and lethal attacker order. Compare stationary extra AP against moving first. Check rescue windows, no recovery saving, positioning and exposure. |
| Access | Test mixed recipients at specialized providers on same, adjacent and diagonal tiles, with 0–2 levels difference, congestion, bridges and landing sites. Track incompatible choices. |
| Concentration | Match 30 damage against 2 AP repairs, vary initiative and speeds. Compare lone vs paired providers and targeting support vs repaired tank. Track net HP, retreats, mandatory pairs and stalls. Test 30 HP instead of orders vs 20 after one purchase or two purchases without repair. Check blocked queues and automatic skips. |
| Deferred effects | Test surviving overwatch then attacking vs detouring, damaged tanks escaping vs blocked retreats. Reconsider suppression and immobilization afterward. If proposed compare radar with hidden jamming and a speed boost breaking a tie. Check understanding, counterplay and preview leaks. |

## [Weapon matchups](../rules/roster.md#weapons-and-health)

Calculated from the 8.11 values, not playtest results. Compare against actual pace, dominant units and time to clear buildings.

Open-ground hits to destroy, at full health without cover:

| Attacker | Weapon | Target | Damage | Hits |
| --- | --- | --- | ---: | ---: |
| Infantry | Bullets | Infantry | 40 | 3 |
| Infantry | Bullets | Tank | 4 | 25 |
| Engineer | Bullets | Infantry | 20 | 5 |
| Machine Gunner | Bullets | Infantry | 60 | 2 |
| Sniper | Bullets | Infantry | 50 | 2 |
| Infantry | Bullets | Sniper | 40 | 2 |
| Rocket Man | Rocket | Tank | 60 | 2 |
| Rocket Man | Rocket | Battle Tank | 60 | 3 |
| Rocket Man | Rocket | Infantry | 15 | 7 |
| Mortar | Explosive | Infantry | 50 | 2 |
| Mortar | Explosive | Artillery | 38 | 3 |
| Mortar | Explosive | Tank | 25 | 4 |
| Tank | Cannon | Infantry | 30 | 4 |
| Battle Tank | Bullets | Infantry | 50 | 2 |
| Tank | Cannon | Tank | 45 | 3 |
| Tank | Cannon | Battle Tank | 45 | 4 |
| Battle Tank | Cannon | Tank | 53 | 2 |
| Artillery | Explosive | Infantry | 50 | 2 |
| Artillery | Explosive | Tank | 25 | 4 |
| L2L Rockets | Explosive | Infantry | 35 | 3 |
| Anti-Air Machine Gunner | Anti-air gun | Fighter | 40 | 3 |
| SAM | Air-defense missile | Fighter | 60 | 2 |
| Fighter | Air-defense missile | Fighter | 60 | 2 |
| Fighter | Air-defense missile | Close Air Support | 60 | 2 |
| Close Air Support | Rotary cannon | Fighter | 45 | 3 |
| Helicopter | Bullets | Fighter | 25 | 4 |
| Helicopter | Rocket | Tank | 40 | 3 |
| Close Air Support | Rotary cannon | Tank | 54 | 2 |
| Bomber | Explosive | Tank | 40 | 3 |
| Gun Boat | Cannon | Destroyer | 25 | 4 |
| Submarine | Torpedo | Battleship | 60 | 3 |
| Destroyer | Torpedo | Submarine | 60 | 2 |
| Battleship | Explosive | Destroyer | 60 | 2 |
| Cruiser | Air-defense missile | Bomber | 50 | 2 |

Buildings have 200 HP:

| Attacker | Damage | Hits |
| --- | ---: | ---: |
| Infantry | 4 | 50 |
| Tank | 30 | 7 |
| Rocket Man | 45 | 5 |
| Artillery | 50 | 4 |
| Howitzer | 60 | 4 |
| Bomber | 80 | 3 |
| Close Air Support | 36 | 6 |
| Battleship | 80 | 3 |
