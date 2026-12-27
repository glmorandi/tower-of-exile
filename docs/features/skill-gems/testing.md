# Skill gems: testing

**Updated:** 2026-12-27 · [Design](design.md) · [Implementation](implementation.md)

## Acceptance criteria
- [x] A support applies only to a skill it fits and in an open socket. *(`tests/rules.rs` › a_support_only_works)*
- [x] Each trigger casts on its event, at its place, and never faster than the cooldown; triggers feeding each other don't loop. *(`tests/rules.rs`)*
- [x] A trigger support does nothing on a Warden's only attack; a second one on a skill does nothing. *(`tests/rules.rs`)*
- [ ] How triggers look and feel in a fight. *(not playtested by a person)*
- [ ] Auras, curses and gem levelling. *(not proven: no test)*

## History
- 2026-12-27: trigger criteria; headless load test `load_report` (ignored).
- 2026-12-27: criteria written.
