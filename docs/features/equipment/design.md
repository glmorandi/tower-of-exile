# Equipment

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

Kills drop items with random affixes. You decide which Warden wears what, so one drop can redefine a build (pillars: a tower is a character; loot changes decisions).

## Rules
1. Each Warden has 5 slots: weapon, armour, amulet, ring, relic. Relics carry unusual, build-changing affixes.
2. Weapons are class-locked; the other slots fit anyone.
3. Rarity sets the affix count. No affix appears twice on one item.
4. Drops fall where monsters die and reach the shared stash when the wave ends; there is nothing to click during a wave. Leaving mid-wave loses them.
10. Every item has a base type with a small built-in bonus, and is named after its first two affixes.
5. Equipping and swapping is free and only between waves.
6. Salvaging an item destroys it and gives shards, spent on [crafting](../crafting/design.md).
7. A loot filter hides unwanted drops.
8. The map tier limits how high affixes roll.
9. An item needs only a minimum Warden level to equip; there are no attribute requirements.

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Drop chance | 1 | % per kill | About 35 items per map |
| Elite drop | 1, magic or better | item | |
| Rarity: normal / magic / rare / unique | 60 / 30 / 9.5 / 0.5 | % | See [uniques](../uniques/design.md) |
| Affixes: normal / magic / rare | 0 / 2 / 4 | affixes | Is normal loot just noise? |
| Required level | map tier × 3 [ASSUMPTION] | level | Can new hires use what drops? |
| Stash size | 100 | items | How often it fills |
| Flat damage | +2 to +6 | dmg | |
| Increased damage | 10–30 | % | |
| Attack speed | 5–15 | % | |
| Range | 0.25–0.75 | m | Likely the strongest affix |
| Crit chance (crit deals 150%) | 3–8 | % | |
| Slow on hit | 5–10 | % for 1 s | |
| Armour / resistance penetration | 5–15 | % points | Answer to tough waves |

Ranges are for item level 5; each +5 item levels adds 50% of the base range.

## Edge cases
- Full stash: the new drop is auto-salvaged if normal, otherwise held until the wave ends.
- Removing a Warden from the field keeps their items; dismissing returns them to the stash.
- Slows don't stack: the strongest applies.

## Open questions

## History
- 2026-12-27: loot falls on the field; base types and names.
- 2026-12-27: designed.
- 2026-12-27: drop chance lowered for packed waves.
- 2026-12-27: 5 slots, loot filter.
- 2026-12-27: minimum level requirement.
