# Combat and waves: testing

**Updated:** 2026-12-27 · [Design](design.md) · [Implementation](implementation.md)

## Acceptance criteria
- [x] Placing costs gold, moving is free, locked during a wave. *(`tests/rules.rs` › placement_costs_gold)*
- [x] A leak costs 1 life, an elite 10. *(`tests/rules.rs` › a_leak_costs)*
- [x] A placed Warden can be benched for a refund. *(`tests/rules.rs` › tapping_a_placed_warden)*
- [x] A Warden set to elite/boss shoots past the leader, else behaves as front. *(`tests/rules.rs` › a_warden_set_to_elites)*
- [x] The order reaches placed Wardens, survives a save, and old saves load as front. *(`tests/rules.rs` › the_target_order, a_save_from_before_target_orders)*
- [ ] 1x to 10x gives the same outcome. *(not proven: no test)*
- [ ] Touch controls on a phone. *(not proven: needs a device)*

## Playtest checks
1. Place two Wardens, start a wave, change speed mid-wave: enemies speed up and controls stay disabled until the wave ends.

## History
- 2026-12-27: criteria written.
