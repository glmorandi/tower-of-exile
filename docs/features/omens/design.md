# Omens

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Combat and waves](../combat-waves/design.md)

Before waves 5 and 15 the player may accept a harder wave in exchange for a prize. Nothing already owned is staked.

## Rules
1. Before wave 5 and wave 15 of any map, three omens are drawn. Each has its own difficulty and its own prize.
2. The player accepts one or refuses all. The next wave does not start, by hand or by auto waves, until they answer.
3. The answer can be changed until the wave starts.
4. Difficulty and prize last for that wave only. They are not map modifiers, so they add no extra drops of their own.
5. The offer and the answer are saved with the run. Reloading mid-wave keeps both.
6. Keys: Z, X, C accept the first, second and third omen; V refuses.

## Numbers
All [ASSUMPTION], not playtested by a person.

| Difficulty | Effect |
|---|---|
| Life | +100% monster life, elite and boss included |
| Swift | +30% monster speed |
| Armour | +100 monster armour |
| Resist | +30% monster fire, cold, lightning and poison resistance |

| Prize | Effect |
|---|---|
| Rarity | Magic chance 30% to 45%, Rare 9.5% to 14.2%; Unique unchanged |
| Quantity | +10% item drop chance from normal monsters |
| Experience | +25% XP for the fielded Wardens and their gems |

## Edge cases
- An elite always drops one item, so Quantity does not change the elite.
- Map modifiers still push rarity on top of the Rarity prize.
- Saves from before omens load with no answer and get the next offer.

## Open questions
- Headless playtest (new warband, tiers 1–3, 6 seeds, automated player): no difficulty cost extra lives on wave 5 or 15; monsters only got further down the road (Life the most, Armour the least). Are the prizes too cheap?
- Quantity adds about 0.1 item on wave 5 and 0.2 on wave 15: is it ever worth picking?

## History
- 2026-12-27: designed.
