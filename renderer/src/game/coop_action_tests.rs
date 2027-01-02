//! Everything a player can do in a match, done alone and as either player of a co-op match: the same answer, price and match after
//! it, refused to the other player where only the owner may, both copies alike, and alike again in a copy loaded from the match's
//! state (a rejoin), with the guest's copy carrying the match on (the host gone).
use super::*;
use crate::coop_game::{Replica, States};
use rrbtd6_coop::{Action, Frame, Input, TowerChange as Change};

const NONE: [f32; 2] = [0.0, 0.0];

/// A map with water, a round of bloons on it, cash for everything.
fn field() -> Game {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let mut d: crate::data::GameData = serde_json::from_slice(&std::fs::read(root.join("game/game.json")).unwrap()).unwrap();
    d.map = serde_json::from_slice(&std::fs::read(root.join("maps/logs/map.json")).unwrap()).unwrap();
    let mut g = Game::new(d);
    g.coop_stock_cash = None;
    g.cash = 1e9;
    g.lives = 1e9;
    g
}

fn kind(g: &Game, name: &str) -> usize { g.tower_defs.iter().position(|(x, _)| x == name).unwrap_or_else(|| panic!("no {name}")) }

fn grid() -> impl Iterator<Item = [f32; 2]> { (0..60 * 44).map(|k| [(k % 60) as f32 * 4.6 - 136.0, (k / 60) as f32 * 4.8 - 104.0]) }

/// The tower at `tiers`, as near the middle of the track as it can stand; its index.
fn stand(g: &mut Game, def: usize, tiers: [u8; 3]) -> Option<usize> {
    let c = g.track.pos(g.track.length() * 0.4);
    let mut spots: Vec<[f32; 2]> = grid().filter(|&p| g.can_place(def, p)).collect();
    spots.sort_by(|a, b| (a[0] - c[0]).dhypot(a[1] - c[1]).total_cmp(&(b[0] - c[0]).dhypot(b[1] - c[1])));
    spots.into_iter().take(40).find(|&p| g.place_tiered(def, p, Some(tiers)))?;
    let t = g.towers.iter().rposition(|t| t.sub.is_none() && t.def == def)?;
    // (A hero comes at level 1.)
    if g.hero_def(def).is_some() {
        g.towers[t].tiers = [tiers[0].max(1), 0, 0];
        g.sync_abilities(t);
    }
    Some(t)
}

fn tower(g: &mut Game, name: &str, tiers: [u8; 3]) -> u64 {
    let def = kind(g, name);
    let t = stand(g, def, tiers).unwrap_or_else(|| panic!("no spot for {name}"));
    g.towers[t].id
}

fn at(g: &Game, id: u64) -> usize { g.towers.iter().position(|t| t.id == id).expect("the tower is gone") }

/// The bloons of a late round out, every ability ready.
fn under_way(g: &mut Game) {
    g.set_round(38);
    g.start_round();
    for _ in 0..240 { g.step(); }
    for b in ["Moab", "Moab", "Bad"] { assert!(g.debug_spawn(b, 1, 0.0)); }
    for _ in 0..30 { g.step(); }
    for t in &mut g.towers { t.ability_cd.values_mut().for_each(|c| *c = 0.0); t.ability_round.clear(); }
}

/// What a player would see of the match; cash is apart, a co-op match splits it.
fn seen(g: &Game) -> String {
    use std::fmt::Write;
    let mut s = format!("round {} {} lives {} popped {}\n", g.round, g.round_active, g.lives, g.popped);
    for t in &g.towers {
        let mut cds: Vec<_> = t.ability_cd.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect();
        cds.sort();
        let _ = writeln!(s, "{} {} {:?} {:?} {:?} {:?} {:?} {:?} {cds:?} bank {} pops {}", t.id, g.tower_defs[t.def].0, t.tiers, t.pos, t.target, t.left_target, t.point, t.patrol, t.bank, t.pops);
    }
    for b in &g.bloons { let _ = writeln!(s, "{} {} {} {:?}", b.id, b.kind, b.hp, b.pos); }
    for p in &g.projectiles { let _ = writeln!(s, "p {} {:?}", p.uid, p.pos); }
    s
}

fn differs(what: &str, alone: &str, together: &str) -> Option<String> {
    let (mut a, mut b) = (alone.lines(), together.lines());
    loop {
        match (a.next(), b.next()) {
            (None, None) => return None,
            (x, y) if x != y => return Some(format!("{what}:\n  alone    {x:?}\n  together {y:?}")),
            _ => {}
        }
    }
}

/// `alone` is single player's own call, `action` what the same press sends in co-op; `theirs`: the other player may do it too (the
/// action then is not on a tower of the presser's). The faults, and whether single player took it.
fn press(g: &Game, what: &str, alone: &dyn Fn(&mut Game) -> bool, action: &Action, theirs: bool, powers: &[(&str, serde_json::Value)], hero: Option<&str>) -> (bool, Vec<String>) {
    let mut faults = Vec::new();
    let mut solo = g.clone();
    let took = alone(&mut solo);
    let paid = solo.cash - g.cash;
    for _ in 0..6 { solo.step(); }
    let after = seen(&solo);
    for _ in 0..120 { solo.step(); }
    let later = seen(&solo);
    if !action.valid() { return (took, vec![format!("{what}: {action:?} can't be sent")]); }
    for slot in 0..2u8 {
        let what = format!("{what}, as {}", ["host", "guest"][slot as usize]);
        let new = || {
            let (mut g, mut r) = (g.clone(), Replica::new(vec![0, 1]).unwrap());
            for t in &g.towers { r.owners.insert(t.id, slot); }
            r.autoplay = [false; rrbtd6_coop::MAX_PLAYERS];
            for (id, b) in powers { r.powers.insert(id.to_string(), b.clone()); }
            r.heroes[slot as usize] = hero.map(str::to_owned);
            r.prepare(&mut g).unwrap();
            r.start = Some(Box::new(g.clone()));
            (g, r)
        };
        let ((mut a, mut ra), (mut b, mut rb)) = (new(), new());
        // (Each screen looks at its own player's match.)
        (a.coop_view, b.coop_view) = (Some(0), Some(1));
        let mine = Input { slot, sequence: 1, action: action.clone() };
        let mut frame = Frame { number: 1, actions: vec![mine] };
        if !theirs { frame.actions.insert(0, Input { slot: 1 - slot, sequence: 1, action: action.clone() }); }
        let wire: Frame = serde_json::from_slice(&serde_json::to_vec(&frame).unwrap()).unwrap();
        let cash = |g: &Game| g.coop_wallets.as_ref().unwrap().balances;
        let had = cash(&a);
        let got = ra.begin(&mut a, &frame).unwrap();
        if got.last() != Some(&took) { faults.push(format!("{what}: {} alone, {got:?} together", if took { "taken" } else { "refused" })); continue; }
        if !theirs && got[0] { faults.push(format!("{what}: the other player may too")); continue; }
        let now = cash(&a);
        let (cost, other) = (now[slot as usize] - had[slot as usize], now[1 - slot as usize] - had[1 - slot as usize]);
        if (cost - paid).abs() > 0.5 || other != 0.0 { faults.push(format!("{what}: cash {paid} alone, {cost} and the other player's {other} together")); }
        while ra.active() { ra.step(&mut a); }
        if rb.apply(&mut b, &wire).unwrap() != got || ra.digest(&a) != rb.digest(&b) { faults.push(format!("{what}: the two copies differ")); continue; }
        faults.extend(differs(&what, &after, &seen(&a)));
        // A player comes back: the host's state after that frame.
        let (mut c, mut rc) = new();
        c.coop_view = Some(0);
        let known = crate::saved_state::known(&ra).unwrap();
        let packed = crate::saved_state::pack(&crate::saved_state::bytes(&a, &ra, &known).unwrap(), &known.hash).unwrap();
        if !States::default().load(&mut c, &mut rc, 1, &packed) || rc.digest(&c) != rb.digest(&b) { faults.push(format!("{what}: another match in the loaded state")); continue; }
        // The host is gone: the guest's copy goes on, the loaded one with it.
        for number in 2..=21 {
            let frame = Frame { number, actions: Vec::new() };
            rb.apply(&mut b, &frame).unwrap();
            rc.apply(&mut c, &frame).unwrap();
        }
        if rb.digest(&b) != rc.digest(&c) { faults.push(format!("{what}: the loaded copy goes another way")); }
        faults.extend(differs(&format!("{what}, two seconds on"), &later, &seen(&b)));
    }
    (took, faults)
}

/// The input tower `t`'s ability `k` takes here: single player's call, and co-op's action.
#[allow(clippy::type_complexity)]
fn ability_press(g: &Game, t: usize, k: usize, bar: bool) -> Option<(Box<dyn Fn(&mut Game) -> bool>, Action)> {
    let name = g.tier(t).unwrap().abilities[k].name.clone();
    let tower = g.towers[t].id;
    let index = k as u16;
    let from = (!bar).then_some(t);
    let (c, n) = (g.towers[t].pos, name.clone());
    let mut spots: Vec<[f32; 2]> = grid().collect();
    spots.sort_by(|a, b| (a[0] - c[0]).dhypot(a[1] - c[1]).total_cmp(&(b[0] - c[0]).dhypot(b[1] - c[1])));
    if let Some(len) = g.ability_line_min(&name) {
        let (a, b) = ([-len, -20.0], [len, 20.0]);
        return Some((Box::new(move |g| g.player_ability_line(&n, a, b)), Action::AbilityLine { tower, index, from: a, to: b }));
    }
    let action = move |at, target| Action::Ability { tower, index, any: bar, at, target };
    if g.ability_is_redeploy(&name) {
        let o = (0..g.towers.len()).find(|&o| o != t && g.ability_target_valid(&name, o))?;
        let p = spots.into_iter().find(|&p| g.clone().redeploy_drop_ok(o, p))?;
        return Some((Box::new(move |g| g.redeploy_from(from, &n, o, p)), action(Some(p), Some(g.towers[o].id))));
    }
    if g.ability_targets_tower(&name) {
        let o = (0..g.towers.len()).rev().find(|&o| o != t && g.ability_target_valid(&name, o))?;
        return Some((Box::new(move |g| match from { Some(t) => g.own_ability_on(t, &n, o), None => g.player_ability_on(&n, o) }), action(None, Some(g.towers[o].id))));
    }
    if g.ability_targets_point(&name) {
        // (As the click: the placement mode's check, then the ability's.)
        let p = spots.into_iter().find(|&p| g.ability_place_ok(&name, p) && g.clone().ability_spot_ok(from, &name, p))?;
        return Some((Box::new(move |g| match from { Some(t) => g.own_ability_at(t, &n, p), None => g.player_ability_at(&n, p) }), action(Some(p), None)));
    }
    Some((Box::new(move |g| match from { Some(t) => g.own_ability(t, &n), None => g.player_ability(&n) }), action(None, None)))
}

/// Every ability of `g`'s towers not in `done` yet, pressed beside its tower and in the bar.
fn abilities(g: &Game, done: &mut std::collections::BTreeSet<(String, String)>, faults: &mut Vec<String>, refused: &mut Vec<String>) {
    for t in 0..g.towers.len() {
        let Some(tier) = g.tier(t) else { continue };
        for (k, a) in tier.abilities.iter().enumerate() {
            let who = g.tower_defs[g.towers[t].def].0.clone();
            let who = g.towers[t].sub.as_ref().map_or(who, |s| s.spec.name.clone());
            if !g.shows_ability(t, a) || !done.insert((who.clone(), a.name.clone())) { continue; }
            for bar in [false, true] {
                let what = format!("{who} {:?} {}{}", g.towers[t].tiers, a.name, if bar { " (bar)" } else { "" });
                let Some((alone, action)) = ability_press(g, t, k, bar) else { refused.push(format!("{what}: no target")); continue };
                let (took, f) = press(g, &what, &*alone, &action, false, &[], None);
                if !took { refused.push(what); }
                faults.extend(f);
            }
        }
    }
}

fn report(faults: Vec<String>, pressed: usize, refused: &[String]) {
    eprintln!("{pressed} pressed; single player took none of: {refused:?}");
    assert!(faults.is_empty(), "{} faults\n{}", faults.len(), faults.join("\n"));
}

/// A scene with one tower of `def`, a few others beside it.
fn scene(base: &Game, def: usize, tiers: [u8; 3], paragon: bool) -> Option<Game> {
    let mut g = base.clone();
    let t = stand(&mut g, def, tiers)?;
    if paragon {
        let tier = g.tower_tiers[def].as_ref()?.paragon.as_ref()?.tier.clone();
        g.towers[t].paragon = Some((40, std::sync::Arc::new(g.paragon_tier(&tier, 40))));
        g.sync_abilities(t);
    }
    under_way(&mut g);
    Some(g)
}

fn base() -> Game {
    let mut g = field();
    for (n, tiers) in [("DartMonkey", [0, 2, 0]), ("MortarMonkey", [2, 0, 0]), ("SniperMonkey", [0, 4, 0])] { tower(&mut g, n, tiers); }
    g
}

/// The heroes' and the normal towers' abilities, each where it first comes.
fn sweep(pick: impl Fn(&Game, usize) -> bool) {
    let base = base();
    let (mut done, mut faults, mut refused, mut none) = (Default::default(), Vec::new(), Vec::new(), Vec::new());
    for def in 0..base.tower_defs.len() {
        let name = base.tower_defs[def].0.clone();
        if !pick(&base, def) || base.tower_tiers.get(def).is_none_or(Option::is_none) { continue; }
        let mut at = base.clone();
        let Some(t) = stand(&mut at, def, [0; 3]) else { none.push(name); continue };
        let hero = base.hero_def(def).is_some();
        let all: Vec<[u8; 3]> = if hero { (1..=20).map(|l| [l, 0, 0]).collect() } else {
            (0..3).flat_map(|p| (1..=5u8).map(move |k| { let mut x = [0; 3]; x[p] = k; x })).collect() };
        let mut names = std::collections::BTreeSet::new();
        for tiers in all {
            at.towers[t].tiers = tiers;
            let here: Vec<String> = at.tier(t).into_iter().flat_map(|x| x.abilities.iter().map(|a| a.name.clone()).chain(x.pets.iter().map(|p| format!("pet {} {tiers:?}", p.id)))).collect();
            if here.into_iter().filter(|n| names.insert(n.clone())).count() == 0 { continue; }
            match scene(&base, def, tiers, false) { Some(g) => abilities(&g, &mut done, &mut faults, &mut refused), None => none.push(format!("{name} {tiers:?}")) }
        }
        if !hero && base.tower_tiers[def].as_ref().is_some_and(|d| d.paragon.is_some()) && let Some(g) = scene(&base, def, [5, 0, 0], true) {
            abilities(&g, &mut done, &mut faults, &mut refused);
        }
    }
    eprintln!("not placed: {none:?}");
    eprintln!("abilities: {done:?}");
    assert!(done.len() > 20, "{done:?}");
    report(faults, done.len(), &refused);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_heros_ability_does_the_same_together() { sweep(|g, d| g.hero_def(d).is_some()); }

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_towers_ability_does_the_same_together() { sweep(|g, d| g.hero_def(d).is_none()); }

type Alone = Box<dyn Fn(&mut Game) -> bool>;

fn code(m: TargetMode) -> u8 { crate::coop_game::target_code(m) }

/// One tower's button: its tower's index there, single player's call, co-op's change.
fn change(id: u64, c: Change, f: impl Fn(&mut Game, usize) -> bool + 'static) -> (Alone, Action) {
    (Box::new(move |g| { let t = at(g, id); f(g, t) }), Action::Tower { tower: id, change: c })
}

/// Every button of a tower's panel, the shop and the map's clicks that aren't abilities, in a match under way.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_button_does_the_same_together() {
    let base = base();
    let (mut faults, mut refused, mut n) = (Vec::new(), Vec::new(), 0);
    let mut try_it = |g: &Game, what: &str, (alone, action): (Alone, Action), theirs: bool| {
        let (took, f) = press(g, what, &*alone, &action, theirs, &[], None);
        if !took { refused.push(what.to_owned()); }
        faults.extend(f);
        n += 1;
    };
    // Place, refused on the track, and an upgrade, a sale, every target type of every tower.
    let g = { let mut g = base.clone(); under_way(&mut g); g };
    let dart = kind(&g, "DartMonkey");
    let free = grid().find(|&p| g.can_place(dart, p)).unwrap();
    let track = g.track.pos(150.0);
    for (what, p) in [("place", free), ("place on the track", track)] {
        try_it(&g, what, (Box::new(move |g| g.place(dart, p)), Action::Place { kind: "DartMonkey".into(), at: p }), true);
    }
    for def in 0..base.tower_defs.len() {
        let name = base.tower_defs[def].0.clone();
        if base.tower_tiers.get(def).is_none_or(Option::is_none) { continue; }
        for tiers in if base.hero_def(def).is_some() { vec![[1, 0, 0], [20, 0, 0]] } else { vec![[0, 0, 0], [5, 0, 0], [0, 5, 0], [0, 0, 5]] } {
            let Some(g) = scene(&base, def, tiers, false) else { continue };
            let t = g.towers.iter().rposition(|t| t.def == def && t.sub.is_none()).unwrap();
            let id = g.towers[t].id;
            let (p, r) = (g.towers[t].pos, g.range(t).min(60.0));
            let near = [p[0] + r * 0.5, p[1] + r * 0.3];
            for m in g.target_modes(t) {
                try_it(&g, &format!("{name} {tiers:?} {m:?}"), (Box::new(move |g| { let t = at(g, id); g.set_target(t, m); true }), Action::Target { tower: id, mode: code(m) }), false);
                let mut aimed = g.clone();
                aimed.set_target(t, m);
                if m == TargetMode::Patrol && aimed.patrol_model(t).is_some() {
                    let to = [p[0] - r * 0.4, p[1] - r * 0.2];
                    try_it(&aimed, &format!("{name} {tiers:?} patrol"), change(id, Change::Patrol { from: near, to }, move |g, t| g.patrol_click(t, near) && g.patrol_click(t, to)), false);
                } else if aimed.uses_point(t) && !aimed.is_necro(t) {
                    try_it(&aimed, &format!("{name} {tiers:?} {m:?} point"), (Box::new(move |g| { let t = at(g, id); g.set_point(t, near) }), Action::Point { tower: id, at: near }), false);
                }
                if aimed.has_hands(t) {
                    try_it(&aimed, &format!("{name} {tiers:?} left hand {m:?}"), change(id, Change::LeftTarget(code(m)), move |g, t| { g.towers[t].left_target = m; true }), false);
                }
            }
            if g.is_necro(t) { try_it(&g, &format!("{name} {tiers:?} graveyard"), (Box::new(move |g| { let t = at(g, id); g.necro_select(t, near); true }), Action::Point { tower: id, at: near }), false); }
            if g.can_submerge(t) { try_it(&g, &format!("{name} {tiers:?} submerge"), change(id, Change::Submerged(true), |g, t| { g.towers[t].submerged = true; true }), false); }
            if g.tier(t).is_some_and(|x| x.stance.is_some()) { try_it(&g, &format!("{name} {tiers:?} stance"), change(id, Change::Stance, |g, t| g.toggle_stance(t)), false); }
            if g.tier(t).is_some_and(|x| x.air.is_some()) { try_it(&g, &format!("{name} {tiers:?} reverse"), change(id, Change::Reverse, |g, t| { g.reverse_air(t); true }), false); }
            if g.can_toggle_ability(t) { try_it(&g, &format!("{name} {tiers:?} ability swap"), change(id, Change::ToggleAbility, |g, t| g.toggle_ability(t)), false); }
            if g.can_target_marked(t) { try_it(&g, &format!("{name} {tiers:?} bounty"), change(id, Change::MarkedPriority(true), |g, t| g.set_marked_prio(t, true)), false); }
            if g.projectile_upgrades(t).is_some() || g.magus_can_toggle(t) {
                try_it(&g, &format!("{name} {tiers:?} theme button"), (Box::new(move |g| { g.queued_themes.push((id, None)); true }), Action::ThemeUpgrade { tower: id }), false);
            }
            if g.tier(t).is_some_and(|x| x.bank.is_some()) {
                let mut g = g.clone();
                g.towers[t].bank = 800.0;
                try_it(&g, &format!("{name} {tiers:?} bank"), change(id, Change::CollectBank, |g, t| { g.collect_bank(t); true }), false);
                try_it(&g, &format!("{name} {tiers:?} all banks"), (Box::new(move |g| { let t = at(g, id); g.collect_bank(t); true }), Action::CollectBanks), true);
            }
            if g.bank_deposit_amount(t) > 0.0 { try_it(&g, &format!("{name} {tiers:?} deposit"), change(id, Change::BankDeposit, |g, t| { g.bank_deposit(t); true }), false); }
            for slot in 0..2u8 {
                if g.leashed_pet(t, slot as usize).is_none() { continue; }
                if let Some(q) = grid().filter(|q| (q[0] - p[0]).dhypot(q[1] - p[1]) < r).find(|&q| g.pet_move_ok(t, slot as usize, q)) {
                    try_it(&g, &format!("{name} {tiers:?} beast {slot}"), change(id, Change::MovePet { slot, at: q }, move |g, t| g.move_pet(t, slot as usize, q)), false);
                    try_it(&g, &format!("{name} {tiers:?} beast's spot"), change(id, Change::DefaultPoint, |g, t| { g.default_point(t); true }), false);
                }
            }
            if name == "Corvus" {
                // (He casts in a round, with the mana for it.)
                let mut g = g.clone();
                if !g.rounds_active() { g.start_round(); }
                g.corvus_mut(id).mana = 800;
                for spell in 0..16u8 { try_it(&g, &format!("Corvus {tiers:?} spell {spell}"), (Box::new(move |g| { let t = at(g, id); g.corvus_cast(t, spell) }), Action::Spell { tower: id, spell }), false); }
            }
            if name == "Rosalia" {
                try_it(&g, "Rosalia jumps", change(id, Change::Jump { at: near }, move |g, t| g.rosalia_jump(t, near)), false);
                try_it(&g, "Rosalia's weapon", change(id, Change::SwapWeapon(true), |g, t| g.swap_weapon(t, true)), false);
                try_it(&g, "Rosalia pursues", change(id, Change::Pursuit(true), |g, t| g.rosalia_pursuit(t, true)), false);
            }
            try_it(&g, &format!("{name} {tiers:?} upgrade"), (Box::new(move |g| { let t = at(g, id); g.upgrade(t, 0) }), Action::Upgrade { tower: id, path: 0 }), false);
            try_it(&g, &format!("{name} {tiers:?} sale"), (Box::new(move |g| { let t = at(g, id); g.sell_ui(t); !g.towers.iter().any(|t| t.id == id) }), Action::Sell { tower: id }), false);
        }
    }
    // The flags any tower has, the camo one on a tower that shows it or not.
    let id = g.towers[0].id;
    try_it(&g, "camo first", change(id, Change::CamoPriority(true), |g, t| { g.towers[t].camo_prio = true; true }), false);
    try_it(&g, "the other hand", change(id, Change::Hand { left: true }, |g, t| { g.towers[t].flip = true; true }), false);
    // Two Beast Handlers.
    let mut two = base.clone();
    for tiers in [[0, 2, 0], [0, 3, 0]] { tower(&mut two, "BeastHandler", tiers); }
    under_way(&mut two);
    let ids: Vec<u64> = two.towers.iter().filter(|t| t.sub.is_none() && two.tower_defs[t.def].0 == "BeastHandler").map(|t| t.id).collect();
    let (from, into) = (ids[0], ids[1]);
    assert!(two.merge_targets(at(&two, from), 0).contains(&at(&two, into)));
    try_it(&two, "merge", change(from, Change::Merge { slot: 0, into }, move |g, t| { let d = at(g, into); g.merge_beast(t, 0, d) }), false);
    // A Paragon of three tier 5s, with cash on top.
    let mut three = base.clone();
    for tiers in [[5, 0, 0], [0, 5, 0], [0, 0, 5]] { tower(&mut three, "BoomerangMonkey", tiers); }
    under_way(&mut three);
    let id = three.towers.iter().rfind(|t| t.tiers[2] == 5 && three.tower_defs[t.def].0 == "BoomerangMonkey").unwrap().id;
    for extra in [0.0, 50_000.0] { try_it(&three, "paragon", (Box::new(move |g| { let t = at(g, id); g.buy_paragon(t, extra) }), Action::Paragon { tower: id, extra }), false); }
    // Cash on the ground.
    let mut farm = base.clone();
    tower(&mut farm, "BananaFarm", [2, 0, 0]);
    under_way(&mut farm);
    let p = farm.towers.iter().find(|t| farm.tower_defs[t.def].0 == "BananaFarm").unwrap().pos;
    try_it(&farm, "collect", (Box::new(move |g| { g.collect_cash(p); true }), Action::Collect { at: p }), true);
    try_it(&base, "start round", (Box::new(|g| { g.start_round(); true }), Action::StartRound), true);
    let cast = 16 - refused.iter().filter(|x| x.starts_with("Corvus [20, 0, 0] spell")).count();
    assert!(cast > 8, "Corvus cast only {cast} spells");
    report(faults, n, &refused);
}

/// Every Power and Insta Monkey, and each of a Power tower's own buttons and abilities.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_power_does_the_same_together() {
    let powers: serde_json::Value = serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/powers.json")).unwrap()).unwrap();
    let mut base = base();
    base.powers_rule = rrbtd6_coop::POWERS_INSTAS;
    tower(&mut base, "BananaFarm", [2, 0, 0]);
    under_way(&mut base);
    let (mut faults, mut refused, mut n, mut done) = (Vec::new(), Vec::new(), 0, Default::default());
    for (id, p) in powers.as_object().unwrap() {
        let b = p["behaviors"].clone();
        let mut spots: Vec<[f32; 2]> = (0..12).map(|k| base.track.pos(150.0 + 20.0 * k as f32)).collect();
        spots.extend(grid());
        // (As the press: queued, done at the next step.)
        let use_at = { let (id, b) = (id.clone(), b.clone()); move |g: &mut Game, p| g.power_allowed(&id) && g.power_usable(&id, &b) && g.queue_power(&id, &b, p) };
        let Some(spot) = spots.into_iter().find(|&p| use_at(&mut base.clone(), p)) else { refused.push(id.clone()); continue };
        let usable = use_at.clone();
        let (took, f) = press(&base, id, &move |g| usable(g, spot), &Action::Power { id: id.clone(), at: spot }, true, &[(id, b)], None);
        assert!(took);
        faults.extend(f);
        n += 1;
        let mut g = base.clone();
        let before: Vec<u64> = g.towers.iter().map(|t| t.id).collect();
        use_at(&mut g, spot);
        for _ in 0..90 { g.step(); }
        for t in &mut g.towers { t.ability_cd.values_mut().for_each(|c| *c = 0.0); }
        abilities(&g, &mut done, &mut faults, &mut refused);
        for t in 0..g.towers.len() {
            let tid = g.towers[t].id;
            if before.contains(&tid) || g.towers[t].sub.is_some() { continue; }
            let mut buttons: Vec<(String, (Alone, Action))> = Vec::new();
            for path in 0..3u8 { buttons.push((format!("{id} path {path}"), (Box::new(move |g| { let t = at(g, tid); g.upgrade(t, path as usize) }), Action::Upgrade { tower: tid, path }))); }
            buttons.push((format!("{id} recharge"), change(tid, Change::Recharge, |g, t| g.recharge(t))));
            buttons.push((format!("{id} by hand"), change(tid, Change::TechManual(true), |g, t| g.tech_set_manual(t, true))));
            let farm = g.towers.iter().find(|t| g.tower_defs[t.def].0 == "BananaFarm").unwrap().id;
            buttons.push((format!("{id} to a farm"), change(tid, Change::RegrowLink { farm }, move |g, t| { let f = at(g, farm); g.regrow_link(t, f) })));
            buttons.push((format!("{id} sale"), (Box::new(move |g| { let t = at(g, tid); g.sell_ui(t); !g.towers.iter().any(|t| t.id == tid) }), Action::Sell { tower: tid })));
            for (what, (alone, action)) in buttons {
                let (took, f) = press(&g, &what, &*alone, &action, false, &[], None);
                if !took { refused.push(what); }
                faults.extend(f);
                n += 1;
            }
        }
    }
    let dart = kind(&base, "DartMonkey");
    let spot = grid().find(|&p| base.can_place_insta(dart, [0, 2, 4], p)).unwrap();
    faults.extend(press(&base, "insta", &move |g| g.place_insta(dart, [0, 2, 4], spot), &Action::Insta { kind: "DartMonkey".into(), tiers: [0, 2, 4], at: spot }, true, &[], None).1);
    eprintln!("abilities: {done:?}");
    report(faults, n, &refused);
}


/// The Pro powers' upgrades: what only they have (a link to a farm, by hand, Recharge, the Hovercraft's gunner and its drop, a Tech
/// Bot's Unlink once something is linked).
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_pro_powers_upgrade_does_the_same_together() {
    let mut base = base();
    let farm = tower(&mut base, "BananaFarm", [2, 0, 0]);
    under_way(&mut base);
    let (mut faults, mut refused, mut n, mut took_any) = (Vec::new(), Vec::new(), 0, std::collections::BTreeSet::new());
    for name in ["BananaFarmerPro", "SuperMonkeyBeacon", "MonkeyBoostPro", "TechBotPrime", "PortableLakePro", "TechBot", "EnergisingTotem"] {
        let def = base.power_tower_defs[name];
        for path in 0..3usize {
            let mut g = base.clone();
            let Some(p) = grid().find(|&p| g.clone().use_power(name, &serde_json::json!([]), p)) else { refused.push(name.into()); break };
            g.use_power(name, &serde_json::json!([]), p);
            let id = g.towers.iter().rfind(|t| t.def == def).unwrap().id;
            while { let t = at(&g, id); g.upgrade(t, path) } {}
            for _ in 0..30 { g.step(); }
            let t = at(&g, id);
            g.sync_abilities(t);
            g.towers[t].ability_cd.values_mut().for_each(|c| *c = 0.0);
            let what = format!("{name} {:?}", g.towers[t].tiers);
            let mut done = Default::default();
            abilities(&g, &mut done, &mut faults, &mut refused);
            took_any.extend(done);
            // Each of its abilities used: what shows only then.
            for k in 0..g.tier(t).unwrap().abilities.len() {
                let a = g.tier(t).unwrap().abilities[k].clone();
                if !g.shows_ability(t, &a) { continue; }
                let Some((alone, _)) = ability_press(&g, t, k, false) else { continue };
                let mut used = g.clone();
                if !alone(&mut used) { continue; }
                // (The Hovercraft fetches its tower first.)
                for _ in 0..40 {
                    for _ in 0..15 { used.step(); }
                    if used.towers.iter().any(|t| t.id == id && t.hover_carry.is_some()) { break; }
                }
                let mut done = Default::default();
                let u = at(&used, id);
                used.towers[u].ability_cd.values_mut().for_each(|c| *c = 0.0);
                abilities(&used, &mut done, &mut faults, &mut refused);
                took_any.extend(done);
            }
            // Recharge: a use and a round are gone.
            let mut worn = g.clone();
            for c in worn.towers[t].ability_cd.values_mut() { *c = 900.0; }
            for r in &mut worn.totem_rounds { r.1 = r.1.saturating_sub(1); }
            let buttons: [(&str, (Alone, Action)); 3] = [
                ("recharge", change(id, Change::Recharge, |g, t| g.recharge(t))),
                ("by hand", change(id, Change::TechManual(true), |g, t| g.tech_set_manual(t, true))),
                ("to a farm", change(id, Change::RegrowLink { farm }, move |g, t| { let f = at(g, farm); g.regrow_link(t, f) })),
            ];
            for (b, (alone, action)) in buttons {
                let (took, f) = press(&worn, &format!("{what} {b}"), &*alone, &action, false, &[], None);
                if took { took_any.insert((name.into(), b.into())); } else { refused.push(format!("{what} {b}")); }
                faults.extend(f);
                n += 1;
            }
        }
    }
    eprintln!("taken: {took_any:?}");
    for b in ["recharge", "by hand", "to a farm", "Unlink", "HovercraftDoorGunner", "HovercraftDeploy"] { assert!(took_any.iter().any(|x| x.1 == b), "never taken: {b}"); }
    report(faults, n, &refused);
}

/// Every item of Geraldo's shop, where the click would be taken, and a click where it isn't; the towers they make.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_shop_item_does_the_same_together() {
    let mut g = base();
    tower(&mut g, "Geraldo", [20, 0, 0]);
    under_way(&mut g);
    let (mut faults, mut refused, mut n, mut done) = (Vec::new(), Vec::new(), 0, Default::default());
    for i in 0..g.geraldo_items().len() {
        let name = g.geraldo_items()[i].name.clone();
        let target = g.item_needs_target(i);
        let mut spots: Vec<[f32; 2]> = g.towers.iter().map(|t| t.pos).chain((0..40).map(|k| g.track.pos(10.0 * k as f32))).chain(grid()).collect();
        if !target { spots = vec![NONE]; }
        let good = spots.iter().copied().find(|&p| g.clone().use_item(i, p));
        let bad = spots.iter().copied().find(|&p| !g.clone().use_item(i, p));
        if good.is_none() { refused.push(name.clone()); }
        for p in [good, bad].into_iter().flatten() {
            let (_, f) = press(&g, &format!("{name} at {p:?}"), &move |g| g.use_item(i, p), &Action::Item { index: i as u16, at: target.then_some(p) }, false, &[], Some("Geraldo"));
            faults.extend(f);
            n += 1;
        }
        let Some(p) = good else { continue };
        let mut after = g.clone();
        let had: Vec<u64> = after.towers.iter().map(|t| t.id).collect();
        after.use_item(i, p);
        for _ in 0..30 { after.step(); }
        abilities(&after, &mut done, &mut faults, &mut refused);
        for t in (0..after.towers.len()).filter(|&t| !had.contains(&after.towers[t].id) && after.towers[t].sub.as_ref().is_some_and(|s| s.spec.selectable)) {
            let id = after.towers[t].id;
            for m in after.target_modes(t) {
                faults.extend(press(&after, &format!("{name}'s tower {m:?}"), &move |g| { let t = at(g, id); g.set_target(t, m); true }, &Action::Target { tower: id, mode: code(m) }, false, &[], None).1);
            }
            faults.extend(press(&after, &format!("{name}'s tower sold"), &move |g| { let t = at(g, id); g.sell_ui(t); !g.towers.iter().any(|t| t.id == id) }, &Action::Sell { tower: id }, false, &[], None).1);
            n += 1;
        }
    }
    report(faults, n, &refused);
}

/// Every map's removables, clicks and gizmos: anyone may, from their own cash.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_map_button_does_the_same_together() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("game/game.json")).unwrap()).unwrap();
    let mut maps: Vec<_> = std::fs::read_dir(root.join("maps")).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("map.json").exists()).collect();
    maps.sort();
    let (mut faults, mut refused, mut n) = (Vec::new(), Vec::new(), 0);
    for map in maps {
        let name = map.file_name().unwrap().to_string_lossy().into_owned();
        let mut d: crate::data::GameData = serde::Deserialize::deserialize(&data).unwrap();
        let Ok(m) = serde_json::from_slice(&std::fs::read(map.join("map.json")).unwrap()) else { refused.push(name); continue };
        d.map = m;
        let mut g = Game::new(d);
        g.coop_stock_cash = None;
        (g.cash, g.lives) = (1e9, 1e9);
        let (r, c, z) = (g.logic.def.removeables.len(), g.logic.def.clicks.len(), g.gizmo_count());
        if r + c + z == 0 { continue; }
        for _ in 0..3 { g.step(); }
        let mut buttons: Vec<(String, Alone, Action)> = Vec::new();
        for i in 0..r.min(4) { buttons.push((format!("{name} removable {i}"), Box::new(move |g| g.sell_removeable(i)), Action::Removeable { index: i as u16 })); }
        for i in 0..c { buttons.push((format!("{name} click {i}"), Box::new(move |g| g.map_click_index(i)), Action::MapClick { index: i as u16 })); }
        for i in 0..z { buttons.push((format!("{name} gizmo {i}"), Box::new(move |g| { g.queued_gizmos.push((i, None)); true }), Action::Gizmo { index: i as u16 })); }
        for (what, alone, action) in buttons {
            let (took, f) = press(&g, &what, &*alone, &action, true, &[], None);
            if !took { refused.push(what); }
            faults.extend(f);
            n += 1;
        }
    }
    assert!(n > 40, "{n}");
    report(faults, n, &refused);
}

/// The bar's button goes to whichever of the presser's own towers can use it, never a teammate's; Adora takes none of theirs.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn an_ability_is_used_by_the_pressers_own_towers() {
    let mut g = field();
    let ids: Vec<u64> = (0..4).map(|_| tower(&mut g, "BoomerangMonkey", [0, 4, 0])).collect();
    under_way(&mut g);
    let mut r = Replica::new(vec![0, 1]).unwrap();
    for (k, id) in ids.iter().enumerate() { r.owners.insert(*id, (k > 0) as u8); }
    r.prepare(&mut g).unwrap();
    let name = g.tier(at(&g, ids[1])).unwrap().abilities[0].name.clone();
    // The guest's first is stunned as the press arrives: their second does it.
    let Some(press) = r.ability(&g, 1, &name) else { panic!("no button") };
    assert!(matches!(&press, Action::Ability { tower, any: true, .. } if *tower == ids[1]));
    let t = at(&g, ids[1]);
    g.towers[t].ability_cd.insert(name.clone(), 500.0);
    let input = |slot, sequence, action| Input { slot, sequence, action };
    assert_eq!(r.apply(&mut g, &Frame { number: 1, actions: vec![input(1, 1, press.clone()), input(1, 2, press.clone()), input(1, 3, press)] }).unwrap(), vec![true, true, false]);
    let cool = |g: &Game, id| g.towers[at(g, id)].ability_cd[&name] > 1000.0 || id == ids[1];
    assert!(!cool(&g, ids[0]) && cool(&g, ids[2]) && cool(&g, ids[3]), "the host's is left alone");

    let mut g = field();
    let adora = tower(&mut g, "Adora", [20, 0, 0]);
    let (own, other) = (tower(&mut g, "DartMonkey", [0; 3]), tower(&mut g, "DartMonkey", [0; 3]));
    under_way(&mut g);
    let mut r = Replica::new(vec![0, 1]).unwrap();
    for (id, s) in [(adora, 1), (own, 1), (other, 0)] { r.owners.insert(id, s); }
    r.prepare(&mut g).unwrap();
    let t = at(&g, adora);
    let index = g.tier(t).unwrap().abilities.iter().position(|a| a.blood_sac.is_some()).unwrap() as u16;
    let name = g.tier(t).unwrap().abilities[index as usize].name.clone();
    g.coop_view = Some(1);
    assert!(g.ability_target_valid(&name, at(&g, own)) && !g.ability_target_valid(&name, at(&g, other)));
    let sac = |sequence, target| input(1, sequence, Action::Ability { tower: adora, index, any: true, at: None, target: Some(target) });
    assert_eq!(r.apply(&mut g, &Frame { number: 1, actions: vec![sac(1, other), sac(2, own)] }).unwrap(), vec![false, true]);
    assert!(g.towers.iter().any(|t| t.id == other) && !g.towers.iter().any(|t| t.id == own));
}
