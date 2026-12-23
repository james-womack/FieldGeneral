# Field General planning

## Resume

**In work: [stage 3](architecture/plan.md#stage-3--basic-editor)** on the branch `stage-3-basic-editor`. Its parts 1 to 4 are built: map files, editing steps, the editor inside the game with random maps, and choosing own maps with Test play. Part 5, [economy and buildings](architecture/plan.md#economy-and-buildings), is done. Part 6, [all units](architecture/plan.md#all-units), is on the screen with ships, submarines and aircraft. A map built in the editor was saved, reloaded and played. [Up to eight players](architecture/plan.md#up-to-eight-players) can play. The owner picks from samples of the [voices](architecture/plan.md#voices) and the [music mix](architecture/plan.md#music-mix), and play tests before Windows, AI and elevation.

**Implementation started. [Stage 1](architecture/plan.md#stage-1--turn-order), turn order, is on `master` and passes on Linux**, as is [stage 0](architecture/plan.md#stage-0--setup). Windows checks wait for the end of [stage 3](architecture/plan.md#stage-3--basic-editor), the basic editor. Decided at stage 1: [B9 groups](rules/scheduling.md#groups) stay, with one exception in the [tick order](rules/scheduling.md#tick-order). [Stage 2](architecture/plan.md#stage-2--small-3d-match), the small 3D match, is built on the branch `stage-2-small-3d-match` with the whole roster's models, the [look](architecture/client.md#one-look) of all screens, settings and [sound](architecture/client.md#audio). It waits for tests by people: a full match between two people, a real gamepad, two computers on one network, the minimum computer and how it sounds. [How to play it](../README.md#2-play-a-small-3d-match). [Stage 3](architecture/plan.md#stage-3--basic-editor) is being built on the branch `stage-3-basic-editor` in eight parts. Part 1 is done: map files, four built-in maps, and land with cover, which moved there from stage 4. At the owner's request [economy and buildings](architecture/plan.md#economy-and-buildings) and [all units](architecture/plan.md#all-units) also moved there, as parts 5 and 6. Next is part 2, editing steps without a window. Stage 3 also remakes the [voices](architecture/plan.md#voices), whose [lines are listed](../asset-src/audio/VOICE_LINES.md), and balances the instruments of the [music](architecture/plan.md#music-mix). The owner begins play testing with it. [One command](architecture/platform.md#one-command) builds and tests everything. Decided at stage 0: the build service runs for [version tags only](architecture/delivery.md#tests), and `rules` may use [`serde`](architecture/platform.md#versions).

**[Round 13](rounds/13.md) and its [consistency audit](reviews/round-13-audit.md) complete.** All rounds are done. See the [game design](GAME_DESIGN.md), [architecture](architecture/overview.md) and [implementation plan](architecture/plan.md). **N1** keeps the [sealed copy](architecture/online.md#when-the-host-leaves) on the relay. **13.21** lets players host online matches, with an approved exception to **9.25** and **9.30**. Its Dedicated Server keeps full protection. **13.13** lets undo keep what was seen. Shades for orange, yellow, pink and black (**[M4](reviews/round-12-audit.md#decisions)**) stay open.

[Round 12](rounds/12.md) and its [consistency audit](reviews/round-12-audit.md) complete. **12.17** adds [Rest](rules/scheduling.md#rest) to the skip rule, and **12.33** makes [sighting](rules/movement.md#sightings) and [overwatch](rules/overwatch.md#reaction) pauses a maximum the mover can end early. **M5** lets the [menu pause](rules/screens.md#menus-and-lobby) any match on one device.

[Round 11](rounds/11.md) and its [consistency audit](reviews/round-11-audit.md) complete. **11.39** adds an exception to 9.31–9.32 for [AI-only matches](rules/ai.md#maps-and-test-play). **10.3** revises 7.4, so [HQs train Engineers](rules/buildings.md#facilities).

[R4–5 audit](reviews/completed-audits.md), [R6 audit](reviews/round-6-audit.md), [R7 audit](reviews/round-7-audit.md), [R8 audit](reviews/round-8-audit.md), [R9 audit](reviews/round-9-audit.md), [R10 audit](reviews/round-10-audit.md), [R11 audit](reviews/round-11-audit.md), [R12 audit](reviews/round-12-audit.md) and [R13 audit](reviews/round-13-audit.md) complete. Preserve [D1 last seen map](rules/visibility.md#observation), [B2 stalemate](rules/victory.md#draws) and [B9 mixed groups](rules/scheduling.md#groups). [P1–P20](GAMEPLAY_CALLBACKS.md) await playtesting.

Carry forward [6.26a supply growth](rules/supply.md#budget) and [6.42 first delay from deployment](rules/scheduling.md#delay). All [roster values](rules/roster.md) are provisional.

## Load only what you need

- **Review** — Read the [short workflow](REVIEW_GUIDE.md) and the current round. Follow only relevant rule sections and their dependencies. Load tests for the specific tradeoff.
- **Lookup** — Go directly to the [rules by topic](design-decisions.md). Shared rules link back to related rounds. Confirmed rules govern over README concepts.
- **Planning** — [Round order and titles](PLANNING_ROADMAP.md) · [Playtesting register](GAMEPLAY_CALLBACKS.md).

| Scheduled reviews complete |
| --- |
| [1 AP](rounds/01.md) · [2 Schedule](rounds/02.md) · [3 Fog](rounds/03.md) |
| [4 Movement and combat](rounds/04.md) · [5 Victory](rounds/05.md) · [6 Economy](rounds/06.md) · [7 Buildings](rounds/07.md) · [8 Units](rounds/08.md) · [9 Multiplayer](rounds/09.md) · [10 Maps](rounds/10.md) · [11 AI](rounds/11.md) · [12 UX](rounds/12.md) · [13 Architecture](rounds/13.md) |
