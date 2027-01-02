//! Emergency Unlock (Monkey Knowledge) as 58's switch: P-UNLOCKTOGGLE.
use super::*;
use serde_json::{json, Value};

const NAME: &str = "Emergency Unlock";

/// Two Dartling Gunners, the ability on their 0-0-0 as the knowledge gives it.
fn game() -> Game {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    j["tower_tiers"]["DartlingGunner"]["tiers"]["000"]["abilities"] =
        json!([{"name": NAME, "cooldown": 3.0, "per_round": -1, "emergency_unlock": [1.5, 900.0]}]);
    j["tower_tiers"]["DartlingGunner"]["tiers"]["000"]["sounds"]["more"]["EmergencyUnlock.activateSound"] = json!("ActivatedEmergencyUnlock");
    let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
    d.mode = String::new();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.sandbox = true;
    let def = g.tower_defs.iter().position(|d| d.0 == "DartlingGunner").unwrap();
    for x in (-140..140).step_by(15) {
        for y in (-100..100).step_by(15) {
            if g.towers.len() < 2 {
                g.place(def, [x as f32, y as f32]);
            }
        }
    }
    assert_eq!(g.towers.len(), 2);
    g
}

fn lock(g: &mut Game, t: usize, p: [f32; 2]) {
    g.set_target(t, TargetMode::Point);
    g.towers[t].point = Some(p);
}
fn shown(g: &Game) -> bool {
    g.ability_menu().iter().any(|a| a.name == NAME)
}
fn use_it(g: &mut Game) -> bool {
    g.towers.iter_mut().for_each(|t| t.ability_cd.clear());
    g.player_ability(NAME)
}

#[test]
fn it_is_there_only_with_a_locked_dartling_or_while_on() {
    let mut g = game();
    assert!(!shown(&g) && !use_it(&mut g));
    lock(&mut g, 0, [30.0, 40.0]);
    assert!(shown(&g) && !g.unlock_following(0));
    assert!(use_it(&mut g));
    assert!(shown(&g) && g.unlock_following(1));
}

#[test]
fn off_locks_them_again_on_their_points() {
    let mut g = game();
    lock(&mut g, 0, [30.0, 40.0]);
    assert!(use_it(&mut g));
    assert_eq!((g.towers[0].target, g.towers[1].target), (TargetMode::Pointer, g.towers[1].target));
    assert!(g.towers[0].timed_muts.iter().any(|m| m.0 == "EmergencyUnlock") && g.towers[1].timed_muts.is_empty());
    g.towers[0].point = Some([1.0, 2.0]);
    let other = g.towers[1].target;
    assert!(use_it(&mut g));
    assert_eq!((g.towers[0].target, g.towers[0].point), (TargetMode::Point, Some([30.0, 40.0])));
    assert_eq!(g.towers[1].target, other);
    // (Its mutator runs out by itself; the switch is off and ready for the next use.)
    assert!(g.towers[0].timed_muts.iter().any(|m| m.0 == "EmergencyUnlock"));
    assert!(g.towers.iter().all(|t| t.unlocked_from.is_none()) && !g.unlock_following(0));
}

#[test]
fn one_locked_again_by_hand_stays_where_it_is() {
    let mut g = game();
    lock(&mut g, 0, [30.0, 40.0]);
    lock(&mut g, 1, [-30.0, 40.0]);
    assert!(use_it(&mut g));
    lock(&mut g, 0, [5.0, 6.0]);
    // (Tower 1 still follows the cursor: the next use is off, and leaves tower 0 alone.)
    assert!(use_it(&mut g));
    assert_eq!((g.towers[0].target, g.towers[0].point), (TargetMode::Point, Some([5.0, 6.0])));
    assert_eq!((g.towers[1].target, g.towers[1].point), (TargetMode::Point, Some([-30.0, 40.0])));
}

/// P-SHAREDCD: one cooldown for all of them, a new one's and the next after the last included.
#[test]
fn its_cooldown_is_shared() {
    let mut g = game();
    lock(&mut g, 0, [30.0, 40.0]);
    g.towers.iter_mut().for_each(|t| { t.ability_cd.insert(NAME.to_string(), 0.0); });
    assert!(g.player_ability(NAME));
    let left = g.towers[0].ability_cd[NAME];
    assert!(left > 0.0 && g.towers[1].ability_cd[NAME] == left);
    let group = g.ability_menu().into_iter().find(|a| a.name == NAME).unwrap();
    assert!(group.ready == 0 && group.no_count);
    assert!(!g.player_ability(NAME));
    g.towers[1].ability_cd.clear();
    g.sync_abilities(1);
    assert_eq!(g.towers[1].ability_cd[NAME], left);
    g.sell(1);
    assert!(g.shared_cd_left.is_empty());
    g.sell(0);
    assert_eq!(g.shared_cd_left.get(NAME), Some(&left));
}

/// EmergencyUnlock.Activate (VERIFIED-DECOMP 58.2 @0x181162710): heard as it goes on, silent as it goes off.
#[test]
fn it_is_heard_going_on_only() {
    let mut g = game();
    let sound = "ActivatedEmergencyUnlock";
    lock(&mut g, 0, [30.0, 40.0]);
    for on in [true, false] {
        g.sfx.clear();
        assert!(use_it(&mut g));
        assert_eq!(g.sfx.iter().filter(|s| s.name == sound).count(), on as usize, "on: {on}");
    }
}
