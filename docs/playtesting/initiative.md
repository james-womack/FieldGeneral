# Initiative, visibility and control

[Testing register](../GAMEPLAY_CALLBACKS.md) · [Index](../INDEX.md)

## [Actions](../rules/activation.md), [scheduling](../rules/scheduling.md) and [forecast](../rules/visibility.md)

| Concern | Compare or observe |
| --- | --- |
| Hidden priority | Put a faster and slower friendly around a visible, hidden or absent enemy. Compare switching and undo, reveal mid-move. Track confusion and incentives to avoid scouting. |
| [Building sight](../rules/lines.md#range) | Compare base sight 1 on flat ground vs a high Road over a valley. Check scouting by cheap buildings, capture alerts, undo of release, spotting loss at occupation and stale markers. |
| [Radar](../rules/lines.md#radar) | Compare solo scan, grouped indirect fire and an already skipped shooter. Check ridge, forest, bridge, submerged and empty scans. Track scouting value, persistent markers, unproductive prompts and whether scan opportunities defeat all-skip while [B2](../rules/victory.md#draws) still applies. |
| [Last seen map](../rules/visibility.md#observation) | Clear a forest, finish, capture and destroy sites unseen. Compare preview with actual cost, then rescout. Check no cue in routes, minimap or logs. Track confusion from outdated tiles. |
| Frozen countdown | Reopen tooltips during long or consecutive hidden turns versus none. Compare jumps at visible refresh, Waiting flicker and timing inferences. |
| Handoff | Pass a hidden turn locally. Check outgoing selections vanish before naming, privacy until Ready and equal clock budgets after playing, skipping or bypassing replay. Measure delays and inference. |
| Crowded timeline | Show consecutive same-player units then alternate owners across eight players. Check handoff recognition and visible forecast depth. |
| Opening skips | Box a unit behind a grouped ally who moves later. Verify one private skip and full savings. Compare a sole clear exit with and without a hidden blocker. Both offer the same activation and preview, then charge 1 AP on commitment. Also test legal capture and a fully skipped group. Check automatic closure. |
| Stationary attacks | Speed 100, base 12, ticks 12–83 inclusive. Immediate attacks at 1/2/3 AP give delays 12/9/8 and 6/8/9 attacks. Compare spending all AP, moving first and stationary dominance. |

## [Commitment](../rules/commitment.md) and [playback](../rules/visibility.md#playback)

| Concern | Compare or observe |
| --- | --- |
| Scouting | Explore empty routes and undo independently. Compare another unit occupying the origin. Track free searches and expected undo choices. Undo keeps what was [seen](../architecture/simulation.md#undo) (**13.13**), so track moves made only to update the last seen map. AI players [never undo](../rules/ai.md#fairness), so check whether that leaves them weaker at scouting. |
| Delayed playback | Move two units, attack with second, then undo or commit first. Verify visible order before attack, no leaked paths or undone events. Check perceived chronology and lock cues. |
| Shared deadline | Finish early versus just before expiry with two units. Measure missed undos and handoff delays. Check players expect the timer to continue after last AP. |
| Expiry in motion | Start a move through overwatch toward a factory just before expiry. Compare survival, death and blockage with manual End. Verify normal pauses, same position, occupation, recovery and single result check. No input, new capture or stale preview. |

## [Overwatch](../rules/overwatch.md)

| Concern | Compare or observe |
| --- | --- |
| Surprise | Compare absent, visible and concealed stances on one lane. Vary animation length. Check recognition of shooter, damage, undo loss and pause fatigue. |
| Extra AP | Commit 1–3 AP to identical defense. Track unnecessary moves before arming and value of enhanced effects. |
| Preview | Arm, switch and undo versus commit or timeout. Check AP, private icon and identical overlays with concealed blockers. Check same-player spotting outside defender sight never triggers a shot. Ask if coverage implies a guaranteed shot. |
| Speed | Cross between fast and slow stance expirations. Track renewals and prediction. |
| Overlap | Decoy then valuable target. Swap speeds. Compare first-shot kill with three shots (+4 seconds). Verify remaining stances, concealment, damage attribution and decoy strength. |

## Presentation tradeoffs

**P16 Rest** Compare [Rest](../rules/scheduling.md#rest) with a plain End button. Track prompts and real time saved per round, forgotten units, missed cancellations and gifts, wake-ups that came too late, needless wake-ups from [visible threats](../rules/scheduling.md#rest) (**[M2](../reviews/round-12-audit.md#decisions)**) and whether opponents can tell a resting group from an active one. Read together with [P12](maps.md#hq-engineers).

**P17 Ending pauses early** Compare the [Continue button](../rules/presentation.md#motion) with full pauses. Track time saved, enemies or shots missed after continuing, how often new and experienced players use it and whether the 1-second minimum is long enough.

**P18 Playback before the timer** Compare the online [20-second limit](../rules/presentation.md#playback) with starting the timer at once and with no limit. Track added waiting for two and eight players, how often the limit is reached, what the delay reveals and drops during playback (**[M11](../reviews/round-12-audit.md#findings)**).

**P19 Music and shared sound** Compare the [steady playlist](../rules/presentation.md#sound) with music that reacts to visible events, asking players about tiredness and drama. On a [shared device](../rules/presentation.md#sound) compare silent turns with full sound and headphones. Track missed events and what opponents learn by listening.

| Concern | Compare or observe |
| --- | --- |
| [Perspective](../rules/interface.md#camera) | Ask players to judge range near and far with overlays off, then on. Track wrong selections on far tiles and units missed behind hills. |
| [Threat map](../rules/interface.md#previews-and-overlays) | Track its use, turn length and players who take unshaded tiles as safe despite hidden enemies. |
| [End count](../rules/interface.md#orders) | Track turns ended by mistake with units left to act, since End never asks (**[M6](../reviews/round-12-audit.md#decisions)**). |
| [Menu pause](../rules/screens.md#menus-and-lobby) | On a shared device, track pauses used to gain thinking time or stall (**[M5](../reviews/round-12-audit.md#decisions)**). |
| [Second press](../rules/interface.md#orders) | Count prevented slips against added time, on gamepad and mouse, with the setting on and off. |
| [Cue privacy](../rules/interface.md#cues-and-hidden-information) | Run the same turn with and without hidden units and compare screen, sound, camera, log and minimap for every viewer. |
| [Access](../rules/presentation.md#accessibility) | Play with sound off, reduced motion, 200% text and simulated color vision. Check nothing is missed and emblems read when zoomed out. |
