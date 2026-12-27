# Terrain: implementation

**Updated:** 2026-12-27 · [Design](design.md) · [Testing](testing.md)

## Code map
`src/data.rs` (`Terrain` and its `Mod`s), `src/sim.rs` (`Game.terrains`, `mark_terrains`), `src/meta.rs` (`fighter_on`, `place`, `start_wave`), icons in `src/art.rs`, labels in `src/screens.rs`.

`mark_terrains` rolls from a copy of the run's seed, so layouts, loot and crits are the same as before terrain existed. A run saved without terrain loads with none.

## History
- 2026-12-27: implemented.
