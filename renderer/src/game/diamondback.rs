//! The Diamondback boss (BTD6 58): DiamondbackBehavior on its core bloon, and the head, middle and
//! tail segments it moves along the track. docs/dev/research/diamondback.md has the decompile notes
//! (all addresses here are 58.2's); no recording has checked any of it yet.
//!
//! The core (Diamondback1-5 / DiamondbackElite1-5) is the boss: it holds the health and the skulls,
//! shows nothing and is always invulnerable. The segments are bloons with 999999999 health; each
//! frame DiamondbackBehavior takes what they lost off the core and fills them up again.
//! Switch RRBTD6_NO_DIAMONDBACK: the core alone, as any other boss.

use super::*;

/// SpawnBloonsAction ids in `BossGame::spawn_times`: a segment's are (its place in `segs` + 1) << 16
/// | the model's index in its behaviours; below that the boss's own.
const SEG_SHIFT: usize = 16;

/// One segment: its bloon, and its behaviours' state.
#[derive(Clone, Debug, rrbtd6_snap::Snap)]
pub struct Segment {
    pub id: u64,
    /// Its BloonModel id (game/boss_minions.json).
    pub model: String,
    /// SpawnDeathAnim.endDeathAnimTime (sim_elapsed; 0: not dying).
    pub death_end: u64,
    /// Its bloon is gone.
    pub gone: bool,
    /// DamageTakenTrigger: the actionId its model names, amountOverride (0: no trigger), the damage
    /// counted so far and forDamageMax (-1: none).
    pub trigger: String,
    pub amount: i32,
    pub counted: i32,
    pub max_count: i32,
    /// The triggers its display got and when (sim_elapsed), as `BossGame::cues`; display only.
    pub cues: Vec<(u64, String)>,
    /// AnimDamageState's State (its health overrides are the core's: UpdateHealth); display only.
    pub state: i32,
}

/// DiamondbackBehavior.GetSaveMetaData (VERIFIED-DECOMP @0x1813251e0): the middle segments left,
/// tailShieldBrokenAt, invulnerableUntil and the tail's armour. The segments themselves aren't saved
/// (BloonModel.isSaved false): LateSetSaveMetaData (@0x1813256a0) makes them again.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, rrbtd6_snap::Snap)]
pub struct DiamondSave {
    pub middles: usize,
    pub broken_at: i64,
    pub until: i64,
    pub armour: i32,
}

/// DiamondbackBehavior's state.
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct DiamondState {
    /// The current boss has a DiamondbackBehaviorModel.
    pub on: bool,
    /// The SpawnDeathAnimModel's spawnAnimLength in frames (7 s; the other bosses' is 3 s).
    pub entrance: i64,
    /// Every segment made, in creation (process) order: the head, the middles, the tail.
    pub segs: Vec<Segment>,
    /// allSegments (+0x78), as places in `segs`: the head, the middles newest first, the tail.
    pub all: Vec<usize>,
    /// middleSegments (+0x88), oldest first.
    pub middles: Vec<usize>,
    /// tailShieldBrokenAt (+0xb0; -1: not broken) and invulnerableUntil (+0xc0), sim_elapsed.
    pub broken_at: i64,
    pub until: i64,
    /// damageModifier (+0xb4).
    pub damage_mult: f32,
    /// SetInvulnerable's last value: the InvulnerableMutator is on the segments.
    pub invulnerable: bool,
    /// DiamondbackBehaviorModel's numbers.
    pub spacing: f32,
    pub head_spacing: f32,
    pub tail_spacing: f32,
    pub regen_frames: i64,
    pub skull_frames: i64,
    pub broken_mult: f32,
    /// The tail's GenerateShieldAction.amountOverride.
    pub shield: i32,
    /// lastTailShieldDamageState (+0xc8); display only.
    pub fort: String,
    /// CapReceivedDamageModel.cap by bloon kind (the diamond bloons'); kept after the boss.
    pub caps: Vec<(usize, f32)>,
    /// Segments destroyed at this frame's start (id, object): they wait for the next flush (P-BOSSDEADFLUSH).
    pub gone_now: Vec<(u64, u32)>,
}

impl Segment {
    /// DisplayNode.SetAnimTrigger (an empty name: nothing).
    fn cue(&mut self, now: u64, name: &str) {
        if !name.is_empty() {
            self.cues.retain(|c| c.0 + 1200 > now);
            self.cues.push((now, name.to_string()));
        }
    }
}

impl DiamondState {
    fn seg(&self, id: u64) -> Option<usize> {
        self.segs.iter().position(|s| s.id == id && !s.gone)
    }
}

impl Game {
    fn diamond(&self) -> Option<&DiamondState> {
        self.boss_game.as_ref().map(|b| &b.diamond).filter(|d| d.on)
    }

    /// Whether bloon `id` is one of the Diamondback's segments (a dying one too).
    pub(crate) fn diamond_segment(&self, id: u64) -> bool {
        self.diamond().is_some_and(|d| d.seg(id).is_some())
    }

    /// The boss's entrance in frames: SpawnDeathAnim.OnSpawn (VERIFIED-DECOMP @0x181362f30)
    /// (int)(spawnAnimLength x 60); 3 s for all but the Diamondback's 7.
    pub(super) fn boss_entrance(&self) -> i64 {
        self.diamond().map_or(180, |d| d.entrance)
    }

    /// The current boss takes no damage of its own (the core's model isInvulnerable) or `id` is a
    /// segment that takes none: entering, dying, or under SetInvulnerable (@0x181326080).
    pub(super) fn diamond_invulnerable(&self, id: u64, ahead: i64) -> bool {
        let Some(d) = self.diamond() else { return false };
        let Some((core, at)) = self.boss_game.as_ref().and_then(|b| b.current) else { return false };
        if id == core {
            return true;
        }
        d.seg(id).is_some_and(|s| d.invulnerable || d.segs[s].death_end > 0 || self.round_clock - at + ahead <= d.entrance + 1)
    }

    /// CapReceivedDamage.GetModifiedDamage (VERIFIED-DISASM @0x181320100): with no damageTypes and
    /// maxHits 0 (remainingHits -1, Initialise @0x181320220) every hit above `cap` is `cap`.
    /// RRBTD6_NO_DIAMONDCAP.
    pub(super) fn diamond_cap(&self, i: usize, dmg: i32) -> i32 {
        let Some(b) = self.boss_game.as_ref().filter(|b| !b.diamond.caps.is_empty()) else { return dmg };
        if env_flag!("RRBTD6_NO_DIAMONDCAP") {
            return dmg;
        }
        let k = self.bloons[i].kind;
        // VERIFIED-DECOMP P-CAPINSIGHT: Bloon.GetModifiedBloonDamage (58.2 @0x1812f1a10) asks the bloon's behaviours in turn and stops at the one
        // that sets its flag; the cap, on it from the start, sets it only for a hit it cuts. A hit of no more than the cap goes on to the
        // Sniper Paragon's mark behind it (IncreaseDamageFromAllTypes.GetModifiedDamage @0x181353950: + 5). Recording diamondback_split
        // rt 1523: a marked Diamond Bloon goes from 9 to 3 by a hit of 1, the 119 larger ones take 1. RRBTD6_NO_CAPINSIGHT.
        let mark = if env_flag!("RRBTD6_NO_CAPINSIGHT") { 0.0 } else { self.bloons[i].insight_damage() };
        let before = dmg as f32 - mark;
        b.diamond.caps.iter().find(|c| c.0 == k).map_or(dmg, |c| if dmg as f32 > c.1 && !(mark > 0.0 && before >= 0.0 && before <= c.1) { c.1 as i32 } else { dmg })
    }

    /// DiamondbackBehavior.Initialise (VERIFIED-DISASM @0x181325340: tailShieldBrokenAt -1,
    /// damageModifier 1, invulnerableUntil -1) and OnSpawn (@0x181325bd0) -> SpawnSegments
    /// (VERIFIED-DECOMP @0x181326260): the head at startingDist 40, each middle at 40 -
    /// extraHeadSpacing - (segments so far) x segmentSpacing, put second in allSegments, then the
    /// tail likewise less extraTailSpacing. Spawner.Emit places them on the core's path past its
    /// spawnDist, no nearer the entrance than 1.25 x radius (as any bloon). The head's and middles'
    /// DamageTakenTrigger.amountOverride is the core's health x bloonBleedHealthPercent rounded half to
    /// even; the tail's GenerateShieldAction.amountOverride (int)(maxHealth x
    /// tailShieldMaxHealthPercent), one layer from the start (its OnSpawn's is taken off first).
    /// From a save (`load`): its number of middles; the bleed from the health the core has now; the
    /// tail's armour as saved, or at 0 the broken tail's actions run once more.
    pub(super) fn diamond_start(&mut self, core: u64, path: u8, start: f32, load: Option<&DiamondSave>) {
        let caps = self.boss_game.as_ref().map(|b| b.diamond.caps.clone()).unwrap_or_default();
        if let Some(b) = self.boss_game.as_mut() {
            b.diamond = DiamondState { caps, ..Default::default() };
        }
        if env_flag!("RRBTD6_NO_DIAMONDBACK") {
            return;
        }
        let Some(bg) = self.boss_game.as_ref() else { return };
        let Some(tier) = bg.tier.clone() else { return };
        let minions = bg.minions.clone();
        let Some(m) = tier.behaviors.iter().find(|m| m["type"] == "DiamondbackBehaviorModel").cloned() else { return };
        let Some(ci) = bloon_idx(&self.bloons, &self.bidx, core) else { return };
        let health = self.bloons[ci].hp;
        let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
        let entrance = tier.behaviors.iter().find(|m| m["type"] == "SpawnDeathAnimModel").and_then(|m| m["spawnAnimLength"].as_f64()).unwrap_or(0.0) as f32;
        let mut d = DiamondState {
            on: true,
            entrance: (entrance * 60.0) as i64,
            broken_at: -1,
            until: -1,
            damage_mult: 1.0,
            // (SpawnDeathAnim.SetSpecialBloonsInvulnerable @0x181363130: SetInvulnerableOverride(true)
            // for the core's entrance.)
            invulnerable: true,
            spacing: f("segmentSpacing"),
            head_spacing: f("extraHeadSpacing"),
            tail_spacing: f("extraTailSpacing"),
            regen_frames: (f("tailShieldRegenerateTime") * 60.0) as i64,
            // (OnBossSkull VERIFIED-DISASM @0x181325937: time - (int)(skullInvulnerableTime x -60).)
            skull_frames: (f("skullInvulnerableTime") * 60.0) as i64,
            broken_mult: f("tailDamageMultiplier"),
            shield: ((self.defs[self.bloons[ci].kind].max_health as f32 * f("tailShieldMaxHealthPercent")) as i32).max(1),
            caps: std::mem::take(&mut self.boss_game.as_mut().unwrap().diamond.caps),
            ..Default::default()
        };
        let bleed = round_half_even(health as f32 * f("bloonBleedHealthPercent")) as i32;
        let count = load.map_or(m["numOfMiddleSegments"].as_i64().unwrap_or(0), |l| l.middles.min(1000) as i64);
        let mut names = vec![(m["headSegmentBloonId"].as_str().unwrap_or("").to_string(), 0u8)];
        names.extend((0..count).map(|_| (m["middleSegmentBloonId"].as_str().unwrap_or("").to_string(), 1)));
        names.push((m["tailSegmentBloonId"].as_str().unwrap_or("").to_string(), 2));
        for (name, part) in names {
            let Some(&k) = self.by_name.get(&name) else { continue };
            self.diamond_kind(k, &name);
            let mut at = 40.0;
            if part > 0 {
                at = at - d.head_spacing - d.all.len() as f32 * d.spacing;
            }
            if part == 2 {
                at -= d.tail_spacing;
            }
            let id = self.spawn_on(k, start + at, path);
            let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) else { continue };
            let h = self.track_height(path, self.bloons[j].dist, self.base_z(k));
            let b = &mut self.bloons[j];
            b.height = h;
            b.boss_off = true;
            b.spawn_round = u32::MAX;
            // (P-SAVEBORN: a save's segments are newer than the towers' attacks, as its bloons are. Recording save_boss_diamondback rt 5510: as the
            // tail's Corrosive Glue runs out, the Glue Gunner takes it a frame later.)
            if load.is_some() && std::env::var_os("RRBTD6_NO_SAVEBORN").is_none() {
                b.born = b.born.max((self.sim_elapsed + 1) * 4);
            }
            let trigger = minions.get(&name).and_then(|m| m.behaviors.iter().find(|b| b["type"] == "DamageTakenTriggerModel"));
            let trigger = trigger.and_then(|t| t["actionId"].as_str()).unwrap_or("").to_string();
            let s = d.segs.len();
            let amount = if trigger.is_empty() { 0 } else { bleed };
            d.segs.push(Segment { id, model: name, death_end: 0, gone: false, trigger, amount, counted: 0, max_count: -1, cues: Vec::new(), state: 0 });
            // (Its own SpawnDeathAnim.OnSpawn; one from a save just stands.)
            if load.is_none() {
                let label = minions.get(&d.segs[s].model).and_then(|m| m.behaviors.iter().find(|b| b["type"] == "SpawnDeathAnimModel")).and_then(|m| m["spawnAnimTrigLabel"].as_str());
                d.segs[s].cue(self.sim_elapsed, label.unwrap_or(""));
            }
            if part == 1 {
                d.middles.push(s);
                d.all.insert(1.min(d.all.len()), s);
            } else {
                d.all.push(s);
            }
        }
        // (The diamond bloons the actions spawn: their pierce consumption and damage cap.)
        let mut spawned: Vec<String> = Vec::new();
        for m in tier.behaviors.iter().chain(d.segs.iter().filter_map(|s| minions.get(&s.model)).flat_map(|m| m.behaviors.iter())) {
            if let Some(n) = m["bloonType"].as_str().filter(|n| minions.contains_key(*n) && !spawned.iter().any(|s| s == n)) {
                spawned.push(n.to_string());
            }
        }
        if let Some(b) = self.boss_game.as_mut() {
            b.diamond = d;
        }
        for n in spawned {
            if let Some(&k) = self.by_name.get(&n) {
                self.diamond_kind(k, &n);
            }
        }
        self.diamond_add_shield();
        if load.is_none() {
            // BloonSpawnEffect.OnSpawn (VERIFIED-DECOMP 58.2 @0x18131dab0).
            self.diamond_effect(core, "BloonSpawnEffectModel");
        }
        if let Some(l) = load {
            if l.armour > 0 {
                if let Some(a) = self.boss_game.as_mut().and_then(|b| b.armour.last_mut()) {
                    a.hp = l.armour.min(a.max);
                }
            } else if l.armour == 0 {
                self.boss_game.as_mut().unwrap().armour.clear();
                self.diamond_shield_broken();
            }
            let now = self.sim_elapsed as i64;
            let d = &mut self.boss_game.as_mut().unwrap().diamond;
            (d.broken_at, d.until, d.invulnerable) = (l.broken_at, l.until, now < l.until);
        }
        self.diamond_positions(core, false);
    }

    pub(super) fn diamond_save(&self) -> Option<DiamondSave> {
        let armour = self.boss_game.as_ref()?.armour.iter().map(|a| a.hp).sum();
        self.diamond().map(|d| DiamondSave { middles: d.middles.len(), broken_at: d.broken_at, until: d.until, armour })
    }

    /// A segment's or diamond bloon's kind: its 3D display, IncreasePierceConsumption.addition
    /// (PreCollision, VERIFIED-DECOMP @0x181353e30: `boss_pierce_add`) and CapReceivedDamage.cap.
    fn diamond_kind(&mut self, k: usize, name: &str) {
        let Some(b) = self.boss_game.as_mut() else { return };
        let Some(m) = b.minions.get(name).cloned() else { return };
        for x in &m.behaviors {
            if x["type"] == "IncreasePierceConsumptionModel" && !b.pierce_add.iter().any(|e| e.0 == k) {
                b.pierce_add.push((k, x["addition"].as_f64().unwrap_or(0.0) as f32));
            }
            if x["type"] == "CapReceivedDamageModel" && !b.diamond.caps.iter().any(|e| e.0 == k) {
                b.diamond.caps.push((k, x["cap"].as_f64().unwrap_or(0.0) as f32));
            }
        }
    }

    /// The start of a frame (`boss_step`): the entrance's end, and the segments whose death
    /// animation is over (SpawnDeathAnim.Process, VERIFIED-DECOMP @0x181363040: RootObject.Destroy);
    /// all of them once the core is gone (OnDestroy, VERIFIED-DECOMP @0x1813259b0).
    pub(super) fn diamond_step(&mut self) {
        let Some(d) = self.diamond() else { return };
        let core = self.boss_game.as_ref().and_then(|b| b.current).filter(|c| bloon_idx(&self.bloons, &self.bidx, c.0).is_some());
        let entered = core.is_some_and(|(_, at)| self.round_clock - at > d.entrance);
        let now = self.sim_elapsed;
        let mut gone = Vec::new();
        for (s, seg) in d.segs.iter().enumerate().filter(|(_, s)| !s.gone) {
            if core.is_none() || seg.death_end > 0 && now >= seg.death_end {
                gone.push((s, seg.id));
            }
        }
        let live: Vec<u64> = if entered { d.segs.iter().filter(|s| !s.gone && s.death_end == 0).map(|s| s.id).collect() } else { Vec::new() };
        for id in live {
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                self.bloons[j].boss_off = false;
            }
        }
        for (s, id) in gone {
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                // P-SEGDEADFLUSH (VERIFIED-DECOMP, as P-BOSSDEADFLUSH: the same SpawnDeathAnim.Process 58.2 @0x181363040, after this frame's
                // flush). Recording diamondback_defence_elite_t1 rt 4380: 1001, gone, keeps its place in the L lines while
                // the dead around it are filled. RRBTD6_NO_SEGDEADFLUSH.
                let obj = self.bloons[j].obj;
                if !env_flag!("RRBTD6_NO_SEGDEADFLUSH") {
                    self.boss_game.as_mut().unwrap().diamond.gone_now.push((id, obj));
                }
                self.remove_bloon(j);
            }
            let b = self.boss_game.as_mut().unwrap();
            b.diamond.segs[s].gone = true;
            b.diamond.all.retain(|&x| x != s);
            b.diamond.middles.retain(|&x| x != s);
            // (SpawnBloonsAction.OnDestroy.)
            b.spawn_times.retain(|t| t.1 >> SEG_SHIFT != s + 1);
        }
        if core.is_none() {
            self.boss_game.as_mut().unwrap().diamond.on = false;
        }
    }

    /// DiamondbackBehavior.Process (VERIFIED-DECOMP @0x181325f30), after the core's own Bloon.Process:
    /// SetInvulnerable(override || time < invulnerableUntil), UpdateHealth, UpdateSegmentPositions,
    /// UpdateTailShield. (UpdateTraverseEffect @0x181327e60 is display.)
    pub(super) fn diamond_process(&mut self, core: u64) {
        let Some((_, at)) = self.boss_game.as_ref().and_then(|b| b.current).filter(|c| c.0 == core) else { return };
        let now = self.sim_elapsed as i64;
        let t = self.round_clock - at;
        let dying = self.boss_game.as_ref().is_some_and(|b| b.death_end > 0);
        let Some(d) = self.boss_game.as_mut().map(|b| &mut b.diamond).filter(|d| d.on) else { return };
        // (invulnerableOverride: SpawnDeathAnim, before this behaviour in the core's list, sets it for
        // the entrance and for the death.)
        d.invulnerable = t <= d.entrance || dying || now < d.until;
        self.diamond_health(core);
        self.diamond_positions(core, true);
        // UpdateTailShield (VERIFIED-DECOMP @0x181327c80): tailShieldRegenerateTime after the break
        // the shield comes back.
        let alive = bloon_idx(&self.bloons, &self.bidx, core).is_some_and(|c| self.bloons[c].hp > 0);
        if self.diamond().is_some_and(|d| alive && d.broken_at >= 0 && d.broken_at + d.regen_frames <= now) {
            self.diamond_trigger(core, "tailShieldRegenerateActionId");
            self.boss_game.as_mut().unwrap().diamond.broken_at = -1;
        }
        if alive {
            self.diamond_fort();
        }
    }

    /// UpdateHealth (VERIFIED-DECOMP @0x181327450): every live segment's DamageTakenTrigger
    /// forDamageMax becomes the damage to the next skull (GetDamageUntilNextSkull @0x181352050), then
    /// what the segments lost is summed, their health set back to the maximum, and (int)(the sum x
    /// damageModifier) goes to the core through Bloon.Damage with ignoreInvulnerable.
    fn diamond_health(&mut self, core: u64) {
        let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) else { return };
        let health = self.bloons[c].hp;
        if health <= 0 {
            return;
        }
        let Some(b) = self.boss_game.as_mut() else { return };
        let until = b.triggers.first().map(|t| t.until_next(health));
        let mut sum = 0i32;
        for k in 0..b.diamond.all.len() {
            let s = b.diamond.all[k];
            if let Some(u) = until {
                b.diamond.segs[s].max_count = u;
            }
            let Some(j) = bloon_idx(&self.bloons, &self.bidx, b.diamond.segs[s].id) else { continue };
            let max = self.defs[self.bloons[j].kind].max_health as i32;
            sum = sum.wrapping_add(max - self.bloons[j].hp);
            self.bloons[j].hp = max;
        }
        if sum <= 0 {
            return;
        }
        let dmg = (sum as f32 * b.diamond.damage_mult) as i32;
        // Bloon.Damage on the core: GetModifiedDamage (the cut at the next skull), the
        // HealthPercentTrigger's Damage, then the health, or at 0 its death animation.
        let dmg = self.boss_modified_damage(c, dmg, false);
        let mut skulls = 0;
        // VERIFIED-DECOMP P-DIAMONDSKULLEVENT: the core's skulls come from the same HealthPercentTrigger.Trigger (58.2 @0x181352a20) as every
        // boss's (`boss_hit`): an Eclipse can stop one, the "IceParagon" mutators go, a Jungle's Bounty is paid (P-BOUNTYEVENTS), and a shot
        // keeps the skulls left as it was made (P-WRATHSKULLOLD). Recording diamondback_defence_normal_t3 rt 1970: + 1700, 5 x 340.
        // RRBTD6_NO_DIAMONDSKULLEVENT.
        let events = !env_flag!("RRBTD6_NO_DIAMONDSKULLEVENT");
        let step = self.sim_elapsed;
        let bg = self.boss_game.as_mut().unwrap();
        for t in &mut bg.triggers {
            let n = t.damage(health, dmg);
            if let Some(left) = t.skulls_left().filter(|_| n > 0 && events) {
                bg.skull_was = Some((step, left + 1));
            }
            skulls += n;
        }
        for _ in 0..skulls {
            if events {
                if let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) {
                    if self.boss_skull_ignored(c) {
                        continue;
                    }
                    self.bounty_event(true);
                    self.boss_skull_ice(c);
                }
            }
            self.diamond_skull(core);
        }
        let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) else { return };
        if !self.boss_layers_exhausted(c, dmg) {
            self.bloons[c].hp -= dmg;
            self.diamond_states(core);
            return;
        }
        // BloonDeathEffect.LayersExhaused (VERIFIED-DECOMP 58.2 @0x18131d7a0): where the core is, as its death begins (Degrade
        // asks every behaviour, none ends the walk).
        self.diamond_effect(core, "BloonDeathEffectModel");
        self.diamond_states(core);
        // PostDegrade (VERIFIED-DECOMP @0x181325da0): the dead core's segments are degraded with it,
        // each into its own death animation.
        for s in self.boss_game.as_ref().unwrap().diamond.all.clone() {
            self.diamond_segment_dies(s);
        }
        self.boss_game.as_mut().unwrap().diamond.invulnerable = true;
    }

    /// UpdateHealth's end: every live segment's AnimDamageState takes the core's health and maximum (+0x78, +0x7c);
    /// AnimDamageState.Process (VERIFIED-DECOMP 58.2 @0x18131d0a0): State = (int)((1 - health / max) x numOfAnimStates).
    fn diamond_states(&mut self, core: u64) {
        let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) else { return };
        let left = self.bloons[c].hp as f32 / self.defs[self.bloons[c].kind].max_health.max(1) as f32;
        let Some(d) = self.boss_game.as_mut().map(|b| &mut b.diamond) else { return };
        for k in 0..d.all.len() {
            let s = d.all[k];
            d.segs[s].state = ((1.0 - left) * 5.0) as i32;
        }
    }

    /// The core's BloonSpawnEffect / BloonDeathEffect: its EffectModel where the core is (a centred one goes to the map's
    /// middle: effect_places.json). Display only.
    fn diamond_effect(&mut self, core: u64, kind: &str) {
        let Some(m) = self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).and_then(|t| t.behaviors.iter().find(|m| m["type"] == kind)) else { return };
        let e = &m["effectModel"];
        let Some(fx) = e["assetId"].as_str().map(String::from) else { return };
        let scale = e["scale"].as_f64().unwrap_or(1.0) as f32;
        if let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) {
            if e["useTransformPosition"] != true {
                self.place_fx.push((self.bloons[c].pos, fx, scale));
                return;
            }
            // (On the core, turned with it. It no longer moves.)
            let b = &self.bloons[c];
            let (at, z, turn) = (b.pos, self.bloon_height(b), b.rot);
            self.shot_fx.push(ShotFx { uid: 0, at, z, fx, scale, turn, life: e["lifespan"].as_f64().unwrap_or(0.0) as f32, moves: false, ends: false });
        }
    }

    /// UpdateTraverseEffect (VERIFIED-DECOMP 58.2 @0x181327e60): while invulnerableUntil is to come, repairTraverseEffect goes
    /// from the head's distance to the tail's in skullInvulnerableTime, on the core's path. Its key, effect and place.
    pub(super) fn diamond_traverse(&self) -> Option<(u64, String, [f32; 2])> {
        let d = self.diamond()?;
        let now = self.sim_elapsed as i64;
        let bg = self.boss_game.as_ref()?;
        let core = &self.bloons[bloon_idx(&self.bloons, &self.bidx, bg.current?.0)?];
        if d.until <= now || core.hp < 1 {
            return None;
        }
        let fx = bg.tier.as_ref()?.behaviors.iter().find(|m| m["type"] == "DiamondbackBehaviorModel")?["repairTraverseEffect"].as_str().filter(|f| !f.is_empty())?.to_string();
        let dist = |s: usize| bloon_idx(&self.bloons, &self.bidx, d.segs[s].id).map(|j| self.bloons[j].dist);
        let (head, tail) = (dist(*d.all.first()?)?, dist(*d.all.last()?)?);
        let t = (now - (d.until - d.skull_frames)) as f32 / d.skull_frames.max(1) as f32;
        let at = self.tracks[core.path as usize].pos(((tail - head) * t + head).dmax(0.0));
        Some((d.until as u64, fx, at))
    }

    /// A segment degraded: SpawnDeathAnim.LayersExhaused (VERIFIED-DECOMP @0x181362dc0; see
    /// `boss_layers_exhausted`). It stays where it is, still running its SpawnBloonsActions, for
    /// deathAnimLength.
    fn diamond_segment_dies(&mut self, s: usize) {
        let Some(bg) = self.boss_game.as_mut() else { return };
        let now = self.sim_elapsed;
        let len = bg.minions.get(&bg.diamond.segs[s].model).and_then(|m| m.behaviors.iter().find(|b| b["type"] == "SpawnDeathAnimModel")).and_then(|m| m["deathAnimLength"].as_f64()).unwrap_or(0.0) as f32;
        let seg = &mut bg.diamond.segs[s];
        seg.death_end = self.sim_elapsed + (len * 60.0) as i32 as u64 + 1;
        // (ClearAnimTriggers first.)
        seg.cues.retain(|c| c.0 != now);
        seg.cue(now, "Die");
        let id = seg.id;
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
            let b = &mut self.bloons[j];
            b.hp = 0;
            b.boss_off = true;
            b.effects.clear();
            // (Bloon.Degrade: PopEffect.PreDegrade, as the boss's own.)
            let (kind, at) = (b.kind, b.pos);
            // P-DIAMONDSKULLEVENT (as P-BOUNTYBOSSKILL: Bloon.Degrade 58.2 @0x1812f0160 raises the popped-BAD event for the "Bad" tag): a segment
            // that dies pays a Jungle's Bounty too. diamondback_defence_normal_t3 rt 1970: 2 x 850, the skull and the middle it breaks off.
            if self.defs[kind].tags.iter().any(|t| t == "Bad") && !env_flag!("RRBTD6_NO_DIAMONDSKULLEVENT") {
                self.bounty_event(true);
            }
            self.pop_sounds(kind, false, None);
            self.pop_mark(at, kind, None);
        }
    }

    /// OnBossSkull (VERIFIED-DECOMP @0x181325870; HealthPercentTrigger.Trigger @0x181352a20 raises the
    /// event with the core's model): BreakMiddleSegment (@0x181325010: the oldest, rearmost middle
    /// leaves the snake and dies), the Skull actions, a whole new tail shield, then
    /// skullInvulnerableTime without damage.
    fn diamond_skull(&mut self, core: u64) {
        let now = self.sim_elapsed as i64;
        let d = &mut self.boss_game.as_mut().unwrap().diamond;
        if !d.middles.is_empty() {
            let s = d.middles.remove(0);
            d.all.retain(|&x| x != s);
            self.diamond_segment_dies(s);
            self.diamond_positions(core, false);
        }
        self.diamond_trigger(core, "skullActionId");
        // (Bloon.RemoveArmor @0x1812f4870 clears the layers without OnArmourBroken.)
        self.boss_game.as_mut().unwrap().armour.clear();
        self.diamond_trigger(core, "tailShieldRegenerateActionId");
        let d = &mut self.boss_game.as_mut().unwrap().diamond;
        d.broken_at = -1;
        d.until = now + d.skull_frames;
        d.invulnerable = true;
    }

    /// TriggerActions (VERIFIED-DECOMP @0x181326e10) with the id the behaviour model's `key` holds:
    /// the core's actions of that id, then each segment's, in allSegments' order.
    fn diamond_trigger(&mut self, core: u64, key: &str) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        let Some(id) = bg.tier.as_ref().and_then(|t| t.behaviors.iter().find(|m| m["type"] == "DiamondbackBehaviorModel")).and_then(|m| m[key].as_str()).map(String::from) else { return };
        if let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) {
            self.boss_run_actions(c, std::slice::from_ref(&id));
        }
        for s in self.boss_game.as_ref().unwrap().diamond.all.clone() {
            self.diamond_segment_actions(s, &id);
        }
    }

    /// One segment's actions of an id: SpawnBloonsAction.PerformAction (as `boss_action`'s),
    /// GenerateShieldAction on the tail, PlayAnimTriggerAction (no pauseMovementDuration on any).
    fn diamond_segment_actions(&mut self, s: usize, id: &str) {
        let rc = self.round_clock;
        let Some(bg) = self.boss_game.as_mut() else { return };
        let Some(m) = bg.minions.get(&bg.diamond.segs[s].model) else { return };
        let mut shield = false;
        for (ai, a) in m.behaviors.iter().enumerate().filter(|(_, a)| a["actionId"] == id) {
            match a["type"].as_str().unwrap_or("") {
                "SpawnBloonsActionModel" => {
                    let over = a["spawnOverTime"].as_f64().unwrap_or(0.0) as f32;
                    for k in 0..a["spawnCount"].as_i64().unwrap_or(0) as i32 {
                        let due = rc - ((k as f32 * over * -60.0) as i32) as i64 + 1;
                        bg.spawn_times.push((due, (s + 1) << SEG_SHIFT | ai));
                    }
                }
                "GenerateShieldActionModel" => shield = true,
                "PlayAnimTriggerActionModel" => bg.diamond.segs[s].cue(self.sim_elapsed, a["triggerName"].as_str().unwrap_or("")),
                _ => {}
            }
        }
        if shield {
            self.diamond_add_shield();
        }
    }

    /// The tail's GenerateShieldAction.PerformAction with amountOverride: Bloon.AddArmourLayer
    /// (VERIFIED-DECOMP @0x1812ee7a0), whose OnArmourAdded is OnTailShieldRestored (@0x181325d90:
    /// damageModifier = 1).
    fn diamond_add_shield(&mut self) {
        let layer = self.boss_game.as_ref().map_or(1, |b| self.boss_layer_amount(b.diamond.shield));
        let Some(bg) = self.boss_game.as_mut() else { return };
        let Some(&s) = bg.diamond.all.last() else { return };
        let Some(m) = bg.minions.get(&bg.diamond.segs[s].model) else { return };
        let Some((ai, a)) = m.behaviors.iter().enumerate().find(|(_, a)| a["type"] == "GenerateShieldActionModel") else { return };
        let tags: Vec<String> = match &a["tags"] {
            serde_json::Value::String(t) => t.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
            t => t.as_array().map(|v| v.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default(),
        };
        let hp = layer;
        bg.armour.push(super::bosses::ArmourLayer { model: ai, tags, hp, max: hp, props: 0 });
        bg.diamond.damage_mult = 1.0;
    }

    /// The tail's behaviour models of a type, the ones about its armour.
    pub(super) fn diamond_tail_behaviors(&self, kind: &str) -> Vec<serde_json::Value> {
        let Some(d) = self.diamond().filter(|_| kind.contains("Armour")) else { return Vec::new() };
        let Some(m) = d.all.last().and_then(|&s| self.boss_game.as_ref()?.minions.get(&d.segs[s].model)) else { return Vec::new() };
        m.behaviors.iter().filter(|b| b["type"] == kind).cloned().collect()
    }

    /// The bloon `BossGame::armour` is on: the Diamondback's tail, else the boss.
    pub(super) fn boss_armour_owner(&self) -> Option<u64> {
        match self.diamond() {
            Some(d) => d.all.last().map(|&s| d.segs[s].id),
            None => self.boss_game.as_ref()?.current.map(|c| c.0),
        }
    }

    /// OnTailShieldBroken (VERIFIED-DECOMP @0x181325d30): tailShieldBrokenAt = now, damageModifier =
    /// tailDamageMultiplier (on what every segment takes), the TailShieldBroken actions (the core's
    /// PlayAnimTriggerAction holds it still for 12 s).
    pub(super) fn diamond_shield_broken(&mut self) {
        let now = self.sim_elapsed as i64;
        let Some(core) = self.boss_game.as_ref().and_then(|b| b.current).map(|c| c.0) else { return };
        let Some(d) = self.boss_game.as_mut().map(|b| &mut b.diamond).filter(|d| d.on) else { return };
        d.broken_at = now;
        d.damage_mult = d.broken_mult;
        self.diamond_trigger(core, "tailShieldBrokenActionId");
    }

    /// A hit on segment `i` past its armour: DamageTakenTrigger.Damage (VERIFIED-DISASM @0x18134f5b0):
    /// min(damage, forDamageMax) is counted and every whole `amount` of it runs the actions (chance 0,
    /// so no draw). Returns the damage its health takes: kept below its whole health, so a hit of
    /// 999999999 doesn't pop it (HYPOTHESIS: the game's segment then goes through Degrade's death
    /// animation; no boss takes such a hit).
    pub(super) fn diamond_hit(&mut self, i: usize, dmg: i32) -> i32 {
        let id = self.bloons[i].id;
        let hp = self.bloons[i].hp;
        let Some(d) = self.boss_game.as_mut().map(|b| &mut b.diamond).filter(|d| d.on) else { return dmg };
        let Some(s) = d.seg(id) else { return dmg };
        let dmg = dmg.min((hp - 1).max(0));
        let seg = &mut d.segs[s];
        let n = if seg.max_count >= 0 { dmg.min(seg.max_count) } else { dmg };
        if n > 0 && seg.amount > 0 {
            seg.counted = seg.counted.wrapping_add(n);
            let runs = seg.counted / seg.amount;
            seg.counted -= runs * seg.amount;
            let action = seg.trigger.clone();
            for _ in 0..runs {
                self.diamond_segment_actions(s, &action);
            }
        }
        dmg
    }

    /// A segment's queued SpawnBloonsAction (`spawn_times`): its model, and the segment's position,
    /// distance, path and rotation, which SpawnBloon (@0x181330ad0) starts from.
    #[allow(clippy::type_complexity)]
    pub(super) fn diamond_action(&self, code: usize) -> Option<(serde_json::Value, ([f32; 2], f32, u8, f32))> {
        let bg = self.boss_game.as_ref()?;
        let seg = bg.diamond.segs.get((code >> SEG_SHIFT).checked_sub(1)?)?;
        let a = bg.minions.get(&seg.model)?.behaviors.get(code & ((1 << SEG_SHIFT) - 1))?.clone();
        let b = &self.bloons[bloon_idx(&self.bloons, &self.bidx, seg.id)?];
        Some((a, (b.pos, b.dist, b.path, b.rot)))
    }

    /// UpdateSegmentPositions (VERIFIED-DISASM @0x1813279a0): with the core alive, segment i of
    /// allSegments goes to the core's distanceTraveled - i x segmentSpacing (less extraHeadSpacing but
    /// for the head, less extraTailSpacing for the tail) on its own path: SetDistanceTravelled
    /// (@0x1812f4b60, no nearer the entrance than 1.25 x radius) and UpdatePositionAlongTrack
    /// (@0x1812f5a30); its rotation the path's there, or `lerp`ed towards it by half the core's
    /// TotalSpeedFrames (Math.LerpAngle @0x18125eaa0). Its own Bloon.Process, at speed 0, then leaves it
    /// there. HYPOTHESIS: on a map whose paths split, the segments' own paths follow the decompile but
    /// want a recording (the core's distance starts again on its new path; theirs doesn't change).
    fn diamond_positions(&mut self, core: u64, lerp: bool) {
        let Some(c) = bloon_idx(&self.bloons, &self.bidx, core) else { return };
        let b = &self.bloons[c];
        if b.hp < 1 {
            return;
        }
        let core_dist = b.dist;
        let def = &self.defs[b.kind];
        let turn = speed_frames(b.model_speed(def, b.frozen_speed(def, b.def_speed(def))) * b.speed_mult(def)) * b.track_mult * self.map_speed * 0.5;
        let Some(d) = self.diamond() else { return };
        let (spacing, head, tail) = (d.spacing, d.head_spacing, d.tail_spacing);
        let order: Vec<(u64, bool)> = d.all.iter().map(|&s| (d.segs[s].id, s + 1 == d.segs.len())).collect();
        for (n, (id, is_tail)) in order.into_iter().enumerate() {
            let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) else { continue };
            let kind = self.bloons[j].kind;
            let mut dist = core_dist - n as f32 * spacing;
            if n > 0 {
                dist -= head;
            }
            if is_tail {
                dist -= tail;
            }
            let from = self.bloons[j].path;
            let lowest = |g: &Self, p: u8| g.track_ends.get(p as usize).and_then(|e| e.0).map(|s| s - g.defs[kind].radius * 1.25);
            if let Some(m) = lowest(self, from).filter(|m| dist < *m) {
                dist = m;
            }
            // (Path.DistanceToPath, 58.2 @0x1812ad580: through its own path's routers.)
            let (path, mut dist) = self.distance_to_path(from as usize, dist);
            let path = path as u8;
            if let Some(m) = lowest(self, path).filter(|m| dist <= *m) {
                dist = m;
            }
            let pos = self.tracks[path as usize].bloon_pos(dist);
            let track_mult = self.tracks[path as usize].speed_mult(dist);
            let height = self.track_height(path, dist, self.base_z(kind));
            let to = self.path_rot(path, dist);
            let steps = self.steps;
            let b = &mut self.bloons[j];
            // (The segment list it is filed on lags its move, as any bloon's; a new path at once.)
            b.seg_dist = if path == from { b.dist } else { dist };
            if path != from {
                b.prev_dist = dist;
            }
            b.path = path;
            b.dist = dist;
            b.pos = pos;
            b.height = height;
            b.track_mult = track_mult;
            b.fresh = false;
            b.first_move = std::mem::take(&mut b.unplaced);
            if let Some(r) = to {
                b.rot = if lerp { lerp_angle(b.rot, r, turn) } else { r };
                // (Bloon.SetRotation: its model's collision circles turn with it, here the newest
                // segment's of a model last, by its own Bloon.Process.)
                let (rot, cs, g) = (b.rot, b.cseq, self.coll_group[kind]);
                if !(self.kind_rot_moved.get(&g) == Some(&steps) && self.kind_rot_cseq.get(&g).is_some_and(|&c| c > cs)) {
                    self.kind_rot.insert(g, rot);
                    self.kind_rot_cseq.insert(g, cs);
                }
                self.kind_rot_moved.insert(g, steps);
            }
        }
    }

    /// Whether bloon `id` is the Diamondback's core, which shows nothing.
    pub fn diamond_core(&self, id: u64) -> bool {
        self.diamond().is_some() && self.boss_game.as_ref().and_then(|b| b.current).is_some_and(|c| c.0 == id)
    }

    /// UpdateTailShield's display part (VERIFIED-DECOMP @0x181327c80): with the shield up, the tail gets the trigger of its
    /// damage stage as that changes: tailShieldDamageStates[min(n - 1, (int)(n x CurrentArmourProportion))].
    fn diamond_fort(&mut self) {
        let now = self.sim_elapsed;
        let Some(bg) = self.boss_game.as_mut() else { return };
        if bg.diamond.broken_at >= 0 {
            bg.diamond.fort.clear();
            return;
        }
        let part = bg.armour.last().map_or(0.0, |l| l.hp as f32 / l.max.max(1) as f32);
        let Some(names) = bg.tier.as_ref().and_then(|t| t.behaviors.iter().find(|m| m["type"] == "DiamondbackBehaviorModel")).and_then(|m| m["tailShieldDamageStates"].as_array()) else { return };
        let Some(name) = names.get(((names.len() as f32 * part) as usize).min(names.len().saturating_sub(1))).and_then(|n| n.as_str()) else { return };
        if name != bg.diamond.fort {
            let name = name.to_string();
            if let Some(&s) = bg.diamond.all.last() {
                bg.diamond.segs[s].cue(now, &name);
            }
            bg.diamond.fort = name;
        }
    }

    /// The triggers segment `id`'s Animator got and its damage stage (boss_look.rs plays them).
    pub fn diamond_look(&self, id: u64) -> Option<(&[(u64, String)], i32)> {
        let d = self.diamond()?;
        let s = &d.segs[d.seg(id)?];
        Some((&s.cues, s.state))
    }

    /// The tail's armour now and at most, for the HUD's tail bar; None without a Diamondback out.
    pub fn diamond_shield(&self) -> Option<(i32, i32)> {
        let d = self.diamond()?;
        Some((self.boss_game.as_ref()?.armour.last().map_or(0, |l| l.hp), self.boss_layer_amount(d.shield)))
    }
}
