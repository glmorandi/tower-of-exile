# Terrain: testing

**Updated:** 2026-12-27 · [Design](design.md) · [Implementation](implementation.md)

## Acceptance criteria
- [x] Each map marks two different spots with two different terrains. *(`tests/rules.rs` › each_map_marks_two_different_spots)*
- [x] Gain and loss apply only on the marked spot, and survive the start of a wave. *(`tests/rules.rs` › terrain_gives_and_takes)*
- [x] Terrain survives a reload; older saves load without it. *(`tests/rules.rs` › terrain_survives_a_reload)*
- [ ] Icons and labels are readable in the window and on a phone. *(not checked on screen)*
- [ ] Players move a Warden because of a spot. *(not playtested by a person)*

## Simulation
The automated player, 40 seeds, one terrain forced under one starter against the same run without it:

- Crypt changes the outcome most and depends on who stands there: at tier 3, wins went from 32/40 to 40/40 under the Ranger and to 26/40 under the Warrior.
- Watchtower moved results little (0 to ±4 wins in 40, tiers 2 and 3).
- Shrine only cost damage, as expected: no starter fields an aura, so its gain was not measured.
- Random terrain with fixed placement barely differs from none (tiers 1 to 3).

## History
- 2026-12-27: criteria written and simulation run.
