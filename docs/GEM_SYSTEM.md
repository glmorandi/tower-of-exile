# Gem system

**Status:** design decided, rework in progress. Everything not listed under "Decided" is a TODO.

Gems are either **primary** or **support**.

- **Primary gem:** anything that produces an effect: direct attack, buff, debuff, minion, totem, etc.
- **Support gem:** boosts or modifies a primary gem. It can only be slotted into a primary's slot if the two share at least one tag.

The model follows Path of Exile: each skill slot is a link group (one primary plus its support sockets).

## Decided

| # | Decision |
|---|---|
| 1 | Start with four primary gems. Everything else is removed for now. |
| 2 | Fireball is a single-target projectile. Its splash is removed. |
| 3 | Matching rule: a support applies when the primary and the support share at least one tag. |
| 4 | Support scaling: additive `Damage` only. |
| 5 | Tag list is fixed and declared on each gem, e.g. `Fireball {tags: [Fire, Projectile]}`. A test checks tags against the gem's shape. |
| 6 | All 32 supports are removed for now. Their descriptions are kept below for the rework. |
| 7 | Primaries keep their built-in mods (Cleave's slow, Thunder Clap's knockback). |
| 8 | Skill slots keep their support sockets and level thresholds (1, 10, 25, 45, 70), empty until the rework. |
| 9 | Gems do not drop in the field until the drop system is reworked. |
| 10 | Each Warden starts with its class primary only. Slots 2–3 stay empty until the rework. |
| 11 | Saved-game compatibility is not a concern for this change. |

## Primary gems (4)

| Gem | Class | Shape | Damage | Tags | Built-in mods |
|---|---|---|---|---|---|
| Volley | Ranger | Projectile, 5 | Physical | Physical, Projectile | none |
| Fireball | Mage | Projectile, single target | Fire | Fire, Projectile | none |
| Cleave | Warrior | Burst | Physical | Physical | 20% slow |
| Thunder Clap | Templar | Burst | Lightning | Lightning | 0.35 m knockback |

## Tags

Fixed list: `Physical`, `Fire`, `Cold`, `Lightning`, `Poison`, `Projectile`, `Area`, `Burst`, `Jump`, `Attack`.

Aura, curse, zone and minion tags are TODO.

## Support gems (removed, to be reworked)

These 32 supports are not in the game. They are kept here as reference for the rework. Their values are the old ones, not reviewed.

| Support | Old fit | Effect |
|---|---|---|
| Brutality | Any | +30% damage |
| Haste | Attack | +25% attack speed |
| Far Sight | Attack | +0.75 m range |
| Concentrate | Area | +45% damage, −0.2 m area |
| Widen | Area | +35% area |
| Pierce | Projectile | pierces 3 more |
| Multishot | Projectile | +2 projectiles, −25% damage |
| Precision | Any | +15% crit chance |
| Execution | Any | +75% crit damage, +5% crit chance |
| Breach | Any | +20% penetration |
| Chill Touch | Attack | 20% slow |
| Sharpen | Attack | +4 flat damage |
| Detonate | Any | +15% explode |
| Wildfire | Fire | proliferate ignite, +10% damage |
| Shatter | Cold | shatter, +10% damage |
| Conduct | Lightning | shock jump, +10% damage |
| Hemorrhage | Physical | bleed splash, +10% damage |
| Contagion | Poison | poison spread, +10% damage |
| Deep Burn | Fire | +60% ailment |
| Toxin | Poison | +60% ailment |
| Lacerate | Physical | +60% ailment |
| Empower | aura/curse | +40% aura effect |
| Broadcast | aura/curse | +1.5 m range |
| Fury | Attack | +40% attack speed, −20% damage |
| Heavy Blow | Attack | +55% damage, −20% attack speed |
| Concussion | Attack | +0.4 m knockback, −10% damage |
| Lingering | Lasting | +50% duration |
| Legion | Minion | +2 minions, −20% damage |
| Brittle Earth | Lasting | +35% damage |
| Cold Harvest | Any (trigger) | cast on a freeze-kill, +50% damage |
| Massacre | Any (trigger) | cast after 10 kills in range, +50% damage |
| Last Stand | Any (trigger) | cast when an enemy passes 75% of the path, +50% damage |

## Removed content

- **39 skills** (all except Volley, Fireball, Cleave and Thunder Clap), including the 12 specialization skills and the 6 unreachable skills (indices 34–39).
- **12 specializations** and their skill grants.
- **25 droppable gems** and the 35% skill / 65% support gem drop split.
- **32 supports** (listed above).

## TODO

- Specializations rework.
- Gem system rework: support tags and the support rework.
- Drop system rework: gem drops, orb and component drops, and drop rates.
- Totems: a new mechanic, not implemented.
- Aura, curse, zone and minion primaries: out of scope for now.
- Convert items: whether they change a gem's tags.
- Support scaling: split into "increased" and "more" later.
- Save compatibility: not addressed.
