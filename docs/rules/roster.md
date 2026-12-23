# Unit roster

[Index](../INDEX.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Producers](buildings.md#facilities) · [Upgrades](buildings.md#upgrades) · Built by [Data files](../architecture/content.md), [Client](../architecture/client.md), [AI architecture](../architecture/ai.md), [Tests](../architecture/delivery.md), [Simulation](../architecture/simulation.md)

**8.1** Units approved for the first playtest. Tables below give names and roles. [AP](activation.md#provisional-roster), [movement and tempo](#movement-and-tempo), [sight](#sight), [weapons and health](#weapons-and-health) and [prices, supply and build time](#prices-supply-and-build-time) are provisional playtest values.

## Ground

| Producer | Unit | Tier | Role |
| --- | --- | --- | --- |
| Barracks | Infantry | Basic | Cheap all-round foot unit. Captures and holds sites |
| Barracks, [HQ](buildings.md#facilities) | [Engineer](buildings.md#construction) | Basic | Builds, clears, demolishes and repairs buildings |
| Barracks | Machine Gunner | Advanced | Strong against foot, weak against armor |
| Barracks | Rocket Man | Advanced | Strong against armor, weak against foot |
| Barracks | Sniper | Advanced | Long range and sight against foot. Fragile, little effect on vehicles |
| Barracks | Mortar | Advanced | Short-range artillery, effective against foot and ground vehicles. As fragile as the Sniper |
| Factory | Humvee | Basic | Fast scout. Carries one foot unit and gives light support. Vulnerable without escort |
| Factory | Armored Personnel Carrier | Advanced | Tougher scout. Carries two foot units and gives support. Vulnerable without escort |
| Factory | Tank | Basic | Direct-fire armor |
| Factory | Battle Tank | Advanced | Tougher Tank |
| Factory | Artillery | Basic | Indirect fire, vulnerable up close |
| Factory | Howitzer | Advanced | Stronger Artillery |
| Factory | Anti-Air Machine Gunner | Basic | Vehicle. Ground defense against aircraft, cannot capture |
| Factory | SAM | Advanced | Longer-range air defense |
| Factory | L2L Rockets | Basic | Wide-area rocket barrage |
| Factory | Long-range L2L Rockets | Advanced | Longer-range barrage |

**8.12** Humvee and Armored Personnel Carrier added. See their [transport rules](transport.md#ground-transports). **Revision at stage 3** Both also scout, with more [sight](#sight) than any other ground vehicle. For that they [cost](#prices-supply-and-build-time) 50 more, and their weak guns and armor stay.

Any [foot unit](buildings.md#capture) can capture. Rockets differ from Artillery through blast, damage and range, since [damage is deterministic](combat.md#damage). When tuning stats, keep that separation and keep Mortar from replacing Rocket Man, Machine Gunner or Artillery.

## Air

All produced at the [Airfield](buildings.md#facilities).

| Unit | Tier | Role |
| --- | --- | --- |
| Fighter | Basic | Fast air control and interception |
| Stealth Fighter | Advanced | [Stealth](aircraft.md#stealth) and long-range air-to-air missiles |
| Bomber | Basic | Heavy damage to ground units and buildings, vulnerable to Fighters and air defense |
| Strategic Bomber | Advanced | Tougher Bomber with a larger blast |
| Helicopter | Basic | Attacks ground and air units directly, moderate against both |
| Close Air Support | Advanced | Fixed-wing ground attacker with a rotary cannon. Very effective against foot and vehicles, slightly better than the Helicopter against Fighters |
| Transport Copter | Basic | Carries foot units only |
| Heavy Transport Copter | Advanced | Also carries ground vehicles |
| AWACS | Basic | Unarmed flying long-range spotter |

**Revision 8.10** Close Air Support replaces the Attack Helicopter. Movement sits between Helicopter and Fighter. AP, speed and sight carry over provisionally.

**Deferred** Electronic Warfare Platform until after initial playtesting.

## Naval

All produced at the [Naval yard](buildings.md#facilities).

| Unit | Tier | Role |
| --- | --- | --- |
| Gun Boat | Basic | Cheap, fast patrol vessel |
| Destroyer | Advanced | Escort and submarine hunter with [sonar](naval.md#detection) |
| Submarine | Basic | Submerged ambush against ships |
| Missile Submarine | Advanced | Strikes land targets with [missiles](naval.md#navigation), surfaced or submerged |
| Cruiser | Basic | Fleet air defense. Strong against aircraft, moderate against ships |
| Battle Cruiser | Advanced | Stronger Cruiser |
| Battleship | Basic | Slow, tough and expensive long-range bombardment |
| Carrier | Advanced | Gives up bombardment to receive and repair aircraft, excluding both Bombers. Cannot produce aircraft |
| [Lander](transport.md) | Basic | Carries foot units only |
| Heavy Lander | Advanced | Also carries ground vehicles |

## Movement and tempo

**8.8 provisional** Every unit has base cooldown 12 and varies only by speed. Movement is the total [allowance](movement.md#steps) per activation. Delay is after spending all [AP](activation.md#provisional-roster), before any [savings](scheduling.md#delay).

| Class | Unit | Movement | Speed | Delay |
| --- | --- | ---: | ---: | ---: |
| Foot | Infantry | 3 | 100 | 12 |
| Foot | Engineer | 3 | 100 | 12 |
| Foot | Machine Gunner | 2 | 100 | 12 |
| Foot | Rocket Man | 3 | 80 | 15 |
| Foot | Sniper | 3 | 100 | 12 |
| Foot | Mortar | 2 | 80 | 15 |
| Tracked | Armored Personnel Carrier | 5 | 100 | 12 |
| Tracked | Tank | 5 | 100 | 12 |
| Tracked | Battle Tank | 4 | 80 | 15 |
| Tracked | Howitzer | 3 | 75 | 16 |
| Wheeled | Humvee | 7 | 120 | 10 |
| Wheeled | Artillery | 4 | 80 | 15 |
| Wheeled | Anti-Air Machine Gunner | 6 | 120 | 10 |
| Wheeled | SAM | 5 | 80 | 15 |
| Wheeled | L2L Rockets | 5 | 80 | 15 |
| Wheeled | Long-range L2L Rockets | 4 | 75 | 16 |
| Air | Fighter | 8 | 150 | 8 |
| Air | Stealth Fighter | 8 | 150 | 8 |
| Air | Bomber | 7 | 100 | 12 |
| Air | Strategic Bomber | 6 | 80 | 15 |
| Air | Helicopter | 6 | 120 | 10 |
| Air | Close Air Support | 7 | 120 | 10 |
| Air | Transport Copter | 7 | 120 | 10 |
| Air | Heavy Transport Copter | 6 | 100 | 12 |
| Air | AWACS | 7 | 100 | 12 |
| Sea | Gun Boat | 8 | 120 | 10 |
| Sea | Destroyer | 7 | 120 | 10 |
| Sea | Submarine | 6 | 100 | 12 |
| Sea | Missile Submarine | 6 | 80 | 15 |
| Sea | Cruiser | 6 | 100 | 12 |
| Sea | Battle Cruiser | 5 | 80 | 15 |
| Sea | Battleship | 4 | 75 | 16 |
| Sea | Carrier | 5 | 80 | 15 |
| Sea | Lander | 6 | 100 | 12 |
| Sea | Heavy Lander | 5 | 80 | 15 |

## Sight

**8.9 provisional** Base [sight](lines.md#range) in tiles on level ground. The last column is detection of an airborne [Stealth Fighter](aircraft.md#stealth), whose missile range is 4. Submerged submarines use [half sight](naval.md#detection).

| Class | Unit | Sight | Against stealth |
| --- | --- | ---: | ---: |
| Foot | Infantry | 3 | 1 |
| Foot | Engineer | 2 | 1 |
| Foot | Machine Gunner | 3 | 1 |
| Foot | Rocket Man | 3 | 1 |
| Foot | Sniper | 5 | 2 |
| Foot | Mortar | 2 | 1 |
| Ground vehicle | Humvee | 5 | 2 |
| Ground vehicle | Armored Personnel Carrier | 5 | 2 |
| Ground vehicle | Tank | 3 | 1 |
| Ground vehicle | Battle Tank | 3 | 1 |
| Ground vehicle | Artillery | 2 | 1 |
| Ground vehicle | Howitzer | 2 | 1 |
| Ground vehicle | Anti-Air Machine Gunner | 4 | 2 |
| Ground vehicle | SAM | 4 | 2 |
| Ground vehicle | L2L Rockets | 2 | 1 |
| Ground vehicle | Long-range L2L Rockets | 2 | 1 |
| Air | Fighter | 5 | 2 |
| Air | Stealth Fighter | 5 | 2 |
| Air | Bomber | 3 | 1 |
| Air | Strategic Bomber | 3 | 1 |
| Air | Helicopter | 4 | 2 |
| Air | Close Air Support | 4 | 2 |
| Air | Transport Copter | 3 | 1 |
| Air | Heavy Transport Copter | 3 | 1 |
| Air | AWACS | 10 | 5 |
| Sea | Gun Boat | 4 | 2 |
| Sea | Destroyer | 5 | 2 |
| Sea | Submarine | 3 | 1 |
| Sea | Missile Submarine | 4 | 2 |
| Sea | Cruiser | 6 | 3 |
| Sea | Battle Cruiser | 6 | 3 |
| Sea | Battleship | 4 | 2 |
| Sea | Carrier | 4 | 2 |
| Sea | Lander | 3 | 1 |
| Sea | Heavy Lander | 3 | 1 |

## Weapons and health

**8.11 provisional** Range is [Manhattan distance](lines.md#range) and direct fire unless marked. Blast is the diamond radius, 0 for one tile. Base damage uses [damage types](combat.md#damage-types). A second row is a second weapon. Ground targets include buildings, [parked aircraft](aircraft.md#landing) and beached landers. Players see health as a [percentage](health.md#survival).

| Unit | Health | Weapon | Base | Range | Blast | Targets |
| --- | ---: | --- | ---: | --- | --- | --- |
| Infantry | 100 | Bullets | 40 | 1–2 | — | Ground, surface |
| Engineer | 100 | Bullets | 20 | 1–2 | — | Ground, surface |
| Machine Gunner | 100 | Bullets | 60 | 1–2 | — | Ground, surface |
| Rocket Man | 100 | Rocket | 60 | 1–2 | — | Ground, surface |
| Sniper | 60 | Bullets | 50 | 1–4 | — | Ground, surface |
| Mortar | 60 | Explosive | 50 | 2–3 indirect | 0 | Ground, surface |
| Humvee | 80 | Bullets | 30 | 1–2 | — | Ground, surface |
| Armored Personnel Carrier | 120 | Bullets | 40 | 1–2 | — | Ground, surface |
| Tank | 100 | Cannon | 60 | 1–2 | — | Ground, surface |
| Battle Tank | 140 | Cannon | 70 | 1–2 | — | Ground, surface |
|  |  | Bullets | 50 | 1–2 | — | Ground, surface |
| Artillery | 100 | Explosive | 50 | 2–5 indirect | 1 | Ground, surface |
| Howitzer | 100 | Explosive | 60 | 2–6 indirect | 1 | Ground, surface |
| Anti-Air Machine Gunner | 100 | Anti-air gun | 40 | 1–2 | — | Ground, surface, air |
| SAM | 100 | Air-defense missile | 60 | 1–5 | — | Air |
| L2L Rockets | 100 | Explosive | 35 | 3–6 indirect | 2 | Ground, surface |
| Long-range L2L Rockets | 100 | Explosive | 35 | 4–9 indirect | 2 | Ground, surface |
| Fighter | 100 | Air-defense missile | 60 | 1–3 | — | Air |
| Stealth Fighter | 100 | Air-defense missile | 60 | 1–4 | — | Air |
| Bomber | 100 | Explosive | 80 | 0–1 | 0 | Ground, surface |
| Strategic Bomber | 130 | Explosive | 80 | 0–1 | 1 | Ground, surface |
| Helicopter | 100 | Rocket | 40 | 1–2 | — | Ground, surface |
|  |  | Bullets | 50 | 1–2 | — | Ground, surface, air |
| Close Air Support | 100 | Rotary cannon | 60 | 1–2 | — | Ground, surface, air |
| Gun Boat | 100 | Cannon | 50 | 1–2 | — | Ground, surface |
| Destroyer | 100 | Cannon | 60 | 1–3 | — | Ground, surface |
|  |  | Torpedo | 60 | 1–2 | — | Submarines in either state |
| Submarine | 100 | Torpedo | 60 | 1–3 | — | Surface, submerged |
| Missile Submarine | 100 | Torpedo | 60 | 1–3 | — | Surface, submerged |
|  |  | Explosive | 60 | 2–7 surfaced, 2–6 submerged, indirect | 0 | Ground |
| Cruiser | 100 | Air-defense missile | 50 | 1–4 | — | Air |
|  |  | Cannon | 60 | 1–3 | — | Ground, surface |
| Battle Cruiser | 130 | Air-defense missile | 60 | 1–5 | — | Air |
|  |  | Cannon | 80 | 1–3 | — | Ground, surface |
| Battleship | 160 | Explosive | 80 | 2–7 indirect | 1 | Ground, surface |
|  |  | Cannon | 60 | 1–2 | — | Ground, surface |
| Carrier | 140 | Anti-air gun | 40 | 1–2 | — | Air |
| Transport Copter, Heavy Transport Copter, AWACS, Lander, Heavy Lander | 100 | Unarmed | — | — | — | — |

## Prices, supply and build time

**8.14 provisional** Ticks are operational [build time](production.md#queue). See [income and building prices](economy.md#provisional-and-deferred).

| Producer | Unit | Price | Supply | Ticks |
| --- | --- | ---: | ---: | ---: |
| Barracks | Infantry | 100 | 1 | 8 |
| Barracks, HQ | Engineer | 150 | 1 | 10, or 20 at an [HQ](buildings.md#facilities) |
| Barracks | Machine Gunner | 200 | 2 | 12 |
| Barracks | Rocket Man | 200 | 2 | 12 |
| Barracks | Sniper | 250 | 2 | 12 |
| Barracks | Mortar | 250 | 2 | 14 |
| Factory | Humvee | 250 | 2 | 10 |
| Factory | Armored Personnel Carrier | 400 | 3 | 16 |
| Factory | Tank | 400 | 4 | 16 |
| Factory | Battle Tank | 700 | 6 | 24 |
| Factory | Artillery | 400 | 4 | 18 |
| Factory | Howitzer | 600 | 5 | 22 |
| Factory | Anti-Air Machine Gunner | 250 | 2 | 12 |
| Factory | SAM | 500 | 4 | 18 |
| Factory | L2L Rockets | 500 | 4 | 20 |
| Factory | Long-range L2L Rockets | 700 | 5 | 24 |
| Airfield | Fighter | 500 | 4 | 18 |
| Airfield | Stealth Fighter | 800 | 5 | 24 |
| Airfield | Bomber | 600 | 5 | 20 |
| Airfield | Strategic Bomber | 900 | 7 | 28 |
| Airfield | Helicopter | 400 | 3 | 16 |
| Airfield | Close Air Support | 700 | 5 | 22 |
| Airfield | Transport Copter | 300 | 2 | 14 |
| Airfield | Heavy Transport Copter | 500 | 4 | 18 |
| Airfield | AWACS | 500 | 3 | 18 |
| Naval yard | Gun Boat | 300 | 3 | 14 |
| Naval yard | Destroyer | 500 | 4 | 20 |
| Naval yard | Submarine | 500 | 4 | 20 |
| Naval yard | Missile Submarine | 800 | 6 | 26 |
| Naval yard | Cruiser | 600 | 5 | 22 |
| Naval yard | Battle Cruiser | 900 | 7 | 28 |
| Naval yard | Battleship | 1000 | 8 | 32 |
| Naval yard | Carrier | 1000 | 8 | 32 |
| Naval yard | Lander | 250 | 2 | 12 |
| Naval yard | Heavy Lander | 450 | 4 | 18 |

**8.15** No experience, veterancy or promotions initially.
