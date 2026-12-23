# Terrain

Tiles, edges, water, bridges, slopes and loose props of the board. One model unit is one tile, with the ground at zero and the tile centered. Everything uses one material with colors at the corners of its meshes.

![A patch of board](art/terrain-bevy.png)

![Units in a wood, on mountains and in a town](art/terrain-close.png)

- [`scripts/build.py`](scripts/build.py) generates [`art/terrain.blend`](art/terrain.blend), where every piece sits on its own Empty in rows.
- `asset-src/scripts/rebuild.sh terrain` bakes one GLB per terrain into `assets/models/terrain/` and writes `assets/models/terrain.ron`. Its fields are explained in [the shared README](../README.md#terrain).
- `asset-src/scripts/pictures.sh board <folder> 1 2 3` saves a patch of 12 by 12 tiles for each of the seeds 1, 2 and 3.
- `asset-src/scripts/pictures.sh land <folder> woods peaks hills wood-1-0 range-1-0 mix-1-0` saves close views with units from the angle of the game.
- `python3 asset-src/scripts/check.py terrain` checks triangles, borders, heights, variants and names.

Pieces by `kind`:

| Kind | What it is |
| --- | --- |
| `ground` | A whole tile of land in at least five looks, in any quarter turn. Hills and mountains rise to `stand` in the middle |
| `path` | A road over the ground of the land around it, picked by the sides it joins |
| `fringe` | An uneven lip over the neighbor to the east (+X) at the same height |
| `water` | Water with its shore inside the tile, picked by the sides where water or a bridge follows |
| `point` | The tip of land that touches a water tile only at a corner, between east and south at rest |
| `bank`, `cliff` | One level down to the east. A cliff is for steps of two or more levels and is stacked |
| `deck`, `pier`, `rail` | A bridge along X, its supports, and a rail for its east side at rest |
