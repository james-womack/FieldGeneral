# Undo and group commitment

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md) · Built by [Simulation](../architecture/simulation.md), [Online play](../architecture/online.md)

## Dependencies

Unless specifically committed, an action can be undone if it affected no other unit and no sighting locked it. AI players [never undo](ai.md#fairness) (**[L1](../reviews/round-11-audit.md#decisions)**). Restore the exact prior state, including tile, movement allowance and AP. Switching members does not change eligibility. Independent actions may be undone in either order. **Clarified in 13.13** Undo never takes back what the player has seen, so the [last seen map](visibility.md#observation) keeps every change seen during the undone move.

- A reversible dependency prevents undo only while it stands, such as an ally occupying a vacated origin.
- A permanent action locks all direct and transitive prerequisites. Undo cannot invalidate it or change cost or effects. Check position, passage, vacancy, vision, AP and participants. Include moves supplying sole spotting or avoiding a resolved blast. Keep unrelated actions reversible. Pending captures and stances follow the same rule.
- Use known requirements and action footprint. Secret hits or casualties must never change controls or explanations. Apply [event-time visibility](visibility.md#playback) to newly committed moves.

[Purchases and cancellations](production.md), [Engineer work](buildings.md#construction), [upgrades](buildings.md#upgrades) and [transfers](economy.md#transfers) use the same dependency test. For irreversible transactions keep the payment or refund, AP cost, reservation change and any used transfer allowance through unrelated undo.

## Deadline

One real-time timer per group, separate from simulation ticks. It starts after any [playback](presentation.md#playback) still to be shown (**12.35**). Multiplayer can change or disable it, including [mid-match by unanimous agreement](multiplayer.md#match-settings) (**9.17**). Default seconds = 60 + 30 × (opening member count − 1), with [other presets](multiplayer.md#match-settings) (**9.18**). Count units and buildings once each in a [B9 group](scheduling.md#groups). Moving, switching and undo share it. Exhausting actions neither pauses nor resets it. In a match on one device, opening the [menu](screens.md#menus-and-lobby) pauses it (**[M5](../reviews/round-12-audit.md#decisions)**).

Eligible actions remain reversible through the last AP of the last actor until **End** or expiry. End commits all remaining reversible actions. With no timer, use End for an input group.

In an already playable group even after the last AP or loss of the last acting unit, allow [cancellation](production.md#cancellation) and [transfers](economy.md#transfers) between resolved actions until End or expiry. No such window for a fully skipped group, an unfinished reaction sequence or the result check itself.

At zero **seconds**, immediately close all input including undo, switching and follow-ups. Discard unsubmitted previews. Finish any accepted action on this tick, including pauses, contact, continuation, reactions and destruction. Time stays at zero. Apply End once after resolution, immediately if idle. Use each actor's own AP for recovery and apply normal [result order](victory.md#result-order). An arrival can establish [occupation](buildings.md#occupation) but cannot add an unsubmitted capture.
