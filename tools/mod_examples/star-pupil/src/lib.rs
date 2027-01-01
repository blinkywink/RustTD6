//! Star Pupil: at the end of a round, each player's tower with the most pops in that round gets its cheapest
//! next upgrade for free; a hero gets xp instead.
//!
//! - `helpers::next_upgrade` tells what an upgrade costs now, or nothing when it can't be bought (the last
//!   tier, the crosspath rule).
//! - `cmd::upgrade_tower` buys it as the player would, from their cash: the mod gives them the price first.
//! - `entity::data` keeps each tower's pops at the start of the round on the tower itself, so the note goes
//!   away with a sold tower and there is no list to tidy up.
#![no_std]
use rtd6_mod::entity::{self, Query, Ref};
use rtd6_mod::{cmd, fields, helpers, players};

fields! {
    ID = "tower.id", POPS = "tower.pops", PLAYER = "tower.player", LEVELS = "tower.hero.max_level",
}
/// The fewest pops in a round that earn anything.
const LEAST: f64 = 10.0;
/// What a hero gets for each pop.
const XP_PER_POP: f64 = 2.0;

/// The tower's pops when the round began (0 for one placed since).
fn before(tower: Ref) -> f64 {
    let mut b = [0u8; 8];
    if entity::data(tower, &mut b) == Some(8) { f64::from_le_bytes(b) } else { 0.0 }
}
fn towers(out: &mut [Ref; 256]) -> &[Ref] {
    let n = Query::towers().run(out).unwrap_or(0);
    &out[..n.min(256)]
}

#[unsafe(no_mangle)]
pub extern "C" fn on_round_start() {
    let mut all = [0 as Ref; 256];
    for &tower in towers(&mut all) {
        if let Some(pops) = entity::get(tower, POPS()) {
            entity::set_data(tower, &pops.to_le_bytes());
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn on_round_end() {
    let mut all = [0 as Ref; 256];
    let all = towers(&mut all);
    let in_match = players::mask();
    for player in (0..8).filter(|p| in_match & (1 << p) != 0) {
        // The most pops this round; of two alike the first, which every player's game finds alike.
        let mut best: Option<(Ref, f64)> = None;
        for &tower in all {
            if entity::get(tower, PLAYER()) != Some(player as f64) { continue; }
            let pops = entity::get(tower, POPS()).unwrap_or(0.0) - before(tower);
            if pops >= LEAST && best.is_none_or(|(_, most)| pops > most) { best = Some((tower, pops)); }
        }
        if let Some((tower, pops)) = best { reward(tower, pops, player); }
    }
}

fn reward(tower: Ref, pops: f64, player: u8) {
    let Some(id) = entity::get(tower, ID()) else { return };
    if entity::get(tower, LEVELS()).unwrap_or(0.0) > 0.0 {
        let _ = cmd::hero_xp(id as u64, pops * XP_PER_POP).send();
        return;
    }
    let mut cheapest: Option<(u8, f64)> = None;
    for path in 0..3u8 {
        if let Some(cost) = helpers::next_upgrade(id, path as u32)
            && cheapest.is_none_or(|(_, least)| cost < least) { cheapest = Some((path, cost)); }
    }
    if let Some((path, cost)) = cheapest {
        let _ = cmd::cash(cost).player(player).send();
        let _ = cmd::upgrade_tower(id as u64, path).player(player).send();
    }
}
