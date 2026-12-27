# Assumptions for review

Choices made while implementing the design on 2026-12-27 without asking. Change any of them. Items 28 onwards cover the second pass (everything the GDD had marked "later").

## Scope
1. "What we discussed" now means every GDD row except creative mode, which you asked to leave for the far future.
2. Three ordinary layouts, picked at random for each map, and one per pinnacle map. The endless map uses the first.

## Changes to documented numbers
3. Enemy life grows ×1.75 per tier up to tier 12 and ×1.2 after it (the design said ×1.2 throughout). A simple automated player with no orbs or crafting reaches tier 30.
4. Recruit rarities are stored like item rarities and shown as common, rare and elite.

## Combat
5. Every hit applies its type's ailment (bleed, ignite, shock, poison); freeze has a 20% chance. Only the spreading and exploding needs a passive, gem or item.
6. Bleed, ignite and poison keep only the strongest (poison adds stacks into one total); damage over time ignores armour and resistance again.
7. Base crit is 5% at 150%. Shocked enemies take 20% more.
8. Elites have 50 armour and 20% resistance. Elites of waves 10 and 20 stun Wardens within 3 m for 1.5 s every 5 s.
9. Auras reach Wardens within their range; curses reach enemies within theirs. A stunned Warden's curses stop, its auras don't.
10. "Deaths heal nearby" restores 2% of maximum life within 0.5 m. "Armoured" adds 40 armour. "Fireproof" is +30% fire resistance.
11. Volley and other arrows pierce enemies within 0.4 m of the line.
12. Tapping the selected Warden again takes them off the field and refunds the gold.

## Loot and growth
13. XP per kill is the map tier, 50× for elites; all fielded Wardens get the full amount. XP and loot are handed out when a wave ends.
14. Gems level on the XP of their Warden (150 × level per level, max 20). Each level adds 5% skill damage, 2% for supports, 3% for auras and curses.
15. 35% of gem drops are skills. Gem bag limit 100.
16. Each map modifier adds 20% drop quantity and shifts item rarity up by 3 points.
17. Items require level (tier − 1) × 3, at least 1, so tier 1 drops fit new hires. The design said tier × 3.
18. Affixes that grow with item level are capped for speed, range, crit, slow and penetration. Projectile and fire spread roll only on relics.
19. Winning always grants one map of the next tier. Maps drop at 0.1% per kill; the best 30 are kept.
20. Salvage gives 1 shard plus 1 per affix. Shards pay for recipes.

## Mercenaries
21. The three starters are common with no traits. A new save has 200 coin, three supports, War Banner and Frailty.
22. Damage growth is 1–3% per level, plus 0.5% per rarity step.
23. Skill slots: 1 (20%), 2 (60%), 3 (20%). Sockets per slot 2–5, one more for one-skill hires.
24. The traits, skills, supports, notables, tree layout, specializations, uniques and recipes are first proposals (`src/data.rs`, `src/craft.rs`).
25. A mercenary's starting class gem can be moved to the bag but not given to anyone else, and it leaves with them.

## Product
26. The save is `~/.tower_of_exile.json` on desktop and localStorage in the browser. It is written after every action and wave. Android has no save location yet.
27. A new pinned dependency set: `serde`, `serde_json`, and `web-sys`/`js-sys` in the browser.

## Map layouts and bosses
28. Wave 20 ends with one of four bosses: Jailer (stun), Sapper (−40% damage), Rimelord (−40% attack speed), Veil (−40% range), for 1.5 to 4 s every 6 s to Wardens within 4 m.
29. A boss has 10× the life of a normal enemy of that wave, walks at 60% speed, cannot be frozen or culled and is slowed at most 30%. Leaking it costs 25 lives and gives no boss loot.
30. A boss kill gives a rare item (10% unique) and an orb; 25% a new recipe; from tier 10, 20% an endless key; from tier 16, 15% a pinnacle map.

## Pinnacle and endless
31. Three pinnacle maps, each with its own layout and boss. Enemy life is tier 30, scaled by item 53. If the boss reaches the gate the map is lost.
32. A pinnacle win gives that boss's own unique (even with a full stash), 500 × tier coin and 3 commander points. It does not raise the best tier.
33. The endless map starts at tier 16 strength, sends a boss every 10th wave and caps a wave at 400 enemies. The score is the last wave cleared. Losing or leaving costs no XP or coin.

## Specializations
34. Three per class. Choosing at level 20 is free and can be redone. Each grants one skill that cannot drop (level = Warden level / 5) and five nodes taken in order, one passive point each.

## Items, crafting and orbs
35. Twelve uniques from drops and bosses and three from pinnacle bosses. A unique also rolls two random affixes and cannot be changed by orbs.
36. Recipes add one "crafted" bonus, replacing the previous one, at a fixed middle value for the item's tier. Three are known from the start; bosses teach the other seven. Five component types drop at 0.4% per kill.
37. Three orbs, 0.05% per kill: Reforge (reroll affixes), Augment (add one, up to 5), Ascend (normal → magic → rare). Reforge and Augment also work on ordinary maps.

## Commander tree
38. Nine skills in three branches of three; a skill opens once the one above it has a rank. Skills bought before the tree are kept. Points: 1 per best tier and 3 per pinnacle win.

## Other changes
39. Failing or leaving a map also costs 10% of coin. Leaving before the first wave is free.
40. The passive tree has 300 nodes (10 rings × 30 spokes). Saves from the 80-node tree get their points back.
41. Mercenaries also roll attack speed growth of 0 to 0.6% per level.
42. The stash shows the worn item under each candidate instead of hover tooltips.

## From the code review
43. Map modifiers never raise the unique chance.
44. A full stash still accepts uniques; other drops become shards, and a lost rare is mentioned in the wave report.
45. During a wave only leaving the map is saved, so reloading resumes at the start of the wave.
46. Area bonuses widen the reach of burst skills; pierce adds jumps to jumping skills.

## New classes, skills, drops and graphics
47. Four base classes: Ranger, Mage, Warrior, Templar (formerly Archer, Pyromancer, Warden of Iron, Stormwarden). Templar keeps the lightning kit. Saved Gravecallers become Mages and Trappers become Rangers, keeping level and gear with points refunded.
48. Minions rise just ahead of the leading enemy, walk back up the road, hit up to 3 enemies once a second and last 5 s. Enemies walk past them.
49. Ground strikes once a second. It and minions vanish when the wave ends; at most 16 patches per Warden; the oldest gives way.
50. Knockback moves a non-boss at most once every 2 s and 3 m in its life. A thawed enemy cannot freeze again for 2 s.
51. Loot falls where monsters die and is collected when the wave ends; leaving mid-wave loses it. Recipes and keys are kept at once.
A skill's own slow adds to other slows, up to 75%.
52. A boss drops two items (one at least Rare) and an orb. Six new uniques. Every new item has a base type with a small built-in bonus that grows with tier.
53. Enemy life is now also ×(1 + 0.1 × (tier − 1)), up to ×2.5; pinnacle life is ×1.1 (was ×1.5). Set against the automated player, to offset the new power.
54. Pixel art is drawn from text in `src/art.rs`: original, with no asset files. Sound effects are synthesised at startup (`src/sfx.rs`).

## Where the game differs from the design notes
56. A full stash turns every new non-unique drop into shards; the design held magic and rare ones until the wave ended.
57. Dropped maps have 0–3 modifiers and no rarity; only the Augment orb adds a fourth.
58. Recruits are refreshed after a win or a loss, not after abandoning a map.
59. Supports don't tell attacks from spells: both accept any skill that isn't an aura or a curse.
60. A small passive node gives +0.1 m range, not +0.2 m.

## Not built
55. Creative mode; hover tooltips; a save location on Android; Android and iOS packaging (no SDKs on this machine). Touch, Linux and Windows are untested.

## Terrain
61. Each map marks two spots. Watchtower: +1 m range, −25% attack speed. Shrine: +50% aura and curse effect, −25% damage. Crypt: kills explode for 15%, −0.75 m range. Pinnacle and endless maps have terrain too; runs saved before it have none.

## Monster families
62. A dropped map is, in equal thirds, plain, runners or splitters; the Reforge orb rerolls the family with the modifiers. Pinnacle and endless maps have none.
63. The family is the last 3 of every 10 monsters of a wave, so it arrives in small packs and never exceeds 30%.
64. Runners have 60% life and ×1.6 speed. Each half of a splitter has 40% of its parent's life and keeps its armour and resistance, not its ailments.
65. Halves still count in the per-Warden kill statistics and still set off on-death effects.

## Target order
66. The order is kept on the mercenary (not on the map), defaults to front, and is changed only from the battle bar between waves. "Elite/boss" treats both alike: the one furthest along is shot first.

## Trigger supports
67. Trigger supports give +50% damage; Massacre needs 10 deaths; Last Stand fires at 75% of the path. Cold Harvest counts only the Warden's own kills.
68. Last Stand has no range limit. Events that find the skill on cooldown or the Warden stunned are lost. DPS estimates leave triggered skills out.

## Omens
69. The owner gave "+100% life for +50% rarity" and "+10% quantity" as examples. The other difficulties (+30% speed, +100 armour, +30% resistance) and the +25% XP prize are ours.
70. "+50% item rarity" makes Magic and Rare 50% likelier and leaves Unique alone, like map modifiers.
71. Omens are offered on every map kind, at waves 5 and 15 only, endless included.
72. No difficulty adds monsters, so an omen pays no extra gold.
