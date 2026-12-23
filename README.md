# Field General

A turn-based strategy game in Rust and Bevy. Players command ground, sea and air units on a cartoon-style 3D grid. Each unit and building has its own place in time. A player who controls a ridge can see farther, but a valley behind it can hide the opponent's next move.

**Status** — Design stage. The following milestones are proposed, with prototype values open to playtesting. Where they differ, the [confirmed rules](docs/design-decisions.md) govern.

## 1. Prove the turn order

Build the simulation as a Rust library with a command line tool, without Bevy. Give each of two sides an HQ, Infantry and a Tank. Use stable actor IDs and integer simulation ticks. Keep rules independent of frame rate, camera and animation. The same command validator should serve local players, AI and the multiplayer host.

- Select the earliest ready actor, breaking ties by speed and then [seeded priority](docs/rules/scheduling.md#tick-order). Advance directly to its tick. One player's actors that come up together act as a [group](docs/rules/scheduling.md#groups), with one shared [deadline](docs/rules/commitment.md#deadline) and [undo](docs/rules/commitment.md#dependencies). A human taking time to decide never advances game time.
- Prototype delay in ticks as `max(1, ceil(100 × action_cooldown / speed))`. For a cooldown of 12, speed 100 waits 12 ticks and speed 150 waits 8. [Saved AP](docs/rules/scheduling.md#delay) shortens the wait, so a unit at speed 100 that saves 1 of 2 AP waits 9.
- Check meaningful legal actions before offering Wait. If none exist, automatically reschedule with positive delay and flash yellow only for the owner. Owners can also set actors to [Rest](docs/rules/scheduling.md#rest), which skips even with a legal action. Detect a [permanent stalemate](docs/rules/victory.md#draws) when nobody can ever win, using the [proof](docs/architecture/endings.md#stalemate-proof).
- Build each player's forecast from visible actors. Exclude hidden portraits, gaps, timestamps that reveal other actors, and private skip events. Refresh it when a [visible activation begins](docs/rules/visibility.md#forecast), never during hidden ones. The forecast is provisional.
- Example test — Blue sees its infantry due at tick 6 and tank at 12. A hidden Red unit is due at 9. After the infantry finishes, Blue loses input while Red acts. If Red stays hidden, Blue sees no identity, location or action details. If Red has no legal action, only Red sees the yellow skip.

**Exit test** — Replay identical commands twice and compare state and per-player event logs. Test ties, removal of queued actors, blocked units and repeated skips.

## 2. Play a small 3D match

Start with a 12 × 12 square grid, [mild perspective camera](docs/rules/interface.md#camera), chunky silhouettes, team colors and clear selection outlines. Use two local players with a private handoff screen. Prototype four-way movement, [1–3 AP per activation](docs/rules/activation.md#actions) with several moves before an attack that ends it, and victory by capturing the opposing HQ.

Show reachable tiles, path cost, target preview and the visible initiative list. Use the same rules for previews and resolution. Validate actual movement on the host so preview paths cannot disclose hidden occupants.

**Exit test** — Finish a match from either side without developer controls.

**Play it** — Run `cargo run --release --locked -p client`. Every button shows its key or gamepad button, with the signs of the controller in use: Xbox, PlayStation 4 or PlayStation 5. Steam may present a PlayStation controller as an Xbox one. Turn off Steam Input for the game to see its own signs.

| | Mouse and keyboard | Xbox | PlayStation |
| --- | --- | --- | --- |
| Select, move, or press twice to attack | Click, or arrows and Enter | D-pad or left stick and A | The same and ✕ |
| Cancel | Right click or Escape | B | ○ |
| Next unit | Tab | RB | R1 |
| Undo, or hold for the list | U | X | □ |
| End turn | E | View | Create, or Share on PS4 |
| Reach the other buttons, then step through all of them | G, then Tab | Y, then LB and RB | △, then L1 and R1 |
| Menu | M | Menu | Options |
| Show the controls | F1 or H | Hold Menu | Hold Options |
| Move, turn and zoom the camera | Drag or screen edge, Z and X, wheel | Right stick, press it, LT and RT | Right stick, press it, L2 and R2 |

With two players at one screen, only music and menu sounds play, so no sound gives anything away. Turn on **Headphones** in the lobby to hear everything. Volume sliders are under **Settings**, **Sound**.

For two computers, one hosts under **Two computers on one network** and the other enters its local address. The host's firewall must allow TCP port 47620.

## 3. Build the basic map editor

Use the same versioned map format as the match loader, starting with the first prototype map. Paint terrain, place HQs and starting units, assign owners, undo edits and launch a local test match. Validate bounds, legal placement and player starts. Save and reload without changing the map.

Every later milestone uses this editor and adds the tools for its own features, following the [editor rules](docs/rules/maps.md#editor).

By request this milestone also brings the [economy with buildings](docs/architecture/plan.md#economy-and-buildings) and [all units](docs/architecture/plan.md#all-units) of milestone 5, and water from milestone 4.

**Exit test** — Build, save, reload and play a new map without editing files by hand. The owner's own play testing starts with this version.

**Play it** — Start the game [as before](#2-play-a-small-3d-match).

- **Build a map** Choose **Map editor**, then **New map** or **Random map**. Paint land, then place one **Standard start** for each seat, which brings an HQ, Barracks, Factory and first units. The line at the bottom says what is still missing. **Save** keeps the map, and **Test play** lets you play every seat, then returns to the editor with nothing changed.
- **See the controls** Press F1, or hold Menu (Options on PlayStation), in the editor, in a match or in a menu. The page starts with a short walkthrough and lists every control for the device you use. **Controls** in the title, pause and editor menus opens it too.
- **Edit with a gamepad** The left stick moves the tile cursor and A or ✕ paints. LB and RB change the land, building or unit. View, Create or Share opens the wheel with every tool, shape, brush size, seat and Test play. Y or △ reaches the panels, such as map size, owners and errors.
- **Play a match** Choose **Play on this device**, press the map to pick another, built in or your own, and set how many play. The map's seats are the most that can, up to eight.
- **Economy** HQs and Refineries bring money, and so do Oil Wells while a unit on them holds the claim. Cities raise the supply limit for units. Engineers build and repair. Barracks, Factories, Airfields and Naval Yards train units, and an upgrade unlocks the stronger ones.
- **Maps to begin with** Tank Country for land, Island Chain for ships, Two Ridges for aircraft, Three Ways for a mix, Four Corners and Free for All for up to four and eight players.

**Not here yet** Elevation, bridges, overwatch, minimap and event log come with milestone 4, computer opponents, teams and play over the internet with milestone 6. Windows is untested.

## 4. Make terrain and vision matter

Support elevations −3 through +3 and a match-level fog toggle. Define movement costs, sight and cover by terrain and movement class. All nine [land types](docs/rules/terrain.md#ground) with cover, and lines on level ground, moved to milestone 3. So did water and coastal production tiles.

Prototype uphill sight relative to the target. Height never changes [weapon range or damage](docs/rules/lines.md#range). Trace intervening ridges for line of sight. Evaluate area effects from the impact tile to each affected tile, with intervening high ground shielding valleys in either direction. Keep the exact thresholds tunable. Add elevation, water and bridge tools to the editor.

**Exit test** — Compare the same encounter on flat ground, across a ridge and inside a valley. With fog enabled, check the board, timeline, previews and event log for leaks. With fog disabled, reveal all units except [hidden loads](docs/rules/multiplayer.md#match-settings). Balances and orders stay private.

## 5. Add the economy and roster

Schedule income, production and [Radar](docs/rules/lines.md#radar) alongside units. No building is [armed](docs/rules/buildings.md#facilities). Resolve passive income automatically. Offer production, upgrades or scans only when legal. Start with one producer before expanding. Each producer has [one advanced tier](docs/rules/buildings.md#upgrades), which unlocks new orders there and never changes existing units. Add building, Oil Well and neutral site placement to the editor.

See the [roster](docs/rules/roster.md) for every unit, its producer and its tier.

**Exit test** — Earn funds, produce a unit, upgrade and deploy it. Verify occupied spawn tiles, unaffordable production and ownership changes.

## 6. Finish single-player and multiplayer

Give AI the same filtered observations and legal commands as a human. Start with scoring objectives, movement and production. Run automated matches to detect stalls.

Use an authoritative host for 2–8 players, which is [a player's computer or a dedicated server](docs/architecture/online.md#who-runs-a-match), through a relay. Follow the [staged plan](docs/architecture/plan.md) for the order of work. Send each client only its own filtered snapshot and events. Validate actor ownership and activation IDs, reject stale commands and restore a private snapshot on reconnect. Test a full eight-player match including hidden activations and disconnects.

Finish the editor with symmetry, stamps, random maps, versions, sharing through the lobby and AI seats in test play.

Add the four [AI difficulty levels and personalities](docs/rules/ai.md), skirmish and the short [guided lessons](docs/rules/ai.md#single-player).

**First playtest** — Starts after this milestone, with the [full editor](docs/rules/maps.md#editor) and the [first playtest maps](docs/rules/maps.md#first-playtest-maps). Earlier exit tests are internal checks.
