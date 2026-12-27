# Chain reactions

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

One kill can tear through a pack: corpses explode and fire jumps between enemies. You build toward these effects and place Wardens to start the chain (pillar: kill packs, not monsters).

## Rules
1. Chain effects come from the build (items, gems or passives); nothing chains by default and enemies don't have them.
2. **Explosion:** an enemy killed by a Warden with this effect deals a percentage of its max HP to enemies within the radius, as the damage type of the killing blow.
3. A kill made by an explosion also explodes, with the same owner. Each enemy explodes at most once.
4. **Ignite:** a fire hit with ignite burns for a percentage of the hit per second. Only the strongest ignite on an enemy counts.
5. **Fire proliferation:** when an ignited enemy dies, enemies within the radius get its ignite with the same damage and the remaining duration plus a bonus.
6. Armour and resistances apply to all of these.
7. Each damage type has an ailment with its own way of chaining (table below).

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Explosion damage | 20 | % of dead enemy's max HP | Endless chains, or none |
| Explosion radius | 1.5 | m | |
| Delay between chain steps | 0.1 | s | Can you see the wave travel? |
| Ignite damage | 30 | % of hit per s | |
| Ignite duration | 4 | s | |
| Proliferation radius | 1.5 | m | |
| Proliferation duration bonus | 1 | s | Does fire ever go out? |

## Ailments
The chain column applies only when a passive, gem or item grants it.

| Type | Ailment | Chain |
|---|---|---|
| Physical | bleed: 20% of hit per s, 4 s | death splashes bleed nearby |
| Fire | ignite | proliferation |
| Cold | freeze: 1 s stop | frozen enemies shatter for 15% max HP |
| Lightning | shock: +20% damage taken, 3 s | jumps to 2 enemies |
| Poison | 30% of hit over 3 s, stacks | death spreads the stacks |

## Sources
| Source | Grants |
|---|---|
| Pyromancer passive notable | fire proliferation |
| Ring or relic affix | explosion, 10–20% |
| Support gems | spread or explode on the linked skill |
| Uniques (later) | bigger radius or damage |

## Edge cases
- Several explosion sources on one Warden: add the percentages; still one explosion per enemy.
- Elites killed by a chain give their normal drop and XP.
- Chain kills give XP, gold and drops like any kill.

## Open questions
- [ASSUMPTION] Fire spreads on death, not at the moment of ignite.

## History
- 2026-12-27: designed.
- 2026-12-27: ailments for all five damage types.
