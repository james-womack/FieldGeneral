# Activation and AP

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R2](../rounds/02.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md) · Built by [Simulation](../architecture/simulation.md), [Tests](../architecture/delivery.md)

## Actions

Each activation starts with full AP. Units have 1–3 action points (AP). Unspent AP only shortens [recovery](scheduling.md#delay). None carries over, even on a skip. This replaces the README's fixed turn sequence.

| Action | AP | Effect |
| --- | --- | --- |
| Wait before acting or finish early | 0 | Save all remaining AP for recovery |
| Move | 1 per move | May repeat before attacking. All moves share one terrain-adjusted allowance |
| Attack | Exactly 1, except [submarine missiles](naval.md#navigation) | Immediately ends this unit's activation. Use AP left after payment for recovery |
| Other standard activity | 1 | Special abilities may cost more |

Before each move after the first, preview its AP cost, total movement AP including this move and AP left afterward. Use visible information only. No extra confirmation.

Attack previews are free and cancelable. Executing permanently commits even against empty ground or for zero damage. Switching, End and timeout cannot refund or repeat a shot. [Overwatch](overwatch.md) spends its reaction separately. Apply [dependency locks](commitment.md#dependencies).

## Building budgets

**7.1–7.2** All buildings start each activation with 2 AP. Share the budget across functions. At [group opening](scheduling.md#groups) look for any apparent action below after payment. Recheck at execution.

| Action | AP | Effect |
| --- | --- | --- |
| [Order](production.md#orders) | 1 each | Can fill both slots. Only active work progresses |
| [Repair](health.md#repairs) | All remaining, minimum 1 | Provisionally 30 HP, or 20 after one purchase |
| [Upgrade](buildings.md#upgrades) or [Radar scan](lines.md#radar) | 2 | No AP left |
| [Cancellation](production.md#cancellation) | 0 | Player command that prevents skips at operational producers |

Payments and passive benefits alone never prevent a skip. Operational Cities and Refineries automatically save both AP. **Revision 10.3** HQs can order [Engineers](buildings.md#facilities), so they skip only without an available order or cancellation. Any building or unit can also [Rest](scheduling.md#rest) (**12.17**). Apply [building recovery](scheduling.md#delay) even on skipped activations.

## Provisional roster

Initial playtest estimates. Advanced units keep the budget of their basic counterpart to avoid automatically gaining actions and faster recovery, except the Armored Personnel Carrier with 3 AP against the Humvee's 2. **8.6–8.7** set AP for submarines, transports, helicopters, Close Air Support, Engineer and Mortar.

| Domain | 1 AP | 2 AP | 3 AP |
| --- | --- | --- | --- |
| Ground | Artillery, Howitzer, L2L Rockets, Long-range L2L Rockets | Infantry, Engineer, Machine Gunner, Rocket Man, Sniper, Mortar, Humvee, Tank, Battle Tank, Anti-Air Machine Gunner, SAM | Armored Personnel Carrier |
| Sea | Battleship, Carrier | Cruiser, Battle Cruiser | Gun Boat, Destroyer, Submarine, Missile Submarine, Lander, Heavy Lander |
| Air | — | Bomber, Strategic Bomber, AWACS, Helicopter, Close Air Support | Fighter, Stealth Fighter, Transport Copter, Heavy Transport Copter |
