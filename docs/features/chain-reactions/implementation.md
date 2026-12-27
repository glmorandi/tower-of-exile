# Chain reactions: implementation

**Updated:** 2026-12-27 · [Design](design.md) · [Testing](testing.md)

## Approach
A kill queues a blast that resolves after the chain delay; its kills queue further blasts.

## Code map
| File / module | Role in this feature |
|---|---|
| `src/sim.rs` | `hit` queues blasts, `step` resolves them |

## Data and config
- **Config constants:** at the top of `src/sim.rs`
- **Persistence:** none

## Deviations from design
See [assumptions](../../ASSUMPTIONS.md).

## History
- 2026-12-27: M1 explosions, not committed.
- 2026-12-27: ported to Bevy, not committed.
