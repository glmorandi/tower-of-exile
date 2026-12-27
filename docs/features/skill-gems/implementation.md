# Skill gems: implementation

**Updated:** 2026-12-27 · [Design](design.md) · [Testing](testing.md)

## Code map
`src/data.rs` (`SKILLS`, `SUPPORTS`), `src/meta.rs` (`socket`, `fighter`), `src/sim.rs`. Triggers: `Mod::Trigger`, `Merc::idle_trigger`, `Game::notice_death` and `notice_breach`; the cooldown loop in `Game::step` casts them.

## Deviations from design
See [assumptions](../../ASSUMPTIONS.md).

## History
- 2026-12-27: trigger supports.
- 2026-12-27: implemented, not committed.
