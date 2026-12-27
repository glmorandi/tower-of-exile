# Combat and waves: implementation

**Updated:** 2026-12-27 · [Design](design.md) · [Testing](testing.md)

## Approach
Rules live in an engine-free module held as one Bevy resource and stepped at a fixed 1/60 s; speed runs more steps per frame, so it doesn't change outcomes. Bevy only draws state and feeds input. Entities per enemy were left for later.

## Code map
| File / module | Role in this feature |
|---|---|
| `src/sim.rs` | map, waves, placement, targeting, the three starting attacks |
| `src/lib.rs` | Bevy app: drawing with gizmos, buttons, mouse, touch and keys, fixed-step loop |
| `src/main.rs` | desktop and web entry |
| `web/` | browser page and build script (see [README](../../../README.md)) |

## Data and config
- **Config constants:** at the top of `src/sim.rs`
- **Persistence:** none

## Deviations from design
See [assumptions](../../ASSUMPTIONS.md).

## History
- 2026-12-27: M1 greybox, not committed.
- 2026-12-27: ported to Bevy, not committed.
