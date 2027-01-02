//! What a save keeps of the projectiles lying on the track and of the Alchemist's potions.
//!
//! VERIFIED-DECOMP P-SAVEPROJ (58.2 MapSaveLoader.CreateMapSaveData @0x1807b1170): a projectile is saved when its
//! model has a `PowerProjectileModel` (the player's Road Spikes, MOAB Mine, Glue and Camo Trap) or a `saveId`
//! (the 0-0-5 Spike Factory's piles, Geraldo's traps, ...). Every other one is gone after Continue in the game too,
//! ordinary spike piles and bananas among them. RRBTD6_NO_SAVEPROJ.
//!
//! VERIFIED-DECOMP P-SAVEPERMABREW: `GetMutatorSaveData` (@0x1807b2d00) has no potion in its list, so Berserker Brew,
//! Stronger Stimulant and Acidic Mixture Dip are lost. Only the 5-x-x Alchemist's `LoadAlchemistBrewInfo` keeps one:
//! the ids of the towers with its Permanent Brew. RRBTD6_NO_SAVEPERMABREW.
use super::*;
use crate::data::{Proj, Tier};

/// KineticChargeProjectile's metaData (P-SAVEKINETIC). Times are frames before the save, bloons their places in its list.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(default)]
pub struct KcSave {
    /// deployTo.
    pub to: [f32; 2],
    pub age: i64,
    /// isFlyingTowardsTarget, and its Target where the save has that bloon.
    pub flying: bool,
    pub target: Option<usize>,
    /// attachedBloon, attachedAt, healthAtAttached.
    pub attached: Option<(usize, i64, i32)>,
}

/// One saved projectile (Projectile.GetSaveData, VERIFIED-DECOMP 58.2 @0x180fb23e0, and its behaviours' metaData).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ProjSave {
    /// metaData "saveId", or the model's id for a Power's.
    pub model: String,
    pub position: [f32; 2],
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub rotation: Option<f32>,
    /// How the pile is turned on screen (display only).
    #[serde(default)]
    pub look: Option<f32>,
    pub pierce: f32,
    pub owner: u64,
    pub emitted_by: u64,
    #[serde(default)]
    pub tiers: [u8; 3],
    #[serde(default)]
    pub origin: [f32; 2],
    /// Age: createdAt (here the frames left) and roundsLeft.
    pub frames_left: f32,
    #[serde(default)]
    pub age: f32,
    #[serde(default)]
    pub rounds_left: u32,
    /// EatBloon's rbeCollected and cashCollected; a full trap's Cash (cashMinimum = cashMaximum).
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub eat_cash: f32,
    /// WallOfTrees' rbeCollected and cashCollected.
    #[serde(default)]
    pub wall: [f32; 2],
    /// TravelAlongPath: its path (with its id, as a bloon's) and distanceTraveled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<(u8, Option<i64>, f32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinetic: Option<KcSave>,
}

/// The model ids of the Powers with a PowerProjectileModel.
const POWERS: [&str; 4] = ["RoadSpikes", "GlueTrap", "MoabMine", "CamoTrap"];

/// ProjectileModel.saveId, which our data doesn't carry, told from the rest of the model: `level` is the hero's, for
/// the ids with one. None: the game doesn't save it. (NOT MODELLED, saved by the game while they are there: Rosalia's
/// Scatter Missile, Corvus' shots, Dan D'Monke's barriers and lightning, Skywarden's and Psi's ones.)
fn save_id(p: &Proj, level: u8) -> Option<String> {
    let life = p.age_lifespan.unwrap_or(0.0).dmax(p.lifespan);
    let levelled = |name: &str, first: u8| if level <= first { name.to_owned() } else { format!("{name}{level}") };
    Some(match p.pid.as_str() {
        x if POWERS.contains(&x) => x.to_owned(),
        // (A thrown pile of 300 s: 0-0-5's and the Paragon's, whose exhaust goes on the track. 0-0-4's have 140 s.)
        "Projectile" if p.arrive.is_some() && p.cash.is_none() && life >= 300.0 => if p.track_exhaust_range > 0.0 { "PermaGonSpikey" } else { "Perma-Spike" }.to_owned(),
        // (Obyn's Brambles: five rounds, lying where they are made.)
        "Projectile" if p.arrive.is_none() && p.cash.is_none() && p.rounds == 5 => format!("Brambles{level}"),
        "SpikeageddonSpikePile" => "SpikeygeddonSpikePile".to_owned(),
        // (The attack's own mini spikes, 10 s, have no saveId.)
        "MiniSpike" if life >= 300.0 => "SpikeygeddonMiniSpike".to_owned(),
        "Collidable" if p.wall_cap.is_some() => levelled("WallOfTrees", 10),
        "Collidable" if p.eat.is_some() => if p.cash.is_some() { "BloonTrapCollidableFull" } else { "BloonTrapCollidable" }.to_owned(),
        "CollidableXXXL" if p.eat.is_some() => if p.cash.is_some() { "BloonTrapCollidableXXXLFull" } else { "BloonTrapCollidableXXXL" }.to_owned(),
        "SeaMineSet" => levelled("SeaMineSet", 1),
        "MegaMineSet" => levelled("MegaMineSet", 10),
        "DoT" => "LeapingSwordDoT".to_owned(),
        "Fallout" => "Fallout".to_owned(),
        "ScrapMagma" => "scrapper_magma".to_owned(),
        "BladeTrapProjectile" | "BladeTrapProjectileV2" | "StackOfOldNailsProjectile" | "StackOfOldNailsProjectileV2" | "StackOfOldNailsProjectileV3" => p.pid.clone(),
        // (Both levels' tubes have the one saveId.)
        "TubeOfAmazoGlueProjectile" | "TubeOfAmazoGlueProjectileV2" => "TubeOfAmazoGlueProjectile".to_owned(),
        "ZombieZOMGProjectile" | "ZombieBFBProjectile" if p.track_travel.is_some() && !env_flag!("RRBTD6_NO_SAVEZOMBIES") => p.pid.clone(),
        "KineticChargeProjectile" if p.kinetic.is_some() && !env_flag!("RRBTD6_NO_SAVEKINETIC") => "JetpackMonkeyKineticCharge".to_owned(),
        "PreGamePrep" => "ProjectileModel_RoadSpikes".to_owned(),
        _ => return None,
    })
}

/// The tower whose models hold a saveId, for a projectile whose own tower is gone or has changed
/// (GameModel.GetProjectileBySaveId, VERIFIED-DECOMP 58.2 @0x1813aa8e0: the first in the whole model).
fn holder(id: &str) -> Option<&'static str> {
    Some(match id {
        "Perma-Spike" | "PermaGonSpikey" | "SpikeygeddonSpikePile" | "SpikeygeddonMiniSpike" => "SpikeFactory",
        "LeapingSwordDoT" => "Sauda",
        "Fallout" => "MonkeySub",
        "scrapper_magma" => "Bloonscrapper",
        "ZombieZOMGProjectile" | "ZombieBFBProjectile" => "WizardMonkey",
        "JetpackMonkeyKineticCharge" => "Rosalia",
        _ if id.starts_with("Brambles") || id.starts_with("WallOfTrees") => "ObynGreenfoot",
        _ if id.starts_with("SeaMineSet") || id.starts_with("MegaMineSet") => "AdmiralBrickell",
        _ if id.starts_with("BloonTrapCollidable") => "EngineerMonkey",
        _ => return None,
    })
}

/// The first projectile model under `p` with the saveId.
fn find_in(p: &Proj, id: &str, level: u8) -> Option<Proj> {
    if save_id(p, level).as_deref() == Some(id) {
        return Some(p.clone());
    }
    p.on_contact
        .iter()
        .find_map(|c| find_in(&c.projectile, id, level))
        .or_else(|| p.on_exhaust.iter().find_map(|c| find_in(&c.projectile, id, level)))
        .or_else(|| p.along.as_ref().and_then(|a| find_in(&a.projectile, id, level)))
        .or_else(|| p.track_expire.as_ref().and_then(|a| find_in(&a.projectile, id, level)))
}

fn find_in_tier(t: &Tier, id: &str, level: u8) -> Option<Proj> {
    let attacks = t.attacks.iter().chain(t.abilities.iter().flat_map(|a| &a.activate).flat_map(|a| &a.attacks));
    attacks.flat_map(|a| &a.weapons).find_map(|w| find_in(&w.projectile, id, level)).or_else(|| {
        t.abilities.iter().find_map(|a| {
            let own = [a.place_at.as_ref().map(|x| &x.projectile), a.spikeageddon.as_ref().map(|x| &x.projectile), a.leap.as_ref().and_then(|x| x.dot.as_ref()), a.final_strike.as_ref().map(|x| &x.projectile), a.rebirth.as_ref().map(|x| &x.zomg)];
            own.into_iter().flatten().find_map(|p| find_in(p, id, level))
        })
    })
}

/// EatBloon.EmitCash's Full trap (VERIFIED-DECOMP @0x180cb98d0): a pickup in the trap's place that hits nothing, its
/// cash set by the trap.
pub(super) fn fill_trap(p: &mut Proj) {
    let Some(eat) = &p.eat else { return };
    // STAND-IN pickup reach where the data has none (a quarter of this: 15 units), like bananas.
    p.cash = Some(eat.full_cash.clone().map(|c| crate::data::Cash { min: 0.0, max: 0.0, ..c }).unwrap_or(crate::data::Cash { min: 0.0, max: 0.0, bonus: 0.0, doubleable: false, pickup: Some(60.0), pickup_delay: 0.0, pickup_camo: false, bonus_shared: false, lives: 0.0, lives_max: 0.0, salvage: 0.0, text: None }));
    p.no_hit = true;
}

impl Game {
    /// The bloons a save keeps, in its order. P-SAVENOBLOONS (VERIFIED-DECOMP 58.2 CreateMapSaveData @0x1807b1170): bloons go in the save
    /// only when GameModel.subGameType (+0x8c) is 4, 10, 11, 12 or 13 (boss events) and the
    /// bloon's BloonModel.isSaved (+0x9a). Recordings save_apop_* (Hard Apopalypse, 20 to 323
    /// bloons on screen at the save): `# save_clock ... bloons 0`, and none after Continue.
    /// RRBTD6_NO_SAVENOBLOONS: every bloon on screen.
    pub(crate) fn saved_bloons(&self) -> impl Iterator<Item = (&Bloon, &str)> {
        let any = self.boss_game.is_some() || std::env::var_os("RRBTD6_NO_SAVENOBLOONS").is_some();
        self.bloons.iter().filter(move |_| any).filter(|b| !self.diamond_segment(b.id)).filter_map(|b| Some((b, self.bloon_name(b.kind)?)))
    }

    /// VERIFIED-DECOMP P-SAVEKINETIC: KineticChargeProjectile.GetSaveMetaData (58.2 @0x180feabb0). RRBTD6_NO_SAVEKINETIC: the charge is lost.
    pub(super) fn kinetic_save(&self, k: &KcState) -> KcSave {
        let now = self.steps as i64;
        let place = |id: u64| self.saved_bloons().position(|(b, _)| b.id == id);
        // (One our step has just put on its bloon is there in the game's next CollisionChecker: still on its way.)
        let on = k.attached.filter(|_| !k.attach_pierce);
        KcSave { to: crate::saved_games::meta_point(k.to), age: now - k.born, flying: k.flying || k.attach_pierce, target: k.target.and_then(place), attached: on.and_then(place).map(|i| (i, now - k.attached_at, k.health_at)) }
    }

    /// KineticChargeProjectile.LateSetSaveMetaData (VERIFIED-DECOMP 58.2 @0x180feb2a0), the saved bloons (`bloons`, their ids now) there: on its
    /// bloon again (AttachToBloon @0x180fe9df0) with the health and time of then. Without that bloon it rests where it is and looks for
    /// another. Flying without its Target (no bloon is kept outside boss events) it has an empty one, whose position is (0, 0):
    /// UpdateMovement (@0x180fec230) takes it there, on to any bloon it meets.
    pub(crate) fn kinetic_restore(&mut self, charges: Vec<(u64, KcSave)>, bloons: &[u64]) {
        for (uid, s) in charges {
            let Some(p) = self.projectiles.iter().position(|q| q.uid == uid) else { continue };
            let at = |g: &Game, i: usize| bloons.get(i).and_then(|&id| g.bloons.iter().position(|b| b.id == id));
            let target = s.target.and_then(|i| at(self, i)).map(|i| (self.bloons[i].id, self.bloons[i].pos));
            let on = s.attached.and_then(|(i, since, health)| Some((at(self, i)?, since, health)));
            let now = self.steps as i64;
            let pr = &mut self.projectiles[p];
            let origin = pr.origin;
            let Some(k) = pr.kc.as_mut() else { continue };
            (k.start, k.to, k.born) = (origin, s.to, now - s.age);
            if s.flying {
                k.flying = true;
                k.target = target.map(|t| t.0);
                k.target_pos = target.map_or([0.0; 2], |t| t.1);
                k.target_was = k.target_pos;
                pr.target = k.target;
            }
            if let Some((i, since, health)) = on {
                let id = self.bloons[i].id;
                (k.flying, k.attached, k.target) = (false, Some(id), Some(id));
                (k.attached_at, k.health_at) = (now - since, health);
                pr.target = Some(id);
                self.kc_display(i);
            }
        }
    }

    pub(crate) fn projectiles_save(&self) -> Vec<ProjSave> {
        self.projectiles
            .iter()
            .filter_map(|p| {
                Some(ProjSave {
                    model: save_id(&p.spec, p.tiers[0])?,
                    position: p.pos,
                    z: p.z,
                    rotation: p.grot,
                    look: self.look_rot.get(&p.uid).copied(),
                    pierce: p.pierce,
                    owner: p.owner,
                    emitted_by: p.emitted_by,
                    tiers: p.tiers,
                    origin: p.origin,
                    // (JSON has no infinity.)
                    frames_left: p.frames_left.dmin(f32::MAX),
                    age: p.age,
                    rounds_left: p.rounds_left,
                    value: p.value,
                    eat_cash: p.eat_cash,
                    wall: [p.wall_rbe, p.wall_cash],
                    track: p.on_track.map(|(k, d)| (k, self.save_path_id(k), crate::saved_games::meta_float(d))),
                    kinetic: p.kc.as_ref().map(|k| self.kinetic_save(k)),
                })
            })
            .collect()
    }

    /// LoadMapSaveData's projectile lookup (VERIFIED-DECOMP 58.2 @0x1807b46a0): the Powers' and Geraldo's by id, else in the
    /// tower that made it as it is now, else the first in the whole model.
    fn saved_model(&self, s: &ProjSave) -> Option<Proj> {
        let id = s.model.as_str();
        if let Some(p) = self.power_projectiles.get(id) {
            return Some(self.power_dressed(id, p.clone()));
        }
        if id == "ProjectileModel_RoadSpikes" {
            return self.pre_game_prep.as_ref().map(|x| (*x.1).clone());
        }
        if let Some(p) = self.geraldo_items.iter().flat_map(|i| &i.projectiles).find(|(_, p)| save_id(p, 0).as_deref() == Some(id)) {
            return Some(p.1.clone());
        }
        let (base, full) = id.strip_suffix("Full").map_or((id, false), |b| (b, true));
        let own = self.towers.iter().position(|t| t.id == s.emitted_by).and_then(|t| find_in_tier(self.tier(t)?, base, self.towers[t].tiers[0]));
        let mut p = own.or_else(|| {
            let def = self.tower_defs.iter().position(|(n, _)| holder(base) == Some(n.as_str()))?;
            let tt = self.tower_tiers[def].as_ref()?;
            let hero = self.hero_def(def).is_some();
            let mut keys: Vec<&String> = tt.tiers.keys().collect();
            keys.sort_by_key(|k| (k.len(), k.as_str()));
            // (A hero's keys are its level and two zeros.)
            let level = |k: &str| k.get(..k.len().saturating_sub(2)).filter(|_| hero).and_then(|l| l.parse().ok()).unwrap_or(0);
            keys.into_iter().find_map(|k| find_in_tier(&tt.tiers[k], base, level(k))).or_else(|| find_in_tier(&tt.paragon.as_ref()?.tier, base, 0))
        })?;
        if full {
            fill_trap(&mut p);
            p.round_time = false;
        }
        Some(p)
    }

    /// The saved projectiles again where they lay (Projectile.SetSaveData, VERIFIED-DECOMP 58.2 @0x180fb3c10). A pile saved in
    /// the air lies where it was: ArriveAtTarget (@0x180fad780), HeightOffsetProjectile and ScaleProjectile are loaded as
    /// arrived. What it has hit isn't kept. HYPOTHESIS: the model is the tower's own, without the buffs it was thrown with
    /// (no recording saves a buffed one).
    /// The Kinetic Charges are the caller's to finish once the bloons are there (`kinetic_restore`).
    pub(crate) fn projectiles_restore(&mut self, saved: &[ProjSave]) -> Vec<(u64, KcSave)> {
        let mut charges = Vec::new();
        // PreGamePrep.OnMatchReady (VERIFIED-DECOMP 58.2 @0x181255330) puts no spikes down in a resumed match: only the
        // saved ones are there.
        self.projectiles.clear(End::Removed);
        // (One model for each saveId, the first one's.)
        let mut models: HashMap<&str, Option<Proj>> = HashMap::new();
        for s in saved {
            if !models.contains_key(s.model.as_str()) {
                let m = self.saved_model(s);
                if m.is_none() {
                    eprintln!("saved game: no projectile {}", s.model);
                }
                models.insert(&s.model, m);
            }
            let Some(spec) = models[s.model.as_str()].clone() else { continue };
            let start = self.projectiles.len();
            let rot = std::mem::replace(&mut self.emit_rot, s.rotation);
            // (KineticChargeProjectile.SetStartPosition draws where it deploys to as it is thrown, not as it is loaded.)
            let synced = spec.kinetic.is_some().then(|| self.synced.clone());
            self.emit(&Origin::Tower, s.position, 0.0, &Self::single_emission(), &spec, None, s.tiers, s.owner);
            self.emit_rot = rot;
            if let Some(r) = synced {
                self.synced = r;
            }
            // VERIFIED-DECOMP P-SAVEZOMBIES: TravelAlongPath.SetSaveMetaData (58.2 @0x18101b9a0): the path and distanceTraveled of Phoenix
            // Rebirth's ZOMG and its BFBs (the only ones with a saveId). Its offset and turn aren't kept. RRBTD6_NO_SAVEZOMBIES: they are lost.
            let track = s.track.filter(|_| spec.track_travel.is_some()).map(|(k, id, d)| (self.load_path(id, k), d));
            for p in start..self.projectiles.len() {
                let pr = &mut self.projectiles[p];
                (pr.pos, pr.prev, pr.vel, pr.origin) = (s.position, s.position, [0.0; 2], s.origin);
                (pr.z, pr.prev_z) = (s.z, s.z);
                pr.grot = s.rotation;
                pr.pierce = s.pierce;
                pr.emitted_by = s.emitted_by;
                pr.frames_left = s.frames_left;
                pr.age = s.age;
                pr.rounds_left = s.rounds_left;
                (pr.value, pr.eat_cash) = (s.value, s.eat_cash);
                if s.model.ends_with("Full") {
                    pr.cash_base = s.value;
                }
                [pr.wall_rbe, pr.wall_cash] = s.wall;
                if track.is_some() {
                    (pr.on_track, pr.track_off) = (track, [0.0; 2]);
                    // (P-ORPHANROT, undead, as they were made.)
                    (pr.orphan, pr.orphan_rot) = (true, Some(spot_rot(s.origin)));
                }
                if let Some(k) = &s.kinetic {
                    charges.push((pr.uid, k.clone()));
                }
                let (uid, range) = (pr.uid, pr.spec.track_exhaust_range);
                if let Some(r) = s.look {
                    self.look_rot.insert(uid, r);
                }
                // (CreateProjectilesOnTrackOnExhaustFraction.Initialise, as a new pile's.)
                if range > 0.0 {
                    self.pile_segments(p, [0.0, 0.0], range);
                }
            }
        }
        charges
    }

    /// The 5-x-x Alchemist's potions: its Permanent Brew and its Acidic Mixture.
    fn perma_brews(&self) -> Option<[crate::data::Brew; 2]> {
        (0..self.towers.len()).find_map(|t| {
            let tier = self.tier(t)?;
            let brew = |id: &str| tier.attacks.iter().filter_map(|a| a.brew.as_ref()).find(|b| b.id == id).cloned();
            Some([brew("BerserkerBrewPerma")?, brew("AcidicMixturePermaBuff")?])
        })
    }

    /// LoadAlchemistBrewInfo.GetSaveMetaData (VERIFIED-DECOMP 58.2 @0x181063bb0): the towers with "BerserkerBrewPerma", while
    /// there is a 5-x-x Alchemist to save them.
    pub(crate) fn perma_brews_save(&self) -> Vec<u64> {
        if self.perma_brews().is_none() {
            return Vec::new();
        }
        self.towers.iter().filter(|t| t.brews.iter().any(|b| b.brew.id == "BerserkerBrewPerma")).map(|t| t.id).collect()
    }

    /// LoadAlchemistBrewInfo.LateSetSaveMetaData, ApplyToTower (VERIFIED-DECOMP 58.2 @0x181063ec0, @0x1810639f0): the Permanent
    /// Brew and always the permanent Acidic Mixture with it, neither with a limit.
    pub(crate) fn perma_brews_restore(&mut self, towers: &[u64]) {
        if towers.is_empty() {
            return;
        }
        let Some(brews) = self.perma_brews() else { return };
        // (RemovePermaBrew.LateSetSaveMetaData @0x1810b2720: they are on its list again.)
        let from = self.towers.iter().find(|t| t.sub.is_none() && t.tiers[0] >= 5 && self.def_kind(t.def) == "Alchemist").map_or(0, |t| t.id);
        let (added, added_step) = (self.sim_elapsed, self.steps as u64);
        for t in self.towers.iter_mut().filter(|t| towers.contains(&t.id)) {
            for brew in &brews {
                if !t.brews.iter().any(|b| b.brew.id == brew.id) {
                    t.brews.push(ActiveBrew { brew: brew.clone(), shots_left: brew.shots.dmax(1), frames_left: f32::INFINITY, added, added_step, from });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saved_games::{parse, restore, snapshot, Save};

    fn new() -> Game {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
        let json = std::fs::read_to_string(root.join("game/game.json")).unwrap();
        let mut g = Game::new(crate::game_data_with(root, &json, Some("Geraldo"), "MonkeyMeadow", false, false));
        g.cash = 1e9;
        g
    }

    /// A tower of these tiers by the track.
    fn put(g: &mut Game, name: &str, tiers: [u8; 3]) -> usize {
        let d = g.tower_defs.iter().position(|(n, _)| n == name).unwrap();
        let at = g.track.pos(300.0);
        let p = (6..120)
            .flat_map(|r| (0..24).map(move |k| (r as f32, k as f32 / 24.0 * std::f32::consts::TAU)))
            .map(|(r, a)| [at[0] + r * a.cos(), at[1] + r * a.sin()])
            .find(|&p| g.can_place(d, p))
            .unwrap();
        assert!(g.place(d, p));
        let t = g.towers.len() - 1;
        for path in 0..3 {
            for _ in 0..tiers[path] {
                assert!(g.upgrade(t, path), "{name} {tiers:?}");
            }
        }
        t
    }

    /// `spec` lying on the track, `d` along it.
    fn lay(g: &mut Game, spec: &Proj, d: f32, tiers: [u8; 3], owner: u64) -> usize {
        let at = g.track.pos(d);
        g.emit_rot = Some(37.5);
        g.emit(&Origin::Tower, at, 0.0, &Game::single_emission(), spec, None, tiers, owner);
        g.emit_rot = None;
        g.projectiles.len() - 1
    }

    fn saved(g: &Game) -> Save {
        parse(&serde_json::to_vec(&snapshot(g, "MonkeyMeadow", "Medium", Some("Geraldo"), "fp")).unwrap()).unwrap()
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn continue_keeps_the_spikes_and_traps_the_game_keeps() {
        let mut g = new();
        let perma = put(&mut g, "SpikeFactory", [0, 0, 5]);
        let long = put(&mut g, "SpikeFactory", [0, 0, 4]);
        let (perma_id, long_id) = (g.towers[perma].id, g.towers[long].id);
        let pile = |g: &Game, t: usize| g.tier(t).unwrap().attacks[0].weapons[0].projectile.clone();
        let (a, b) = (pile(&g, perma), pile(&g, long));
        let p = lay(&mut g, &a, 100.0, [0, 0, 5], perma_id);
        g.projectiles[p].pierce = 17.0;
        g.projectiles[p].rounds_left = 2;
        g.projectiles[p].frames_left = 1234.0;
        lay(&mut g, &b, 140.0, [0, 0, 4], long_id);
        let trap = g.geraldo_items.iter().flat_map(|i| &i.projectiles).find(|(_, p)| p.pid == "BladeTrapProjectile").unwrap().1.clone();
        lay(&mut g, &trap, 180.0, [3, 0, 0], 77);
        let spikes = g.power_projectiles["RoadSpikes"].clone();
        let p = lay(&mut g, &spikes, 220.0, [0; 3], 0);
        g.projectiles[p].pierce = 3.0;
        let before = g.projectiles_save();
        assert_eq!(before.iter().map(|p| p.model.as_str()).collect::<Vec<_>>(), ["Perma-Spike", "BladeTrapProjectile", "RoadSpikes"], "an ordinary pile isn't kept");
        assert_eq!((before[0].pierce, before[0].rounds_left, before[0].frames_left, before[2].pierce), (17.0, 2, 1234.0, 3.0));
        let s = saved(&g);
        let mut back = new();
        restore(&mut back, &s).unwrap();
        assert_eq!(back.projectiles_save(), before);
        assert_eq!(back.projectiles[0].spec.damage, a.damage);
        // They lie there as the match goes on.
        for _ in 0..30 {
            back.step();
        }
        // (The factory goes on throwing: the saved piles are all still there, and what is new is its own.)
        let after = back.projectiles_save();
        for b in &before {
            assert!(after.iter().any(|a| (&a.model, a.position, a.pierce) == (&b.model, b.position, b.pierce)), "{} gone or changed", b.model);
        }
        for a in after.iter().filter(|a| before.iter().all(|b| b.position != a.position)) {
            assert_eq!((a.model.as_str(), a.owner), ("Perma-Spike", perma_id), "an unexpected new pile");
        }
        // The factory sold: its piles are still the same ones.
        let mut s = s;
        s.towers.retain(|t| t.id != perma_id);
        let mut back = new();
        restore(&mut back, &s).unwrap();
        assert_eq!(back.projectiles_save(), before);
        // A save from before has none of this, and loads.
        s.projectiles = None;
        restore(&mut new(), &s).unwrap();
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn every_kept_projectile_has_its_model() {
        let g = new();
        for id in [
            "Perma-Spike", "PermaGonSpikey", "SpikeygeddonSpikePile", "SpikeygeddonMiniSpike", "Brambles3", "Brambles20", "WallOfTrees", "WallOfTrees20",
            "SeaMineSet", "SeaMineSet20", "MegaMineSet", "MegaMineSet20", "BloonTrapCollidable", "BloonTrapCollidableFull", "BloonTrapCollidableXXXL", "BloonTrapCollidableXXXLFull",
            "LeapingSwordDoT", "Fallout", "scrapper_magma", "BladeTrapProjectile", "BladeTrapProjectileV2", "StackOfOldNailsProjectile", "StackOfOldNailsProjectileV2",
            "StackOfOldNailsProjectileV3", "TubeOfAmazoGlueProjectile", "RoadSpikes", "GlueTrap", "MoabMine", "CamoTrap",
            "ZombieZOMGProjectile", "ZombieBFBProjectile", "JetpackMonkeyKineticCharge",
        ] {
            let s = ProjSave { model: id.into(), position: [0.0; 2], z: 0.0, rotation: None, look: None, pierce: 1.0, owner: 0, emitted_by: 0, tiers: [0; 3], origin: [0.0; 2], frames_left: 1.0, age: 0.0, rounds_left: 0, value: 0.0, eat_cash: 0.0, wall: [0.0; 2], track: None, kinetic: None };
            assert!(g.saved_model(&s).is_some(), "{id}");
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn continue_keeps_permanent_brews_only() {
        let mut g = new();
        let alch = put(&mut g, "Alchemist", [5, 0, 0]);
        let (d1, d2) = (put(&mut g, "DartMonkey", [0; 3]), put(&mut g, "DartMonkey", [0; 3]));
        let (id1, id2) = (g.towers[d1].id, g.towers[d2].id);
        let perma = g.perma_brews().unwrap();
        let ad = g.towers[alch].def;
        let short = g.tower_tiers[ad].as_ref().unwrap().tiers["300"].attacks.iter().find_map(|a| a.brew.clone().filter(|b| b.kind == "berserk")).unwrap();
        g.land_brew(id1, &perma[0], g.towers[alch].id);
        g.land_brew(id2, &short, g.towers[alch].id);
        assert_eq!((g.towers[d1].brews.len(), g.towers[d2].brews.len()), (1, 1));
        let s = saved(&g);
        assert_eq!(s.perma_brews, vec![id1]);
        let mut back = new();
        restore(&mut back, &s).unwrap();
        // The game puts the permanent Acidic Mixture on with it, whether the tower had it or not.
        let ids = |g: &Game, id: u64| g.towers.iter().find(|t| t.id == id).unwrap().brews.iter().map(|b| b.brew.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&back, id1), ["BerserkerBrewPerma", "AcidicMixturePermaBuff"]);
        assert!(ids(&back, id2).is_empty(), "an ordinary brew is lost, as in the game");
        assert!(back.towers.iter().find(|t| t.id == id1).unwrap().brews.iter().all(|b| b.frames_left == f32::INFINITY && b.shots_left == 9999999));
        // Without a 5-x-x Alchemist nothing keeps them.
        g.towers.remove(alch);
        assert!(saved(&g).perma_brews.is_empty());
    }
}
