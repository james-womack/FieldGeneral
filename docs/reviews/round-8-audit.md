# Round 8 consistency audit

[Resume](../INDEX.md#resume) · [Round 8 decisions](../rounds/08.md) · [Prior audit](round-7-audit.md)

**Complete.** F1–F5 apply existing rules. F6–F12 approved. No open decisions. Written scenarios only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major F6 | Can a parked aircraft attack or arm overwatch without taking off? No rule covered it | **Approved:** no, it must [take off first](../rules/aircraft.md#flight) |
| Major F7 | What do aircraft aboard a Carrier see, and what do opponents see of them? They are not [cargo](../rules/transport.md#cargo), so its privacy did not apply | **Approved:** [no sight and hidden](../rules/aircraft.md#carrier), like cargo |
| Minor F8 | Can a loaded Transport Copter land on a Carrier? [8.13](../rules/transport.md#ground-transports) bars craft from carrying loaded craft but was written for ground transports | **Approved:** [empty only](../rules/aircraft.md#carrier) |
| Minor F9 | Can aircraft use a Carrier under a [bridge](../rules/terrain.md#bridges)? | **Approved:** no takeoff or landing |
| Major F10 | Does land stop torpedoes? Only higher ground [blocks direct fire](../rules/lines.md#obstruction), so they crossed flat land and could hit beached landers | **Approved:** [land between blocks them](../rules/naval.md#navigation), but beached landers stay targetable. Sonar-style blocking that also protected beached landers was declined |
| Minor F11 | Does a submerged submarine see ground units? [8.9](../rules/naval.md#detection) said only surface targets | **Approved:** [yes](../rules/naval.md#detection), at the same half sight |
| Major F12 | Does Cruiser [overwatch](../rules/overwatch.md#stance) include its cannon? The table named only its missiles | **Approved:** missiles only |

## Findings

- **Major F1** — [Repairs](../rules/health.md#repairs), [fallback](../rules/aircraft.md#flight) and [touchdown reactions](../rules/overwatch.md#reaction) named only Airfields, contradicting the Carrier repairs in 8.2 and 8.12. Extended to the [Carrier](../rules/aircraft.md#carrier). Touchdown aboard draws no ground shot, since aircraft aboard cannot be targeted.
- **Minor F2** — [Blast domains](../rules/combat.md#blasts) had no source. The 8.11 target lists now supply them. Bombs never hit airborne aircraft, including the Bomber itself. Ground targets include buildings.
- **Minor F3** — The [AP note](../rules/activation.md#provisional-roster) said upgrades never add AP, but the Armored Personnel Carrier has 3 against the Humvee's 2. Recorded as an exception. No values changed.
- **Minor F4** — Exact HP alone does not stop rounding to 0% or 100%. [Health display](../rules/health.md#survival) is now limited to 1–99% for damaged survivors.
- **Minor F5** — Removed notes awaiting stats, weights and overwatch exceptions that Round 8 settled. [Urban parked cover](../rules/terrain.md#ground) is unreachable while Airfields are never urban.

## Trace results

| Check | Result |
| --- | --- |
| E1 Roster tables | F3. All 35 units appear once in every table. Delays, stealth detection, listed matchups and economy pace recompute exactly. Producers, tiers and armor classes fit. Engineer deals 20 against Infantry's 40. |
| E2 Attacks | F2, F6 and F10. Attack costs agree. Mortar, Artillery, Howitzer, both rocket units, SAM, Battleship and Missile Submarine outrange their own sight and need spotting for full range. |
| E3 Aircraft and Carrier | F1 and F6–F9. Aircraft launched before a sinking survive. With no facility left they stay airborne without repairs. Among air units only AWACS, at 5, detects a Stealth Fighter beyond its missile range of 4. |
| E4 Submarines | F10 and F11. With 3 AP, dive then torpedo, scan then torpedo and surface then missile all fit. A submerged missile needs all 3. Submerged torpedo range 3 exceeds own sight of 1 or 2, so full range needs spotting or sonar. |
| E5 Transport and healing | F4 and F8. Otherwise consistent. Copters transfer across cliffs and from over water but respect passenger terrain. A blocked unload costs 1 AP and keeps the passenger. |
| E6 Overwatch | F1, F6 and F12. Reduced ranges stay within own sight. Against a Stealth Fighter, own detection limits the SAM to 2 and the Battle Cruiser to 3. A Destroyer reacts to a submerged submarine only directly below. |
| E7 Economy and recovery | F5. Otherwise consistent. Half refunds are 100, 200 or 300. One HQ payment funds an Infantry order at an operational Barracks. Every unit fits the starting 24 supply at zero units unless reservations hold it. B2 covers forces unable to hurt each other. |

Keep [P1–P9](../GAMEPLAY_CALLBACKS.md) for playtesting. Preserve [D1](../rules/visibility.md#observation), B2 and B9. No roster values changed. Next, when requested, [Round 9](../rounds/09.md).
