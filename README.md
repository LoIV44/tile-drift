# Tile Drift

![Tile Drift, a warm paper-like sliding puzzle](assets/banner.svg)

A small, offline 15-tile puzzle in Rust. Pick a seed, slide the empty space, and put the numbered tiles back in order. Every scramble starts from the solved board and takes legal moves, so every puzzle is solvable.

## Try it

With Rust 1.70 or later:

```sh
cargo run --locked --offline -- 27 24
```

Type one command per line:

| Key | Action |
| --- | --- |
| `u`, `d`, `l`, `r` | Slide the **empty space** in that direction |
| `z` | Undo your last successful move |
| `q` | Quit |

The goal is the numbers 1 through 15 in reading order, with the empty space at bottom right. The distance shown is the sum of each numbered tile’s Manhattan distance from its goal position, not a solution-length prediction.

The optional arguments are a seed (unsigned 64-bit integer) and requested legal shuffle length (1–1000). A shuffle can take one extra move to avoid returning an already-solved board. No immediate reverse moves are used while scrambling. The shuffle is deterministic but not uniformly random, nor does its length guarantee difficulty.

## Check the reversible demo

```sh
cargo run --locked --offline -- --demo
cargo test --locked --offline
```

The demo displays a board and replays its scramble backwards, ending with all 15 tiles restored. Tests cover edges, repeatability, 500 seeded legal walks, tile distance, undo, and command handling. No dependencies, network access, user data or external assets.
