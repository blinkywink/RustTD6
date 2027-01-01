//! Which sounds start: the game's groups and limits (docs/dev/research/sound.md). Display only: nothing here reaches the simulation.
//!
//! AudioLimiterManager (VERIFIED-DECOMP 58.2 PlaySound @0x1813812e0, Process @0x1813815a0): a limiter key that has played is shut for so many
//! simulation frames. Then the group: AudioFactory (FindFreeSource @0x181882250) gives a full one's new sound the source that has played
//! longest, so the newest are heard (audio.rs).
use super::*;

/// How a sound starts: its group (and how many of it may play, -1 any number), its limiter key and frames (`frames` -1: no limiter;
/// `frames_ff` in fast forward), whose slider it's on, and its volume.
#[derive(Clone, Copy)]
pub(crate) struct Room {
    group: u64,
    key: u64,
    limit: i32,
    frames: i32,
    frames_ff: i32,
    voice: bool,
    volume: f32,
    /// Of a tower that isn't the hero: the picked skin's clips don't replace it.
    unskinned: bool,
    /// Co-op: of this player's hero (slot + 1; 0: no one's), whose skin's clips replace it.
    player: u8,
}

const fn hash_on(mut h: u64, s: &str) -> u64 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        h = (h ^ b[i] as u64).wrapping_mul(0x100_0000_01b3);
        i += 1;
    }
    h
}

const fn hash(s: &str) -> u64 {
    hash_on(0xcbf2_9ce4_8422_2325, s)
}

impl Room {
    /// AudioManagerSim.PlaySound: a group without a limiter.
    pub(crate) const fn plain(group: &str, limit: i32) -> Self {
        let g = hash(group);
        Self { group: g, key: g, limit, frames: -1, frames_ff: -1, voice: false, volume: 1.0, unskinned: false, player: 0 }
    }

    /// AudioLimiterManager.PlaySound.
    pub(crate) const fn limited(group: &str, key: &str, limit: i32, frames: i32) -> Self {
        Self { group: hash(group), key: hash(key), limit, frames, frames_ff: frames, voice: false, volume: 1.0, unskinned: false, player: 0 }
    }

    /// Heard in its own clip whatever skin the hero wears.
    pub(crate) const fn unskinned(self) -> Self {
        Self { unskinned: true, ..self }
    }

    /// A hero's line: one at a time over all of them, `frames` apart from the others of `key`.
    pub(crate) const fn speech(key: &str, frames: i32) -> Self {
        Self { voice: true, ..Self::limited("HeroSpeech", key, 1, frames) }
    }

    /// The group its key names.
    pub(crate) fn own_group(self) -> Self {
        Self { group: self.key, ..self }
    }

    /// On the hero voice slider.
    pub(crate) const fn spoken(self) -> Self {
        Self { voice: true, ..self }
    }

    /// The same, of `id`'s own group (AudioLimiterManager.GroupIdLookup: the id and the suffix put together), its key too with `keyed`.
    pub(crate) const fn of(self, id: &str, keyed: bool) -> Self {
        Self { group: hash_on(self.group, id), key: if keyed { hash_on(self.key, id) } else { self.key }, ..self }
    }

    pub(crate) fn of_def(self, def: usize) -> Self {
        let on = |h: u64| (h ^ (def as u64 + 1)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self { group: on(self.group), key: on(self.key), ..self }
    }

    /// A pop (PopEffect.PlayPopSound 58.2 @0x18135d860): the model's own group, limit and frames.
    pub(crate) fn pop(p: &crate::data::PopSound) -> Self {
        Self { frames_ff: p.frames_ff as i32, ..Self::limited(&p.group, &p.group, p.limit as i32, p.frames as i32) }
    }

    /// CreateSoundOnProjectileCreated.PlayProjectileSound (VERIFIED-DECOMP 58.2 @0x180f95700): a weapon's shots, by its model's type.
    pub(crate) fn fire(kind: &str) -> Self {
        let (limit, frames, volume) = match kind {
            "QuickFire" => (2, 3, 1.0),
            "FireBurst" | "Ice" => (2, 10, 1.0),
            "IceWall" => (2, 15, 1.0),
            "Sword" => (3, 12, 0.5),
            "SuperMonkeyBeacon" => (4, 12, 1.0),
            "Sniper" => (1, 15, 1.0),
            "PsychicBlast" => (1, 25, 1.0),
            "Trance" => (1, 120, 1.0),
            _ => (1, 5, 1.0),
        };
        let g = "ProjectileCreatedSounds";
        Self { volume, ..Self::limited(g, g, limit, frames).of(kind, true) }
    }

    /// One of `id`'s shots hits or runs out (CreateSoundOnProjectileCollision, ...Exhaust).
    pub(crate) const HIT: Self = Self::limited("ProjectileCollisionSounds", "ProjectileCollisionSounds", 2, 5);
    pub(crate) const ENTER: Self = Self { voice: true, ..Self::plain("MoabEnterTrackSounds", 1) };
    pub(crate) const DELAYED: Self = Self::plain("ProjectileDelayedCollisionSounds", 3);
    pub(crate) const PICKUP: Self = Self::plain("PickupSounds", 1);
    pub(crate) const PLACE: Self = Self::limited("TowerGenericPlaceSounds", "TowerGenericPlaceSounds", 1, 5);
    pub(crate) const UPGRADE: Self = Self::plain("TowerUpgradeSounds", -1);
    pub(crate) const SELL: Self = Self::plain("TowerSellSounds", 1);
    pub(crate) const ATTACHED: Self = Self::plain("PlayOnAttachedSound", 1);
    pub(crate) const ROUND_END: Self = Self::plain("TowerEndOfRoundSounds", 1);
    pub(crate) const ABILITY: Self = Self::plain("TowerAbilitySounds", 1);
    pub(crate) const POWER: Self = Self::plain("PowerupSounds", 1);
    pub(crate) const ITEM: Self = Self::plain("HeroSpeech", 1);
    pub(crate) const VINE_BLAST: Self = Self::limited("VineRuptureProjectileSound", "VineRuptureProjectileSound", 1, 5);
    /// MoabBarrageBloonBehavior.CheckExplosionTick: its towerName + "DoTSounds" for the group and the key.
    pub(crate) const BARRAGE: Self = Self::limited("DoTSounds", "DoTSounds", 2, 5).of("CaptainChurchill", true);
    /// SilasTrackTarget.PlaySound: one of its five as a shot sets off after its wait.
    pub(crate) const SILAS: Self = Self::limited("SilasAutoAttackSounds", "SilasAutoAttackSounds", 5, 2);
    pub(crate) const VINE: Self = Self::limited("JunglePop", "JunglePop", 1, 1);
    pub(crate) const BLOON_HIT: Self = Self::limited("DS", "BloonDamageSounds", 1, 5);
    pub(crate) const BOSS_SPAWN: Self = Self::limited("BossSpawn", "BossSpawn", 1, 5);
    pub(crate) const BOSS_ACTION: Self = Self::limited("AS", "BloonActionSounds", 3, 5);
    pub(crate) const BOSS_PLAY: Self = Self::limited("PlaySoundAction", "PlaySoundAction", 4, 5);
    pub(crate) const COUNTDOWN: Self = Self::limited("NuclearCountDownSound", "NuclearCountDownSound", 1, 30);
    pub(crate) const LAUNCH: Self = Self::limited("NuclearLaunchSound", "NuclearLaunchSound", 1, 0);
    pub(crate) const MERGE: Self = Self::plain("MergeSound", 1);
    pub(crate) const PET: Self = Self::plain("PetGenericSounds", 1);
    pub(crate) const PARAGON: Self = Self::plain("ParagonUpgradeSound", 1);
    pub(crate) const WRATH: Self = Self::plain("WrathActivatedSound", 1);
    pub(crate) const VICTORY: Self = Self::plain("Victory", 1);

    /// CreateSoundOnProjectileExpire: the model's limiter's frames.
    pub(crate) const fn expire(frames: i32) -> Self {
        Self::limited("ProjectileExpireSounds", "ProjectileExpireSounds", 1, frames)
    }

    /// Corvus's spells: one group, a key each.
    pub(crate) fn spell(id: u8) -> Self {
        Self::limited("CorvusSpellSounds", "CorvusSpellSounds", 1, 100).keyed(id as u64)
    }

    const fn keyed(self, k: u64) -> Self {
        Self { key: (self.key ^ (k + 1)).wrapping_mul(0x9E37_79B9_7F4A_7C15), ..self }
    }
}

/// What the limiter and the heroes' lines remember. Kept out of saves and checksums.
#[derive(Clone, Default)]
pub struct SoundState {
    /// Fast forward is on (main.rs, each frame): some sounds have a shorter one, some limits other frames.
    pub fast: bool,
    /// Nothing starts: a sub-tower or squad member made anew without being placed.
    pub mute: bool,
    /// What the hero's skin replaces: {clip: its own} (`set_hero_skin`).
    skin: std::sync::Arc<FastMap<String, String>>,
    /// The same per player in co-op (`set_player_skin_sounds`).
    player_skin: [std::sync::Arc<FastMap<String, String>>; 4],
    /// By limiter key: the frame it played and the first at which it may again.
    shut: FastMap<u64, (u64, u64)>,
    /// By hero: CreateSoundOnSelected's (selectCounter, the frame its timer lets the next line through, selectTimer).
    select: FastMap<u64, (u32, u64, u32)>,
    /// By tower: its def (the group of what its shots play).
    def_of: FastMap<u64, usize>,
    /// Bloon Traps standing open: (uid, frame it shuts, its sound then).
    traps: Vec<(u64, u64, String)>,
}

/// RRBTD6_SOUND_LOG=<file>: each sound our game starts, a line, to lay beside the recorder's log of the real game's
/// (tools/mod/sound_compare.py). Tab separated: `sim`, frame, clip, volume, group limit, limiter frames, delay, slider
/// type, whether the limiter let it through; or `ui`, frame, clip, volume, the button or screen.
pub(crate) mod sound_log {
    use std::io::Write;
    static LOG: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    fn file() -> Option<&'static std::sync::Mutex<std::fs::File>> {
        LOG.get_or_init(|| std::env::var_os("RRBTD6_SOUND_LOG").and_then(|p| std::fs::File::create(p).ok()).map(std::sync::Mutex::new)).as_ref()
    }
    pub(crate) fn on() -> bool {
        file().is_some()
    }
    pub(crate) fn line(l: &str) {
        if let Some(f) = file() && let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{l}");
        }
    }
}

impl Game {
    /// The single-player hero's picked skin (heroes menu) and, from setup's audio/skin_swaps.json
    /// ({hero: {skin: {clip: replacement}}}, export_skin_audio.py), the clips it replaces. A clip it doesn't name keeps the default
    /// (CosmeticHelper.ApplyTowerSkinToTowerModel, VERIFIED-DECOMP 58.2 @0x18139e270). No file (older setup): the default clips.
    pub fn set_hero_skin(&mut self, hero: Option<&str>, skin: Option<String>, swaps: &serde_json::Value) {
        let map = hero.zip(skin.as_deref()).and_then(|(h, s)| swaps[h][s].as_object());
        self.snd.skin = std::sync::Arc::new(map.into_iter().flatten().filter_map(|(a, b)| Some((a.clone(), b.as_str()?.to_owned()))).collect());
        self.hero_skin = skin;
    }

    /// Co-op: what player `slot`'s hero's skin replaces, for the sounds of that player's hero only.
    pub fn set_player_skin_sounds(&mut self, slot: u8, hero: &str, skin: &str, swaps: &serde_json::Value) {
        let map = swaps[hero][skin].as_object();
        self.snd.player_skin[slot as usize % 4] = std::sync::Arc::new(map.into_iter().flatten().filter_map(|(a, b)| Some((a.clone(), b.as_str()?.to_owned()))).collect());
    }

    /// `room` for a sound of tower `t`'s: a skin replaces only the clips of the hero's own model (and its sub-towers'), not the same
    /// clip played by another tower.
    pub(crate) fn skin_room(&self, mut t: usize, room: Room) -> Room {
        while let Some(parent) = self.towers[t].sub.as_ref().and_then(|s| self.towers.iter().position(|o| o.id == s.parent)) {
            t = parent;
        }
        if self.hero_def(self.towers[t].def).is_none() {
            return room.unskinned();
        }
        Room { player: self.cash_owner(self.towers[t].id).map_or(0, |s| s % 4 + 1), ..room }
    }

    /// Starts `name` if its limiter key is open. The queue holds what its group could still play.
    pub(crate) fn start_sound(&mut self, name: &str, room: Room, delay: f32) {
        let skin = match room.player { 0 => &self.snd.skin, n => &self.snd.player_skin[n as usize - 1] }.clone();
        let name = skin.get(name).filter(|_| !room.unskinned).map_or(name, String::as_str);
        if name.is_empty() || self.snd.mute {
            return;
        }
        let now = self.sim_elapsed;
        // (Every call, as the recorder logs the game's: before the limiter.)
        if sound_log::on() {
            let frames = if self.snd.fast { room.frames_ff } else { room.frames };
            let shut = room.frames >= 0 && self.snd.shut.get(&room.key).is_some_and(|&(at, open)| at <= now && now < open);
            sound_log::line(&format!("sim\t{now}\t{name}\t{}\t{}\t{frames}\t{delay}\t{}\t{}", room.volume, room.limit, if room.voice { 2 } else { 0 }, u8::from(!shut)));
        }
        if room.frames >= 0 {
            if self.snd.shut.get(&room.key).is_some_and(|&(at, open)| at <= now && now < open) {
                return;
            }
            let frames = if self.snd.fast { room.frames_ff } else { room.frames };
            self.snd.shut.insert(room.key, (now, now + frames.max(0) as u64 + 1));
        }
        if room.limit > 0 && self.sfx.iter().filter(|s| s.group == room.group).count() >= room.limit as usize {
            if let Some(i) = self.sfx.iter().position(|s| s.group == room.group) {
                self.sfx.remove(i);
            }
        }
        if self.sfx.len() < crate::audio::TOTAL_LIMIT {
            self.sfx.push(Sfx { name: name.to_owned(), group: room.group, limit: room.limit, voice: room.voice, volume: room.volume, delay });
        }
    }

    /// One of `names` (the game's sound models list variants and pick one with Simulation.unsyncedRandom.Next(n) before
    /// AudioLimiterManager.PlaySound looks for room: a sound that finds none has drawn too. PopEffect.PlayPopSound, VERIFIED-DECOMP
    /// 58.2 @0x18135d860.)
    pub(crate) fn sound(&mut self, names: &[String], room: Room) {
        self.sound_later(names, room, 0.0);
    }

    /// `sound`, heard `delay` seconds from now (audio.rs holds it).
    pub(crate) fn sound_later(&mut self, names: &[String], room: Room, delay: f32) {
        if !names.is_empty() {
            let k = ((self.look_draw() * names.len() as f64) as usize).min(names.len() - 1);
            self.start_sound(&names[k], room, delay);
        }
    }

    /// `sound` for the behaviours without a draw of the unsynced generator (CreateSoundOnUpgrade's upgrade sound, CreateSoundOnSell,
    /// OnAttached, OnEndOfRound, OnPickup: none calls Next, VERIFIED-DISASM 58.2 over all callers of BufferedRandom).
    pub(crate) fn sound_plain(&mut self, names: &[String], room: Room) {
        if !names.is_empty() {
            let k = (self.sim_elapsed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
            self.start_sound(&names[k as usize % names.len()], room, 0.0);
        }
    }

    /// A sound of one of tower `t`'s own behaviours or its abilities' ("DoorGunner.pickupSound": build_game_data.py's NAMED_SOUNDS).
    pub(crate) fn named_sound(&mut self, t: usize, field: &str, room: Room) {
        let name = self.tier(t).and_then(|tr| tr.sounds.more.get(field).or_else(|| tr.abilities.iter().find_map(|a| a.more_sounds.get(field)))).cloned();
        if let Some(name) = name {
            self.start_sound(&name, room, 0.0);
        }
    }

    /// Those of `fields` tower `t` has, to pick one from.
    pub(crate) fn named_of(&self, t: usize, fields: &[&str]) -> Vec<String> {
        self.tier(t).map_or(Vec::new(), |tr| fields.iter().filter_map(|f| tr.sounds.more.get(*f)).cloned().collect())
    }

    /// EatBloon (PlayEffect @0x180fdff40, Process @0x180fe0280, PlaySound @0x180fe0130; VERIFIED-DECOMP 58.2): a shut Bloon Trap opens as
    /// it eats and shuts timeUntilClose after its last.
    pub(crate) fn trap_eats(&mut self, uid: u64, eat: &crate::data::Eat) {
        let (Some(open), Some(shut)) = (&eat.open_sound, &eat.close_sound) else { return };
        let until = self.sim_elapsed + eat.close_frames as u64 + 1;
        match self.snd.traps.iter_mut().find(|x| x.0 == uid) {
            Some(x) => x.1 = until,
            None => {
                self.snd.traps.push((uid, until, shut.clone()));
                self.start_sound(open, Room::limited("BloonTrapSound_", "BloonTrapSound_", 1, 5).of(open, true), 0.0);
            }
        }
    }

    /// Each step: the traps whose time is up shut.
    pub(crate) fn traps_shut(&mut self) {
        while let Some(i) = self.snd.traps.iter().position(|x| x.1 <= self.sim_elapsed) {
            let shut = self.snd.traps.remove(i).2;
            self.start_sound(&shut, Room::limited("BloonTrapSound_", "BloonTrapSound_", 1, 5).of(&shut, true), 0.0);
        }
    }

    /// AddSoundToShopMenu: Geraldo's shop or Corvus's spellbook opens: its own sound and one of two lines.
    pub fn shop_sound(&mut self, t: usize) {
        self.named_sound(t, "AddSoundToShopMenu.openShopSound", Room::plain("OpenShop", 1));
        let line = self.named_of(t, &["AddSoundToShopMenu.heroVoiceSound1", "AddSoundToShopMenu.heroVoiceSound2"]);
        self.sound(&line, Room::plain("HeroSpeech", 1).spoken());
    }

    /// Stops what plays of `room`'s group (SniperParagonAbilityWeaponBehavior.StopChargeSound).
    pub(crate) fn stop_group(&mut self, room: Room) {
        self.sfx.retain(|s| s.group != room.group);
        self.sfx.push(Sfx { name: String::new(), group: room.group, limit: 1, voice: false, volume: 0.0, delay: 0.0 });
    }

    /// The same with a shorter one for fast forward (`alt`; ParagonTower.PlayParagonUpgradeSound @0x181082f80, CreateSoundOnAttached
    /// .PlaySound @0x1810409d0).
    pub(crate) fn named_sound_ff(&mut self, t: usize, field: &str, alt: &str, room: Room) {
        let fast = self.snd.fast && self.tier(t).is_some_and(|tr| tr.sounds.more.contains_key(alt));
        self.named_sound(t, if fast { alt } else { field }, room);
    }

    /// The group of tower `owner`'s shots' own sounds: its base id's.
    pub(crate) fn shot_room(&mut self, owner: u64, room: Room) -> Room {
        if let Some(&d) = self.snd.def_of.get(&owner) {
            return room.of_def(d);
        }
        let d = self.towers.iter().find(|t| t.id == owner).map_or(usize::MAX - 1, |t| t.def);
        self.snd.def_of.insert(owner, d);
        room.of_def(d)
    }

    /// CreateSoundOnAbility.Activate (VERIFIED-DECOMP 58.2 @0x1811587e0): the ability's sound, then a hero's line for it, one of two, in
    /// the heroes' group for Brickell, Adora, DanD and Corvus and in its own for the others.
    pub(crate) fn ability_sound(&mut self, t: usize, a: &crate::data::Ability) {
        if a.sounds.len() == 1 {
            self.sound_plain(&a.sounds, Room::ABILITY);
        } else {
            self.sound(&a.sounds, Room::ABILITY);
        }
        if a.voice.is_empty() || t >= self.towers.len() || self.hero_def(self.towers[t].def).is_none() {
            return;
        }
        let room = match self.tower_defs[self.towers[t].def].0.as_str() {
            n @ ("AdmiralBrickell" | "Adora" | "DanDMonke" | "Corvus") => Room::speech(n, 15),
            _ => Room::limited("HeroAbilitySound", "HeroAbilitySound", 1, 15).spoken(),
        };
        let mut lines = a.voice.clone();
        // (AdoraTransformSound: the dark Adora's own.)
        if self.towers[t].vengeful {
            let own = [("Long", "3"), ("Blood", "7"), ("Ball", "10")].iter().find(|x| a.name.contains(x.0))
                .map_or(Vec::new(), |x| self.named_of(t, &[&format!("AdoraTransformSound.newUltimate{}Sound", x.1)]));
            if !own.is_empty() {
                lines = own;
            }
        }
        self.sound(&lines, room);
    }

    /// The placed hero's line from `pick` (its tier's sounds).
    pub(crate) fn hero_voice(&mut self, pick: impl Fn(&crate::data::TowerSounds) -> &Vec<String>, room: Room) {
        let Some(h) = (0..self.towers.len()).find(|&t| self.towers[t].sub.is_none() && self.hero_def(self.towers[t].def).is_some()) else { return };
        let s = self.tier_sounds(h);
        self.sound(pick(&s), room);
    }

    /// TowerModel.skinName of the hero tower `t`: its owner's pick in co-op.
    pub(crate) fn picked_skin(&self, t: usize) -> Option<&String> {
        match self.cash_owner(self.towers[t].id) {
            Some(slot) if self.coop_wallets.is_some() => self.player_skins.get(slot as usize).and_then(|s| s.as_ref()),
            _ => self.hero_skin.as_ref(),
        }
    }

    /// CreateSoundOnTowerPlace.PlayReactionVoice (VERIFIED-DECOMP 58.2 @0x181043c80), the first that answers: a tower of the type stands,
    /// not the one placed, its owner's skin for it the line's (`hero_skin`; in co-op `player_skins`). A hero
    /// placed in the default skin says nothing. (Alternative lines: Adora's once she is dark, Dan D's in his transformed model.)
    pub(crate) fn react_voice(&mut self, t: usize) {
        let s = self.tier_sounds(t);
        if s.react.is_empty() || self.hero_skin.is_none() && self.player_skins.is_empty() {
            return;
        }
        for [kind, skin, line, alt] in &s.react {
            let there = (0..self.towers.len()).find(|&o| o != t && self.towers[o].sub.is_none() && self.tower_defs[self.towers[o].def].0 == *kind);
            let Some(o) = there.filter(|&o| self.picked_skin(o) == Some(skin)) else { continue };
            let line = if (self.towers[o].vengeful || self.towers[o].morph.is_some()) && !alt.is_empty() { alt } else { line };
            self.start_sound(line, Room::speech("HeroReactSpeech", 20).own_group(), s.react_delay);
            return;
        }
    }

    /// CreateSoundOnSelected.OnSelectionChanged (VERIFIED-DECOMP 58.2 @0x181042220), when the player selects a hero: one of six lines; its
    /// timer (Process @0x181042900) lets the next through a second later. The twelfth is the first of the annoyed ones, every later one
    /// the second, 140 frames apart.
    pub fn select_voice(&mut self, t: usize) {
        if t >= self.towers.len() || self.hero_def(self.towers[t].def).is_none() {
            return;
        }
        let (id, now) = (self.towers[t].id, self.sim_elapsed);
        let (count, open, timer) = self.snd.select.get(&id).copied().unwrap_or_default();
        if now < open {
            return;
        }
        let s = self.tier_sounds(t);
        match count {
            0..=10 => self.sound(&s.select, Room::speech("HeroSelect", 60)),
            n => {
                let line = s.select_alt.get((n > 11) as usize).cloned().unwrap_or_default();
                self.start_sound(&line, Room::speech("HeroSelect", 140), 0.0);
            }
        }
        self.snd.select.insert(id, ((count + 1).min(12), now + timer as u64 + 1, if count < 10 { 60 } else { 140 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(g: &mut Game) -> Vec<String> {
        g.sfx.drain(..).map(|s| s.name).collect()
    }

    /// A limiter key shuts for its frames of the simulation, a full group keeps the newest, and one without a limit takes all.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_group_is_limited_as_the_game_does() {
        let mut g = super::super::tests_support::game();
        g.sfx.clear();
        let gun = Room::fire("");
        for name in ["A", "B"] {
            g.start_sound(name, gun, 0.0);
        }
        assert_eq!(heard(&mut g), ["A"], "shut in the same frame");
        g.sim_elapsed += 5;
        g.start_sound("C", gun, 0.0);
        g.sim_elapsed += 1;
        g.start_sound("D", gun, 0.0);
        assert_eq!(heard(&mut g), ["D"], "five frames shut");
        for name in ["A", "B", "C", "D"] {
            g.start_sound(name, Room::DELAYED, 0.0);
            g.start_sound(name, Room::UPGRADE, 0.0);
        }
        assert_eq!(heard(&mut g), ["A", "B", "B", "C", "C", "D", "D"], "three of a group of three, the newest; every upgrade");
        g.start_sound("I", Room::fire("Ice"), 0.0);
        g.start_sound("S", Room::fire("Sword"), 0.0);
        assert_eq!(g.sfx.iter().map(|s| (s.limit, s.volume)).collect::<Vec<_>>(), [(2, 1.0), (3, 0.5)], "each type its own group");
    }

    /// An older time than the last sound's (a loaded save, a replayed step) doesn't keep the key shut.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn going_back_in_time_opens_the_limiter() {
        let mut g = super::super::tests_support::game();
        g.sfx.clear();
        g.sim_elapsed = 5000;
        g.start_sound("A", Room::speech("BloonLeakSpeech", 2400), 0.0);
        g.sim_elapsed = 100;
        g.start_sound("B", Room::speech("BloonLeakSpeech", 2400), 0.0);
        assert_eq!(heard(&mut g), ["B"], "the newer of the one group");
        g.sim_elapsed = 2500;
        g.start_sound("C", Room::speech("BloonLeakSpeech", 2400), 0.0);
        assert!(heard(&mut g).is_empty());
    }

    /// Each kind of sound is on the slider BTD6 58.2 puts it on (AudioFactory.ExecuteTask @0x181897e00: type 2 is the
    /// hero's, everything else the effects').
    #[test]
    fn each_kind_of_sound_has_its_own_slider() {
        for (kind, room) in [("a hero's line", Room::speech("BloonLeakSpeech", 1)), ("a MOAB warning", Room::ENTER), ("a line in a skin's clip", Room::UPGRADE.spoken())] {
            assert!(room.voice, "{kind}");
        }
        let effects = [("placement", Room::PLACE), ("level up jingle", Room::UPGRADE), ("an ability's own sound", Room::ABILITY),
            ("an attack", Room::fire("")), ("a hit", Room::HIT), ("a Geraldo item", Room::ITEM), ("a Corvus spell", Room::spell(1)),
            ("a sale", Room::SELL), ("a boss", Room::BOSS_SPAWN), ("victory", Room::VICTORY), ("a pet", Room::PET)];
        for (kind, room) in effects {
            assert!(!room.voice, "{kind}");
        }
    }

    /// Quincy in a skin: his clips are the skin's, one it doesn't name stays, and another tower's same clip stays.
    #[test]
    fn a_skin_replaces_the_clips_it_names() {
        let mut g = super::super::tests_support::game();
        g.sfx.clear();
        let swaps = serde_json::json!({"Quincy": {"Cyber Quincy": {"A": "B", "Gone": ""}}});
        g.set_hero_skin(Some("Quincy"), Some("Cyber Quincy".into()), &swaps);
        for name in ["A", "C", "Gone"] {
            g.start_sound(name, Room::UPGRADE, 0.0);
        }
        g.start_sound("A", Room::UPGRADE.unskinned(), 0.0);
        assert_eq!(heard(&mut g), ["B", "C", "A"]);
        g.set_hero_skin(Some("Quincy"), None, &swaps);
        g.start_sound("A", Room::UPGRADE, 0.0);
        assert_eq!(heard(&mut g), ["A"]);
    }

    /// A match with a skinned Quincy on the real data: what is heard names the skin's clips where the skin has a line and the default
    /// where it has none. Run by hand: RRBTD6_GAME_JSON, RRBTD6_SKIN_SWAPS (and RRBTD6_SOUND_LOG for the log).
    #[test]
    #[ignore = "needs RRBTD6_GAME_JSON and RRBTD6_SKIN_SWAPS"]
    fn a_skinned_match_log() {
        let read = |v: &str| std::fs::read_to_string(std::env::var(v).expect(v)).unwrap();
        let mut d: crate::data::GameData = serde_json::from_str(&read("RRBTD6_GAME_JSON")).unwrap();
        d.mode = String::new();
        let swaps: serde_json::Value = serde_json::from_str(&read("RRBTD6_SKIN_SWAPS")).unwrap();
        let skin = swaps["Quincy"].as_object().unwrap().keys().find(|k| k.contains("Cyber")).unwrap().clone();
        let map = swaps["Quincy"][&skin].as_object().unwrap().clone();
        let mut heard = [std::collections::BTreeSet::new(), std::collections::BTreeSet::new()];
        for (k, on) in [None, Some(skin.clone())].into_iter().enumerate() {
            let mut g = crate::game::Game::new(d.clone());
            g.cash = 1e9;
            g.lives = 1e9;
            g.set_hero_skin(Some("Quincy"), on, &swaps);
            let def = g.tower_defs.iter().position(|(x, _)| x == "Quincy").unwrap();
            let t = super::super::tests_support::place_near(&mut g, def, 200.0);
            for frame in 0..60 * 240 {
                if frame % 600 == 0 {
                    g.start_round();
                    g.add_hero_xp(t, 4000.0);
                    let names: Vec<String> = g.tier(t).map(|tr| tr.abilities.iter().map(|a| a.name.clone()).collect()).unwrap_or_default();
                    for n in names {
                        g.activate_ability(&n);
                    }
                }
                g.step();
                heard[k].extend(g.sfx.drain(..).map(|s| s.name));
            }
        }
        let [plain, skinned] = heard;
        let swapped: Vec<_> = plain.iter().filter_map(|n| Some((n, map.get(n)?.as_str()?))).collect();
        let kept: Vec<_> = plain.iter().filter(|n| !map.contains_key(*n) && skinned.contains(*n)).collect();
        eprintln!("skin {skin}: {} of {} heard lines swapped, {} kept", swapped.len(), plain.len(), kept.len());
        for (a, b) in &swapped {
            eprintln!("  {a} -> {b} {}", if skinned.contains(*b) && !skinned.contains(*a) { "ok" } else { "NOT HEARD" });
        }
        eprintln!("  kept: {kept:?}");
        // (Which of a group plays is a draw, so the two matches needn't name the same one.) No clip the skin has its own of is heard.
        let old: Vec<_> = skinned.iter().filter(|n| map.get(*n).and_then(|v| v.as_str()).is_some_and(|b| b != n.as_str())).collect();
        eprintln!("  skinned heard: {:?}", skinned.iter().filter(|n| n.contains("Quincy") || n.contains("Activated")).collect::<Vec<_>>());
        assert!(old.is_empty(), "default lines heard with the skin on: {old:?}");
    }

    /// The Sword of Power placed while Dan D wears his He-Man skin: he answers a second later; in his own skin he doesn't.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_hero_answers_a_power_of_his_skin() {
        for (skin, lines) in [(None, 0), (Some("DanDMonkeHeMan"), 1), (Some("AdoraSheRa"), 0)] {
            let mut g = super::super::tests_support::game();
            let Some(&def) = g.power_tower_defs.get("SwordOfPower") else { return };
            g.sandbox = true;
            let dan = g.tower_defs.iter().position(|(x, _)| x == "DanDMonke").unwrap();
            super::super::tests_support::place_near(&mut g, dan, 200.0);
            g.hero_skin = skin.map(str::to_owned);
            let c = g.track.pos(400.0);
            let spot = (0..96)
                .map(|k| (20.0 + k as f32, k as f32 / 12.0 * std::f32::consts::TAU))
                .map(|(r, q)| [c[0] + r * q.dcos(), c[1] + r * q.dsin()])
                .find(|p| g.can_place(def, *p))
                .unwrap();
            g.sfx.clear();
            assert!(g.use_power("SwordOfPower", &serde_json::json!([]), spot));
            let t = g.towers.iter().position(|t| t.def == def).unwrap();
            if g.tier_sounds(t).react.is_empty() {
                eprintln!("game.json from before game_data 186: skipped");
                return;
            }
            assert_eq!(g.sfx.iter().filter(|s| s.voice && s.delay == 1.0).count(), lines, "{skin:?}");
        }
    }
}
