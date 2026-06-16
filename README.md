# Conway's Game of Life

A Rust implementation of Conway's Game of Life with a GPU-backed renderer, colorful state-driven cells, and procedural audio for births and deaths.

## Run

```sh
cargo run --features app
```

Controls:

- `Space`: pause or resume
- `N`: advance one generation
- `R`: reseed the world
- `C`: clear the board
- `+` / `-`: change simulation speed
- Mouse wheel: zoom
- `WASD` / arrow keys: pan
- Left click: toggle a cell

## Test

```sh
cargo test
```

The core Life rules, known patterns, color mapping, and deterministic audio events are covered by unit tests.

The `app` feature enables Macroquad GPU rendering and Rodio output. On Windows MSVC targets, install Visual Studio Build Tools with the C++ workload so Cargo can find `link.exe`.
