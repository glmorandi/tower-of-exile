# Mercenaries

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

Every Warden is a hired mercenary with their own rolls. Hunting for the right hire and building them is a main goal (pillars: a tower is a character; hires change decisions).

## Rules
1. Hiring costs coin. Dismissing is free and returns items and gems to the stash; level and passives are lost.
2. Each hire rolls class, rarity, attribute growth, 1–3 traits and skill and support slot counts. Rolls never change.
3. Some traits are strong and carry a drawback.
4. There is no permanent death.
5. Each Warden levels alone; only those on the field gain XP. New hires start near the field's average level.
6. Level cap 100.

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Starting mercenaries | 4, one per class | | |
| Roster limit | 20 | mercenaries | |
| Hire cost: common / rare / elite | 100 / 500 / 2000 | coin | |
| Traits: common / rare / elite | 1 / 2 / 3 | traits | |
| Recruits on offer | 5, refreshed after each map | | Is hunting fun or slow? |
| New hire level | field average − 2 | levels | |
| XP to next level | 200 × current level | XP | Is 100 reachable? |
| XP per kill / elite | 1 × map tier / 50 × map tier | XP | |

## Classes
| Class | Attribute (theme, not a stat) | Core identity | Starting skill |
|---|---|---|---|
| Ranger | Dexterity | precision, agility, ranged combat | Volley |
| Mage | Intelligence | magic and supernatural forces | Fireball |
| Warrior | Strength | physical power and martial prowess | Cleave |
| Templar | Faith | divine power and spiritual conviction | Thunder Clap |

Base classes are broad on purpose: their Ascendancies are the [specialization paths](../specializations/design.md).

## Open questions
- [ASSUMPTION] Example traits: "Pyromaniac: +40% fire damage, −20% range"; "Veteran: +10% XP".

## History
- 2026-12-27: designed.
- 2026-12-27: six classes became four base classes; Gravecaller and Trapper were removed.
