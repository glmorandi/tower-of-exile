# Tower of Exile — Game Design Document

**Version:** 0.9 · **Updated:** 2026-12-27 · [Features](#feature-index) · [Decisions](#decisions) · [Change log](#change-log) · [Assumptions](ASSUMPTIONS.md)

## Summary
In a dark world that exiled its own, you hire mercenary Wardens who fight as towers. You place them along the path of huge monster packs, build them with gems, passives and looted items, and watch the chain reactions. You run consumable maps of rising tiers, hunting for better loot and better hires. You lose a map when too many monsters get through.

| | |
|---|---|
| Genre and camera | Tower defense with action-RPG progression; 2D top-down; pixel art generated in code |
| Audience | ARPG fans who like theorycrafting |
| Platforms and input | PC (Linux, macOS, Windows) first, mouse and keyboard; browser; Android and iOS with touch |
| Session | One map of 20 waves, about 20 minutes at 1x speed; speed control 1x–10x |
| Engine | Bevy 0.20 (Rust), 2D |
| Scope | Offline single-player; prototype first, no deadline [ASSUMPTION]; monetization undecided |
| References | Diablo 2: rarity tiers, loot excitement. Path of Exile: passive tree, gems, maps. Grim Dawn: specializations, recipes, gritty tone. Original names, art and content throughout. |

## Pillars
1. **A tower is a character.** Every Warden is different; there is no upgrade button.
2. **Very wide, deep builds.** Gems, a shared passive tree, traits and items must combine in many ways; a single best build is a balance bug.
3. **Loot and hires change decisions.** A good drop or recruit should make you rethink the whole warband.
4. **Kill packs, not monsters.** Maps are heavily packed and the best builds set off chain reactions.
5. **Prepare, then watch.** All choices happen before and between waves; during a wave you have no controls.

## Core loop
```
pick a map → place Wardens → waves → loot and XP → build and hire → harder maps
```
- **Seconds:** Wardens cast their [skills](features/skill-gems/design.md) automatically into packs ([combat and waves](features/combat-waves/design.md)); deaths set off [chain reactions](features/chain-reactions/design.md)
- **Minutes:** between waves, sort [items](features/equipment/design.md) and gems and spend [passive points](features/skill-tree/design.md)
- **Between maps:** hire and dismiss [mercenaries](features/mercenaries/design.md), choose and modify the next [map](features/maps/design.md)

## Feature index

| Feature | Status | Scope | Summary | Docs |
|---|---|---|---|---|
| Combat and waves | in progress | MVP | Fixed path and build spots, damage types, packed 20-wave maps, lives | [design](features/combat-waves/design.md) |
| Terrain | in progress | later | Two build spots per map give one thing and take another | [design](features/terrain/design.md) |
| Mercenaries | in progress | MVP | Hire Wardens with rolled rarity, growth, traits and slots; 4 base classes | [design](features/mercenaries/design.md) |
| Skill gems | in progress | MVP | Droppable skill and support gems, including auras and curses | [design](features/skill-gems/design.md) |
| Passive tree | in progress | MVP | One shared tree, a different start per class | [design](features/skill-tree/design.md) |
| Equipment | in progress | MVP | 5 slots, random affixes, drops from kills | [design](features/equipment/design.md) |
| Chain reactions | in progress | MVP | Ailments that spread and corpses that explode | [design](features/chain-reactions/design.md) |
| Maps | in progress | MVP | Consumable, modifiable maps in tiers 1–30; coin and penalties | [design](features/maps/design.md) |
| Stash and loot filter | in progress | MVP | Shared stash, compare tooltips, filter, salvage | [design](features/stash/design.md) |
| Saving | in progress | MVP | Offline save of warband, items, gems and maps | [design](features/saving/design.md) |
| Specializations | in progress | later | From level 20, each class picks a second path from its own set | [design](features/specializations/design.md) |
| Crafting | in progress | later | Grim Dawn-style recipes and components first, random orbs later; also on maps | [design](features/crafting/design.md) |
| Bosses | in progress | later | Some stun, disable or cut Warden damage, attack speed or other stats | [design](features/bosses/design.md) |
| Uniques | in progress | later | Hand-made items with build-changing effects | [design](features/uniques/design.md) |
| Pinnacle maps | in progress | later | Hand-made very hard maps with unique bosses and drops | [design](features/pinnacle-maps/design.md) |
| Endless map | in progress | later | Scaling waves until defeat, scored; needs a rare key, no XP loss | [design](features/endless-map/design.md) |
| Commander tree | in progress | later | Account-wide bonuses earned from maps | [design](features/commander-tree/design.md) |
| Creative mode | idea | later | End-game unlock, to be designed far in the future | — |

## Milestones
1. **M1, greybox defense:** combat and waves · done when: a 10-wave map can be won and lost with 3 placed Wardens, and an explosion chain clears a pack.
2. **M2, loot and hiring:** equipment, mercenaries, stash · done when: a hired Warden can equip a dropped item and visibly change damage numbers.
3. **M3, builds:** skill gems, passive tree, saving · done when: two Wardens of one class play clearly differently and survive a restart.
4. **M4, first playable:** maps · done when: tiers 1–5 with modifiers can be run, failed and replayed.

## Decisions

| ID | Date | Decision | Alternatives considered | Why | Affects |
|---|---|---|---|---|---|
| D-001 | 2026-12-27 | Wardens keep items, level and skills across maps | roguelite runs | Designer's choice | [equipment](features/equipment/design.md) |
| D-002 | 2026-12-27 | Cap of 5 Wardens on the field | unlimited towers | Keeps builds manageable | [combat and waves](features/combat-waves/design.md) |
| D-003 | 2026-12-27 | Heavily packed maps with weak enemies | fewer, tougher enemies | Designer's choice; feeds chain reactions | [combat and waves](features/combat-waves/design.md) |
| D-004 | 2026-12-27 | No player input during waves | active skills; controllable hero | Designer's choice | [combat and waves](features/combat-waves/design.md) |
| D-005 | 2026-12-27 | Mercenaries, hired and dismissed at will | fixed named roster | Variety and min-maxing | [mercenaries](features/mercenaries/design.md) |
| D-006 | 2026-12-27 | No campaign; consumable tiered maps, capped at 30 | campaign; infinite tiers | Designer's choice; infinite play goes to the endless map | [maps](features/maps/design.md) |
| D-007 | 2026-12-27 | Skills from gems, passives from one shared tree | a small tree per class | Very wide build variety | [skill gems](features/skill-gems/design.md), [passive tree](features/skill-tree/design.md) |
| D-008 | 2026-12-27 | 5 item slots | 4 slots; 8 slots | Simpler inventory | [equipment](features/equipment/design.md) |
| D-009 | 2026-12-27 | Web, 2D, plain JavaScript and canvas → superseded by D-010 | Godot; Unity | Designer's choice to start simple | [combat and waves](features/combat-waves/design.md) |
| D-010 | 2026-12-27 | Bevy, 2D placeholders, exported to browser, Android, iOS, Linux, macOS and Windows | plain JavaScript | Designer's choice: one codebase for every target | [combat and waves](features/combat-waves/design.md) |

## Open questions
- **Assumptions to confirm:** scope, and the numbers in each feature note.
- **Pending:** final name ("Tower of Exile" is close to "Path of Exile").
- **Risks:**
  - About 250 enemies plus chains may not run well or stay readable, especially on mobile. Not stress-tested yet.
  - Build screens for 5 Wardens may be a chore, especially on touch. Time the pause between waves (target under 45 s).
  - Build variety may collapse into one best combination. Compare builds at M3.

## Change log
**0.9 (2026-12-27):** six classes became four base classes (Ranger, Mage, Warrior, Templar).
**0.9:** Gravecaller, Trapper and Stormwarden classes; summon, ground and knockback skills; loot drops on the field; pixel art.
**0.1 (2026-12-27):** first draft.
**0.2 (2026-12-27):** persistence confirmed; packed maps; [chain reactions](features/chain-reactions/design.md) designed; engine and graphics pending.
**0.8 (2026-12-27):** later features implemented: specializations, crafting, bosses, uniques, pinnacle and endless maps, commander tree.
**0.7 (2026-12-27):** MVP implemented; choices to review in [assumptions](ASSUMPTIONS.md).
**0.6 (2026-12-27):** moved to Bevy (D-010); M1 ported.
**0.5 (2026-12-27):** web stack chosen (D-009); M1 greybox built.
**0.4 (2026-12-27):** assumptions confirmed: Warden cap, slots, traits, chains, item level requirement, map length; speed control added.
**0.3 (2026-12-27):** design quiz: [mercenaries](features/mercenaries/design.md), [skill gems](features/skill-gems/design.md) and [maps](features/maps/design.md) designed; D-004 to D-008.
