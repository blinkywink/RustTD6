//! Load-time content edits for large battles: `squad` (a shop tower that is a group of the game's own
//! towers, game/squads.rs), `crowd` (every bloon of a round becomes many that pay the same together)
//! and `shop_only`. Authors: mods/README.md, "Squads, crowds and big worlds". Example:
//! tools/mod_examples/army-war.
//!
//! A squad's price is worked out here from the game data the player has: what each member costs with
//! its upgrades, added up and divided by `share`. A mod carries no price of the game's.
use super::rules::Num;
use crate::game::squads::{Entry, Squad};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The `squad` edit.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SquadSpec {
    pub id: String,
    /// The tower it borrows its shop entry and card art from.
    pub base: String,
    /// Shop category: 1 primary, 2 military, 4 magic, 8 support (left out: the base's).
    #[serde(default)]
    pub set: Option<u32>,
    /// The ground it takes when placed; its members stand within `radius` less 4.
    pub radius: f32,
    /// A squad costs what its members cost, divided by this (`share` and `price` may be settings).
    pub share: Num,
    /// Per cent of that.
    #[serde(default = "full")]
    pub price: Num,
    /// Per cent on top of `share` and `price` for the members' fourth and fifth tiers, which one strong member of a
    /// large squad would otherwise have for next to nothing.
    #[serde(default = "full")]
    pub top: Num,
    pub roster: Vec<Entry>,
    /// Each member is drawn from the roster at random (`Squad::dip`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dip: bool,
    /// Every member that attacks sees at least this far: those in the middle see past their comrades.
    #[serde(default, skip_serializing_if = "none")]
    pub sight: f32,
    /// What this squad pays of its price, per cent (left out: 100): for one whose members do less for their money.
    #[serde(default, skip_serializing_if = "none")]
    pub weight: f32,
    /// Three paths of upgrade names, up to five each (their shown names and descriptions are `text`).
    pub upgrades: [Vec<String>; 3],
    /// The crosspath rule (left out: the game's 2 / 1 / 2). A fourth number: only one path goes above that tier
    /// ([3, 2, 2, 4]: 5-4-2).
    #[serde(default)]
    pub crosspath: Option<Vec<u8>>,
}

fn none(v: &f32) -> bool { *v == 0.0 }
fn full() -> Num { Num::Value(100.0) }
/// A number of an edit is inside `range`, or a setting (its own limits, and `apply`, keep it there).
fn within(n: &Num, range: std::ops::RangeInclusive<f64>) -> bool {
    match n { Num::Value(v) => range.contains(v), Num::Setting(_) => true }
}
/// The number once settings are filled in.
fn number(n: &Num, what: &str, range: std::ops::RangeInclusive<f64>) -> Result<f64, String> {
    n.value().and_then(|v| if range.contains(&v) { Ok(v) } else { Err(format!("{what} is {} to {} (found {v})", range.start(), range.end())) })
}

impl SquadSpec {
    pub fn validate(&self) -> Result<(), String> {
        use super::content::identifier;
        if !identifier(&self.id) || !identifier(&self.base) || self.set.is_some_and(|s| !matches!(s, 1 | 2 | 4 | 8)) {
            return Err("A squad needs an id, a base tower and category 1, 2, 4 or 8".into());
        }
        if !(0.0..=200.0).contains(&self.sight) { return Err("A squad's sight is 0 to 200".into()); }
        if !(self.weight == 0.0 || (10.0..=400.0).contains(&self.weight)) { return Err("A squad's weight is 10 to 400 per cent".into()); }
        if !(6.0..=80.0).contains(&self.radius) || !within(&self.share, 1.0..=1000.0) || !within(&self.price, 1.0..=1000.0) || !within(&self.top, 1.0..=5000.0) {
            return Err("A squad's radius is 6 to 80, its share 1 to 1000, its price 1 to 1000 and its top 1 to 5000 per cent".into());
        }
        if self.roster.is_empty() || self.roster.len() > 48 {
            return Err("A squad has 1 to 48 roster entries".into());
        }
        for e in &self.roster {
            if !identifier(&e.tower) || e.count_by > 2 || e.tiers_by > 2 || e.count.iter().any(|&n| n > 200)
                || e.tiers.iter().any(|t| t.len() != 3 || !t.bytes().all(|b| (b'0'..=b'5').contains(&b))) || !(0.1..=10.0).contains(&e.reach)
            {
                return Err(format!("Roster entry {}: count and tiers are six values each (counts to 200, tiers like \"302\"), count_by and tiers_by a path 0 to 2, reach 0.1 to 10", e.tower));
            }
        }
        if (0..6).any(|a| (0..6).any(|b| (0..6).any(|c| self.roster.iter().map(|e| e.at([a, b, c]).0).sum::<usize>() > 200))) {
            return Err("A squad has at most 200 members".into());
        }
        if self.upgrades.iter().any(|p| p.len() > 5 || p.iter().any(|n| n.trim().is_empty() || n.len() > 96 || n.chars().any(char::is_control))) {
            return Err("A squad has up to five named upgrades a path".into());
        }
        if self.crosspath.as_ref().is_some_and(|c| !(3..=4).contains(&c.len()) || !(1..=3).contains(&c[0]) || c[1] > 3 || c[2..].iter().any(|t| *t > 5)) {
            return Err("A squad's crosspath is [paths 1 to 3, high 0 to 3, above 0 to 5, one path above 0 to 5]".into());
        }
        Ok(())
    }

    pub fn apply(&self, game: &mut Value) -> Result<(), String> {
        if !game["towers"][&self.id].is_null() { return Err(format!("Tower {} already exists", self.id)); }
        let base = game["towers"].get(&self.base).ok_or_else(|| format!("Unknown base tower {}", self.base))?.clone();
        let base_states = game["tower_tiers"].get(&self.base).ok_or("Base tower has no tiers")?.clone();
        let mut shop = game["shop"].as_array().and_then(|l| l.iter().find(|s| s["id"] == self.base)).ok_or("Base tower is not in the shop")?.clone();
        let rule = self.crosspath.as_ref().map_or(crate::data::Crosspath::GAME, |c| crate::data::Crosspath { paths: c[0], high: c[1], above: c[2] });
        let alone = self.crosspath.as_ref().and_then(|c| c.get(3)).copied().unwrap_or(5);
        let set = self.set.map(Value::from).or_else(|| base_states["tiers"]["000"].get("set").cloned()).unwrap_or(json!(1));
        let share = number(&self.share, "share", 1.0..=1000.0)? * 100.0 / number(&self.price, "price", 1.0..=1000.0)?
            * if self.weight > 0.0 { 100.0 / f64::from(self.weight) } else { 1.0 };
        let top = number(&self.top, "top", 1.0..=5000.0)? / 100.0;
        // Every state the rule and the named upgrades allow, with what its members cost.
        let mut states: std::collections::BTreeMap<[u8; 3], f64> = Default::default();
        for n in 0..216u8 {
            let t = [n / 36, n / 6 % 6, n % 6];
            if !rule.allows(t) || t.iter().filter(|x| **x > alone).count() > 1 || (0..3).any(|p| t[p] as usize > self.upgrades[p].len()) { continue; }
            let mut sum = 0.0;
            for e in &self.roster {
                let (count, tiers) = e.at(t);
                if count > 0 { sum += count as f64 * worth(game, &e.tower, tiers, top)?; }
            }
            states.insert(t, sum / share);
        }
        let mut tiers = serde_json::Map::new();
        let mut costs = serde_json::Map::new();
        let mut start = self.radius;
        for (t, price) in &states {
            let key = format!("{}{}{}", t[0], t[1], t[2]);
            let next = |p: usize| {
                let mut n = *t;
                n[p] += 1;
                states.get(&n).map(|c| (c - price).max(5.0))
            };
            costs.insert(key.clone(), json!([next(0), next(1), next(2)]));
            // The squad's card shows the portrait of its highest member (the first of equals).
            let best = self.roster.iter().map(|e| (e, e.at(*t))).filter(|(_, (n, _))| *n > 0)
                .min_by_key(|(_, (_, look))| std::cmp::Reverse(look.bytes().map(|b| b - b'0').max()));
            let portrait = best.and_then(|(e, (_, look))| game["tower_tiers"][&e.tower]["tiers"][look].get("portrait").cloned()).unwrap_or(json!(""));
            // Its circle reaches as far as most of its members do from the squad's edge.
            let most = self.roster.iter().map(|e| e.at(*t)).zip(&self.roster).max_by_key(|((n, _), _)| *n);
            let reach = most.and_then(|((_, look), e)| Some(game["tower_tiers"][&e.tower]["tiers"][look]["range"].as_f64()? as f32 * e.reach)).unwrap_or(0.0).max(self.sight);
            let reach = self.radius + if reach < 400.0 { reach } else { 0.0 };
            if *t == [0; 3] { start = reach; }
            tiers.insert(key, json!({"range": reach, "set": set, "attacks": [], "portrait": portrait}));
        }
        let upgrades: Vec<Value> = self.upgrades.iter().enumerate().flat_map(|(p, names)| names.iter().enumerate().map(move |(k, name)| {
            // (Shown until a squad stands: its own price is the state's, `Squad::costs`.)
            json!({"name": name, "path": p, "tier": k, "cost": 0})
        })).collect();
        let price = (states[&[0; 3]] / 5.0).round() * 5.0;
        let mut tower = base.clone();
        for (k, v) in [("cost", json!(price)), ("range", json!(start)), ("radius", json!(self.radius)), ("global", json!(false)), ("foot", Value::Null), ("place_fx", Value::Null)] {
            tower[k] = v;
        }
        let model = tower["model"].as_str().unwrap_or(&self.base).to_owned();
        tower["model"] = json!(model);
        for (k, v) in [("id", json!(self.id)), ("cost", json!(price)), ("icon", tower["icon"].clone()), ("modded", json!(true)), ("hero", json!(false)), ("set", set)] {
            shop[k] = v;
        }
        let mut roster = self.roster.clone();
        for e in &mut roster { e.room = game["towers"][&e.tower]["radius"].as_f64().unwrap_or(6.0) as f32; }
        let squad = Squad { roster, radius: self.radius, dip: self.dip, sight: self.sight, costs: serde_json::from_value(Value::Object(costs)).map_err(|e| e.to_string())? };
        game["towers"][&self.id] = tower;
        game["tower_tiers"][&self.id] = json!({"tiers": tiers, "upgrades": upgrades, "crosspath": {"paths": rule.paths, "high": rule.high, "above": rule.above}, "squad": squad});
        game["shop"].as_array_mut().ok_or("Missing shop")?.push(shop);
        Ok(())
    }
}

/// What a tower at `tiers` costs in this game's data: its price and every upgrade on the way, the fourth
/// and fifth of a path times `top`.
fn worth(game: &Value, tower: &str, tiers: &str, top: f64) -> Result<f64, String> {
    let def = game["towers"].get(tower).ok_or_else(|| format!("Unknown squad member {tower}"))?;
    let tt = &game["tower_tiers"][tower];
    if tt["tiers"].get(tiers).is_none() { return Err(format!("{tower} has no tier state {tiers}")); }
    let mut sum = def["cost"].as_f64().ok_or_else(|| format!("{tower} has no price"))?;
    for (path, b) in tiers.bytes().enumerate() {
        for tier in 0..(b - b'0') as u64 {
            sum += if tier > 2 { top } else { 1.0 } * tt["upgrades"].as_array().into_iter().flatten().find(|u| u["path"] == path as u64 && u["tier"] == tier)
                .and_then(|u| u["cost"].as_f64()).ok_or_else(|| format!("{tower} has no upgrade {}-{}", path + 1, tier + 1))?;
        }
    }
    Ok(sum)
}

/// The `shop_only` edit: the shop holds the hero and these towers, in this order. The hero's price and
/// what its levels cost can be shared out as a squad's are (`Squad`'s `share` and `price`).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ShopOnly {
    pub towers: Vec<String>,
    #[serde(default = "yes")]
    pub heroes: bool,
    #[serde(default = "one")]
    pub hero_share: Num,
    #[serde(default = "full")]
    pub hero_price: Num,
    /// The game's own towers stay too, below the named ones, at this per cent of their prices (left out: they go).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub singles: Option<Num>,
}
fn one() -> Num { Num::Value(1.0) }
fn yes() -> bool { true }

impl ShopOnly {
    pub fn validate(&self) -> Result<(), String> {
        if self.towers.is_empty() || self.towers.len() > 64 || !self.towers.iter().all(|t| super::content::identifier(t)) {
            return Err("shop_only names 1 to 64 towers".into());
        }
        if self.singles.as_ref().is_some_and(|n| !within(n, 1.0..=1000.0)) { return Err("shop_only's singles is 1 to 1000 per cent".into()); }
        if !within(&self.hero_share, 1.0..=1000.0) || !within(&self.hero_price, 1.0..=1000.0) {
            return Err("shop_only's hero_share and hero_price are 1 to 1000".into());
        }
        Ok(())
    }
    pub fn apply(&self, game: &mut Value) -> Result<(), String> {
        let shop = game["shop"].as_array().ok_or("Missing shop")?;
        let mut kept: Vec<Value> = if self.heroes { shop.iter().filter(|s| s["hero"] == true).cloned().collect() } else { Vec::new() };
        for id in &self.towers {
            kept.push(shop.iter().find(|s| s["id"] == *id).ok_or_else(|| format!("{id} is not in the shop"))?.clone());
        }
        let by = number(&self.hero_price, "hero_price", 1.0..=1000.0)? / 100.0 / number(&self.hero_share, "hero_share", 1.0..=1000.0)?;
        if by != 1.0 {
            for hero in kept.iter_mut().filter(|s| s["hero"] == true) {
                let id = hero["id"].as_str().ok_or("A hero has no id")?.to_owned();
                let cost = hero["cost"].as_f64().ok_or_else(|| format!("{id} has no price"))?;
                let cost = json!(((cost * by / 5.0).round() * 5.0).max(5.0));
                if let Some(t) = game["towers"].get_mut(&id) { t["cost"] = cost.clone(); }
                hero["cost"] = cost;
                if let Some(h) = game["tower_tiers"].get_mut(&id).and_then(|t| t.get_mut("hero")).filter(|h| h.is_object()) {
                    h["cost_per_xp"] = json!(h["cost_per_xp"].as_f64().unwrap_or(1.0) * by);
                }
            }
        }
        if let Some(n) = &self.singles {
            let by = number(n, "singles", 1.0..=1000.0)? / 100.0;
            let named: Vec<Value> = shop_rest(game["shop"].as_array().ok_or("Missing shop")?, &self.towers);
            for mut s in named {
                let id = s["id"].as_str().unwrap_or("").to_owned();
                if by != 1.0 {
                    let price = |v: &Value| json!(((v.as_f64().unwrap_or(0.0) * by / 5.0).round() * 5.0).max(5.0));
                    s["cost"] = price(&s["cost"]);
                    if let Some(t) = game["towers"].get_mut(&id) { t["cost"] = price(&t["cost"]); }
                    for u in game["tower_tiers"].get_mut(&id).and_then(|t| t["upgrades"].as_array_mut()).into_iter().flatten() { u["cost"] = price(&u["cost"]); }
                }
                kept.push(s);
            }
        }
        game["shop"] = Value::Array(kept);
        Ok(())
    }
}

/// The shop's towers that aren't heroes, the named ones or a mod's.
fn shop_rest(shop: &[Value], named: &[String]) -> Vec<Value> {
    shop.iter().filter(|s| s["hero"] != true && s["modded"] != true && !named.iter().any(|n| s["id"] == **n)).cloned().collect()
}

/// The `crowd` edit: each bloon a round sends becomes `count`. They pay what the one paid between
/// them, and lives grow as much, so a leak of the whole crowd costs the same share.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Crowd {
    pub count: Num,
    /// What each MOAB-class bloon a round sends becomes, if not `count`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moab_count: Option<Num>,
    /// Seconds between one bloon and the next at the least, over all lanes (MOAB-class: `moab_gap`): a
    /// group too short for its crowd is made longer.
    #[serde(default)]
    pub gap: f64,
    #[serde(default)]
    pub moab_gap: f64,
    /// Bosses are drawn this many times as large (0.5 to 4): among many monkeys they are still the biggest thing.
    #[serde(default = "same", skip_serializing_if = "is_same")]
    pub boss_size: f64,
    /// Every bloon this many times as fast (0.25 to 5): a larger map is a longer way.
    #[serde(default = "same", skip_serializing_if = "is_same")]
    pub speed: f64,
    /// Per cent of the health of every bloon with more than one (Ceramics and MOAB-class; a boss has its own).
    #[serde(default = "full", skip_serializing_if = "hundred")]
    pub health: Num,
    /// Per cent of all the money: what a match starts with, pops and rounds.
    #[serde(default = "full", skip_serializing_if = "hundred")]
    pub cash: Num,
    /// The next round comes as soon as the last one is all out, after a pause of up to three seconds (longer before a
    /// boss or a tenth round).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub endless: bool,
    /// Per cent of the bloons (10 to 500): that many more or fewer come, paying the same together.
    #[serde(default = "full", skip_serializing_if = "hundred")]
    pub amount: Num,
    /// With `endless`, the longer pause before a boss or a tenth round: 0 none, 1 as usual, 2 twice as long.
    #[serde(default = "one_time", skip_serializing_if = "once")]
    pub calm: Num,
    /// Rounds come as pushes of an army (left out: as the game sends them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push: Option<Push>,
}

fn hundred(n: &Num) -> bool { matches!(n, Num::Value(v) if *v == 100.0) }
fn same() -> f64 { 1.0 }
fn one_time() -> Num { Num::Value(1.0) }
fn once(n: &Num) -> bool { matches!(n, Num::Value(v) if *v == 1.0) }
fn is_same(v: &f64) -> bool { *v == 1.0 }

/// A round as an army's pushes: each crowd comes in platoons with a pause between them, the strongest bloon the
/// game knows some rounds later at the head of the first ones, and a boss at the head of some rounds.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Push {
    /// A crowd is split into up to this many platoons (1 to 8) of `size` bloons or more.
    pub platoons: u32,
    pub size: u32,
    /// Leaders come from round `from` on, from up to `ahead` rounds later.
    pub from: usize,
    pub ahead: usize,
    #[serde(default)]
    pub bosses: Vec<BossPush>,
    /// Per cent of every boss's health (10 to 1000).
    #[serde(default = "full", skip_serializing_if = "hundred")]
    pub health: Num,
}

/// Boss `bloon` leads round `round` (from 1): its health times `health`, as fast as `speed` times a MOAB. One that
/// gets through takes every life.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BossPush {
    pub round: usize,
    pub bloon: String,
    pub health: f64,
    pub speed: f64,
    /// 0 (or a setting at 0): this boss stays away, and one of those that are on takes its round.
    #[serde(default = "one_time", skip_serializing_if = "once")]
    pub on: Num,
}

/// A boss bloon's family and tier: "Lych1" is ("Lych", 1).
fn family(id: &str) -> (&str, u32) {
    let name = id.trim_end_matches(|c: char| c.is_ascii_digit());
    (name, id[name.len()..].parse().unwrap_or(1))
}

impl Push {
    fn validate(&self) -> Result<(), String> {
        if !(1..=8).contains(&self.platoons) || self.size == 0 || self.ahead > 60 || self.bosses.len() > 30
            || self.bosses.iter().any(|b| b.round == 0 || b.bloon.is_empty() || !(0.01..=100.0).contains(&b.health) || !(0.01..=5.0).contains(&b.speed)) {
            return Err("A push is 1 to 8 platoons, leaders from up to 60 rounds ahead, bosses with health 0.01 to 100 and speed 0.01 to 5".into());
        }
        if !within(&self.health, 10.0..=1000.0) { return Err("A push's boss health is 10 to 1000 per cent".into()); }
        Ok(())
    }

    /// The bosses that come: each round's own where its switch is on. A round whose boss is off gets one of the families
    /// that are on, in turn, with the health the round's own boss would have had. With none on, no boss comes.
    /// Returns (round, bloon, health, speed): `health` as the bloon's whole health.
    fn lineup(&self, bloons: &serde_json::Map<String, Value>) -> Result<Vec<(usize, String, f64, f64)>, String> {
        let health = |id: &str| bloons.get(id).filter(|m| m.get("isBoss").is_some_and(|v| v == true)).and_then(|m| m["maxHealth"].as_f64());
        let percent = number(&self.health, "boss health", 10.0..=1000.0)? / 100.0;
        let mut on = Vec::new();
        let mut families: Vec<&str> = Vec::new();
        for b in &self.bosses {
            let here = b.on.value()? != 0.0;
            on.push(here);
            if here && !families.contains(&family(&b.bloon).0) { families.push(family(&b.bloon).0); }
        }
        let mut claimed: std::collections::BTreeSet<String> = self.bosses.iter().zip(&on).filter(|(_, on)| **on).map(|(b, _)| b.bloon.clone()).collect();
        let mut out = Vec::new();
        for (slot, (b, &here)) in self.bosses.iter().zip(&on).enumerate() {
            let whole = health(&b.bloon).ok_or(format!("{} is no boss", b.bloon))? * b.health * percent;
            let id = if here {
                b.bloon.clone()
            } else {
                if families.is_empty() { continue; }
                let (name, tier) = (families[slot % families.len()], family(&b.bloon).1);
                // (A tier of that family nobody else comes as, if it has one left: each kind has one health.)
                let free = (0..5).map(|k| format!("{name}{}", (tier + k + 4) % 5 + 1)).find(|id| !claimed.contains(id) && health(id).is_some());
                let id = free.unwrap_or_else(|| format!("{name}{tier}"));
                if health(&id).is_none() { continue; }
                claimed.insert(id.clone());
                id
            };
            out.push((b.round, id, whole, b.speed));
        }
        Ok(out)
    }

    /// `rounds` as they are after the crowd, `was` as the game has them.
    fn march(&self, rounds: &mut [Value], was: &[Value], bloons: &serde_json::Map<String, Value>, bosses: &[(usize, String, f64, f64)], gap: f64) {
        let flag = |id: &str, f: &str| bloons.get(id).and_then(|b| b.get(f)).is_some_and(|v| v == true);
        let num = |id: &str, f: &str| bloons.get(id).and_then(|b| b.get(f)).and_then(Value::as_f64).unwrap_or(0.0);
        let strength = |id: &str| (flag(id, "isMoab"), num(id, "maxHealth"), num(id, "danger"));
        let better = |a: &str, b: &str| strength(a).partial_cmp(&strength(b)) == Some(std::cmp::Ordering::Greater);
        for (r, round) in rounds.iter_mut().enumerate() {
            let Some(groups) = round.as_array_mut() else { continue };
            let mut out = Vec::new();
            let mut heads: Vec<f64> = Vec::new();
            for g in std::mem::take(groups) {
                let (count, start, long) = (g["count"].as_u64().unwrap_or(0), g["start"].as_f64().unwrap_or(0.0), g["duration"].as_f64().unwrap_or(0.0));
                let k = (count / u64::from(self.size)).clamp(1, u64::from(self.platoons));
                if g["bloon"].as_str().is_some_and(|b| flag(b, "isMoab")) || count == 0 || k < 2 {
                    heads.push(start);
                    out.push(g);
                    continue;
                }
                for j in 0..k {
                    let n = count / k + u64::from(j < count % k);
                    let at = start + long * j as f64 / k as f64;
                    let mut p = g.clone();
                    p["count"] = json!(n);
                    p["start"] = json!(at);
                    p["duration"] = json!((long / k as f64 * 0.5).max(gap * n.saturating_sub(1) as f64));
                    heads.push(at);
                    out.push(p);
                }
            }
            let first = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
            if r + 1 >= self.from && self.ahead > 0 && !heads.is_empty() {
                let known = was[..(r + 1 + self.ahead).min(was.len())].iter().filter_map(Value::as_array).flatten().filter_map(|g| g["bloon"].as_str())
                    .filter(|b| !flag(b, "isBoss") && !flag(b, "isCamo"));
                if let Some(lead) = known.reduce(|a, b| if better(b, a) { b } else { a }) {
                    heads.sort_by(f64::total_cmp);
                    // (Not all at once: at least two seconds from one leader to the next, three at most.)
                    let mut last = f64::NEG_INFINITY;
                    let mut n = 0;
                    for &at in &heads {
                        if at - last < 2.0 || n == 3 { continue; }
                        out.push(json!({"bloon": lead, "count": 1, "start": at, "duration": 0.0}));
                        (last, n) = (at, n + 1);
                    }
                }
            }
            for (_, bloon, _, _) in bosses.iter().filter(|b| b.0 == r + 1) {
                out.push(json!({"bloon": bloon, "count": 1, "start": if heads.is_empty() { 0.0 } else { first(&heads) }, "duration": 0.0}));
            }
            *groups = out;
        }
    }
}

impl Crowd {
    pub fn validate(&self) -> Result<(), String> {
        if !within(&self.count, 1.0..=50.0) || ![self.gap, self.moab_gap].iter().all(|g| (0.0..=5.0).contains(g)) {
            return Err("A crowd is 1 to 50 bloons for one, with gaps of 0 to 5 seconds".into());
        }
        if !within(&self.amount, 10.0..=500.0) || !within(&self.calm, 0.0..=2.0) { return Err("A crowd's amount is 10 to 500 per cent and its calm 0 to 2".into()); }
        if !within(&self.health, 10.0..=5000.0) || !within(&self.cash, 10.0..=5000.0) { return Err("A crowd's health and cash are 10 to 5000 per cent".into()); }
        if !(0.25..=5.0).contains(&self.speed) { return Err("A crowd's speed is 0.25 to 5".into()); }
        if !(0.5..=4.0).contains(&self.boss_size) { return Err("A crowd's boss size is 0.5 to 4".into()); }
        self.push.as_ref().map_or(Ok(()), Push::validate)
    }

    pub fn apply(&self, game: &mut Value) -> Result<(), String> {
        let k = number(&self.count, "count", 1.0..=50.0)?.round();
        let many = k as u64;
        let few = match &self.moab_count { Some(n) => number(n, "moab_count", 1.0..=50.0)?.round().min(k), None => k };
        let amount = number(&self.amount, "amount", 10.0..=500.0)? / 100.0;
        let calm = number(&self.calm, "calm", 0.0..=2.0)?;
        let flag = |b: &Value, f: &str| b.get(f).is_some_and(|v| v == true);
        let kinds: std::collections::HashMap<String, (bool, bool)> = game["bloons"].as_object().ok_or("No bloons found")?.iter()
            .map(|(id, b)| (id.clone(), (flag(b, "isBoss"), flag(b, "isMoab")))).collect();
        let more = |g: &mut Value| -> Result<(), String> {
            let &(boss, moab) = kinds.get(g["bloon"].as_str().unwrap_or("")).unwrap_or(&(false, false));
            if boss { return Ok(()); }
            let was = g["count"].as_u64().ok_or("A round group has no count")?;
            let count = was * if moab { few as u64 } else { many };
            let count = if amount == 1.0 { count } else { ((count as f64 * amount).round() as u64).max(was.min(1)) };
            let gap = if moab { self.moab_gap } else { self.gap };
            let long = g["duration"].as_f64().unwrap_or(0.0).max(gap * count.saturating_sub(1) as f64);
            g["count"] = json!(count.min(100_000));
            g["duration"] = json!(long);
            if let Some(o) = g.as_object_mut() { o.remove("start_frames"); o.remove("end_frames"); }
            Ok(())
        };
        if self.boss_size != 1.0 {
            for b in game["bloons"].as_object_mut().into_iter().flat_map(|o| o.values_mut()).filter(|b| flag(b, "isBoss")) { b["drawn"] = json!(self.boss_size); }
        }
        let was = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let before = was(&game["rounds"]);
        let sets: std::collections::HashMap<String, Vec<Value>> = game["round_sets"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), was(v))).collect();
        for g in game["rounds"].as_array_mut().into_iter().flatten().filter_map(Value::as_array_mut).flatten() { more(g)?; }
        for g in game.get_mut("round_sets").and_then(Value::as_object_mut).into_iter().flat_map(|o| o.values_mut()).filter_map(Value::as_array_mut).flatten().filter_map(Value::as_array_mut).flatten() { more(g)?; }
        for g in game.get_mut("freeplay").and_then(Value::as_array_mut).into_iter().flatten() { more(g)?; }
        // Who leads which round (none of its health changed yet).
        let bosses = match &self.push { Some(p) => p.lineup(game["bloons"].as_object().ok_or("No bloons found")?)?, None => Vec::new() };
        if let Some(push) = &self.push {
            let mut bloons = game["bloons"].as_object().cloned().unwrap_or_default();
            if let Some(rounds) = game["rounds"].as_array_mut() { push.march(rounds, &before, &bloons, &bosses, self.gap); }
            for (id, rounds) in game.get_mut("round_sets").and_then(Value::as_object_mut).into_iter().flatten() {
                if let Some(rounds) = rounds.as_array_mut() { push.march(rounds, &sets[id], &bloons, &bosses, self.gap); }
            }
            let quick = bloons.get("Moab").and_then(|b| b["speed"].as_f64()).unwrap_or(25.0);
            let mut done = std::collections::HashSet::new();
            for (_, bloon, health, speed) in bosses.iter().filter(|b| done.insert(&b.1)) {
                let m = bloons.get_mut(bloon).filter(|m| m.get("isBoss").is_some_and(|v| v == true)).ok_or(format!("{bloon} is no boss"))?;
                m["maxHealth"] = json!(health.round().clamp(1.0, 2e9) as i64);
                m["speed"] = json!(quick * speed);
                m["leakDamage"] = json!(1_000_000.0);
            }
            game["bloons"] = Value::Object(bloons);
        }
        if self.endless {
            // (Another pause for every round, the same in every match: 0 to 3 seconds, and a calm before a storm: seven more
            // where a boss leads, four more before every tenth round.)
            let big = |r: usize| bosses.iter().any(|b| b.0 == r + 1);
            let wait = |r: usize| (if big(r) { 7.0 } else if (r + 1) % 10 == 0 { 4.0 } else { 0.0 }) * calm + ((r as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 48) as f64 / 65536.0 * 3.0;
            let shift = |rounds: &mut Value| for (r, round) in rounds.as_array_mut().into_iter().flatten().enumerate() {
                for g in round.as_array_mut().into_iter().flatten() { g["start"] = json!(g["start"].as_f64().unwrap_or(0.0) + wait(r)); }
            };
            shift(&mut game["rounds"]);
            for v in game.get_mut("round_sets").and_then(Value::as_object_mut).into_iter().flat_map(|o| o.values_mut()) { shift(v); }
            game["endless"] = json!(true);
        }
        let times = |v: &mut Value, by: f64| if let Some(x) = v.as_f64() { *v = json!(x * by); };
        let (health, cash) = (number(&self.health, "health", 10.0..=5000.0)? / 100.0, number(&self.cash, "cash", 10.0..=5000.0)? / 100.0);
        if health != 1.0 {
            for b in game["bloons"].as_object_mut().into_iter().flat_map(|o| o.values_mut()) {
                if b["maxHealth"].as_f64().is_some_and(|h| h > 1.0) && !flag(b, "isBoss") { b["normalHealth"] = b["maxHealth"].clone(); b["maxHealth"] = json!((b["maxHealth"].as_f64().unwrap_or(1.0) * health).round().clamp(1.0, 2e9) as i64); }
            }
        }
        times(&mut game["start"]["cash"], cash);
        times(&mut game["start"]["lives"], k);
        // (More or fewer bloons pay the same together.)
        let paid = k * amount;
        for m in game.get_mut("modes").and_then(Value::as_object_mut).into_iter().flat_map(|o| o.values_mut()) {
            // (One life stays one life: a mode where any leak loses.)
            if m["lives"].as_f64().is_some_and(|l| l > 1.0) { times(&mut m["lives"], k); }
            if self.speed != 1.0 { m["speed_mult"] = json!(m.get("speed_mult").and_then(Value::as_f64).unwrap_or(1.0) * self.speed); }
            // Every income is a `count`th, the round's bonus alone as it was.
            let was = m.get("cash_mult").and_then(Value::as_f64).unwrap_or(1.0);
            m["cash_mult"] = json!(was / paid * cash);
            times(&mut m["cash"], cash);
            for b in m.get_mut("bonus").and_then(Value::as_array_mut).into_iter().flatten() { times(b, paid); }
        }
        Ok(())
    }
}
