# Skill gems

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

Skill gems decide what a Warden casts; support gems change how it behaves. This is the main source of build variety.

## Rules
1. Each Warden has fixed skill slots and support slots per skill, rolled at hire. Items add no sockets.
2. Wardens cast automatically whenever a target is in range.
3. Gems drop as loot, move freely between Wardens between waves, and level with the Warden using them.
4. A support applies only to the skill it is linked to and only if their tags match (attack, spell, projectile, area, aura, curse).
5. Skills can damage, buff allies (auras) or debuff enemies (curses). Different auras stack; identical ones don't. A Warden can be built purely to support.

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Skill slots | 1–3, usually 2 | slots | Is a 1-skill hire ever worth it? |
| Support slots per skill | 2–5 | slots | |
| Support slots unlock at Warden level | 1, 10, 25, 45, 70 | level | |
| Gem max level | 20 | | |
| Gem drop chance | 0.3 | % per kill | |
| Gems | 25 droppable skills, 32 supports | | |

## Trigger supports
1. A trigger support takes the linked skill off its cooldown: it is cast only when its event happens, at the place of the event, with +50% damage.
2. The skill's normal cooldown is the minimum time between casts. An event that arrives sooner is lost, so triggers can set each other off without looping.
3. A Warden keeps at least one attack on cooldown (a path skill counts). Otherwise the first attack skill ignores its trigger support.
4. Only the first trigger support on a skill counts.

| Support | Event | What to watch in playtests |
|---|---|---|
| Cold Harvest | The Warden kills a frozen enemy | Is freezing common enough without a second Warden? |
| Massacre | Every 10 enemies that die in reach | |
| Last Stand | An enemy passes 75% of the path, anywhere on the map | Is global reach too strong for short-range skills? |

## Starting skills
| Skill | Effect |
|---|---|
| Volley | 8 physical, 1.5/s, range 4 m, pierces 5 enemies |
| Fireball | 14 fire, 1.5 m splash, 0.7/s, range 3 m |
| Cleave | 10 physical, 1.0/s, range 1.5 m, hits all in range, 20% slow for 1 s |

## Ground, minions and knockback
1. Ground skills leave a patch at the target that strikes once a second; it vanishes when the wave ends.
2. Minion skills raise minions ahead of the leading enemy; they march back up the path, hit up to 3 enemies once a second and last 5 s. Enemies walk past them.
3. Knockback moves a non-boss enemy at most once every 2 s and 3 m in its life.

## History
- 2026-12-27: trigger supports added.
- 2026-12-27: ground, minion and knockback skills added.
- 2026-12-27: designed.
