use tower_of_exile::data::*;
use tower_of_exile::meta::*;
use tower_of_exile::sim::*;

const DT: f32 = 1. / 60.;
const PLAN: [usize; 5] = [4, 5, 7, 2, 8];

fn fighter(skill: usize) -> Fighter {
    let mut p = Profile::new(7);
    p.roster[0].slots[0].skill = Some(Gem::new(GemKind::Skill(skill)));
    p.roster[0].fighter()
}

/// Plays the run to its end with everyone affordable on the field.
fn spend_points(p: &mut Profile) {
    for m in 0..p.roster.len() {
        let class = p.roster[m].class;
        if p.roster[m].spec.is_none()
            && let Some(s) = SPECS.iter().position(|s| s.class == class) {
                p.choose_spec(m, s);
            }
        while p.take_spec_node(m) {}
        while let Some(n) = (0..NODES).find(|&n| p.roster[m].can_take(n)) {
            p.take_passive(m, n);
        }
    }
}

fn play(p: &mut Profile) -> Phase {
    loop {
        spend_points(p);
        for (merc, spot) in PLAN.iter().enumerate().take(p.roster.len()) {
            let id = p.roster[merc].id;
            if !p.run.as_ref().unwrap().wardens.iter().any(|w| w.fighter.id == id) {
                p.place(merc, *spot);
            }
        }
        assert!(p.start_wave());
        for _ in 0..60 * 900 {
            p.step(DT);
            if p.run.as_ref().unwrap().phase != Phase::Wave {
                break;
            }
        }
        match p.run.as_ref().unwrap().phase {
            Phase::Build => {}
            Phase::Wave => panic!("wave never ended"),
            done => return done,
        }
    }
}

#[test]
fn placement_costs_gold_once_and_is_locked_during_a_wave() {
    let mut g = Game::new(1, vec![], 1);
    assert!(g.place(fighter(0), 0));
    assert!(g.place(fighter(0), 1), "moving is free");
    assert_eq!(g.gold, 100);
    g.start_wave();
    assert!(!g.place(fighter(0), 2));
}

#[test]
fn a_leak_costs_1_life_an_elite_10() {
    let mut g = Game::new(1, vec![], 1);
    g.phase = Phase::Wave;
    g.spawn(path_length(0) - 0.001, 5., false);
    g.spawn(path_length(0) - 0.001, 5., true);
    g.step(DT);
    assert_eq!(g.lives, 89);
}

fn survivors(explode: f32) -> usize {
    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(10);
    f.attacks[0].chains.explode = explode;
    g.place(f, 0);
    g.phase = Phase::Build;
    g.start_wave();
    // Drain the spawner so only the hand-placed pack is on the path.
    let (x, _) = g.spot(0);
    let start = x;
    g.spawn(start, 5., false).hp = 1.;
    for i in 1..=8 {
        g.spawn(start + i as f32 * 1.2, 5., false).hp = 0.9;
    }
    for _ in 0..60 {
        g.step(DT);
    }
    g.enemies.iter().filter(|e| e.distance >= start).count()
}

#[test]
fn explosions_chain_through_a_damaged_pack() {
    assert!(survivors(0.) >= 6);
    assert_eq!(survivors(0.2), 0);
}

#[test]
fn a_support_only_works_on_skills_it_fits_and_when_its_socket_is_open() {
    let mut p = Profile::new(3);
    let base = p.roster[0].fighter().attacks[0].damage;
    p.roster[0].slots[0].supports[0] = Some(Gem::new(GemKind::Support(13))); // Wildfire on physical Volley
    assert_eq!(p.roster[0].fighter().attacks[0].damage, base);
    p.roster[0].slots[0].supports[0] = Some(Gem::new(GemKind::Support(0)));
    assert!(p.roster[0].fighter().attacks[0].damage > base);
    assert_eq!(p.roster[0].open_supports(0), 1, "level 1 opens one socket");
}

#[test]
fn passives_must_connect_to_the_class_start() {
    let mut p = Profile::new(3);
    p.roster[0].level = 3;
    let start = class_start(p.roster[0].class);
    assert!(!p.take_passive(0, start - SPOKES));
    assert!(p.take_passive(0, start));
    assert!(p.take_passive(0, start - SPOKES));
}

#[test]
fn equipping_respects_class_and_level() {
    let mut p = Profile::new(3);
    let item = |class, level| Item { slot: Slot::Weapon, class: Some(class), rarity: Rarity::Magic, level, affixes: vec![Affix::Damage(0.5)], unique: None, crafted: None, base: None };
    p.stash = vec![item(Class::Warrior, 1), item(Class::Ranger, 9), item(Class::Ranger, 1)];
    assert!(!p.equip(0, 0));
    assert!(!p.equip(0, 1));
    assert!(p.equip(0, 2));
    assert_eq!(p.stash.len(), 2);
}

#[test]
fn a_map_is_consumed_and_abandoning_costs_a_tenth_of_level_progress() {
    let mut p = Profile::new(3);
    p.maps = vec![Map { tier: 2, mods: vec![], kind: MapKind::Normal, family: None }];
    assert!(p.start_map(Some(0)));
    assert!(p.maps.is_empty());
    p.place(0, 4);
    p.start_wave();
    p.roster[0].xp = 100;
    p.leave_map();
    assert_eq!((p.roster[0].xp, p.roster[0].level), (90, 1));
}

#[test]
fn a_save_taken_mid_wave_resumes_before_that_wave() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    p.start_wave();
    for _ in 0..30 {
        p.step(DT);
    }
    let loaded = Profile::load(&p.save()).unwrap();
    let g = loaded.run.unwrap();
    assert_eq!((g.wave, g.phase, g.enemies.len(), g.wardens.len()), (0, Phase::Build, 0, 1));
}

#[test]
fn a_new_player_can_win_the_free_map() {
    for seed in [1, 2, 3] {
        let mut p = Profile::new(seed);
        p.start_map(None);
        assert_eq!(play(&mut p), Phase::Won, "seed {seed}");
        assert!(!p.maps.is_empty() && p.coin > 200);
    }
}

#[test]
fn a_new_warband_cannot_skip_to_tier_8() {
    let mut p = Profile::new(1);
    p.maps = vec![Map { tier: 8, mods: vec![], kind: MapKind::Normal, family: None }];
    p.start_map(Some(0));
    assert_eq!(play(&mut p), Phase::Lost);
}

/// `cargo test --release -- --ignored --nocapture` prints how far a warband gets by replaying.
#[test]
#[ignore]
fn balance_report() {
    for seed in [1, 2] {
        let mut p = Profile::new(seed);
        for run in 1..=80 {
            for node in 0..9 {
                while p.buy_commander(node) {}
            }
            // Hire the best on offer once the field has room.
            while p.roster.len() < 5 + p.rank(0) as usize && (0..p.recruits.len()).rev().any(|i| p.hire(i)) {}
            // Spend everything the simple way before each map.
            for m in 0..p.roster.len() {
                for i in (0..p.stash.len()).rev() {
                    let slot = p.stash[i].slot as usize;
                    let score = |x: &Item| (x.level + 3) * (1 + x.affixes.len() as u32) + 100 * u32::from(x.unique.is_some());
                    if p.roster[m].items[slot].as_ref().is_none_or(|old| score(old) < score(&p.stash[i])) {
                        p.equip(m, i);
                    }
                }
                for s in 0..p.roster[m].slots.len() {
                    for sup in 0..p.roster[m].open_supports(s) {
                        if p.roster[m].slots[s].supports[sup].is_none() {
                            for g in (0..p.gems.len()).rev() {
                                if p.socket(m, s, Some(sup), g) {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            // A full stash would stop new drops.
            p.salvage_below(Rarity::Unique);
            let best = p.best_tier;
            let pinnacle = p.maps.iter().position(|m| m.kind != MapKind::Normal && best >= 29);
            let pick = pinnacle.or_else(|| p.maps.iter().position(|m| m.kind == MapKind::Normal && m.tier <= best + 1));
            p.start_map(pick);
            let (tier, kind) = { let g = p.run.as_ref().unwrap(); (g.tier, g.kind) };
            let result = play(&mut p);
            let g = p.run.as_ref().unwrap();
            println!("s{seed} r{run} t{tier} {} {result:?} w{} l{} lv{} boss{} k{} pin{}", if kind == MapKind::Normal { "" } else { "PIN" }, g.wave, g.lives, p.roster.iter().map(|m| m.level).max().unwrap(), g.boss_kills, p.keys, p.pinnacle_wins);
            p.leave_map();
        }
    }
}

#[test]
fn tapping_a_placed_warden_benches_and_refunds_them() {
    let mut p = Profile::new(3);
    p.start_map(None);
    assert!(p.place(0, 4));
    assert!(!p.bench(1, 4), "someone else's spot");
    assert!(p.bench(0, 4));
    assert_eq!(p.run.unwrap().gold, 200);
}

#[test]
fn bulk_salvage_keeps_the_chosen_rarity() {
    let mut p = Profile::new(3);
    let item = |rarity| Item { slot: Slot::Ring, class: None, rarity, level: 1, affixes: vec![], unique: None, crafted: None, base: None };
    p.stash = vec![item(Rarity::Normal), item(Rarity::Magic), item(Rarity::Rare)];
    p.salvage_below(Rarity::Rare);
    assert_eq!((p.stash.len(), p.stash[0].rarity, p.shards), (1, Rarity::Rare, 2));
}

/// Distance from a point to the nearest part of a layout's path.
fn off_path(layout: &Layout, p: (f32, f32)) -> f32 {
    layout.path.windows(2).map(|s| {
        let (a, b) = (s[0], s[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        distance(p, (a.0 + dx * t, a.1 + dy * t))
    }).fold(f32::MAX, f32::min)
}

#[test]
fn every_build_spot_is_beside_its_path_and_apart_from_the_others() {
    for layout in &LAYOUTS {
        for (i, &spot) in layout.spots.iter().enumerate() {
            let d = off_path(layout, spot);
            assert!((0.9..=1.6).contains(&d), "{} spot {} is {d} from the path", layout.name, i + 1);
            for &other in &layout.spots[i + 1..] {
                assert!(distance(spot, other) >= 1.1, "{} spot {} overlaps", layout.name, i + 1);
            }
        }
    }
}

/// Kills the rearmost of two enemies with one chain effect on, and returns the other.
fn neighbour_after_death(set: impl Fn(&mut Chains), prepare: impl Fn(&mut Enemy), kind: Damage) -> Enemy {
    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(10);
    f.attacks[0].kind = kind;
    set(&mut f.attacks[0].chains);
    g.place(f, 0);
    g.start_wave();
    let (x, _) = g.spot(0);
    let victim = g.spawn(x, 100., false);
    victim.hp = 0.1;
    prepare(victim);
    g.spawn(x + 1.3, 100., false); // outside Cleave, inside the chain radius
    for _ in 0..10 {
        g.step(DT);
    }
    g.enemies.iter().find(|e| e.distance > x + 1.).expect("neighbour alive").clone()
}

#[test]
fn each_chain_effect_reaches_the_neighbour() {
    let e = neighbour_after_death(|c| c.proliferate = true, |v| v.ignite = (5., 3.), Damage::Fire);
    assert!(e.ignite.1 > 3., "fire spreads with extra time");
    let e = neighbour_after_death(|c| c.shatter = true, |v| v.frozen = 1., Damage::Cold);
    assert!(e.hp <= 85., "shatter hurts for 15% of max life");
    let e = neighbour_after_death(|c| c.shock_jump = true, |_| {}, Damage::Lightning);
    assert!(e.shock > 0.);
    let e = neighbour_after_death(|c| c.bleed = true, |_| {}, Damage::Physical);
    assert!(e.bleed.1 > 0.);
    let e = neighbour_after_death(|c| c.poison = true, |_| {}, Damage::Poison);
    assert!(e.poison.1 > 0.);
    let e = neighbour_after_death(|_| {}, |_| {}, Damage::Physical);
    assert!(e.hp == 100. && e.bleed.1 <= 0. && e.shock <= 0., "nothing chains by default");
}

#[test]
fn identical_auras_do_not_stack() {
    let damage_with = |banners: usize| {
        let mut g = Game::new(1, vec![], 1);
        g.gold = 1000;
        for i in 0..banners {
            let mut f = fighter(11);
            f.id = 100 + i as u32;
            g.place(f, [0, 4][i]);
        }
        let mut cleaver = fighter(10);
        cleaver.attacks[0].range = 3.;
        g.place(cleaver, 5);
        g.start_wave();
        g.spawn(5., 1000., false);
        g.step(DT);
        1000. - g.enemies.iter().find(|e| e.max_hp == 1000.).unwrap().hp
    };
    assert!(damage_with(1) > damage_with(0));
    // Crits can't differ: both runs share the seed and the same number of rolls.
    assert_eq!(damage_with(2), damage_with(1));
}

#[test]
fn uniques_change_the_damage_type_and_cull_spares_bosses() {
    let mut p = Profile::new(3);
    p.roster[0].items[2] = Some(Item { slot: Slot::Amulet, class: None, rarity: Rarity::Unique, level: 1, affixes: vec![], unique: Some(0), crafted: None, base: None });
    let a = p.roster[0].fighter().attacks[0].clone();
    assert_eq!((a.kind, a.chains.proliferate), (Damage::Fire, true));

    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(10);
    f.attacks[0].cull = 0.5;
    g.place(f, 0);
    g.start_wave();
    let (x, _) = g.spot(0);
    g.spawn(x, 100., false).hp = 40.;
    g.spawn(x, 100., true).boss = Some(Boss::Jailer);
    g.enemies[1].hp = 40.;
    g.step(DT);
    assert!(g.enemies.iter().any(|e| e.boss.is_some()));
    assert!(!g.enemies.iter().any(|e| e.boss.is_none() && e.max_hp == 100.));
}

#[test]
fn a_boss_arrives_on_the_last_wave_and_weakens_nearby_wardens() {
    let mut g = Game::new(1, vec![], 1);
    g.wave = WAVES - 1;
    g.place(fighter(0), 0);
    g.start_wave();
    for _ in 0..60 * 22 {
        g.step(DT);
    }
    assert!(g.enemies.iter().any(|e| e.boss.is_some()));
    let at = g.enemies.iter().find(|e| e.boss.is_some()).map(|e| (e.x, e.y)).unwrap();
    assert!(at.0 > 0.);
    let mut hit = false;
    for _ in 0..60 * 20 {
        g.step(DT);
        hit |= g.wardens[0].debuffed();
    }
    assert!(hit, "the boss never debuffed a Warden on its way past");
}

#[test]
fn the_endless_map_costs_a_key_and_no_experience() {
    let mut p = Profile::new(3);
    assert!(!p.start_endless());
    p.keys = 1;
    p.roster[0].xp = 100;
    assert!(p.start_endless());
    assert_eq!(p.keys, 0);
    assert_eq!(p.run.as_ref().unwrap().total_waves(), None);
    p.place(0, 4);
    p.start_wave();
    p.leave_map();
    assert_eq!((p.roster[0].xp, p.coin, p.best_wave), (100, 200, 0));
}

#[test]
fn winning_a_pinnacle_map_gives_its_own_unique() {
    let mut p = Profile::new(3);
    p.maps = vec![Map { tier: 30, mods: vec![], kind: MapKind::Pinnacle(1), family: None }];
    p.start_map(Some(0));
    let g = p.run.as_mut().unwrap();
    // One absurdly strong Warden stands in for a finished build.
    let mut f = fighter(10);
    (f.attacks[0].damage, f.attacks[0].range, f.attacks[0].rate) = (1e12, 100., 60.);
    g.place(f, 0);
    g.wave = WAVES - 1;
    g.start_wave();
    for _ in 0..60 * 60 {
        if p.step(DT).is_some() {
            break;
        }
    }
    assert_eq!(p.run.as_ref().unwrap().phase, Phase::Won);
    assert!(p.stash.iter().any(|i| i.unique == Some(PINNACLE_UNIQUES + 1)));
    assert_eq!((p.pinnacle_wins, p.best_tier), (1, 0));
}

#[test]
fn a_second_path_opens_at_level_20_and_shares_passive_points() {
    let mut p = Profile::new(3);
    let spec = SPECS.iter().position(|s| s.class == Class::Ranger).unwrap();
    assert!(!p.choose_spec(0, spec));
    p.roster[0].level = 20;
    assert!(!p.choose_spec(0, spec + 3), "another class's path");
    assert!(p.choose_spec(0, spec));
    let points = p.roster[0].points();
    assert!(p.take_spec_node(0));
    assert_eq!(p.roster[0].points(), points - 1);
    assert_eq!(p.roster[0].fighter().attacks.len(), 2);
}

#[test]
fn crafting_spends_materials_and_replaces_the_earlier_bonus() {
    let mut p = Profile::new(3);
    p.stash = vec![Item { slot: Slot::Armour, class: None, rarity: Rarity::Normal, level: 1, affixes: vec![], unique: None, crafted: None, base: None }];
    assert!(!p.craft(0, 0), "nothing to pay with");
    (p.shards, p.components) = (100, [10; 5]);
    assert!(p.craft(0, 0));
    assert!(p.craft(0, 1));
    assert!(matches!(p.stash[0].crafted, Some(Affix::Damage(_))));
    assert_eq!((p.shards, p.components[0], p.components[1]), (87, 7, 7));
    assert!(!p.craft(0, 7), "recipe not learnt");
    p.orbs = [0, 1, 1];
    assert!(!p.use_orb(0, 1), "augment needs a magic item");
    assert!(p.use_orb(0, 2));
    assert_eq!((p.stash[0].rarity, p.stash[0].affixes.len(), p.orbs[2]), (Rarity::Magic, 2, 0));
    assert!(p.use_orb(0, 1));
    assert_eq!(p.stash[0].affixes.len(), 3);
}

#[test]
fn commander_points_buy_a_sixth_post_and_more_lives() {
    let mut p = Profile::new(3);
    assert!(!p.buy_commander(1));
    p.best_tier = 7;
    // The extra post is at the end of its branch.
    assert!(!p.buy_commander(0));
    assert!(p.buy_commander(1));
    assert!(p.buy_commander(2));
    assert!(p.buy_commander(0));
    assert_eq!(p.commander_points(), 0);
    p.start_map(None);
    let g = p.run.unwrap();
    assert_eq!((g.cap, g.lives, g.gold), (6, 120, 250));
}

#[test]
fn a_class_gem_stays_with_its_mercenary() {
    let mut p = Profile::new(3);
    let mine = p.roster[0].slots[0].skill.unwrap();
    p.unsocket(0, 0, None);
    let i = p.gems.iter().position(|g| g.owner == mine.owner).unwrap();
    p.roster[1].slots[0].skill = None;
    assert!(!p.socket(1, 0, None, i));
    let others = p.gems.len() - 1;
    assert!(p.dismiss(0));
    assert_eq!(p.gems.len(), others);
}

#[test]
fn a_save_from_the_smaller_tree_gets_its_points_back() {
    let mut p = Profile::new(3);
    p.roster[0].passives = vec![64];
    p.version = 1;
    let loaded = Profile::load(&p.save()).unwrap();
    assert!(loaded.roster[0].passives.is_empty());
}

#[test]
fn a_pinnacle_boss_that_gets_through_ends_the_attempt() {
    let lives_after = |kind| {
        let mut g = Game::new(1, vec![], 1);
        g.kind = kind;
        g.wave = WAVES - 1;
        g.start_wave();
        g.spawn(path_length(0) - 0.001, 1e9, true).boss = Some(Boss::Jailer);
        g.step(DT);
        (g.lives, g.phase)
    };
    assert_eq!(lives_after(MapKind::Pinnacle(0)), (0, Phase::Lost));
    assert_eq!(lives_after(MapKind::Normal).0, 75);
}

fn support(name: &str) -> usize {
    SUPPORTS.iter().position(|s| s.name == name).unwrap()
}

#[test]
fn a_support_goes_where_it_fits_and_follows_converted_damage() {
    let mut p = Profile::new(3);
    let m = &mut p.roster[0];
    m.slots[0].supports.fill(None);
    if m.slots.len() < 2 {
        let spare = m.slots[0].clone();
        m.slots.push(spare);
    }
    m.slots[1].supports.fill(None);
    m.slots[1].skill = Some(Gem::new(GemKind::Skill(1))); // a poison skill
    let toxin = SUPPORTS.iter().position(|s| s.fits == Fits::Type(Damage::Poison)).unwrap();
    assert_eq!(SKILLS[1].kind, Damage::Poison);
    assert_eq!(m.free_socket(GemKind::Support(toxin)).map(|s| s.0), Some(1));

    let fire = SUPPORTS.iter().position(|s| s.fits == Fits::Type(Damage::Fire)).unwrap();
    assert!(!m.fits(fire, 0));
    m.items[2] = Some(Item { slot: Slot::Amulet, class: None, rarity: Rarity::Unique, level: 1, affixes: vec![], unique: Some(0), crafted: None, base: None });
    assert!(m.fits(fire, 0), "Emberheart makes arrows burn");
}

#[test]
fn area_widens_bursts_and_pierce_adds_jumps() {
    let mut p = Profile::new(3);
    let m = &mut p.roster[0];
    for (skill, support_name) in [(10, "Widen"), (7, "Pierce")] {
        m.slots[0].skill = Some(Gem::new(GemKind::Skill(skill)));
        m.slots[0].supports.fill(None);
        let before = m.fighter().attacks[0].clone();
        m.slots[0].supports[0] = Some(Gem::new(GemKind::Support(support(support_name))));
        let after = m.fighter().attacks[0].clone();
        assert!(after.range > before.range || after.shape != before.shape, "{support_name} did nothing");
    }
}

#[test]
fn leaving_after_reloading_during_the_first_wave_still_costs() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    p.start_wave();
    let mut loaded = Profile::load(&p.save()).unwrap();
    loaded.leave_map();
    assert_eq!(loaded.coin, 180);
}

#[test]
fn every_class_has_a_start_nine_notables_three_paths_and_a_skill() {
    for class in Class::ALL {
        assert_eq!((0..NODES).filter(|&n| notable(n).is_some_and(|i| NOTABLES[i].1 == class)).count(), 9, "{}", class.name());
        assert_eq!(SPECS.iter().filter(|s| s.class == class).count(), 3, "{}", class.name());
        assert!(notable(class_start(class)).is_none() && DROPPABLE.contains(&class.starting_skill()));
    }
}

/// A warband of one, mid-wave with nothing left to spawn but what the test places.
fn lone(skill: usize) -> (Game, f32) {
    let mut g = Game::new(1, vec![], 1);
    g.place(fighter(skill), 0);
    g.start_wave();
    let x = g.spot(0).0;
    (g, x)
}

#[test]
fn minions_are_capped_and_hurt_what_they_meet() {
    let (mut g, x) = lone(24);
    g.spawn(x, 1e6, false);
    for _ in 0..60 * 4 {
        g.step(DT);
    }
    assert!((1..=4).contains(&g.minions.len()), "{} skeletons", g.minions.len());
    assert!(g.enemies.iter().any(|e| e.max_hp == 1e6 && e.hp < 1e6));
}

#[test]
fn ground_keeps_hurting_newcomers_then_fades() {
    let (mut g, x) = lone(25);
    g.spawn(x, 1e6, false);
    g.step(DT);
    assert_eq!(g.zones.len(), 1);
    // The Warden goes quiet; the caltrops stay.
    g.wardens[0].stun = 100.;
    let at = g.enemies.iter().find(|e| e.max_hp == 1e6).unwrap().distance;
    g.spawn(at - 0.8, 2e6, false);
    for _ in 0..62 {
        g.step(DT);
    }
    assert!(g.enemies.iter().any(|e| e.max_hp == 2e6 && e.hp < 2e6));
    for _ in 0..60 * 5 {
        g.step(DT);
    }
    assert!(g.zones.is_empty());
}

#[test]
fn knockback_pushes_back_once_per_brace_and_never_a_boss() {
    let travelled = |boss: bool| {
        let (mut g, x) = lone(26);
        g.spawn(x, 1e6, false);
        if boss {
            g.enemies.iter_mut().for_each(|e| e.boss = Some(Boss::Jailer));
        }
        for _ in 0..60 {
            g.step(DT);
        }
        g.enemies.iter().find(|e| e.max_hp == 1e6).unwrap().distance - x
    };
    let free = 1.5; // a second of walking
    assert!((travelled(false) - (free - 0.35)).abs() < 0.1, "one push of 0.35 m: {}", travelled(false));
    assert!(travelled(true) > travelled(false) - 0.35);
}

#[test]
fn loot_lies_on_the_ground_until_the_wave_is_over() {
    let mut p = Profile::new(5);
    p.start_map(None);
    p.place(0, 4);
    p.place(2, 5);
    p.start_wave();
    let (before, mut fell) = (p.stash.len(), 0);
    while p.step(DT).is_none() {
        fell += p.drops.len();
        assert_eq!(p.stash.len(), before, "nothing is stowed mid-wave");
        // The fifth-wave elite is not needed: one is planted to guarantee a drop.
        if fell == 0 && p.run.as_ref().unwrap().enemies.len() == 1 {
            p.run.as_mut().unwrap().spawn(8., 1., true);
        }
    }
    assert!(fell > 0 && p.pending.is_empty());
    assert!(p.stash.len() > before || !p.gems.is_empty() || p.components.iter().sum::<u32>() > 0);
}

#[test]
fn leaving_a_map_leaves_the_loot_behind() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.pending.push(Loot::Component(0));
    p.leave_map();
    assert!(p.pending.is_empty());
    assert_eq!(p.components[0], 0);
}

#[test]
fn a_save_from_the_six_classes_keeps_its_wardens() {
    let mut p = Profile::new(3);
    p.roster[0].level = 30;
    let mut save: serde_json::Value = serde_json::from_str(&p.save()).unwrap();
    save["version"] = 3.into();
    for (i, (class, spec)) in [("Grave", 10), ("Trapper", 13), ("Storm", 16), ("Iron", 7)].into_iter().enumerate() {
        let m = &mut save["roster"][i];
        m["class"] = class.into();
        m["spec"] = spec.into();
        m["spec_taken"] = 2.into();
        m["passives"] = serde_json::json!([270]);
    }
    let r = Profile::load(&save.to_string()).unwrap().roster;
    let got: Vec<_> = r.iter().map(|m| (m.class, m.spec, m.spec_taken, m.passives.len())).collect();
    assert_eq!(got, [(Class::Mage, None, 0, 0), (Class::Ranger, None, 0, 0), (Class::Templar, Some(10), 2, 1), (Class::Warrior, Some(7), 2, 1)]);
    assert_eq!(SPECS[10].name, "Windcaller");
}

#[test]
fn an_older_save_gains_the_later_classes_once() {
    let mut p = Profile::new(3);
    p.roster.truncate(3);
    p.version = 2;
    let loaded = Profile::load(&p.save()).unwrap();
    assert_eq!(loaded.roster.len(), 4);
    assert_eq!(Profile::load(&loaded.save()).unwrap().roster.len(), 4);
}

#[test]
fn an_item_is_named_for_its_bonuses_and_its_base_adds_one() {
    let mut item = Item { slot: Slot::Ring, class: None, rarity: Rarity::Magic, level: 1, affixes: vec![Affix::Damage(0.2), Affix::Speed(0.1)], unique: None, crafted: None, base: Some(9) };
    assert_eq!(item.name(), "Cruel Signet of Haste");
    assert_eq!(item.modifiers().count(), 3);
    item.base = None;
    assert_eq!((item.name().as_str(), item.modifiers().count()), ("Cruel Ring of Haste", 2));
}

#[test]
fn knockback_can_never_pin_an_enemy_in_place() {
    let (mut g, x) = lone(26);
    g.wardens[0].fighter.attacks[0].knockback = 2.;
    g.wardens[0].fighter.attacks[0].slow = 0.75;
    g.spawn(x - 1., 1e12, false);
    for _ in 0..60 * 60 {
        g.step(DT);
    }
    assert!(!g.enemies.iter().any(|e| e.max_hp == 1e12), "it walks out the far end");
}

#[test]
fn every_path_node_and_minion_support_changes_what_its_warden_does() {
    let mut p = Profile::new(3);
    for (i, spec) in SPECS.iter().enumerate().filter(|(_, s)| !matches!(SKILLS[s.skill].shape, Shape::Aura(_) | Shape::Curse(_))) {
        let m = p.roster.iter_mut().find(|m| m.class == spec.class).unwrap();
        (m.level, m.spec) = (20, Some(i));
        let mut before = String::new();
        for taken in 0..=5 {
            m.spec_taken = taken;
            let own = m.fighter().attacks.pop().unwrap();
            let now = serde_json::to_string(&own).unwrap();
            // Aura nodes pay off through gems, not the path's own skill.
            let aura = taken > 0 && matches!(spec.nodes[taken - 1], [Mod::AuraEffect(_)]);
            assert!(aura || now != before, "{} node {taken} does nothing", spec.name);
            before = now;
        }
    }
}

#[test]
fn legion_raises_more_minions_and_haste_makes_them_swing_faster() {
    let damage = |set: fn(&mut Attack)| {
        let (mut g, x) = lone(24);
        set(&mut g.wardens[0].fighter.attacks[0]);
        g.spawn(x, 1e6, false);
        for _ in 0..90 {
            g.step(DT);
        }
        1e6 - g.enemies.iter().find(|e| e.max_hp == 1e6).unwrap().hp
    };
    let plain = damage(|_| {});
    assert!(damage(|a| a.projectiles += 2) > plain);
    assert!(damage(|a| a.rate *= 1.4) > plain);
}

#[test]
fn constant_cold_can_never_freeze_an_enemy_for_ever() {
    let (mut g, x) = lone(6);
    g.wardens[0].fighter.attacks[0].rate = 60.;
    g.wardens[0].fighter.attacks[0].range = 100.;
    g.spawn(x, 1e12, false);
    for _ in 0..60 * 60 {
        g.step(DT);
    }
    assert!(!g.enemies.iter().any(|e| e.max_hp == 1e12), "it walks out the far end");
}

#[test]
fn the_results_tally_covers_one_map_and_resets_with_the_next() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.pending.push(Loot::Item(Item { slot: Slot::Ring, class: None, rarity: Rarity::Rare, level: 1, affixes: vec![], unique: None, crafted: None, base: None }));
    p.place(0, 4);
    p.start_wave();
    while p.step(DT).is_none() {}
    assert!(p.tally.items.iter().any(|i| i.rarity == Rarity::Rare));
    assert!(p.tally.kills > 0);
    assert_eq!(p.tally.coin_before, 200);
    p.leave_map();
    p.start_map(None);
    assert_eq!((p.tally.items.len(), p.tally.kills), (0, 0));
}

#[test]
fn the_next_wave_preview_warns_of_elites_and_the_boss() {
    let mut g = Game::new(1, vec![], 1);
    assert_eq!(g.next_wave(), "60 monsters");
    g.wave = 4;
    assert!(g.next_wave().ends_with("elite"));
    g.wave = WAVES - 1;
    assert!(g.next_wave().contains("BOSS"));
}

#[test]
fn the_dps_estimate_rises_with_a_damage_item() {
    let mut m = Profile::new(3).roster.remove(0);
    let before = m.dps();
    m.items[Slot::Ring as usize] = Some(Item { slot: Slot::Ring, class: None, rarity: Rarity::Rare, level: 1, affixes: vec![Affix::Damage(0.5)], unique: None, crafted: None, base: None });
    assert!(before > 0. && m.dps() > before * 1.2, "{before} -> {}", m.dps());
}

#[test]
fn every_kill_and_the_damage_behind_it_is_credited_to_a_warden_skill() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    p.place(1, 3);
    p.start_wave();
    while p.step(DT).is_none() {}
    let g = p.run.as_ref().unwrap();
    assert_eq!(g.stats.iter().map(|s| s.kills).sum::<u32>(), g.kills);
    assert!(g.stats.iter().all(|s| g.wardens.iter().any(|w| w.fighter.id == s.by.owner)));
    let damage: f32 = g.stats.iter().map(|s| s.damage).sum();
    // No more than the life that was actually there.
    assert!(damage > 0. && damage <= 60. * wave_hp(1, 1) * 1.01, "{damage}");
    assert!(g.time > 0.);
}

#[test]
fn comparing_bonuses_nets_each_kind() {
    let old = [Mod::Damage(0.1), Mod::Damage(0.1), Mod::Range(0.5), Mod::Proliferate];
    let new = [Mod::Damage(0.5), Mod::Projectiles(1), Mod::Proliferate];
    let (gains, losses) = difference(&old, &new);
    assert_eq!(losses, vec![Mod::Range(0.5)]);
    assert_eq!(gains.len(), 2);
    assert!(gains.iter().any(|m| matches!(m, Mod::Damage(v) if (v - 0.3).abs() < 1e-5)));
    assert!(gains.contains(&Mod::Projectiles(1)));
}

#[test]
fn a_commander_rank_bought_before_the_tree_stays_open() {
    let mut p = Profile::new(7);
    p.best_tier = 30;
    p.commander[2] = 1;
    assert!(p.buy_commander(2));
    assert!(!p.buy_commander(4), "an unbought node still needs the one above");
}

#[test]
fn each_map_marks_two_different_spots_with_different_terrain() {
    let mut seen = Vec::new();
    for seed in 1..60 {
        let mut p = Profile::new(seed);
        p.start_map(None);
        let t = p.run.unwrap().terrains;
        assert_eq!(t.len(), 2);
        assert!(t[0].0 != t[1].0 && t[0].1 != t[1].1 && t.iter().all(|&(s, _)| s < 10), "{t:?}");
        seen.extend(t.iter().map(|&(_, kind)| kind));
    }
    assert!(Terrain::ALL.iter().all(|k| seen.contains(k)));
}

/// What the first Warden attacks with on spot 4 (marked `terrain`) and after moving to plain spot 5.
fn on_and_off(terrain: Terrain, skill: usize) -> (Attack, Attack) {
    let mut p = Profile::new(3);
    p.roster[0].slots[0].skill = Some(Gem::new(GemKind::Skill(skill)));
    p.roster[0].slots[0].supports.fill(None);
    p.start_map(None);
    p.run.as_mut().unwrap().terrains = vec![(4, terrain)];
    let held = |p: &Profile| p.run.as_ref().unwrap().wardens[0].fighter.attacks[0].clone();
    assert!(p.place(0, 4));
    let on = held(&p);
    assert!(p.place(0, 5));
    let off = held(&p);
    assert!(p.place(0, 4));
    p.start_wave();
    assert_eq!(held(&p).range, on.range, "kept when the wave rebuilds the Warden");
    (on, off)
}

#[test]
fn terrain_gives_and_takes_only_while_the_warden_stands_on_it() {
    let (on, off) = on_and_off(Terrain::Watchtower, 0);
    assert!(on.range > off.range && on.rate < off.rate);
    let (on, off) = on_and_off(Terrain::Crypt, 0);
    assert!(on.chains.explode > off.chains.explode && on.range < off.range);
    let (on, off) = on_and_off(Terrain::Shrine, 0);
    assert!(on.damage < off.damage);
    let (on, off) = on_and_off(Terrain::Shrine, 11); // War Banner
    assert!(on.damage > off.damage, "the aura grows");
}

#[test]
fn terrain_survives_a_reload_and_older_saves_have_none() {
    let mut p = Profile::new(3);
    p.start_map(None);
    let marked = p.run.as_ref().unwrap().terrains.clone();
    assert_eq!(Profile::load(&p.save()).unwrap().run.unwrap().terrains, marked);
    let mut save: serde_json::Value = serde_json::from_str(&p.save()).unwrap();
    save["run"].as_object_mut().unwrap().remove("terrains");
    assert!(Profile::load(&save.to_string()).unwrap().run.unwrap().terrains.is_empty());
}

/// A tier 1 wave of one family, with nobody to stop it.
fn family_wave(family: Family) -> Game {
    let mut g = Game::new(1, vec![], 1);
    g.family = Some(family);
    g.start_wave();
    for _ in 0..60 * 5 {
        g.step(DT);
    }
    g
}

#[test]
fn three_in_ten_of_a_wave_belong_to_the_maps_family_and_the_preview_says_so() {
    let mut g = Game::new(1, vec![], 1);
    g.family = Some(Family::Splitters);
    assert_eq!(g.next_wave(), "60 monsters (18 splitters)");
    let g = family_wave(Family::Splitters);
    assert_eq!(g.enemies.len(), 60);
    assert_eq!(g.enemies.iter().filter(|e| e.family == Some(Family::Splitters)).count(), 18);
}

#[test]
fn runners_are_faster_and_frailer_than_the_rest_of_the_wave() {
    let g = family_wave(Family::Runners);
    let (runner, other) = (&g.enemies[7], &g.enemies[6]);
    assert_eq!((runner.family, other.family), (Some(Family::Runners), None));
    assert!(runner.max_hp < other.max_hp);
    // Spawned a moment later, yet already ahead.
    assert!(runner.distance > other.distance);
}

#[test]
fn a_splitter_leaves_two_halves_that_each_cost_a_life_and_give_nothing() {
    let mut g = Game::new(1, vec![], 1);
    g.place(fighter(10), 0);
    g.start_wave();
    let (x, _) = g.spot(0);
    g.step(DT);
    g.enemies.clear();
    let parent = g.spawn(x, 100., false);
    (parent.hp, parent.family) = (0.1, Some(Family::Splitters));
    let (gold, kills) = (g.gold, g.kills);
    g.step(DT);
    let halves: Vec<_> = g.enemies.iter().filter(|e| e.child).collect();
    assert_eq!(halves.len(), 2);
    assert!(halves.iter().all(|e| e.max_hp < 100. && e.family.is_none()));
    assert_eq!((g.gold, g.kills), (gold + 1, kills + 1), "only the parent pays");

    g.wardens.clear();
    for e in g.enemies.iter_mut().filter(|e| e.child) {
        e.distance = path_length(0) - 0.001;
    }
    let lives = g.lives;
    g.step(DT);
    assert_eq!(g.lives, lives - 2);
}

#[test]
fn killing_the_halves_pays_nothing_and_they_do_not_split_again() {
    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(10);
    (f.attacks[0].damage, f.attacks[0].rate, f.attacks[0].range) = (1000., 30., 100.);
    g.place(f, 0);
    g.start_wave();
    let (x, _) = g.spot(0);
    g.step(DT);
    g.enemies.clear();
    g.spawn(x, 100., false).family = Some(Family::Splitters);
    let (gold, kills) = (g.gold, g.kills);
    let mut halves = 0;
    for _ in 0..60 {
        g.step(DT);
        halves += g.effects.iter().filter(|e| matches!(e, Effect::Death { child: true, .. })).count();
    }
    assert_eq!(halves, 2, "both die, and leave no quarters");
    assert!(!g.enemies.iter().any(|e| e.child));
    // The wave is still arriving, so compare gold with kills instead of counting them.
    assert_eq!(g.gold - gold, g.kills - kills);
}

#[test]
fn only_maps_you_find_can_have_a_family() {
    let mut p = Profile::new(3);
    p.start_map(None);
    assert_eq!(p.run.as_ref().unwrap().family, None, "the free map");
    p.leave_map();
    p.maps = vec![Map { tier: 2, mods: vec![], kind: MapKind::Normal, family: Some(Family::Runners) }];
    p.start_map(Some(0));
    assert_eq!(Profile::load(&p.save()).unwrap().run.unwrap().family, Some(Family::Runners));
}

#[test]
fn a_save_from_before_families_still_loads() {
    let mut p = Profile::new(3);
    p.maps = vec![Map { tier: 2, mods: vec![], kind: MapKind::Normal, family: None }];
    p.start_map(None);
    let old = p.save().replace(",\"family\":null", "");
    assert!(!old.contains("family"));
    let loaded = Profile::load(&old).expect("old save");
    assert_eq!((loaded.maps[0].family, loaded.run.unwrap().family), (None, None));
}

/// Which of a leading monster and an elite behind it lose life to one single-target shot.
fn hit_by_first_shot(elite_first: bool, elite: bool) -> (bool, bool) {
    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(0);
    f.attacks[0].shape = Shape::Projectile(0);
    f.attacks[0].projectiles = 1;
    f.elite_first = elite_first;
    g.place(f, 0);
    g.start_wave();
    let (x, _) = g.spot(0);
    g.spawn(x, 1e6, elite);
    g.spawn(x + 0.5, 1e6, false);
    g.step(DT);
    let hurt = |distance: f32| g.enemies.iter().any(|e| (e.distance - distance).abs() < 0.3 && e.hp < e.max_hp);
    (hurt(x + 0.5), hurt(x))
}

#[test]
fn a_warden_set_to_elites_shoots_past_the_leader() {
    assert_eq!(hit_by_first_shot(false, true), (true, false), "front is the default");
    assert_eq!(hit_by_first_shot(true, true), (false, true));
    assert_eq!(hit_by_first_shot(true, false), (true, false), "no elite in range: the leader");
}

#[test]
fn the_target_order_reaches_the_field_and_survives_a_save() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    p.roster[0].elite_first = true;
    p.start_wave();
    assert!(p.run.as_ref().unwrap().wardens[0].fighter.elite_first, "changed after placing");
    let loaded = Profile::load(&p.save()).unwrap();
    assert!(loaded.roster[0].elite_first && loaded.run.unwrap().wardens[0].fighter.elite_first);
}

#[test]
fn a_save_from_before_target_orders_still_loads() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    let old = p.save().replace("\"elite_first\":false,", "").replace(",\"elite_first\":false", "");
    assert!(!old.contains("elite_first"));
    let loaded = Profile::load(&old).expect("old save");
    assert!(!loaded.roster[0].elite_first);
}

/// A Warden with an idle cooldown attack and a Fireball waiting for `trigger`; `x` is under its spot.
fn triggered(trigger: Trigger) -> (Game, f32) {
    let mut g = Game::new(1, vec![], 1);
    let mut f = fighter(10);
    f.attacks[0].range = 0.1;
    let mut fireball = fighter(5).attacks[0].clone();
    fireball.trigger = Some(trigger);
    f.attacks.push(fireball);
    g.place(f, 0);
    g.start_wave();
    let x = g.spot(0).0;
    (g, x)
}

fn fire_casts(g: &Game) -> usize {
    g.effects.iter().filter(|e| matches!(e, Effect::Shot { kind: Damage::Fire, .. })).count()
}

/// Something that dies of its bleeding on the next step.
fn doomed(g: &mut Game, along: f32) {
    let e = g.spawn(along, 100., false);
    (e.hp, e.bleed) = (0.1, (1000., 1.));
}

fn hurt(g: &Game, max_hp: f32) -> bool {
    g.enemies.iter().any(|e| e.max_hp == max_hp && e.hp < max_hp)
}

#[test]
fn a_frozen_kill_casts_the_skill_where_it_happened() {
    let after = |frozen: f32| {
        let (mut g, x) = triggered(Trigger::FrozenKill);
        g.wardens[0].fighter.attacks[0].range = 1.5; // Cleave does the killing
        g.wardens[0].fighter.attacks[1].range = 2.6;
        let victim = g.spawn(x, 100., false);
        (victim.hp, victim.frozen) = (0.1, frozen);
        g.spawn(x + 2.5, 1000., false); // in reach of the kill, not of the Warden
        g.step(DT);
        hurt(&g, 1000.)
    };
    assert!(after(1.));
    assert!(!after(0.), "an ordinary kill is not an event");
}

#[test]
fn a_triggered_skill_waits_for_enough_deaths_in_reach() {
    let casts = |deaths: usize, at: f32| {
        let (mut g, x) = triggered(Trigger::Kills(3));
        g.spawn(x, 1e6, false);
        for _ in 0..deaths {
            doomed(&mut g, x + at);
        }
        let mut casts = 0;
        for _ in 0..30 {
            g.step(DT);
            casts += fire_casts(&g);
        }
        casts
    };
    assert_eq!(casts(2, 0.), 0);
    assert_eq!(casts(3, 0.), 1);
    assert_eq!(casts(3, 8.), 0, "too far to count");
}

#[test]
fn passing_three_quarters_of_the_path_draws_the_skill_from_any_distance() {
    let (mut g, _) = triggered(Trigger::Breach(0.75));
    let line = path_length(0) * 0.75;
    g.spawn(line - 1., 1000., false);
    g.step(DT);
    assert!(!hurt(&g, 1000.), "not there yet");
    g.spawn(line - 0.001, 2000., false);
    g.step(DT);
    assert!(hurt(&g, 2000.));
}

#[test]
fn a_triggered_skill_never_beats_its_cooldown() {
    let (mut g, x) = triggered(Trigger::Kills(1));
    g.spawn(x, 1e9, false).frozen = 100.;
    let (rate, mut casts) = (g.wardens[0].fighter.attacks[1].rate, 0);
    for _ in 0..60 * 10 {
        doomed(&mut g, x);
        g.step(DT);
        casts += fire_casts(&g);
    }
    let cap = (10. * rate).ceil() as usize;
    assert!((cap - 2..=cap).contains(&casts), "{casts} casts, cap {cap}");
}

#[test]
fn skills_that_trigger_each_other_cannot_loop() {
    let mut g = Game::new(1, vec![], 1);
    g.gold = 1000;
    for (id, spot) in [(1, 4), (2, 5)] {
        let mut f = fighter(10);
        f.id = id;
        for trigger in [Trigger::FrozenKill, Trigger::Kills(1)] {
            let mut a = fighter(5).attacks[0].clone();
            (a.trigger, a.damage, a.range, a.chains.explode) = (Some(trigger), 1e6, 20., 1.);
            f.attacks.push(a);
        }
        g.place(f, spot);
    }
    g.start_wave();
    for i in 0..400 {
        g.spawn(i as f32 * 0.05, 5., false).frozen = 60.;
    }
    let rate = g.wardens[0].fighter.attacks[1].rate;
    let mut casts = 0;
    for _ in 0..60 * 5 {
        g.step(DT);
        assert!(fire_casts(&g) <= 4, "each of the four fires at most once a step");
        casts += fire_casts(&g);
    }
    assert!(casts > 0 && casts <= 4 * ((5. * rate).ceil() as usize + 1), "{casts} casts");
}

#[test]
fn a_trigger_gem_needs_another_attack_and_only_one_counts_per_skill() {
    let mut p = Profile::new(3);
    let m = &mut p.roster[0];
    m.level = 10;
    m.slots = vec![SkillSlot { skill: Some(Gem::new(GemKind::Skill(5))), supports: vec![None; 2] }];
    let plain = m.fighter().attacks[0].clone();
    m.slots[0].supports[0] = Some(Gem::new(GemKind::Support(support("Massacre"))));
    let alone = &m.fighter().attacks[0];
    assert_eq!((m.idle_trigger(), alone.trigger, alone.damage), (Some(0), None, plain.damage));

    m.slots.push(SkillSlot { skill: Some(Gem::new(GemKind::Skill(0))), supports: vec![None; 2] });
    let linked = m.fighter().attacks[0].clone();
    assert_eq!(linked.trigger, Some(Trigger::Kills(10)));
    assert!(linked.damage > plain.damage);
    let volley = m.fighter().attacks[1].clone();
    assert!((m.dps() - volley.damage * volley.rate * (1. + volley.crit * (volley.crit_damage - 1.))).abs() < 0.01);

    m.slots[0].supports[1] = Some(Gem::new(GemKind::Support(support("Last Stand"))));
    let both = &m.fighter().attacks[0];
    assert_eq!((both.trigger, both.damage), (linked.trigger, linked.damage), "the second trigger adds nothing");

    // Both skills triggered: the first keeps its cooldown.
    m.slots[1].supports[0] = Some(Gem::new(GemKind::Support(support("Cold Harvest"))));
    let fighter = m.fighter();
    assert_eq!(fighter.attacks.iter().map(|a| a.trigger).collect::<Vec<_>>(), [None, Some(Trigger::FrozenKill)]);
}

#[test]
fn a_run_saved_before_trigger_gems_still_loads() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    let mut save: serde_json::Value = serde_json::from_str(&p.save()).unwrap();
    let attack = save["run"]["wardens"][0]["fighter"]["attacks"][0].as_object_mut().unwrap();
    assert!(attack.remove("trigger").is_some());
    let loaded = Profile::load(&save.to_string()).unwrap();
    assert_eq!(loaded.run.unwrap().wardens[0].fighter.attacks[0].trigger, None);
}

/// `cargo test --release --test rules load_report -- --ignored --nocapture`: time per step with a crowd and every chain on.
#[test]
#[ignore]
fn load_report() {
    for (count, hp) in [(250, 60.), (325, 60.), (400, 60.), (250, 1000.), (325, 1000.), (400, 1000.)] {
        let mut g = Game::new(1, vec![], 1);
        (g.gold, g.lives) = (1000, 1_000_000);
        for (n, skill) in [0, 5, 6, 7, 1].into_iter().enumerate() {
            let mut f = fighter(skill);
            f.id = n as u32;
            f.attacks[0].chains = Chains { explode: 0.15, proliferate: true, shatter: true, shock_jump: true, bleed: true, poison: true };
            f.attacks[0].range = 6.;
            g.place(f, PLAN[n]);
        }
        if std::env::var("TOE_TRIGGERS").is_ok() {
            // Each Warden also carries all three triggers, fed by each other's kills.
            for w in &mut g.wardens {
                for trigger in [Trigger::FrozenKill, Trigger::Kills(10), Trigger::Breach(0.75)] {
                    let mut a = w.fighter.attacks[0].clone();
                    a.trigger = Some(trigger);
                    w.fighter.attacks.push(a);
                }
            }
        }
        g.start_wave();
        let splitters = std::env::var("TOE_SPLITTERS").is_ok();
        for i in 0..count {
            let e = g.spawn(path_length(0) * 0.6 * i as f32 / count as f32, hp, false);
            // The map's share: the last 3 of every 10.
            e.family = (splitters && i % 10 >= 7).then_some(Family::Splitters);
        }
        let (mut times, mut shots, mut peak) = (Vec::new(), 0, 0);
        while g.phase == Phase::Wave && times.len() < 60 * 120 {
            let start = std::time::Instant::now();
            g.step(DT);
            times.push(start.elapsed().as_secs_f64() * 1e6);
            shots += g.effects.iter().filter(|e| matches!(e, Effect::Shot { .. })).count();
            peak = peak.max(g.effects.len());
        }
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        times.sort_by(f64::total_cmp);
        println!("{count} enemies of {hp} life: {} steps, mean {mean:.1} us, p99 {:.1} us, max {:.1} us, {shots} casts, peak {peak} effects/step", times.len(), times[times.len() * 99 / 100], times[times.len() - 1]);
    }
}

/// A free map standing just before `wave`.
fn before_wave(wave: u32) -> Game {
    let mut g = Game::new(1, vec![], 1);
    g.wave = wave - 1;
    g
}

#[test]
fn three_omens_are_offered_only_before_waves_5_and_15() {
    for wave in 1..=WAVES {
        let offered = before_wave(wave).omens();
        assert_eq!(offered.is_some(), wave == 5 || wave == 15, "wave {wave}");
        if let Some([a, b, c]) = offered {
            assert!(a.curse != b.curse && a.curse != c.curse && b.curse != c.curse);
            assert!(a.prize != b.prize && a.prize != c.prize && b.prize != c.prize);
        }
    }
}

#[test]
fn an_omen_lasts_one_wave_and_refusing_leaves_it_normal() {
    let mut g = before_wave(5);
    assert!(g.omen_pending());
    assert!(g.choose_omen(None));
    assert!(!g.omen_pending() && g.start_wave());
    assert_eq!(g.omen(), None);

    let mut g = before_wave(5);
    assert!(g.choose_omen(Some(1)));
    let chosen = g.omens().unwrap()[1];
    g.start_wave();
    assert_eq!(g.omen(), Some(chosen));
    assert!(!g.choose_omen(None), "no changing your mind mid-wave");
    g.phase = Phase::Build;
    g.start_wave();
    assert_eq!(g.omen(), None, "wave 6 is normal again");
}

#[test]
fn each_curse_hardens_the_monsters_of_that_wave() {
    let march = |curse| {
        let mut g = before_wave(5);
        g.omen = Some(Omen { curse, prize: Prize::Rarity });
        g.omen_wave = 5;
        g.start_wave();
        let e = g.spawn(0., 100., false);
        let (hp, armour, resist) = (e.hp, e.armour, e.resist);
        g.step(DT);
        (hp, armour, resist, g.enemies[0].distance)
    };
    let mut plain = before_wave(5);
    plain.start_wave();
    let e = plain.spawn(0., 100., false);
    let (hp, armour, resist) = (e.hp, e.armour, e.resist);
    plain.step(DT);
    let far = plain.enemies[0].distance;

    assert_eq!(march(Curse::Life).0, hp * 2.);
    assert_eq!(march(Curse::Armour).1, armour + 100.);
    assert_eq!(march(Curse::Resist).2, resist + 0.3);
    assert!(march(Curse::Swift).3 > far * 1.25);
}

#[test]
fn a_chosen_omen_survives_reloading_in_the_middle_of_its_wave() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.place(0, 4);
    p.run.as_mut().unwrap().wave = 4;
    let offer = p.run.as_ref().unwrap().omens().unwrap();
    assert!(p.run.as_mut().unwrap().choose_omen(Some(2)));
    p.start_wave();
    for _ in 0..30 {
        p.step(DT);
    }
    let mut loaded = Profile::load(&p.save()).unwrap();
    let g = loaded.run.as_ref().unwrap();
    assert_eq!((g.wave, g.omen_pending()), (4, false));
    assert_eq!(g.omens(), Some(offer));
    loaded.start_wave();
    assert_eq!(loaded.run.unwrap().omen(), Some(offer[2]));
}

#[test]
fn a_run_saved_before_omens_still_loads_and_gets_the_offer() {
    let mut p = Profile::new(3);
    p.start_map(None);
    p.run.as_mut().unwrap().wave = 4;
    let mut old: serde_json::Value = serde_json::from_str(&p.save()).unwrap();
    let run = old["run"].as_object_mut().unwrap();
    run.remove("omen");
    run.remove("omen_wave");
    let loaded = Profile::load(&old.to_string()).unwrap();
    assert!(loaded.run.unwrap().omen_pending());
}

/// A warband in wave 5 under a prize, or a normal wave 5.
fn omen_wave_5(prize: Option<Prize>) -> Profile {
    let mut p = Profile::new(11);
    p.start_map(None);
    p.place(0, 4);
    let g = p.run.as_mut().unwrap();
    g.wave = 4;
    g.omen = prize.map(|prize| Omen { curse: Curse::Armour, prize });
    g.omen_wave = 5;
    p.start_wave();
    p
}

/// One step in which everything on the road burns to death.
fn burn(p: &mut Profile) -> Option<Report> {
    for e in &mut p.run.as_mut().unwrap().enemies {
        e.ignite = (1e9, 1.);
    }
    p.step(DT)
}

/// Items, and the share of them above common, from 4000 kills.
fn haul(prize: Option<Prize>) -> (usize, f32) {
    let mut p = omen_wave_5(prize);
    for _ in 0..4000 {
        p.run.as_mut().unwrap().spawn(0., 5., false);
    }
    burn(&mut p);
    let found: Vec<Rarity> = p.pending.iter().filter_map(|l| match l { Loot::Item(i) => Some(i.rarity), _ => None }).collect();
    let better = found.iter().filter(|&&r| r > Rarity::Normal).count();
    (found.len(), better as f32 / found.len() as f32)
}

#[test]
fn the_item_prizes_pay_what_they_promise() {
    let (items, better) = haul(None);
    assert!(haul(Some(Prize::Quantity)).0 > items);
    assert!(haul(Some(Prize::Rarity)).1 > better * 1.2);
}

#[test]
fn the_experience_prize_pays_a_quarter_more() {
    let xp = |prize| {
        let mut p = omen_wave_5(prize);
        while burn(&mut p).is_none() {}
        let m = &p.roster[0];
        (1..m.level).map(|l| 200 * l).sum::<u32>() + m.xp
    };
    let plain = xp(None);
    assert_eq!(xp(Some(Prize::Experience)), plain * 5 / 4);
}

#[test]
fn the_halves_of_a_splitter_keep_the_omen_on_its_wave() {
    let mut g = before_wave(5);
    g.omen = Some(Omen { curse: Curse::Resist, prize: Prize::Rarity });
    g.omen_wave = 5;
    g.start_wave();
    let parent = g.spawn(1., 100., false);
    (parent.hp, parent.bleed, parent.family) = (0.1, (1000., 1.), Some(Family::Splitters));
    let resist = parent.resist;
    g.step(DT);
    let halves: Vec<_> = g.enemies.iter().filter(|e| e.child).collect();
    assert_eq!(halves.len(), 2);
    assert!(resist > 0. && halves.iter().all(|e| e.resist == resist));
}
