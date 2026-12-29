//! A boss game saved as a round ends and continued, against the same game played on (P-BOSSSAVE), on
//! the game's own data: ../local_extracted, or the folder RRBTD6_BOSS_DATA names. Without its tiers
//! they pass without testing anything.
use super::*;
use crate::saved_games::{parse, restore, snapshot, Save};

const FAMILIES: [&str; 6] = ["Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos"];

fn new_game(family: &str, elite: bool, tier: usize) -> Option<Game> {
    let root = std::env::var("RRBTD6_BOSS_DATA").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let text = std::fs::read_to_string(root.join("game/game.json")).ok()?;
    // (The tier's boss comes with round 3, the next two rounds later.)
    let mut rounds = vec![-1; 5];
    for t in tier - 1..5 {
        rounds[t] = 2 + 3 * (t + 1 - tier) as i32;
    }
    let bg = crate::boss_event::boss_game(&root, family, elite, rounds);
    if !bg.tiers.contains_key(&crate::boss_logic::bloon_id(family, elite, tier - 1)) {
        eprintln!("no {family} in {}: skipped", root.display());
        return None;
    }
    let d: crate::data::GameData = serde_json::from_str(&text).unwrap();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.lives = 1e6;
    g.freeplay_seed = 7;
    g.boss_game = Some(bg);
    g.round = 2;
    Some(g)
}

fn boss(g: &Game) -> Option<usize> {
    let id = g.boss_game.as_ref()?.current?.0;
    g.bloons.iter().position(|b| b.id == id)
}

fn hit(g: &mut Game, dmg: i32) {
    if let Some(i) = boss(g) {
        g.damage(i, dmg, &mut Vec::new());
    }
}

/// The boss, its tombstones and the MiniLych whose death ends a Lych's ethereal form.
fn hit_all(g: &mut Game, dmg: i32) {
    hit(g, dmg);
    let tombs: Vec<u64> = g.bloons.iter().filter(|b| g.bloon_name(b.kind).is_some_and(|n| n.starts_with("Tombstone") || n.starts_with("MiniLych"))).map(|b| b.id).collect();
    for id in tombs {
        if let Some(i) = g.bloons.iter().position(|b| b.id == id) {
            g.damage(i, dmg, &mut Vec::new());
        }
    }
}

fn to_round_end(g: &mut Game) {
    for _ in 0..20_000 {
        if !g.round_active {
            return;
        }
        g.step();
    }
    panic!("the round doesn't end");
}

fn saved(g: &Game) -> Save {
    let s = snapshot(g, "fixture", "", None, "fixture");
    parse(&serde_json::to_vec(&s).unwrap()).expect("the save reads back")
}

/// What the test compares: the boss as a save sees it, its health, distance and mutators' ids.
fn state(g: &Game) -> (Option<BossSave>, Option<(i32, f32, Vec<String>)>) {
    let ids: Vec<u64> = boss(g).map(|i| g.bloons[i].id).into_iter().collect();
    let mut s = g.boss_save(&ids);
    if let Some(s) = s.as_mut() {
        // (Bloons' places differ where a save loses one.)
        s.tombs.clear();
        s.immune.clear();
    }
    (s, boss(g).map(|i| {
        let mut e: Vec<String> = g.bloons[i].effects.iter().map(|e| e.id.to_string()).collect();
        e.sort();
        (g.bloons[i].hp, g.bloons[i].dist, e)
    }))
}

/// Through `cut` (what the family's fight does before the save), to the round's end: the game played
/// on, and the one loaded from its save.
fn both(family: &str, elite: bool, tier: usize, cut: impl Fn(&mut Game)) -> Option<(Game, Game)> {
    let mut g = new_game(family, elite, tier)?;
    g.start_round();
    for _ in 0..240 {
        g.step();
    }
    cut(&mut g);
    to_round_end(&mut g);
    let s = saved(&g);
    let mut l = new_game(family, elite, tier)?;
    restore(&mut l, &s).unwrap();
    assert_eq!(saved(&l).boss, s.boss, "{family}: the loaded game saves the same boss");
    Some((g, l))
}

/// To the next skull (a hit stops there, preventFallthrough).
fn skull(g: &mut Game) {
    let Some(i) = boss(g) else { return };
    let max = g.defs[g.bloons[i].kind].max_health.max(1);
    let before = g.boss_game.as_ref().unwrap().triggers.iter().map(|t| t.saved().1).sum::<usize>();
    for _ in 0..200 {
        hit(g, max / 50 + 1);
        g.step();
        if boss(g).is_none() || g.boss_game.as_ref().unwrap().triggers.iter().map(|t| t.saved().1).sum::<usize>() > before {
            return;
        }
    }
}

/// Every family, mid-fight before its first skull and after it: the loaded boss is the one saved, and
/// goes on as the uninterrupted one's.
#[test]
fn a_boss_mid_fight_goes_on_after_loading() {
    let mut wrong = Vec::new();
    for family in FAMILIES {
        for (elite, tier, skulls) in [(false, 1, 0), (false, 1, 1), (true, 3, 0), (true, 3, 1), (true, 3, 2)] {
            let Some((mut a, mut b)) = both(family, elite, tier, |g| {
                hit(g, 100);
                for _ in 0..skulls {
                    skull(g);
                }
            }) else { return };
            let who = format!("{family} elite {elite} tier {tier} skulls {skulls}");
            assert!(boss(&a).is_some() && boss(&b).is_some(), "{who}: the boss is out");
            a.start_round();
            b.start_round();
            for f in 0..1500 {
                let (x, mut y) = (state(&a), state(&b));
                // (The heat is saved to three decimals, as the game's: P-SAVETEXT.)
                let heat = |s: &mut BossSave| s.boss.as_mut().and_then(|b| b.heat.as_mut().map(|h| std::mem::take(&mut h.level)));
                if let (Some(p), Some(q)) = (x.0.clone().as_mut().and_then(heat), y.0.as_mut().and_then(|s| s.boss.as_mut()).and_then(|b| b.heat.as_mut())) {
                    if (p - q.level).abs() < 0.05 {
                        q.level = p;
                    }
                }
                // (The Phayze's ShieldSpeedBoost, a mutator, isn't saved: its first Process puts it on
                // again, as in the game, one frame's worth of it behind.)
                let same = x == y || (family == "Phayze" && x.0 == y.0 && x.1.as_ref().zip(y.1.as_ref()).is_some_and(|(p, q)| p.0 == q.0 && (p.1 - q.1).abs() < 0.02 && (f == 0 || p.2 == q.2)));
                if !same {
                    wrong.push(format!("{who}: frame {f}\n  played on {x:?}\n  loaded    {y:?}"));
                    break;
                }
                if f % 200 == 100 {
                    hit(&mut a, 50);
                    hit(&mut b, 50);
                }
                a.step();
                b.step();
            }
        }
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// Between bosses: the first beaten, the times and tiers kept, the next one comes on its round.
#[test]
fn between_bosses_the_times_and_tiers_come_back() {
    for family in FAMILIES {
        let Some((a, mut b)) = both(family, false, 1, |g| {
            for _ in 0..4000 {
                hit_all(g, 1_000_000);
                g.step();
                if g.boss_game.as_ref().unwrap().current.is_none() {
                    return;
                }
            }
            panic!("{family}: the boss doesn't die");
        }) else { return };
        let (x, y) = (a.boss_game.as_ref().unwrap(), b.boss_game.as_ref().unwrap());
        assert!(x.times[0] > 0 && x.defeated == 1, "{family}");
        assert_eq!((x.times, x.defeated, x.current.is_none()), (y.times, y.defeated, y.current.is_none()), "{family}");
        for _ in 0..3 {
            b.start_round();
            b.step();
            if boss(&b).is_some() {
                break;
            }
            to_round_end(&mut b);
        }
        let i = boss(&b).unwrap_or_else(|| panic!("{family}: the second boss comes"));
        assert_eq!(b.bloon_name(b.bloons[i].kind), Some(&*crate::boss_logic::bloon_id(family, false, 1)));
    }
}

/// The loaded boss counts: beating the last tier's boss wins, its leak loses.
#[test]
fn a_loaded_last_boss_can_be_beaten_and_can_leak() {
    for family in FAMILIES {
        let Some((_, l)) = both(family, false, 5, |_| ()) else { return };
        let mut won = l.clone();
        won.start_round();
        for _ in 0..6000 {
            hit_all(&mut won, 100_000_000);
            won.step();
            if won.boss_victory() {
                break;
            }
        }
        assert!(won.boss_victory(), "{family}: the last boss beaten");
        let mut lost = l.clone();
        lost.start_round();
        let id = lost.boss_game.as_ref().unwrap().current.unwrap().0;
        lost.boss_leaked(id);
        assert_eq!(lost.lives, 0.0, "{family}: the leak loses");
    }
}

/// A save from before P-BOSSSAVE (bloons only): it loads, and its boss is the boss again.
#[test]
fn an_older_save_finds_its_boss_among_the_bloons() {
    for family in FAMILIES {
        let Some(mut g) = new_game(family, false, 1) else { return };
        g.start_round();
        for _ in 0..240 {
            g.step();
        }
        skull(&mut g);
        to_round_end(&mut g);
        let mut v = serde_json::to_value(snapshot(&g, "fixture", "", None, "fixture")).unwrap();
        for k in ["boss", "time", "round_time"] {
            v.as_object_mut().unwrap().remove(k);
        }
        for b in v["bloons"].as_array_mut().unwrap() {
            b.as_object_mut().unwrap().remove("spawn_round");
        }
        let mut l = new_game(family, false, 1).unwrap();
        restore(&mut l, &parse(v.to_string().as_bytes()).unwrap()).unwrap();
        assert!(boss(&l).is_some(), "{family}");
        let skulls = |g: &Game| g.boss_game.as_ref().unwrap().triggers.iter().map(|t| t.saved().1).collect::<Vec<_>>();
        assert_eq!(skulls(&l), skulls(&g), "{family}: no skull runs twice");
    }
}

/// P-LYCHWORTH: a tower sold while a Lych is out pays 0.35 less of its worth.
#[test]
fn a_lych_halves_what_a_sale_pays() {
    for (family, off) in [("Lych", 0.35), ("Vortex", 0.0)] {
        let Some(mut g) = new_game(family, false, 1) else { return };
        let def = g.tower_defs.iter().position(|(x, _)| x == "DartMonkey").unwrap();
        let c = g.track.pos(200.0);
        let at = (0..200).map(|k| { let (q, r) = (k as f32 * 0.7, 20.0 + k as f32 * 0.4); [c[0] + r * q.dcos(), c[1] + r * q.dsin()] }).find(|p| g.can_place(def, *p)).unwrap();
        assert!(g.place(def, at));
        let before = g.sell_fraction(0);
        g.start_round();
        for _ in 0..3000 {
            if boss(&g).is_some() { break; }
            g.step();
        }
        assert!(boss(&g).is_some(), "no {family}");
        assert!((before - g.sell_fraction(0) - off).abs() < 1e-5, "{family}: {before} -> {}", g.sell_fraction(0));
    }
}
