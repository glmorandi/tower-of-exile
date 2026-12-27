# Maps

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

There is no campaign. You choose a map item, optionally make it harder for more reward, and run it once.

## Rules
1. Starting a map consumes it. A tier 1 map is free and always available.
2. Maps drop from kills, at the current tier or one above, up to tier 30.
3. Rarity sets the number of modifiers. Each makes the map harder and raises loot quantity or rarity.
4. Winning pays coin. Gold exists only inside a map and resets; coin persists and pays for hiring and crafting.
5. Failing or abandoning a map loses the map and some XP progress on the fielded Wardens, never a level. It also costs 10% of coin. Loot and XP earned are kept.
6. Closing the game mid-map resumes at the start of the current wave.
7. A dropped map may carry one monster family, shown when choosing it and in the wave preview. The free tier 1 map and pinnacle and endless maps never do. See [combat and waves](../combat-waves/design.md).

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Tiers | 1–30 | | |
| Enemy HP per tier | ×1.75 to tier 12, then ×1.2 | | A simple test player reaches tier 30 |
| Map drop chance | 0.1 | % per kill | Can players sustain their tier? |
| Drop tier: same / +1 | 80 / 20 | % | |
| Modifiers: normal / magic / rare | 0 / 1–2 / 3–4 | | |
| XP lost on failure | 10 | % of progress in current level | |
| Coin for winning | 100 × tier | coin | |

Example modifiers: +30% pack size; enemies +40% HP; enemies +30% fire resistance; dying enemies heal those nearby.

## Related
[Pinnacle maps](../pinnacle-maps/design.md), [endless map](../endless-map/design.md), [crafting](../crafting/design.md), [bosses](../bosses/design.md).

## History
- 2026-12-27: designed.
- 2026-12-27: monster families.
