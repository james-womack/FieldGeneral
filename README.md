# Field General

A turn-based strategy game in Rust and Bevy. Players command ground, sea and air units on a cartoon-style 3D grid. Each unit and building has its own place in time. A player who controls a ridge can see farther, but a valley behind it can hide the opponent's next move.

**Status** — Design stage. The following milestones are proposed, with prototype values open to playtesting. Where they differ, the [confirmed rules](docs/design-decisions.md) govern.

## 1. Prove the turn order

Build a headless Bevy app with two sides, infantry, a tank and a base per side. Use stable actor IDs and integer simulation ticks. Keep rules independent of frame rate, camera and animation. The same command validator should serve local players, AI and the multiplayer host.

- Select the earliest ready actor, breaking ties by stable ID. Advance directly to its tick. A human taking time to decide never advances game time.
- Prototype delay in ticks as `max(1, ceil(100 × action_cooldown / speed))`. For a cooldown of 12, speed 100 waits 12 ticks and speed 150 waits 8.
- Check meaningful legal actions before offering Wait. If none exist, automatically reschedule with positive delay and flash yellow only for the owner. Detect a permanent stalemate if no actor or scheduled event can change the state.
- Build each player's forecast from visible actors. Exclude hidden portraits, gaps, timestamps that reveal other actors, and private skip events. Recompute after each action. The forecast is provisional.
- Example test — Blue sees its infantry due at tick 6 and tank at 12. A hidden Red unit is due at 9. After the infantry finishes, Blue loses input while Red acts. If Red stays hidden, Blue sees no identity, location or action details. If Red has no legal action, only Red sees the yellow skip.

**Exit test** — Replay identical commands twice and compare state and per-player event logs. Test ties, removal of queued actors, blocked units, unaffordable production and repeated skips.

## 2. Play a small 3D match

Start with a 12 × 12 square grid, [mild perspective camera](docs/rules/interface.md#camera), chunky silhouettes, team colors and clear selection outlines. Use two local players with a private handoff screen. Prototype four-way movement, one move followed by one action or Wait, and victory by capturing the opposing HQ.

Show reachable tiles, path cost, target preview and the visible initiative list. Use the same rules for previews and resolution. Validate actual movement on the host so preview paths cannot disclose hidden occupants.

**Exit test** — Finish a match from either side without developer controls.

## 3. Build the basic map editor

Use the same versioned map format as the match loader, starting with the first prototype map. Paint terrain, place HQs and starting units, assign owners, undo edits and launch a local test match. Validate bounds, legal placement and player starts. Save and reload without changing the map.

Every later milestone uses this editor and adds the tools for its own features, following the [editor rules](docs/rules/maps.md#editor).

**Exit test** — Build, save, reload and play a new map without editing files by hand.

## 4. Make terrain and vision matter

Support elevations −3 through +3 and a match-level fog toggle. Define movement costs, sight and attack modifiers by terrain and movement class. Include forest, swamp, road, plains and desert. Add water for naval movement and define coastal production tiles.

Prototype uphill sight and range bonuses relative to the target. Trace intervening ridges for line of sight. Evaluate area effects from the impact tile to each affected tile, with intervening high ground shielding valleys in either direction. Keep the exact thresholds tunable. Add elevation, water and bridge tools to the editor.

**Exit test** — Compare the same encounter on flat ground, across a ridge and inside a valley. With fog enabled, check the board, timeline, previews and event log for leaks. With fog disabled, reveal all units.

## 5. Add the economy and roster

Schedule income, production and area-effect buildings alongside units. Resolve passive income automatically. Offer production, upgrades or area targeting only when legal. Start with one base and one upgrade branch before expanding. Decide whether upgrades unlock production or change existing units. Add building, Oil Well and neutral site placement to the editor.

| Domain | Starting unit | Upgrade choices |
| --- | --- | --- |
| Ground | Infantry | Machine Gunner, Rocket Man or Sniper |
| Ground | Tank | Battle Tank |
| Ground | Artillery | Howitzer |
| Ground | Anti-Air Machine Gunner | SAM |
| Ground | L2L Rockets | Long-range L2L Rockets |
| Sea | Gun Boat | Destroyer |
| Sea | Submarine | Missile Submarine |
| Sea | Battleship | Carrier |
| Sea | Cruiser | Battle Cruiser |
| Air | Fighter | Stealth Fighter |
| Air | Bomber | Strategic Bomber |
| Air | AWACS | Electronic Warfare Platform |

**Exit test** — Earn funds, produce a unit, upgrade and deploy it. Verify occupied spawn tiles, insufficient funds and ownership changes.

## 6. Finish single-player and multiplayer

Give AI the same filtered observations and legal commands as a human. Start with scoring objectives, movement and production. Run automated matches to detect stalls.

Use an authoritative host for 2–8 players. Send each client only its own filtered snapshot and events. Validate actor ownership and activation IDs, reject stale commands and restore a private snapshot on reconnect. Test a full eight-player match including hidden activations and disconnects.

Finish the editor with symmetry, stamps, random maps, versions, sharing through the lobby and AI seats in test play.

Add the four [AI difficulty levels and personalities](docs/rules/ai.md), skirmish and the short [guided lessons](docs/rules/ai.md#single-player).

**First playtest** — Starts after this milestone, with the [full editor](docs/rules/maps.md#editor) and the [first playtest maps](docs/rules/maps.md#first-playtest-maps). Earlier exit tests are internal checks.
