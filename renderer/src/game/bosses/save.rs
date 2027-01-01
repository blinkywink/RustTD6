//! P-BOSSSAVE: a boss game in a map save, as the game keeps it (VERIFIED-DECOMP 58.2;
//! docs/dev/research/saved-games.md "Boss games"): BossBloonManager.Get/SetSaveMetaData
//! (@0x18128a170 / @0x18128ade0: the tier, bossTimes, and the boss among the saved bloons linked
//! again) and each boss behaviour's own Get/SetSaveMetaData. What the game doesn't write is lost on
//! load here too: queued spawns (SpawnBloonsAction.spawnTimes), flights, the entrance and the death
//! animation, status mutators, a TimeTrigger's pauses, a Lych's queued tombstones and exit time.

use super::*;
use crate::saved_games::{meta_float, meta_point};
use serde::{Deserialize, Serialize};

/// The boss game's own state in a save. Bloons are named by their place in `Save::bloons`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BossSave {
    /// bossTimes, in frames.
    pub times: [u32; 5],
    /// RustTD6's own: the tiers beaten this game (`BossGame::defeated`).
    #[serde(default)]
    pub defeated: u8,
    /// penaltyTime, in frames.
    #[serde(default)]
    pub penalty: u32,
    /// currentBoss.
    #[serde(default)]
    pub boss: Option<BossState>,
    /// The tombstones' and MiniLychs' behaviours.
    #[serde(default)]
    pub tombs: Vec<TombSave>,
    /// Bloon.TowerSetImmunity of the other bloons.
    #[serde(default)]
    pub immune: Vec<(usize, u32)>,
    /// `BossGame::next`, by bloon name.
    #[serde(default)]
    pub next: Option<String>,
}

/// One boss's behaviours. Behaviour indices are into its tier's list in game/bosses.json (the game
/// keys them by model name or actionId).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BossState {
    pub bloon: usize,
    /// HealthPercentTrigger (and LychBossSuperScript's): lowestHealth, currentSkull.
    pub triggers: Vec<(i32, usize)>,
    /// TimeTrigger.lastActivatedAt.
    pub timers: Vec<(usize, i64)>,
    /// WaitForSecondsAction.startingTime while isTimerOn.
    pub waits: Vec<(usize, i64)>,
    /// SetSpeedPercentAction.isSpeedChanged.
    pub speed: Vec<usize>,
    /// DashForwardsAction.endPos while isDashing.
    pub dash: Option<(usize, f32)>,
    /// SetInvulnerableAction.isInvulnerable (written only above 0 health).
    pub invulnerable: bool,
    /// ReflectProjectilesInRadiusAction: the seconds left.
    pub reflect: Vec<(usize, f32)>,
    /// Bloon.armour: the model, amount, original.
    pub armour: Vec<(usize, i32, i32)>,
    /// Bloon.TowerSetImmunity.
    pub immunity: u32,
    /// PhayzeBehavior: the model's isCamo, isInCamoImmunityPhase.
    pub phayze: Option<(bool, bool)>,
    /// RedirectBloonSpawnAction.lastSpawningPosition: the path, the segment's distance, its point.
    pub redirect: Option<(u8, f32, [f32; 2])>,
    /// The id of `redirect`'s path (P-SAVEPATHID).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_path: Option<i64>,
    /// CreatePropsOnBloonAction.rockDataList: when made, the middle (y up).
    pub rocks: Vec<(u64, [f32; 2])>,
    /// FireballAction.fireBalls: position, target tower.
    pub fireballs: Vec<([f32; 2], u64)>,
    pub heat: Option<HeatSave>,
    pub lych: Option<LychSave>,
    pub diamond: Option<super::super::diamondback::DiamondSave>,
}

/// OverheatTrigger: heatLevel, heatEffectActive, heatInCooldown, lastAddedHeatAt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HeatSave {
    pub level: f32,
    pub active: bool,
    pub cooldown: bool,
    pub last: i64,
}

/// LychBossSuperScript: each ability's duration and enabled flag, etherealActive, enterEtherealAt,
/// etherealMaxArmour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LychSave {
    pub drain: (i32, bool),
    pub regrow: (i32, bool),
    pub tombstone: (i32, bool),
    pub ethereal: bool,
    pub enter_at: i64,
    pub max_armour: i32,
}

/// TombstoneSpawner (spawnInterval, enabled, tombstoneTier), DestroySelfAction.destroyAt, TimeTrigger.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TombSave {
    pub bloon: usize,
    pub interval: i32,
    pub enabled: bool,
    pub tier: i32,
    pub destroy_at: i64,
    pub timers: Vec<(usize, i64)>,
}

impl Game {
    /// `ids`: the saved bloons' ids, in `Save::bloons`' order.
    pub(crate) fn boss_save(&self, ids: &[u64]) -> Option<BossSave> {
        let bg = self.boss_game.as_ref()?;
        let place = |id: u64| ids.iter().position(|&x| x == id);
        let boss = bg.current.and_then(|(id, _)| Some((place(id)?, bloon_idx(&self.bloons, &self.bidx, id)?))).map(|(bloon, j)| {
            let b = &self.bloons[j];
            let rc = self.round_clock;
            let l = &bg.lych;
            BossState {
                bloon,
                triggers: bg.triggers.iter().map(|t| t.saved()).collect(),
                timers: bg.timers.iter().map(|t| (t.0, t.1)).collect(),
                waits: bg.waits.clone(),
                speed: bg.speed_on.clone(),
                dash: bg.dash.map(|d| (d.0, meta_float(d.1))),
                // (The Lych's own InvulnerableMutator comes back with etherealActive.)
                invulnerable: bg.invulnerable && b.hp >= 1 && !l.ethereal,
                reflect: bg.reflect.iter().map(|r| (r.0, meta_float((r.1 - rc) as f32 / 60.0))).collect(),
                armour: bg.armour.iter().filter(|a| a.hp > 0 && !bg.diamond.on).map(|a| (a.model, a.hp, a.max)).collect(),
                immunity: bg.immunity.1,
                phayze: bg.phayze.on.then(|| (b.camo(&self.defs[b.kind]), bg.phayze.immune)),
                redirect: bg.redirect_next.as_ref().map_or(bg.redirect, |n| n.0).filter(|r| r.0 == b.id).map(|r| (r.1, r.2, meta_point(r.3))),
                redirect_path: bg.redirect_next.as_ref().map_or(bg.redirect, |x| x.0).filter(|r| r.0 == b.id).and_then(|r| self.save_path_id(r.1)),
                rocks: bg.rocks.iter().map(|r| (r.0, meta_point(r.2))).collect(),
                fireballs: bg.fireballs.iter().map(|f| (meta_point(f.0), f.1)).collect(),
                heat: bg.heat.on.then(|| HeatSave { level: meta_float(bg.heat.level), active: bg.heat.active, cooldown: bg.heat.cooldown, last: bg.heat.last }),
                diamond: self.diamond_save(),
                lych: l.on.then(|| LychSave {
                    drain: (l.drain.0, l.drain.2),
                    regrow: (l.regrow.0, l.regrow.2),
                    tombstone: (l.tomb.0, l.tomb.2),
                    ethereal: l.ethereal,
                    enter_at: l.enter_at,
                    max_armour: l.max_armour,
                }),
            }
        });
        let tombs = bg
            .tombs
            .iter()
            .filter_map(|t| Some(TombSave { bloon: place(t.id)?, interval: t.interval, enabled: t.enabled, tier: t.tier, destroy_at: t.destroy_at, timers: t.timers.clone() }))
            .collect();
        let mut immune: Vec<(usize, u32)> = bg.set_immune.iter().filter_map(|(&id, &v)| Some((place(id)?, v))).collect();
        immune.sort_unstable();
        let next = bg.next.and_then(|k| self.bloon_name(k).map(str::to_owned));
        Some(BossSave { times: bg.times, defeated: bg.defeated, penalty: bg.penalty, boss, tombs, immune, next })
    }

    /// `ids`: the bloons just made from the save, in its order. The clocks and towers are back already
    /// (MapSaveLoader.LoadMapSaveData @0x1807b46a0: the times first, the bloons after the towers,
    /// Simulation.SetSaveMetaData last). Err: the save names a bloon or a boss this game hasn't.
    pub(crate) fn boss_restore(&mut self, s: &BossSave, ids: &[u64]) -> Result<(), String> {
        self.wave_boss_install();
        let next = s.next.as_ref().and_then(|n| self.by_name.get(n).copied());
        let Some(bg) = self.boss_game.as_mut() else { return Ok(()) };
        bg.next = next;
        bg.times = s.times;
        bg.defeated = s.defeated;
        bg.penalty = s.penalty;
        let id_of = |n: usize| ids.get(n).copied().ok_or_else(|| "a boss bloon is missing".to_string());
        for &(n, v) in &s.immune {
            let id = id_of(n)?;
            bg.set_immune.insert(id, v);
        }
        if let Some(b) = &s.boss {
            self.boss_restore_current(b, id_of(b.bloon)?)?;
        }
        // (After the boss: a tombstone's numbers come from its Lych's model.)
        for t in &s.tombs {
            let id = id_of(t.bloon)?;
            let Some(kind) = bloon_idx(&self.bloons, &self.bidx, id).map(|j| self.bloons[j].kind) else { continue };
            let Some(name) = self.bloon_name(kind).map(str::to_owned) else { continue };
            self.boss_tomb_attach(id, &name, kind);
            let Some(tb) = self.boss_game.as_mut().and_then(|b| b.tombs.iter_mut().find(|x| x.id == id)) else { continue };
            (tb.interval, tb.enabled, tb.tier, tb.destroy_at) = (t.interval, t.enabled, t.tier, t.destroy_at);
            for x in &mut tb.timers {
                if let Some(y) = t.timers.iter().find(|y| y.0 == x.0) {
                    x.1 = y.1;
                }
            }
        }
        Ok(())
    }

    /// A save from before P-BOSSSAVE: its bloons only. BossBloonManager.SetSaveMetaData finds the boss
    /// among them; its skulls are the ones its health has passed.
    pub(crate) fn boss_relink(&mut self) {
        if self.boss_event().is_none() {
            return;
        }
        let Some(bg) = self.boss_game.as_ref() else { return };
        let Some((id, hp)) = self.bloons.iter().find(|b| self.bloon_name(b.kind).is_some_and(|n| bg.tiers.contains_key(n))).map(|b| (b.id, b.hp)) else { return };
        if self.boss_restore_current(&BossState::default(), id).is_err() {
            return;
        }
        let Some(bg) = self.boss_game.as_mut() else { return };
        let max = bg.tier.as_ref().map_or(hp, |t| t.health);
        for t in &mut bg.triggers {
            let _ = t.damage(max, max - hp);
        }
    }

    /// Puts a saved boss's state back on bloon `id`.
    fn boss_restore_current(&mut self, s: &BossState, id: u64) -> Result<(), String> {
        let redirect = s.redirect.map(|(path, d, pt)| (self.load_path(s.redirect_path, path), d, pt));
        let missing = || "a boss bloon is missing".to_string();
        let j = bloon_idx(&self.bloons, &self.bidx, id).ok_or_else(missing)?;
        let kind = self.bloons[j].kind;
        let name = self.bloon_name(kind).map(str::to_owned).ok_or_else(missing)?;
        if let (Some(b), Some(bar)) = (self.boss_game.as_mut().filter(|b| b.wave), self.defs[kind].bar.clone()) {
            (b.family, b.elite) = (bar.family, bar.elite);
        }
        if !self.boss_game.as_ref().is_some_and(|b| b.tiers.contains_key(&name)) {
            return Err(format!("{name} is no boss of this game"));
        }
        self.boss_displays(kind, &name);
        self.boss_begin(id, &name);
        let rc = self.round_clock;
        if self.boss_event().is_some() {
            self.bloons[j].spawn_round = u32::MAX;
        }
        let bg = self.boss_game.as_mut().ok_or_else(missing)?;
        // (SpawnDeathAnim saves nothing: no entrance again. Recording _save/save_boss_bloonarius
        // moves on from its saved 267.19 in the first frame.)
        bg.current = Some((id, rc - 1_000_000));
        let tier = bg.tier.clone().ok_or_else(missing)?;
        // (An index this data hasn't, a damaged save: left out.)
        let at = |k: usize, t: &str| tier.behaviors.get(k).filter(|m| m["type"] == t);
        for (t, &v) in bg.triggers.iter_mut().zip(&s.triggers) {
            t.load(v);
        }
        for t in &mut bg.timers {
            if let Some(v) = s.timers.iter().find(|v| v.0 == t.0) {
                t.1 = v.1;
            }
        }
        bg.waits = s.waits.iter().copied().filter(|w| at(w.0, "WaitForSecondsActionModel").is_some()).collect();
        bg.invulnerable = s.invulnerable;
        for &(k, left) in &s.reflect {
            let Some(m) = at(k, "ReflectProjectilesInRadiusActionModel") else { continue };
            let f = |key: &str| m[key].as_f64().unwrap_or(0.0) as f32;
            let (inner, outer) = (f("innerRadius"), f("outerRadius"));
            bg.reflect.push((k, rc - (left * -60.0) as i64, inner * inner, outer * outer, f("reflectionDamper"), m["onlyIfImmune"] == true));
        }
        for &(k, hp, max) in &s.armour {
            let Some(m) = tier.behaviors.get(k) else { continue };
            let tags = m["tags"].as_array().map(|v| v.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default();
            let props = if m["type"] == "GenerateArmourActionModel" { m["properties"].as_u64().unwrap_or(0) as u32 } else { 0 };
            bg.armour.push(ArmourLayer { model: k, tags, hp, max, props });
        }
        let armoured = bg.armour.iter().any(|a| a.hp > 0);
        // Bloon.ApplyTowerSetImmunity, then ApplyTowerSetImmunity.OnLoadedFromSave (@0x181364620).
        let index = match s.immunity { 2 => 1, 4 => 2, 8 => 3, _ => 0 };
        bg.immunity = (index, s.immunity);
        // SpawnBloonsUntilArmourBreaksAction.OnLoadedFromSave (@0x1813776a0): spawning again at
        // once behind armour, but in the first phase.
        if armoured && s.immunity != 1 {
            for (k, m) in tier.behaviors.iter().enumerate() {
                if m["type"] == "SpawnBloonsUntilArmourBreaksActionModel" {
                    bg.rock_spawn.push((k, true, 0));
                }
            }
        }
        // PhayzeBehavior: initialCamoSet and wasCamo = the camo saved.
        if let Some((camo, immune)) = s.phayze.filter(|_| bg.phayze.on) {
            bg.phayze.initial = camo;
            bg.phayze.immune = immune;
        }
        bg.redirect = redirect.map(|(path, d, pt)| (id, path, d, pt));
        bg.fireballs = s.fireballs.clone();
        if let Some(h) = s.heat.as_ref().filter(|_| bg.heat.on) {
            (bg.heat.level, bg.heat.active, bg.heat.cooldown, bg.heat.last) = (h.level, h.active, h.cooldown, h.last);
        }
        if let Some(l) = s.lych.as_ref().filter(|_| bg.lych.on) {
            let x = &mut bg.lych;
            (x.drain.0, x.drain.2) = l.drain;
            (x.regrow.0, x.regrow.2) = l.regrow;
            (x.tomb.0, x.tomb.2) = l.tombstone;
            (x.ethereal, x.enter_at, x.max_armour) = (l.ethereal, l.enter_at, l.max_armour);
            bg.invulnerable |= l.ethereal;
        }
        let overheated = bg.heat.active;
        // DiamondbackBehavior.LateSetSaveMetaData: its segments, on the core's path. (A save without it
        // gets the whole snake.)
        let path = self.bloons[j].path;
        let start = self.track_ends.get(path as usize).and_then(|e| e.0).unwrap_or(0.0);
        self.diamond_start(id, path, start, s.diamond.as_ref());
        let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) else { return Err(missing()) };
        // GenerateArmourAction.LateSetSaveMetaData (@0x18136f060): the slowMutator again.
        if armoured {
            for m in tier.behaviors.iter().filter(|m| m["type"] == "GenerateArmourActionModel") {
                self.boss_armour_slow(j, m["speedMultiplier"].as_f64().unwrap_or(1.0) as f32);
            }
        }
        for &k in &s.speed {
            if let Some(m) = at(k, "SetSpeedPercentActionModel") {
                self.boss_action(j, k, m);
            }
        }
        if let Some((k, end)) = s.dash {
            if let Some(m) = at(k, "DashForwardsActionModel") {
                self.boss_dash_speed(j, m["speedMultiplier"].as_f64().unwrap_or(1.0) as f32);
                if let Some(bg) = self.boss_game.as_mut() {
                    bg.dash = Some((k, end));
                }
            }
        }
        if s.phayze.is_some_and(|p| p.1) {
            self.phayze_restore_camo(j);
        }
        // CreatePropsOnBloonAction: each circle put on the map again, with its age.
        if let Some(m) = tier.behaviors.iter().find(|m| m["type"] == "CreatePropsOnBloonActionModel") {
            for &(made, c) in &s.rocks {
                self.boss_rock_circle(m, c, made);
            }
        }
        // OverheatTrigger: ApplyStunMutatorToTowers again.
        if overheated {
            for t in 0..self.towers.len() {
                self.boss_tower_created(t);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
