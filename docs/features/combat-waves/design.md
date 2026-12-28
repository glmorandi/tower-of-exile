# Combat and waves

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

Monsters walk a fixed path toward your gate; Wardens placed beside it attack on their own. Attack stats come from [skill gems](../skill-gems/design.md). Winning depends on covering the path with the right damage types (pillars: few towers, deep builds; prepare then watch).

## Rules
1. Wardens stand on fixed build spots. Placing one costs gold; at most the cap can be on the field.
2. Between waves you may move Wardens freely and change gear, gems and passives. During a wave you have no controls.
3. Each Warden has a target order, chosen between waves: **front** (default), the enemy in range that is furthest along the path; or **elite/boss**, an elite or boss in range first (furthest along among them), else the front.
   - The order picks where single shots, projectiles, jumps, areas and ground land, and where minions rise. Burst skills hit everything in range anyway; auras and curses aim at nothing.
   - Elites and bosses spawn behind the pack, so minions raised beside one miss the monsters already ahead of it.
4. Damage is physical, fire, cold, lightning or poison. Enemy armour reduces physical by `armour / (armour + 100)`; resistances reduce the other types by their percentage. Both cap at 75%.
5. An enemy that reaches the gate costs 1 life (elite 10). At 0 lives the map is lost.
6. The player starts the next wave; there is no timer. Game speed can be set from 1x to 10x, at any time, without changing outcomes.
7. Clearing wave 20 wins the map; [maps](../maps/design.md) owns tiers, rewards and penalties.
8. Enemies ignore Wardens, except some elites and bosses that stun or weaken them.
9. A [map](../maps/design.md) may have one family, 3 of every 10 monsters of a wave. Runners are faster and frailer. Splitters leave two halves when they die; a half costs 1 life if it gets through, gives no gold, XP or loot, is not a kill for rewards and does not split again. Halves explode in proportion to their own life. Elites and bosses have no family.

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Warden cap | 5 | towers | Are all 5 distinct? |
| Starting gold | 200 | gold | Opening with 2 Wardens |
| Warden cost | 100 | gold | When the 5th arrives |
| Gold per kill | 1 | gold | |
| Lives | 100 | | Losses should not happen on wave 1–3 |
| Enemy HP, wave w | 5 × 1.18^(w−1) | HP | Wave that stalls each map |
| Enemies, wave w | 60 + 10 × (w − 1) | | Does it look packed? |
| Enemy speed | 1.5 | m/s | |
| Spawn interval | 0.08 | s | Packs should overlap, not trickle |
| Elites | 1 on every 5th wave, 40× HP | | |
| Family share of a wave | 30 | % | Does the map's family change what you build? |
| Runner speed / life | ×1.6 / ×0.6 | | Do runners leak more than the rest? |
| Splitter half life | 40 | % of parent, each | Do halves leak with single-target builds? |

## Edge cases
- Two enemies of the same priority equally far along: attack the one with less HP.
- Quitting mid-wave: see [maps](../maps/design.md).

## Open questions
- Later versions may give gold another use; the first one only places Wardens.

## History
- 2026-12-27: designed.
- 2026-12-27: packed waves (count, HP, gold, lives), multi-hit base attacks, meters as unit.
- 2026-12-27: no input in waves, poison, enemy debuffs; attack stats moved to skill gems, tier scaling to maps.
- 2026-12-27: 1x–10x speed control; Warden cap confirmed.
- 2026-12-27: runner and splitter families.
- 2026-12-27: target order per Warden (front or elite/boss). If playtests show front is always enough, remove it.
