# Drawing test

Measures how many units can be drawn at once, for [stage 2](../../docs/architecture/plan.md#stage-2--small-3d-match). Everything is in sight, moving and casting shadows on a 64 × 64 board.

```sh
cd examples/drawing
cargo run --release --locked -- simple 480
cargo run --release --locked -- abrams 200
cargo run --release --locked -- detailed 200
```

Each run opens a 1920 × 1080 window for about 13 seconds, prints the result and closes. Add a file name to save a picture, and a zoom such as `7` after it to look closer. `WGPU_ADAPTER_NAME` picks a graphics card by part of its name.

`abrams` is the worst case for the [game version](../../asset-src/abrams/README.md#game-version). Every tank fires, turns its turret and moves its own tracks all the time.

## Results on 2026-12-22

Linux, 1920 × 1080, no frame limit. The [target](../../docs/architecture/delivery.md#performance-targets) is 60 frames a second and never under 30 on the minimum computer, which has not been tested. The built-in graphics stand in for a weak one.

| Drawn | Radeon RX 7900 XTX | Radeon 610M built-in graphics, four cores |
| --- | --- | --- |
| 480 simple units | 710, slowest 1% at 2.2 ms | 112, slowest 1% at 10.0 ms |
| 200 Abrams, game version | 275, slowest 1% at 4.7 ms | 50, slowest 1% at 20.6 ms |
| 480 Abrams, game version | 178 on four cores, slowest 1% at 6.9 ms | 37, slowest 1% at 28.1 ms |
| 200 Abrams, detailed | 88, slowest 1% at 14.7 ms | Not run |
