# Gameplay testing register

[Resume](INDEX.md) · [Rules](design-decisions.md)

These are proposed checks. No playtest findings yet. For each tradeoff, link the governing rule and keep the risk, comparison and observation together. After testing record build, observations and recommendation against that entry. Change rules only with approval.

| Test area | Includes |
| --- | --- |
| [Initiative](playtesting/initiative.md) | Priority, AP frequency, skips, privacy, handoff, undo, timeout, overwatch, and [P16 Rest, P17 early pauses, P18 playback before the timer, P19 music and shared sound](playtesting/initiative.md#presentation-tradeoffs) |
| [Movement](playtesting/movement.md) | Standing review of all current and future movement, routes, terrain, bridges |
| [Combat](playtesting/combat.md) | Lines, cover, damage, blasts, repairs, status effects |
| [Domains](playtesting/domains.md) | Aircraft, submarines, sonar review, landers, cargo and P1 pickup timing |
| [Victory](playtesting/victory.md) | Occupation, capture, elimination, draws, votes, AI takeover, [allied access](playtesting/victory.md#allied-access), results, [P7 defense](playtesting/victory.md#building-defense) and [P10 leaving, P11 AI replacement and P20 trust in player hosting](playtesting/victory.md#disconnects) |
| [Economy](playtesting/economy.md) | Income, claims, balances, supply, orders, recovery, deployment, accounting, [P3–P5](reviews/round-6-audit.md) and [P6 and P8 construction](playtesting/economy.md#construction), [P9 Refinery payback](playtesting/economy.md#calculated-814-pace) |
| [AI](playtesting/ai.md) | [P13 strength, P14 fixed wait, P15 surrender offers](playtesting/ai.md#tradeoffs), fairness, personalities, teammates, votes, lessons |
| [Maps](playtesting/maps.md) | Sizes, starts, [P12 HQ Engineers](playtesting/maps.md#hq-engineers), opening knowledge, site placement, fairness, editor |

Technical checks, such as speed, leaks and repeatable results, belong in [tests and targets](architecture/delivery.md#tests). Each entry above should be observable by the end of [stage 6d](architecture/plan.md#stage-6d--lessons-access-and-finish).

Keep balance risks separate from [consistency review](reviews/round-13-audit.md).
