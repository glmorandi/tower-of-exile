# Terrain

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

Every map marks two build spots as special, so where a Warden stands depends on their build.

## Rules
1. Each map rolls two different spots with two different terrains. They stay for the whole map.
2. A terrain always gives something and takes something, and only for the Warden standing on it.
3. The spot shows an icon, the name and both effects, without hovering. The reach preview includes them.

## Terrains

| Terrain | Gain | Loss | Who wants it |
|---|---|---|---|
| Watchtower | +1 m range | −25% attack speed | Short reach, or a spot that covers two stretches of road |
| Shrine | +50% aura and curse effect | −25% damage | Aura and curse Wardens; pure loss for anyone else |
| Crypt | kills explode for 15% of their life | −0.75 m range | Wardens that finish packs off |

All [ASSUMPTION], not playtested by a person.

## What to watch in playtests
- Does the player move a Warden because of the spot? If not, the trade is too small or too one-sided.
- Watchtower and Crypt change range in opposite directions: is either always taken or always avoided?

## History
- 2026-12-27: designed and implemented (idea I-07).
