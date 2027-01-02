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

    /// The same at another volume.
    pub(crate) const fn at(self, volume: f32) -> Self {
        Self { volume, ..self }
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
    /// A hero's line that no limiter holds back.
    pub(crate) const SPEECH: Self = Self::plain("HeroSpeech", 1).spoken();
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
    /// CreateSoundOnProjectileExpire.PlayProjectileExpireSound (@0x180fd4570): the model's limiter, 30 frames if it has none.
    pub(crate) const fn expire(frames: i32) -> Self {
        Self::limited("ProjectileExpireSounds", "ProjectileExpireSounds", 1, if frames > 0 { frames } else { 30 })
    }

    /// Corvus's spells: one group, a key each.
    pub(crate) fn spell(id: u8) -> Self {
        Self::limited("CorvusSpellSounds", "CorvusSpellSounds", 1, 100).keyed(id as u64)
    }

    /// A boss's armour hit or broken (theirs: group "<id>DS" or "<id>ABS", a key for each kind; `of` gives the group).
    pub(crate) const ARMOUR_HIT: Self = Self::limited("DS", "ArmourDamageSounds", 2, 5);
    pub(crate) const ARMOUR_BREAK: Self = Self::limited("ABS", "ArmourBreakSounds", 1, 5);
    /// OverheatTrigger.PerformHeatActions.
    pub(crate) const OVERHEAT: Self = Self::limited("BlastOverheatSound", "BlastOverheatLimiterSound", 1, 5);

    /// A boss action's sound: the limiter key is "BloonActionSounds" and the action's id, so two actions don't shut each other.
    pub(crate) const fn action(id: &str) -> Self {
        Self::BOSS_ACTION.keyed(hash(id))
    }

    const fn keyed(self, k: u64) -> Self {
        Self { key: (self.key ^ (k + 1)).wrapping_mul(0x9E37_79B9_7F4A_7C15), ..self }
    }
}

/// The sounds the clips of the maps' own animations play (AnimationEvent PlayAudioTrack, 58.2 bundles), by the Animator a
/// PlayAnimationAction sets off and its trigger: (seconds into the clip, sound clip).
const MAP_ANIM_SOUNDS: [(&str, &str, &[(f32, &str)]); 5] = [
    ("Map/Environment/AdorasTemple", "Entry", &[(1.5, "AdoraTemple01"), (2.85, "AdoraTemple02"), (3.333, "AdoraTemple03"), (3.8, "AdoraTemple04"), (4.333, "AdoraTemple05")]),
    ("Map/Environment/Trucks", "Round39", &[(0.0, "RemovableTrucks")]),
    ("Map/Environment/ChuteObjects", "Round39", &[(0.0, "RemovableWorkshopChuteBoxes")]),
    ("Map/Environment/Removables/RemovablesBloodyPuddles", "HelicopterCrash",
        &[(0.317, "ActivatedChinookFlight"), (2.167, "ActivatedChinookPickup"), (3.467, "RemovableImpact01"), (4.367, "RemovableImpact02")]),
    ("Map/Environment/Removables/RemovablesBloodyPuddles", "Bulldozer",
        &[(0.2, "RemovableDozerLoop"), (1.983, "RemovableImpact03"), (2.217, "RemovableMetalGroan01"), (3.3, "RemovableImpact04"), (3.5, "RemovableDozer"), (3.667, "RemovableMetalGroan02")]),
];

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
            // (Group and limiter key last, as their FNV-1a hashes: tools/assets/sound_groups.py names them.)
            sound_log::line(&format!("sim\t{now}\t{name}\t{}\t{}\t{frames}\t{delay}\t{}\t{}\t{:x}\t{:x}", room.volume, room.limit, if room.voice { 2 } else { 0 }, u8::from(!shut), room.group, room.key));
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

    /// A sound an animation's event plays (AnimationEventAudio: its group, one at a time, no limiter).
    pub(crate) fn animator_sound(&mut self, clip: &str, group: &str) {
        self.start_sound(clip, Room::plain(group, 1), 0.0);
    }

    /// An Animator whose events `map_anim_sounds` plays already, by the trigger.
    pub(crate) fn map_anim_listed(path: &str) -> bool {
        MAP_ANIM_SOUNDS.iter().any(|s| s.0 == path)
    }

    /// A map Animator's clip event (map_motion.rs `ClipSound`): PlaySoundFromUnity, grouped by the clip.
    pub fn map_clip_sound(&mut self, name: &str, volume: f32, limit: i32) {
        self.start_sound(name, Room::plain(name, limit).at(volume), 0.0);
    }

    /// The sounds of the map animations set off since `seen` of `logic.anims` were had (a shorter list: a new game);
    /// what it is now.
    pub fn map_anim_sounds(&mut self, seen: usize) -> usize {
        let from = if self.logic.anims.len() < seen { 0 } else { seen };
        for i in from..self.logic.anims.len() {
            let (path, label) = &self.logic.anims[i];
            if let Some(&(_, _, sounds)) = MAP_ANIM_SOUNDS.iter().find(|s| s.0 == path.as_str() && s.1 == label.as_str()) {
                for &(delay, clip) in sounds {
                    self.start_sound(clip, Room::plain(clip, 1), delay);
                }
            }
        }
        self.logic.anims.len()
    }

    /// One of `names` (the game's sound models list variants and pick one with Simulation.unsyncedRandom.Next(n) before
    /// AudioLimiterManager.PlaySound looks for room: a sound that finds none has drawn too. PopEffect.PlayPopSound, VERIFIED-DECOMP
    /// 58.2 @0x18135d860.)
    #[track_caller]
    pub(crate) fn sound(&mut self, names: &[String], room: Room) {
        self.sound_later(names, room, 0.0);
    }

    /// `sound`, heard `delay` seconds from now (audio.rs holds it).
    #[track_caller]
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

    /// AudioLimiterManager.OnRoundStart (VERIFIED-DECOMP 58.2 @0x1813812a0): every key is open again. (Not in gameType 10, Boss Rush,
    /// which we don't have.)
    pub(crate) fn open_limiters(&mut self) {
        self.snd.shut.clear();
    }

    /// The Link button of a Tech Bot's pressed: TowerSelectionMenu.OnPrimeCustomAbilityInput (58.2 @0x180ed98a0) asks
    /// TechBotLink.CanUseAbility (VERIFIED-DECOMP @0x181194ca0), which plays the sound.
    pub fn link_button_sound(&mut self, ability: &str) {
        let has = |g: &Self, t: usize| g.tier(t).is_some_and(|tr| tr.abilities.iter().any(|a| a.name == ability && a.tech_link.is_some()));
        if let Some(t) = (0..self.towers.len()).find(|&t| has(self, t)) {
            self.named_sound(t, "TechBotLink.activateSound", Room::plain("TechBotClickedSounds", 1));
        }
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

    /// CreateSoundOnBloonDestroyed.PlayBloonDegradeSound (VERIFIED-DECOMP 58.2 @0x181040ed0): one of the two lines (Next(0, 2)), and the
    /// key shut for 7200 + Next(0, 600) frames.
    pub(crate) fn moab_pop_voice(&mut self) {
        let Some(h) = (0..self.towers.len()).find(|&t| self.towers[t].sub.is_none() && self.hero_def(self.towers[t].def).is_some()) else { return };
        let lines = self.tier_sounds(h).moab_pop;
        if lines.is_empty() {
            return;
        }
        let k = ((self.look_draw() * lines.len() as f64) as usize).min(lines.len() - 1);
        let more = (self.look_draw() * 600.0) as i32;
        self.start_sound(&lines[k], Room::speech("BloonDestroyedOnHeroKillSounds", 7200 + more), 0.0);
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
    /// timer (Process @0x181042900) lets the next through a second later. The twelfth and thirteenth are the annoyed ones, 140 frames
    /// apart, and then it counts from the start (selectTimer and selectCounter written as one: 0x8c, 0). Five heroes' lines go
    /// through AudioManagerSim, without the limiter.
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
        let free = matches!(self.tower_defs[self.towers[t].def].0.as_str(), "Geraldo" | "AdmiralBrickell" | "Adora" | "Rosalia" | "Corvus");
        match count {
            0..=10 => self.sound(&s.select, if free { Room::SPEECH } else { Room::speech("HeroSelect", 60) }),
            n => {
                let line = s.select_alt.get((n > 11) as usize).cloned().unwrap_or_default();
                self.start_sound(&line, if free { Room::SPEECH } else { Room::speech("HeroSelect", 140) }, 0.0);
            }
        }
        self.snd.select.insert(id, (if count < 12 { count + 1 } else { 0 }, now + timer as u64 + 1, if count < 10 { 60 } else { 140 }));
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

    /// A round's start opens every limiter key: a hero speaks of a leak again though his 2400 frames aren't over.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_round_opens_the_limiters() {
        let mut g = super::super::tests_support::game();
        g.sfx.clear();
        let leak = Room::speech("BloonLeakSpeech", 2400);
        g.start_sound("A", leak, 0.0);
        g.sim_elapsed += 100;
        g.start_sound("B", leak, 0.0);
        assert_eq!(heard(&mut g), ["A"]);
        g.start_round();
        g.sfx.clear();
        g.start_sound("C", leak, 0.0);
        assert_eq!(heard(&mut g), ["C"]);
    }

    /// Eleven lines, the two annoyed ones, and from the start again.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_hero_selected_over_and_over_calms_down() {
        for hero in ["Quincy", "Adora"] {
            let mut g = super::super::tests_support::game();
            let def = g.tower_defs.iter().position(|(x, _)| x == hero).unwrap();
            let t = super::super::tests_support::place_near(&mut g, def, 200.0);
            let s = g.tier_sounds(t);
            for n in 0..28 {
                g.sim_elapsed += 200;
                g.sfx.clear();
                g.select_voice(t);
                let line = heard(&mut g).pop().unwrap();
                match n % 13 {
                    k @ 11..=12 => assert_eq!(line, s.select_alt[k - 11], "{hero} {n}"),
                    _ => assert!(s.select.contains(&line), "{hero} {n}: {line}"),
                }
            }
        }
    }

    /// Comanche Defence (4-x-x's helis come as a bloon is a quarter, half and three quarters along): each coming is heard.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_comanches_are_heard_coming() {
        let mut g = super::super::tests_support::game();
        g.sandbox = true;
        (g.cash, g.lives) = (1e9, 1e9);
        let def = g.tower_defs.iter().position(|(x, _)| x == "HeliPilot").unwrap();
        let t = super::super::tests_support::place_near(&mut g, def, 200.0);
        for _ in 0..4 {
            g.upgrade(t, 2);
        }
        if g.tier(t).is_none_or(|tr| !tr.sounds.more.contains_key("ComancheDefence.sound")) {
            eprintln!("game.json from before this sound's step: skipped");
            return;
        }
        g.towers[t].comanche = (0.0, 0);
        let lives = g.lives;
        g.start_round();
        let mut n = 0;
        for _ in 0..60 * 90 {
            g.step();
            n += g.sfx.drain(..).filter(|s| s.name == "ActivatedChinookFlight").count();
            if g.lives < lives { break; }
        }
        assert_eq!(n, g.towers[t].comanche.1.count_ones() as usize, "once for each coming");
    }

    /// The real data, sandbox, and a tower of `kind` near the track.
    fn with(kind: &str) -> (Game, usize) {
        let mut g = super::super::tests_support::game();
        (g.cash, g.lives, g.sandbox) = (1e9, 1e9, true);
        let def = g.tower_defs.iter().position(|(x, _)| x == kind).unwrap();
        let t = super::super::tests_support::place_near(&mut g, def, 200.0);
        g.sfx.clear();
        (g, t)
    }

    /// A MOAB out of the sandbox's menu comes on the track like a round's: every hero there warns of it, once a round.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn each_hero_warns_of_a_moab() {
        let (mut g, t) = with("Quincy");
        let gwen = g.tower_defs.iter().position(|(x, _)| x == "Gwendolin").unwrap();
        // (Another player's, in co-op: a dart made her.)
        let dart = g.tower_defs.iter().position(|(x, _)| x == "DartMonkey").unwrap();
        let o = super::super::tests_support::place_near(&mut g, dart, 320.0);
        (g.towers[o].def, g.towers[o].tiers) = (gwen, g.towers[t].tiers);
        g.sfx.clear();
        let mut warned = Vec::new();
        for _ in 0..2 {
            assert!(g.sandbox_spawn("Moab", false, false, false, 1, 0.0));
            for _ in 0..300 {
                g.step();
                warned.extend(heard(&mut g).into_iter().filter(|n| n.starts_with("MoabWarning")));
            }
        }
        // (One group of one: of the two at once the later is heard.)
        assert_eq!(warned, ["MoabWarningGwen"]);
        assert_eq!(g.voice_warned.len(), 2);
    }

    /// A weapon that fires with no target about is heard (CreateSoundOnProjectileCreated asks for none): Psi's Psychic Blast.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_blast_without_a_target_is_heard() {
        let (mut g, t) = with("Psi");
        g.towers[t].tiers = [3, 0, 0];
        let Some(name) = g.tier(t).and_then(|x| x.abilities.iter().find(|a| a.name.contains("Psychic Blast")).map(|a| a.name.clone())) else {
            panic!("Psi's level 3 ability")
        };
        g.sandbox_spawn("Ceramic", false, false, false, 20, 0.1);
        (0..240).for_each(|_| g.step());
        g.sfx.clear();
        g.towers[t].ability_cd.clear();
        assert!(g.own_ability(t, &name));
        let mut all = Vec::new();
        for _ in 0..240 {
            g.step();
            all.extend(heard(&mut g));
        }
        assert!(all.iter().any(|n| n == "ActivatedPsychicBlastPulse"), "{all:?}");
    }

    /// Beast Handler: the beast that is out says its new tier's own sound, beside the handler's.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_beast_grown_is_heard() {
        let (mut g, t) = with("BeastHandler");
        let id = g.towers[t].id;
        for tier in 1..=5u8 {
            let t = g.towers.iter().position(|x| x.id == id).unwrap();
            assert!(g.upgrade(t, 1));
            let own = heard(&mut g);
            let t = g.towers.iter().position(|x| x.id == id).unwrap();
            let pet = g.matching_pet(t, "Microraptor").unwrap();
            let line = g.tier_sounds(pet).upgrade[0].clone();
            assert_eq!(own.contains(&line), tier > 1, "tier {tier}: {line} in {own:?}");
            (0..30).for_each(|_| g.step());
            g.sfx.clear();
        }
    }

    /// Obyn's Wall of Trees full of Bloons expires: heard.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_full_wall_of_trees_is_heard() {
        let (mut g, t) = with("ObynGreenfoot");
        g.towers[t].tiers = [10, 0, 0];
        g.sandbox_spawn("Ceramic", false, false, false, 80, 0.1);
        (0..240).for_each(|_| g.step());
        g.towers[t].ability_cd.clear();
        assert!(g.own_ability(t, "Wall of Trees"));
        let mut n = 0;
        for _ in 0..60 * 60 {
            g.step();
            n += heard(&mut g).iter().filter(|n| *n == "InactivatedWallOfTrees").count();
        }
        assert_eq!(n, 1);
    }

    /// The Sniper Paragon's charge ends with the tower sold.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_sold_sniper_stops_charging() {
        for charging in [false, true] {
            let (mut g, t) = with("SniperMonkey");
            g.towers[t].pab.single_out = charging.then_some(super::super::paragon_abilities::SingleOutState { since: 0, damage: 0, charging: true, firing: false, aim: None });
            let charge = Room::plain("SniperChargeSounds", 1);
            g.start_sound("ChargingSniperParagon", charge, 0.0);
            g.sell(t);
            assert_eq!(g.sfx.iter().any(|s| s.name == "ChargingSniperParagon"), !charging);
            assert_eq!(g.sfx.iter().any(|s| s.group == charge.group && s.name.is_empty()), charging);
        }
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

    /// The clips `the_rarer_sounds_are_heard` asks for.
    const RARE: &str = "
        ActivatedAirdropCrate ActivatedBattleCat ActivatedBigSqueezeMaxLvl ActivatedCorvusAbility7NoVO ActivatedDarkBloodSacrifice
        ActivatedDarkLongArmOfLight ActivatedDarkShift ActivatedEnergizingTotemRecharge ActivatedGenericRecharge
        ActivatedPsychicBlastPulse ActivatedSniperParagonScopeCreep ActivatedTechBotLink ActivatedTechbotPrimeAbility
        AttackMeleeLarge01 AttackMeleeLarge02 AttackMeleeLarge03 AttackMeleeLarge04 AttackMeleeSmol01 AttackMeleeSmol02
        AttackMeleeSmol03 AttackMeleeSmol04 AttackSniperRifleHeavy01 AttackSniperRifleHeavy02 AttackSniperRifleHeavy03
        AttackSniperRifleHeavy04 AttackSwordOfPower01 AttackSwordOfPower02 AttackSwordOfPower03 AttackSwordOfPower04
        AttackSwordOfPower05 BadWarningAdora BadWarningBenjamin BadWarningBrickell BadWarningChurchill BadWarningCorvus
        BadWarningDanMasked BadWarningDarkAdora BadWarningEtienne BadWarningGeraldo BadWarningGwen BadWarningJones BadWarningObyn
        BadWarningPat BadWarningPatMaxLvl BadWarningPsi BadWarningQuincy BadWarningRosalia BadWarningSauda BadWarningSilas
        BfbWarningDarkAdora ChargingSniperParagon DdtWarningChurchill DdtWarningCorvus DdtWarningDan DdtWarningDarkAdora
        DdtWarningJones DdtWarningPat DdtWarningPatMaxLvl DdtWarningPsi DdtWarningRosalia DdtWarningSauda ExitBattleCat
        ExitSwordOfProtection GeraldoItemActionFigure GeraldoItemActionFigureInflation GeraldoItemGerrysFire
        GeraldoItemPotionRejuve InactivatedWallOfTrees MagicDismiss MoabDestroyedPatMaxLvl01 MoabDestroyedPatMaxLvl02
        MoabWarningDarkAdora ModeEmerge OpenShopGeraldo01 OpenShopGeraldo02 OpenShopGeraldoSound PlaceBattleCatDarkSheRa
        PlaceBattleCatSheRa PlaceBattleCatSkeletor PlaceBeastHandlerDinoLarge PlaceBeastHandlerDinoMedium02
        PlaceBeastHandlerFishLarge PlaceCamoDetector PlaceCrate PlaceGlueTrap PlaceHavocStaffSkeletor
        PlaceSpikes PlaceSwordOfProtectionDarkSheRa
        PlaceSwordOfProtectionSheRa ReactBattleCatDanAdam ReactBattleCatDanHeMan ReactHavocStaffDanAdam ReactHavocStaffDanHeMan
        ReactHeManDarkSheRa ReactHeManSheRa ReactHeManSkeletor ReactPrinceAdamDanAdam ReactPrinceAdamDanHeMan ReactSheRaDanAdam
        ReactSheRaDanHeMan ReactSheRaSkeletor ReactSkeletorDanAdam ReactSkeletorDanHeMan ReactSkeletorDarkSheRa ReactSkeletorSheRa
        ReactSwordOfPowerDanAdam ReactSwordOfPowerDanHeMan ReactSwordOfProtectionDanAdam ReactSwordOfProtectionDanHeMan
        SelectAltBrickell01 SelectAltBrickell02 SelectAltDanMasked01 SelectAltDanMasked02 SelectAltDarkAdora01 SelectAltDarkAdora02
        SelectBeastHandlerFishLarge01 SelectBeastHandlerFishMedium02 SelectBrickell01
        SelectBrickell02 SelectBrickell03 SelectBrickell04 SelectBrickell05 SelectBrickell06 SelectDanMasked01 SelectDanMasked02
        SelectDanMasked03 SelectDanMasked04 SelectDanMasked05 SelectDanMasked06 SelectDarkAdora01 SelectDarkAdora02
        SelectDarkAdora03 SelectDarkAdora04 SelectDarkAdora05 SelectDarkAdora06 SelectPatMaxLvl01 SelectPatMaxLvl02
        SelectPatMaxLvl03 SelectPatMaxLvl04 SelectPatMaxLvl05 SelectPatMaxLvl06 SpellbookOpenCorvus01 SpellbookOpenCorvus02
        SwapGrenadesRosaliaVO02 SwapLaserRosaliaVO01 UIGlint UIMerged UIPaper01 UIPropSmallGlitch02 UIRestoreHealth01 UITick01
        UpgradeDanMaskedMaxLevel UpgradeDarkRoboSunGodAlt UpgradeMaxLevelBrickell UpgradeParagonBombShooterFF
        UpgradeParagonDartMonkeyFF UpgradeParagonIceFF UpgradeParagonMonkeyAceFF UpgradeParagonSpactoryFF UpgradeParagonSubFF
        UpgradeParagonTackFF UpgradeParagonWizardFF UpgradeSniperParagonFF UpgradeSunGod3Fast ZomgWarningDarkAdora";

    /// What `every_tower_says_its_lines` and the recordings don't reach, each through the game's own entry point (place, power, item,
    /// ability, selection, sale, merge, paragon): which clips are heard, into the sound log too. Run by hand, RRBTD6_GAME_JSON=<game.json>
    /// with its powers.json beside it. Golden Bloons are not in this version, so theirs (HitGolden, PopGolden, SpawnGolden) are not asked for, nor PlacePatMaxLvl:
    /// only Pat Fusty's level 20 model has it for its placing, and no hero is ever placed at level 20. (PlaceMonkeyMud likewise: the 0-0-2 Portable Lake Pro's, placed as a 0-0-0; and
    /// PlaceBeastHandlerDinoSmall02 and SelectBeastHandlerFishMedium01, upgrades to a first beast, which isn't out yet: `a_beast_grown_is_heard`.)
    #[test]
    #[ignore = "needs RRBTD6_GAME_JSON; some minutes"]
    fn the_rarer_sounds_are_heard() {
        use super::super::tests_support::place_near;
        type Heard = std::collections::BTreeSet<String>;
        let path = std::env::var("RRBTD6_GAME_JSON").expect("RRBTD6_GAME_JSON");
        let read = |p: &str| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap() };
        let mut j = read(&path);
        let powers = read(&path.replace("game.json", "powers.json"));
        // (The test map has little water: those towers go on land.)
        for tower in j["towers"].as_object_mut().unwrap().values_mut() {
            tower["areas"] = serde_json::json!([2, 1]);
        }
        for tier in j["tower_tiers"]["BeastHandler"]["tiers"].as_object_mut().unwrap().values_mut() {
            for pet in tier["pets"].as_array_mut().unwrap() {
                pet["areas"] = serde_json::json!([2, 1]);
            }
            for a in tier["attacks"].as_array_mut().unwrap() {
                if a["random_pos"].is_object() { a["random_pos"]["water"] = false.into(); }
            }
        }
        let mut d: crate::data::GameData = serde_json::from_value(j.clone()).unwrap();
        d.mode = String::new();
        let new = |fast: bool| {
            let mut g = Game::new(d.clone());
            (g.cash, g.lives, g.sandbox) = (1e12, 1e9, true);
            g.snd.fast = fast;
            g
        };
        // (None: no spot, or not allowed.)
        let put = |g: &mut Game, def: usize, d: f32| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| place_near(g, def, d))).ok();
        let at = |g: &Game, id: u64| g.towers.iter().position(|t| t.id == id);
        let def = |g: &Game, n: &str| g.tower_defs.iter().position(|x| x.0 == n).unwrap();
        fn run(g: &mut Game, frames: usize, heard: &mut Heard) {
            for _ in 0..frames {
                heard.extend(g.sfx.drain(..).map(|s| s.name));
                g.step();
            }
            heard.extend(g.sfx.drain(..).map(|s| s.name));
        }
        // Every ability of tower `id`, however it is aimed, with bloons about.
        let use_all = |g: &mut Game, id: u64, other: u64, secs: usize, heard: &mut Heard| {
            let Some(t) = at(g, id) else { return };
            let names: Vec<String> = g.tier(t).map_or(Vec::new(), |x| x.abilities.iter().map(|a| a.name.clone()).collect());
            for n in names {
                for kind in ["Red", "Ceramic", "Moab", "Bad"] {
                    g.sandbox_spawn(kind, false, false, false, 5, 0.3);
                }
                run(g, 240, heard);
                let Some(t) = at(g, id) else { return };
                g.towers[t].ability_cd.clear();
                let (p, o) = (g.towers[t].pos, at(g, other));
                let spot = g.tier(t).and_then(|x| x.abilities.iter().find(|a| a.name == n)).is_some_and(|a| a.darkshift.is_some()) || g.ability_targets_point(&n);
                let plain = !spot && g.own_ability(t, &n);
                if !plain && !o.is_some_and(|o| g.own_ability_on(t, &n, o)) {
                    for k in 0..240 {
                        let (r, q) = (15.0 + k as f32 * 0.5, k as f32 / 12.0 * std::f32::consts::TAU);
                        if k == 239 { eprintln!("not used: {n} of {}", g.tower_defs[g.towers[t].def].0); }
                        if at(g, id).is_none_or(|t| g.own_ability_at(t, &n, [p[0] + r * q.dcos(), p[1] + r * q.dsin()])) {
                            break;
                        }
                    }
                }
                // (What it drops, the cursor picks up.)
                for _ in 0..secs {
                    run(g, 30, heard);
                    g.cursor = g.projectiles.iter().find(|p| p.spec.cash.as_ref().is_some_and(|c| c.pickup.is_some())).map(|p| p.pos);
                    run(g, 30, heard);
                }
            }
        };
        let select = |g: &mut Game, id: u64, times: usize, heard: &mut Heard| {
            for _ in 0..times {
                let Some(t) = at(g, id) else { return };
                g.select_voice(t);
                run(g, 150, heard);
            }
        };
        let mut heard = Heard::new();
        // Heroes: all levels, the shops, the lines, each MOAB-class bloon's warning, the abilities; Adora dark too, Dan D transformed.
        let heroes: Vec<String> = j["heroes"].as_array().unwrap().iter().filter_map(|h| h["id"].as_str().map(str::to_owned)).collect();
        for (hero, dark) in heroes.iter().map(|h| (h, false)).chain(heroes.iter().filter(|h| *h == "Adora").map(|h| (h, true))) {
            let mut g = new(false);
            let k = def(&g, hero);
            let Some(t) = put(&mut g, k, 200.0) else { eprintln!("no place: {k}"); continue };
            let id = g.towers[t].id;
            let dart = def(&g, "DartMonkey");
            let Some(o) = put(&mut g, dart, 300.0) else { continue };
            let other = g.towers[o].id;
            let warn = |g: &mut Game, heard: &mut Heard| {
                g.bloons.clear();
                g.pending.clear();
                for kind in ["Moab", "Bfb", "Zomg", "Ddt", "Bad"] {
                    g.start_round();
                    g.voice_warned.clear();
                    g.sandbox_spawn(kind, false, false, false, 1, 0.0);
                    run(g, if kind == "Bad" { 900 } else { 240 }, heard);
                }
                g.bloons.clear();
                g.pending.clear();
            };
            select(&mut g, id, 14, &mut heard);
            warn(&mut g, &mut heard);
            for _ in 0..20 {
                let Some(t) = at(&g, id) else { break };
                g.shop_sound(t);
                run(&mut g, 1, &mut heard);
                let Some(t) = at(&g, id) else { break };
                let was = g.towers[t].tiers[0];
                for _ in 0..4000 {
                    if g.towers[t].tiers[0] != was { break; }
                    g.add_hero_xp(t, 100.0);
                }
                run(&mut g, 60, &mut heard);
                if [3, 7, 10, 20].contains(&(was + 1)) {
                    if let Some(t) = at(&g, id).filter(|_| dark) { g.towers[t].vengeful = true; }
                    use_all(&mut g, id, other, 12, &mut heard);
                }
            }
            if let Some(t) = at(&g, id).filter(|_| dark) { g.towers[t].vengeful = true; }
            for _ in 0..3 {
                select(&mut g, id, 20, &mut heard);
                warn(&mut g, &mut heard);
                // (Dan D is another tower while his ability lasts.)
                if let Some(t) = at(&g, id).filter(|_| hero == "DanDMonke") {
                    g.towers[t].ability_cd.clear();
                    let n = g.tier(t).and_then(|x| x.abilities.iter().find(|a| a.morph_self.is_some()).map(|a| a.name.clone()));
                    if let Some(n) = n { g.own_ability(t, &n); }
                    warn(&mut g, &mut heard);
                }
            }
            // Obyn's trees are full after 2500 of cash.
            if hero == "ObynGreenfoot" {
                if let Some(t) = at(&g, id) { g.towers[t].ability_cd.clear(); g.own_ability(t, "Wall of Trees"); }
                for _ in 0..4 { g.sandbox_spawn("Bfb", false, false, false, 20, 0.2); run(&mut g, 60 * 25, &mut heard); }
            }
            if hero == "Rosalia" {
                for b in [true, false].into_iter().cycle().take(40) {
                    if let Some(t) = at(&g, id) { g.swap_weapon(t, b); }
                    run(&mut g, 30, &mut heard);
                }
            }
            // Geraldo's shelves.
            for i in 0..if hero == "Geraldo" { g.geraldo_items().len() } else { 0 } {
                let c = g.track.pos(250.0);
                for k in 0..80 {
                    let (r, q) = (k as f32, k as f32 / 12.0 * std::f32::consts::TAU);
                    if g.use_item(i, [c[0] + r * q.dcos(), c[1] + r * q.dsin()]) { break; }
                }
                run(&mut g, 30, &mut heard);
            }
            for _ in 0..if hero == "Geraldo" { 3 } else { 0 } {
                g.start_round();
                run(&mut g, 60 * 40, &mut heard);
            }
        }
        // Powers: the plain ones, then the towers among them on each path, to the end of their time.
        for (id, p) in powers.as_object().unwrap() {
            for path in 0..3 {
                let mut g = new(false);
                let dart = def(&g, if id.starts_with("BananaFarmer") { "BananaFarm" } else { "DartMonkey" });
                let Some(o) = put(&mut g, dart, 300.0) else { continue };
                let other = g.towers[o].id;
                g.sandbox_spawn("Moab", false, false, false, 2, 2.0);
                run(&mut g, 200, &mut heard);
                let before: Vec<u64> = g.towers.iter().map(|t| t.id).collect();
                let c = g.track.pos(200.0);
                let used = (0..140).any(|k| {
                    let (r, q) = (k as f32 * 0.5, k as f32 / 12.0 * std::f32::consts::TAU);
                    g.use_power(id, &p["behaviors"], [c[0] + r * q.dcos(), c[1] + r * q.dsin()])
                });
                if !used { eprintln!("not used: {id}"); }
                run(&mut g, 120, &mut heard);
                let Some(tid) = g.towers.iter().find(|t| !before.contains(&t.id) && t.sub.is_none()).map(|t| t.id) else { break };
                for _ in 0..4 {
                    use_all(&mut g, tid, other, 6, &mut heard);
                    if let Some(t) = at(&g, tid) {
                        g.link_button_sound("Link");
                        if let Some(o) = at(&g, other) { g.regrow_link(t, o); }
                        g.recharge(t);
                        g.upgrade(t, path);
                    }
                    run(&mut g, 30, &mut heard);
                }
                if let Some(t) = at(&g, tid) {
                    let p = g.towers[t].pos;
                    g.tech_spawn_at(t, [p[0] + 20.0, p[1]]);
                    run(&mut g, 10, &mut heard);
                }
                // (A sub-tower of its may be sold like any.)
                if let Some(s) = g.towers.iter().position(|x| x.sub.is_some()) { g.sell(s); }
                for _ in 0..12 {
                    g.start_round();
                    run(&mut g, 60 * 12, &mut heard);
                    if let Some(t) = at(&g, tid) { g.recharge(t); }
                    g.bloons.clear();
                    g.pending.clear();
                }
            }
        }
        // Each tower at a path's end (Super Monkey, Heli, Sub, Engineer, Beast Handler...) in fast forward, and its Paragon.
        for kind in ["SuperMonkey", "HeliPilot", "MonkeySub", "EngineerMonkey", "BeastHandler", "Druid"] {
            for path in 0..3 {
                let mut g = new(true);
                let k = def(&g, kind);
                let Some(o) = put(&mut g, k, 300.0) else { continue };
                let other = g.towers[o].id;
                for _ in 0..5 { g.upgrade(o, path); run(&mut g, 20, &mut heard); }
                let Some(t) = put(&mut g, k, 200.0) else { eprintln!("no place: {k}"); continue };
                let id = g.towers[t].id;
                for _ in 0..5 {
                    if let Some(t) = at(&g, id) { g.upgrade(t, path); }
                    run(&mut g, 20, &mut heard);
                }
                use_all(&mut g, id, other, 20, &mut heard);
                if let (Some(a), Some(b)) = (at(&g, id), at(&g, other)) {
                    g.merge_beast(a, 0, b);
                    if kind == "MonkeySub" {
                        g.set_target(a, TargetMode::Submerge);
                        g.set_target(a, TargetMode::First);
                    }
                }
                run(&mut g, 600, &mut heard);
                while let Some(s) = g.towers.iter().position(|x| x.sub.is_some() && kind == "EngineerMonkey") {
                    let n = g.towers.len();
                    g.sell(s);
                    if g.towers.len() == n { break; }
                }
                run(&mut g, 2, &mut heard);
            }
        }
        // The dark temple: 2-0-5 sacrifices, an anti-bloon and a legend beside it.
        for (kind, def_tower) in g_paragons(&new(true)) {
            for fast in [false, true] {
                let mut g = new(fast);
                for p in 0..3 {
                    let Some(t) = put(&mut g, def_tower, 150.0 + 100.0 * p as f32) else { continue };
                    let id = g.towers[t].id;
                    for _ in 0..5 { if let Some(t) = at(&g, id) { g.upgrade(t, p); } }
                }
                run(&mut g, 400, &mut heard);
                let ids: Vec<u64> = g.towers.iter().filter(|t| t.sub.is_none()).map(|t| t.id).collect();
                if !(0..g.towers.len()).any(|t| g.towers[t].sub.is_none() && g.buy_paragon(t, 0.0)) { eprintln!("no paragon: {kind}"); }
                run(&mut g, 400, &mut heard);
                if kind == "SniperMonkey" {
                    for id in ids.iter().flat_map(|id| [*id; 10]) { use_all(&mut g, id, id, 25, &mut heard); }
                }
            }
        }
        // The Vengeful Sun God, its sacrifices taken as given: a 5-0-0, then a 0-5-0 and a 0-0-5.
        for fast in [false, true] {
            let mut g = new(fast);
            let k = def(&g, "SuperMonkey");
            let mut god = 0;
            for p in 0..3 {
                let Some(t) = put(&mut g, k, 250.0) else { continue };
                let id = g.towers[t].id;
                if p == 0 { god = id; }
                for _ in 0..5 {
                    if let Some(t) = at(&g, id) { g.upgrade(t, p); }
                    run(&mut g, 20, &mut heard);
                }
            }
            let now = g.sim_elapsed;
            g.logic.vengeful_due.push((god, now + 1));
            run(&mut g, 60, &mut heard);
            if !g.towers.iter().any(|t| t.vengeful) { eprintln!("no Vengeful Sun God: {:?}", g.towers.iter().map(|t| t.tiers).collect::<Vec<_>>()); }
        }
        // The lines a skin has for another: whoever they answer stands there in it.
        let names: Vec<String> = new(false).tower_defs.iter().map(|x| x.0.clone()).collect();
        for (n, name) in names.iter().enumerate() {
            let react = { let mut g = new(false); put(&mut g, n, 200.0).map_or(Vec::new(), |t| g.tier_sounds(t).react) };
            for [kind, skin, line, alt] in react {
                for dark in [false, true] {
                    if dark && alt.is_empty() { continue; }
                    let mut g = new(false);
                    let Some(k) = g.tower_defs.iter().position(|x| x.0 == kind) else { continue };
                    let Some(o) = put(&mut g, k, 320.0) else { eprintln!("no place: {kind}"); continue };
                    g.towers[o].vengeful = dark;
                    let oid = g.towers[o].id;
                    // (Of two heroes, one is another player's: co-op.)
                    if g.hero_def(n).is_some() && g.hero_def(k).is_some() {
                        coop_pair(&mut g, oid, &skin);
                    } else {
                        g.hero_skin = Some(skin.clone());
                    }
                    g.sfx.clear();
                    let c = g.track.pos(150.0);
                    for r in 0..200 {
                        let (r, q) = (18.0 + r as f32 * 0.4, r as f32 / 12.0 * std::f32::consts::TAU);
                        if g.place(n, [c[0] + r * q.dcos(), c[1] + r * q.dsin()]) { break; }
                    }
                    let _ = oid;
                    let want = if dark { &alt } else { &line };
                    if !g.sfx.iter().any(|s| s.name == *want) { eprintln!("no answer: {name} to {kind} {skin} {want}"); }
                    run(&mut g, 2, &mut heard);
                }
            }
        }
        let missing: Vec<&str> = RARE.split_whitespace().filter(|n| !heard.contains(*n)).collect();
        eprintln!("{} clips heard, {} of the rarer ones missing: {missing:?}", heard.len(), missing.len());
        assert!(missing.is_empty());
    }

    /// Co-op of two: the hero standing (`there`) is the second player's in `skin`, what comes next the first's in a skin of his own.
    fn coop_pair(g: &mut Game, there: u64, skin: &str) {
        g.cash = 1000.0;
        g.coop_start_cash(2);
        g.coop_init_cash(vec![0, 1]).unwrap();
        g.coop_wallets.as_mut().unwrap().owners.insert(there, 1);
        g.player_skins = vec![Some("Other".into()), Some(skin.into())];
        g.coop_wallets.as_mut().unwrap().balances.fill(1e9);
        g.coop_actor(0);
    }

    /// The towers with a Paragon.
    fn g_paragons(g: &Game) -> Vec<(String, usize)> {
        g.tower_defs.iter().enumerate().filter(|(d, _)| g.tower_tiers[*d].as_ref().is_some_and(|t| t.paragon.is_some())).map(|(d, x)| (x.0.clone(), d)).collect()
    }

    /// A match with a skinned Quincy on the real data: what is heard names the skin's clips where the skin has a line and the default
    /// where it has none. Run by hand: RRBTD6_GAME_JSON, RRBTD6_SKIN_SWAPS (and RRBTD6_SOUND_LOG for the log).
    /// What a replay never does: a player selects, upgrades and sells. Every tower and hero of the data, its lines into
    /// the sound log (tools/assets/sound_groups.py holds them against the data).
    ///   RRBTD6_GAME_JSON=<game.json> RRBTD6_SOUND_LOG=<file> cargo test every_tower_says_its_lines -- --ignored
    #[test]
    #[ignore]
    fn every_tower_says_its_lines() {
        let path = std::env::var("RRBTD6_GAME_JSON").expect("RRBTD6_GAME_JSON");
        let mut d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        d.mode = String::new();
        let kinds = crate::game::Game::new(d.clone()).tower_defs.len();
        for def in 0..kinds {
            for path in 0..3 {
                let mut g = crate::game::Game::new(d.clone());
                (g.cash, g.lives) = (1e12, 1e9);
                if g.tower_defs[def].1.areas == [1] {
                    continue;
                }
                let t = super::super::tests_support::place_near(&mut g, def, 200.0);
                if t >= g.towers.len() {
                    continue;
                }
                let hero = g.hero_def(def).is_some();
                for _ in 0..if hero { 21 } else { 6 } {
                    for _ in 0..14 {
                        g.select_voice(t);
                        for _ in 0..150 {
                            g.step();
                        }
                    }
                    g.sfx.clear();
                    if hero { let was = g.towers[t].tiers[0]; for _ in 0..4000 { if g.towers[t].tiers[0] != was { break; } g.add_hero_xp(t, 100.0); } } else { g.upgrade(t, path); }
                    for _ in 0..90 {
                        g.step();
                    }
                }
                g.sell(t);
                g.sfx.clear();
                if hero {
                    break;
                }
            }
        }
    }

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
