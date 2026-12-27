# Passive tree

**Status:** in progress · **Updated:** 2026-12-27 · [GDD](../../GDD.md) · [Implementation](implementation.md) · [Testing](testing.md)

One large passive tree shared by all classes, each starting in a different place. Two Wardens of one class can go very different ways (pillar: very wide, deep builds).

## Rules
1. Every Warden gets 1 point per level.
2. A node can be taken only if it connects to the class start or to a taken node.
3. Small nodes give a stat; notable nodes change behaviour.
4. Points are spent between waves. Respec is free in the prototype.
5. Points and nodes persist across maps.

## Numbers
All [ASSUMPTION], not playtested.

| Name | Value | Unit | What to watch in playtests |
|---|---|---|---|
| Nodes | 300 | nodes | Level 100 should cover about a third of the full tree |
| Small node | +8% damage, or +4% speed, or +0.2 m range | | |

Example notables:

| Near | Notables |
|---|---|
| Archer | pierce 3 more enemies; +1.5 m range; crits deal 200% |
| Pyromancer | fire proliferation; +30% area |
| Warden of Iron | slows also reduce armour; auras +25% effect |

## Edge cases
- Range bonuses apply at once to the placement preview.

## History
- 2026-12-27: designed.
- 2026-12-27: XP and Volley pierce adjusted for packed waves.
- 2026-12-27: replaced per-class trees with one shared tree; XP and levels moved to mercenaries.
