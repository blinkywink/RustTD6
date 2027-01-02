//! Playable local prototype. Loads data and art extracted from the user's own
//! BTD6 install (local_extracted/, git-ignored) at runtime.
//!
//! Controls: click the Dart Monkey, Bomb Shooter or Tack Shooter in the shop (or press
//! 1 / 2 / 3), click the map to place.
//! Space / Go button = start next round, F = toggle 1x/3x speed, A = auto-start,
//! gear button / Esc = pause screen, Esc = cancel placement, V = toggle 3D / 2D view.

// No console window behind the game (its output still reaches a parent that redirects it).
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(all(windows, not(feature = "mem_count")))]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;
#[cfg(all(windows, feature = "mem_count"))]
#[global_allocator]
static ALLOC: mem_report::count::Counting = mem_report::count::Counting;

mod fast_map;
mod map_clicks;
mod range_mesh;
mod rec_taps;
mod text_check;
mod controller;
mod glide;
mod controller_field;
mod placing;
mod selecting;
mod aiming;
mod pointer_play;
mod boss_event;
mod boss_records;
#[cfg(test)]
mod old_saves_tests;
mod saved_games;
mod presets;
mod packed;
mod review;
mod boss_logic;
mod boss_look;

/// A name -> name index file (models' tiers/index.json, projectiles/index.json, effects/proj_index.json): empty when the file is
/// missing (as before), but a file that exists and doesn't parse prints one error line with the path and the reason instead of
/// quietly becoming empty. A leading BOM (Notepad, PowerShell) is skipped.
fn read_string_index(path: &std::path::Path) -> HashMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path) else { return HashMap::default() };
    match serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text)) {
        Ok(map) => map,
        Err(error) => {
            eprintln!("index file {} could not be read: {error}", path.display());
            HashMap::default()
        }
    }
}

/// The animated snake inside one of the Diamondback's entrance or death effects (models/extra/Diamondback*VFX*): particles.rs plays the
/// effect's systems and flat parts, this its skinned model, with the same Animator (boss_look.rs).
struct SnakeFx {
    id: u64,
    name: String,
    at: [f32; 3],
    yaw: f32,
    start: u64,
    life: f32,
}

/// `SnakeFx::id`s, apart from the bloons'.
const SNAKE_FX: u64 = 1 << 62;

fn is_snake_fx(name: &str) -> bool {
    name.starts_with("DiamondbackPlaceVFX") || name.starts_with("DiamondbackDeathVFX")
}

/// A bloon display's model folder: models/bloons/<name>, or a boss's (models/bosses/<name>), or one
/// of the displays no exporter names (models/extra: the Diamondback's segments in older extractions).
fn bloon_model_dir(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    if name.starts_with("as:") {
        return mod_assets::body(root, name); // a BTD6 mod's: any other of the game's models
    }
    let boss = root.join("models").join("bosses").join(name);
    if boss.join("meta.json").is_file() {
        return boss;
    }
    let bloon = root.join("models").join("bloons").join(name);
    if bloon.join("meta.json").is_file() {
        return bloon;
    }
    // A boss minion's display (Tombstone*, LychMini, UnpoppedArmy*, DreadRockBloon*: models/extra).
    let extra = root.join("models").join("extra").join(name);
    if extra.join("meta.json").is_file() { extra } else { bloon }
}

mod links;
mod trophy_cosmetics;
mod pets;
mod named_monkeys;
mod rejoin_popup;
mod coop_lost;
mod mem_guard;
mod mem_report;
mod model_retire;
mod map_routes;
mod anim;
mod instanced;
mod animation_storage;
mod runtime_anim_export;
mod audio;
mod ui_sound;
mod data;
mod game;
mod modding;
mod official_mods;
mod tied;
mod mod_package;
mod mod_editor;
mod community_mods;
mod mod_updates;
mod mod_merge;
mod mailbox;
mod community_index;
mod card_info;
mod custom_card;
mod nk_maps;
mod mod_icon;
mod mod_assets;
mod mod_runtime;
mod mod_wasm;
mod mod_log;
mod mod_present;
mod mod_refs;
mod mod_schema;
mod mod_wire;
mod mod_commands;
mod mod_helpers;
mod mod_events;
mod mod_status;
mod mod_spawn;
mod mod_input;
mod mod_camera;
mod mod_entities;
mod mod_ui;
mod mod_visual;
mod mod_shaders;
mod graphics_fallback;
mod shader_guard;
mod settings_recovery;
mod save_file;
mod save_threads;
mod mod_maps;
mod custom_maps;
mod custom_map_render;
mod draw_pool;
mod load_work;
mod bench;
mod frame_bench;
mod frame_pacer;
mod frame_parts;
mod platform;
mod custom_picture;
mod sim_thread;
mod lang;
mod lang_ours;
mod presentation_check;
mod round_bench;
mod coop_emotes;
mod coop_game;
mod coop_play;
mod saved_state;
#[cfg(test)]
mod coop_soak;
#[cfg(test)]
mod controller_player;
#[cfg(test)]
mod coop_replay_tests;
#[cfg(test)]
mod determinism_tests;
#[cfg(test)]
mod fuzz_inputs;
#[cfg(test)]
mod mod_hostile_tests;
#[cfg(test)]
mod mod_json_examples_tests;
#[cfg(test)]
mod save_compat_tests;
#[cfg(test)]
mod save_crash_tests;
mod dead_buttons;
mod hero_in_game;
mod hero_skins;
mod hud;
mod particle_noise;
mod particles;
mod unity_rand;
mod frontend;
mod fx;
mod advanced;
#[cfg(not(target_os = "ios"))]
mod discord_ipc;
#[cfg(not(target_os = "ios"))]
mod discord_status;
mod keybinds;
mod settings_migrations;
mod menus;
mod render3d;
mod startup;
mod crash_report;
mod account_ui;
mod local_profile;
mod lifetime;
mod profile_backup;
mod static_map;
mod map_motion;
mod map_props;
mod map_texts;
mod sandbox;
mod temple_popup;
mod tower_abilities;
mod support_popup;
mod welcome_popup;
mod level_up;
mod text_input;
mod insta;
mod insta_collection;
mod challenge_editor;
mod list_scroll;
mod drive;
mod walk;
mod mod_catalog;
mod mod_unpack;
mod coop_mods_popup;
mod geraldo_shop;
mod corvus_spellbook;
mod powers_menu;
mod removable_panel;
mod helper_message;
mod mode_popup;
mod ui;
mod uitree;
mod callouts;
mod coop_end;
mod continue_popup;
mod coop_defeat;
mod tower_xp;
mod perf_overlay;
mod wide_view;

use game::{FPS, Game};
use hud::Hud;
use macroquad::prelude::*;
use crate::fast_map::{HashMap, HashSet};
use std::path::PathBuf;

/// Seconds a Sniper shot's tracer stays visible (stand-in effect).
const TRACER_LIFE: f32 = 0.12;
/// What fast-forward divides a map sound's delays by (its speed, 3, / 2: PlayInteractableAudio, 58.2 @0x1805257c0).
const MAP_SOUND_FAST: f32 = 1.5;
/// Seconds a LineEffectModel beam stays drawn after its shot.
const BEAM_HOLD: f32 = 0.25;

/// A pointer line's start and its end `len` on (an endless one's 400), cut at the first blocker taller than it.
fn pointer_line_ends(game: &Game, l: &game::PointerLine, len: f32) -> ([f32; 2], [f32; 2]) {
    if let Some(at) = l.at {
        return (l.from, at);
    }
    let len = if l.fx.endless { 400.0 } else { len };
    let end = [l.from[0] + l.dir[0] * len, l.from[1] + l.dir[1] * len];
    (l.from, game.blocker_clip(l.from, l.h, end).unwrap_or(end))
}

/// An attack's display (Dartling gun, Super Monkey arm) turns with its own attack; `yaw` is the body's.
fn attack_display_yaw(game: &Game, t: &game::Tower, ai: usize, yaw: f32) -> f32 {
    let turns = game.tier_of(t).and_then(|tr| tr.attacks.get(ai)).is_some_and(|a| a.turn_rate.is_some_and(|r| r < 1e5));
    // RotateToTargetAttackOffset.RotateToStartingPoint (VERIFIED-DECOMP @0x180ddb3f0):
    // before its attack aims, a display rests along up turned by startRotation
    // (Mermonkey 3xx+'s eight tentacles fanned around it, 22.5 + 45 x n);
    // (sin r, -cos r) on the map: real vis_look late scenes, tentacle 8 (337.5) at yaw 202.5.
    // (Only with alwaysIgnore, RotateToTargetAttackOffset.Process 58.2 @0x18110ca30. The Navarch's guns have none: with the
    // ship until their first throw, then as thrown for good, ignoreParentRotationTime 9999999; real
    // va_MonkeyBuccaneer_paragon, all six at yaw 180 in every picture.)
    let with_ship = game.tier_of(t).and_then(|tr| tr.attacks.get(ai)).is_some_and(|a| a.offset_rot.is_some() && a.offset_ignore > 1e5);
    let rest = game.tier_of(t).and_then(|tr| tr.attacks.get(ai)).filter(|_| !with_ship).and_then(|a| a.offset_rot).map(|[_, _, _, r]| {
        let r = r.to_radians();
        (-r.cos()).atan2(r.sin())
    });
    // (A tentacle is turned to its throw's rotation in the throw's step alone: RotateToTargetAttackOffset.Process puts it
    // back to the start each step, VERIFIED-DECOMP 58.2 @0x18110ca30, once ignoreParentRotationFrames are over; real
    // vb_Mermonkey_500, 217.67 at shot 341, 202.33 from 342.)
    let spot = game.tier_of(t).filter(|tr| !tr.base_rotation).and_then(|tr| tr.attacks.get(ai)).filter(|a| a.offset_rot.is_some());
    let aimed = match spot {
        Some(a) => t.offset_throws.iter().find(|x| x.0 == ai as u32 && game.sim_elapsed <= x.1 + (a.offset_ignore * 60.0) as u64).map(|x| (x.2 - 90.0).to_radians()),
        None => t.aims.get(ai).filter(|a| a.1.is_some()).map(|a| a.0),
    };
    on_hull_yaw(&game, t, ai).or((with_ship && aimed.is_none()).then_some(yaw)).unwrap_or_else(|| game::shown_yaw(std::f32::consts::FRAC_PI_2 - if turns || ai == usize::MAX { facing(&game, t) } else { aimed.or(rest).unwrap_or_else(|| t.aims.get(ai).map_or(t.aim, |a| a.0)) }))
}

type AttackIndex=HashMap<String,Vec<(String,[f32;3],usize)>>;
fn tower_metadata(root:&std::path::Path,names:&[String])->(Vec<HashMap<String,String>>,Vec<AttackIndex>){
    let mut tier_index=Vec::new();let mut attack_index:Vec<AttackIndex>=Vec::new();
    let skins=game::hero_skins::load(root);
    for name in names {
        let a: serde_json::Value = std::fs::read_to_string(mod_assets::model(root,name).join("tiers").join("attack.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        attack_index.push(
            a.as_object()
                .map(|o| {
                    o.iter()
                        .map(|(k, v)| {
                            let list = v.as_array().map(|l| {
                                l.iter()
                                    .filter_map(|e| {
                                        let off = e["offset"].as_array().map(|o| [0, 1, 2].map(|i| o.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32)).unwrap_or([0.0; 3]);
                                        // ("attack": -1: an ability's attack display, usize::MAX: drawn only while it runs.)
                                        Some((e["dir"].as_str()?.to_string(), off, e["attack"].as_i64().map_or(0, |a| if a < 0 { usize::MAX } else { a as usize })))
                                    })
                                    .collect()
                            });
                            (k.clone(), list.unwrap_or_default())
                        })
                        .collect()
                })
                .unwrap_or_default(),
        );
        let mut idx: HashMap<String, String> = read_string_index(&mod_assets::model(root,name).join("tiers").join("index.json"));
        if let Some(attacks)=attack_index.last_mut(){hero_skins::add_models(&skins,name,&mut idx,attacks);}
        tier_index.push(idx);
    }
    (tier_index,attack_index)
}

/// The effect inside each of tower `name`'s models: {model folder: effect}.
fn tier_effects(root:&std::path::Path,name:&str)->HashMap<String,String>{
    let mut fx=std::fs::read_to_string(root.join("effects").join(format!("tier_{name}.json"))).ok().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
    hero_skins::add_effects(root,name,&mut fx);
    fx
}

/// The extra model drawn as a Tech Bot's rotating top: the Tech Bot's PlaceableItemTechBot, the Prime's TechBotPro<tiers> (000: TechBotPro).
fn techbot_top(tower: &str, tier_key: &str) -> Option<String> {
    match tower {
        "TechBot" => Some("PlaceableItemTechBot".to_string()),
        "TechBotPrime" => Some(format!("TechBotPro{}", if tier_key == "000" { "" } else { tier_key })),
        _ => None,
    }
}

/// Marks a worn look's name among the tier models' folders (`model_poses`).
const LOOK: &str = "look:";

/// What a tower's plane or helicopter is drawn as (`boost`: while it fires both ways). An Ace Paragon's Goliath Doomship goes by the
/// Paragon's display level, as other Paragons' tops do (displayDegreePaths; real vis_boss_diamondback, degree 100: GoliathDoomshipLvl5).
/// Also the model with the other weapon (P-ROSAGRENADE), or the Spirit's in Aggression.
fn air_display<'a>(game: &'a game::Game, t: &'a game::Tower, boost: bool) -> Option<&'a String> {
    if let Some(d) = game.spirit_look(t) {
        return Some(d);
    }
    let d = game.tier_of(t)?.air.as_ref()?.shown(boost, t.weapon_b)?;
    let level = || {
        let lvl = game.paragon_level(t)?;
        let pd = game.tower_tiers[t.def].as_ref()?.paragon.as_ref()?;
        pd.tops.get(lvl - 1).filter(|_| pd.tops.first() == Some(d))
    };
    Some(level().unwrap_or(d))
}

/// The Druid Paragon's look while Primordial Wrath is on and the Wizard Paragon's while morphed (VERIFIED-DECOMP 58.2 ArcaneMetamorphosis.Morph
/// @0x181147b90, a display mutator until Unmorph): the ability model's displayDegreePaths at the tower's display level.
fn wrath_look(game: &Game, t: &game::Tower) -> Option<String> {
    let displays = match (&t.pab.primordial, &t.pab.metamorphosis) {
        (Some((model, _)), _) => &model.displays,
        (_, Some((model, _))) => &model.displays,
        _ => return None,
    };
    let lvl = game.paragon_level(t)?;
    displays.get(lvl - 1).or(displays.last()).cloned()
}

/// `plain_model_keys` in the looks of the tower's owner.
fn model_keys(game: &Game, t: &game::Tower, idx: &HashMap<String, String>) -> (String, Option<String>) {
    let (key, top) = plain_model_keys(game, t, idx);
    let look = game.look_of(t.id);
    (hero_skins::look_key(idx, key, look), top.map(|k| hero_skins::look_key(idx, k, look)))
}

/// The tier-index keys of tower `t`'s model and, for a Paragon, of its top: the display level's
/// own versions when exported ("paragon3", "paragon_top3"), else the first level's.
fn plain_model_keys(game: &Game, t: &game::Tower, idx: &HashMap<String, String>) -> (String, Option<String>) {
    let Some(lvl) = game.paragon_level(t) else {
        // (A mod's copied crosspath state shows its source's model: `TowerTiers::model_from`.)
        let key = t.tier_key();
        // (Adora's own model as a Sun God, which only her level 20 has.)
        if t.sun_god && idx.contains_key("god") && game.tier_of(t).is_some_and(|x| x.sun_god_look.is_some()) {
            let key = if t.vengeful && idx.contains_key("god_dark") { "god_dark" } else { "god" }.to_string();
            return (hero_skins::key(idx, key, game.worn(t)), None);
        }
        // (The Vengeful True Sun God's: GameData.darkTempleAssetChanges.)
        if t.vengeful && !t.sun_god && t.sub.is_none() && idx.contains_key("555") {
            return ("555".to_string(), None);
        }
        let key = match game.tower_tiers[t.def].as_ref().and_then(|tt| tt.model_from.get(&key)) {
            Some(from) if !idx.contains_key(&key) => from.clone(),
            _ => key,
        };
        return (hero_skins::key(idx, key, game.worn(t)), None);
    };
    let pick = |base: &str| {
        let k = format!("{base}{lvl}");
        if idx.contains_key(&k) { k } else { base.to_string() }
    };
    (pick("paragon"), t.air.is_none().then(|| pick("paragon_top")))
}

/// The models tier `key`'s attacks add on the tower (attack.json); a Paragon's are the same at every degree.
fn attack_displays<'a>(index: &'a AttackIndex, key: &str) -> impl Iterator<Item = &'a (String, [f32; 3], usize)> {
    let first = || match key.split_once('~') {
        Some((_, look)) => index.get(&format!("paragon~{look}")),
        None => index.get("paragon"),
    };
    index.get(key).or_else(|| key.starts_with("paragon").then(first).flatten()).into_iter().flatten()
}

/// Circle shown while placing: TowerModel.range (map-wide towers show their small nominal range).
/// A takedown hook's displays (models/ropes/ropes.json, export_projectile_sorting.py): its size, pivot, and how far
/// ahead of the hook's spot its sprite stands. (The chain has none: its quad is built from the model's numbers.)
#[derive(serde::Deserialize)]
struct RopeDisplay {
    png: String,
    w: f32,
    h: f32,
    pivot: [f32; 2],
    along: f32,
}

fn load_ropes(root: &std::path::Path) -> HashMap<String, (Texture2D, RopeDisplay)> {
    let dir = root.join("models").join("ropes");
    let all: HashMap<String, RopeDisplay> = std::fs::read(dir.join("ropes.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    all.into_iter()
        .filter_map(|(n, r)| {
            let t = Texture2D::from_file_with_format(&std::fs::read(dir.join(&r.png)).ok()?, None);
            t.set_filter(FilterMode::Linear);
            let gl = unsafe { get_internal_gl() }.quad_context;
            gl.texture_set_wrap(t.raw_miniquad_id(), miniquad::TextureWrap::Repeat, miniquad::TextureWrap::Repeat);
            Some((n, (t, r)))
        })
        .collect()
}

/// The MortarTarget marker's size in the 2D debug view: its prefab's Marker sprite, 390 px at 10.8 px per unit.
const MARKER_SIZE: f32 = 390.0 / 10.8;

/// Where the set-point marker goes: the cursor while picking a point, else the selected
/// tower's set point when it is aiming there.
/// A Heli faces its target for a second after attacking, else its heading.
/// A track-following blimp's or boss's way on screen (radians): Bloon.rotation, which lags the path by about two units, as the node shows
/// it (real vq5_Blastapopoulos 4329 to 5409 and vqd_Phayze 1374, up to 12 degrees behind the track at its first corner).
fn bloon_heading(b: &game::Bloon) -> f32 {
    std::f32::consts::FRAC_PI_2 - game::shown_yaw((180.0 - b.rot).to_radians())
}

/// The hover's display yaw: HoverState.heading is the game rotation.y; it flies along
/// (heading - 90) degrees in the clone frame (game.rs hover_apply / FireFromAirUnit.EmitRotation).
fn hover_yaw(h: &game::HoverState) -> f32 {
    game::shown_yaw(std::f32::consts::FRAC_PI_2 - (h.heading - 90.0).to_radians())
}

/// A bloon's look (and the pop star) used for the first time in a match comes one step late: until then the bloon it replaces stays where it
/// was and a new one isn't seen. Later uses are there at once. (Real pictures vb_*, `VN` lines beside the recordings' `B`: 159 of 159 first uses
/// late, 34 of 34 others not.) RRBTD6_NO_FIRSTLOOK: never late.
#[derive(Default)]
struct FirstLooks {
    known: HashSet<usize>,
    pop: bool,
    at: u64,
    shown: HashMap<u64, (usize, [f32; 2])>,
    /// This step's late ones: what they still show, if anything.
    late: HashMap<u64, Option<(usize, [f32; 2])>>,
}

impl FirstLooks {
    /// `bloons`: (id, kind, place) of this drawn frame.
    fn update(&mut self, step: u64, bloons: impl Iterator<Item = (u64, usize, [f32; 2])>) {
        if step == self.at && !self.shown.is_empty() {
            return;
        }
        // (A new match, or one shown from its middle: everything there is there.)
        let fresh = step < self.at || self.at == 0;
        if fresh {
            *self = Self::default();
        }
        self.at = step;
        self.late.clear();
        let (mut shown, mut new) = (HashMap::default(), Vec::new());
        for (id, kind, at) in bloons {
            let before = self.shown.get(&id).copied();
            if !self.known.contains(&kind) {
                new.push(kind);
                if !fresh && before.is_none_or(|b| b.0 != kind) {
                    self.late.insert(id, before);
                }
            }
            shown.insert(id, (kind, at));
        }
        self.known.extend(new);
        self.shown = shown;
        if std::env::var_os("RRBTD6_NO_FIRSTLOOK").is_some() {
            self.late.clear();
        }
    }

    /// Steps the pop star comes late.
    fn pop_wait(&mut self) -> f32 {
        if std::mem::replace(&mut self.pop, true) || std::env::var_os("RRBTD6_NO_FIRSTLOOK").is_some() { 0.0 } else { 1.0 }
    }
}

/// A shot's display used for the first time in a match is loaded first: every shot made meanwhile is seen two steps later, its own time starting
/// then. (Real captures vb_*, displays matched by place, 58.2: 110 of 112 as this says, 93 of 93 later uses there at once.) RRBTD6_NO_SHOTLOAD: never.
#[derive(Default)]
struct ShotLoads {
    ready: HashMap<String, u64>,
    /// Drawn steps so far, and the simulation step of the last.
    count: u64,
    at: u64,
    /// By shot: the count when its display is there.
    late: HashMap<u64, (u64, u64)>,
    /// Displays by name: its number here, and those free to be used again: the age (steps) the last shot of each left it with, the count then, and the steps
    /// it was in use altogether.
    pools: HashMap<String, usize>,
    pool: Vec<Vec<(Option<u64>, u64, u64)>>,
    /// Shots so far.
    made: u64,
    /// By shot: its display's number, the count it came at, the age (steps) that display's last shot ended at (None: made for this shot),
    /// which shot it was, and the steps the display was in use before.
    of: HashMap<u64, (usize, u64, Option<u64>, u64, u64)>,
}

impl ShotLoads {
    /// Before a drawn frame's new shots; true: those of this frame are all there (a new match, or one shown from its middle).
    fn begin(&mut self, step: u64) -> bool {
        let fresh = step < self.at || self.at == 0;
        if fresh {
            *self = Self::default();
        }
        self.count += (step != self.at) as u64;
        self.at = step;
        let now = self.count;
        self.late.retain(|_, l| now < l.1 + 600);
        fresh
    }

    /// The displays of the shots that are gone can be used again (before `begin`: `count` is still the last drawn step). Factory.Tidy
    /// (VERIFIED-DECOMP 58.2 @0x18186f660) goes through the displays in use from the newest to the oldest and puts each at the end of its name's
    /// list, whose last CreateAsync (@0x18186e8f0) takes; DecayPools (@0x18186ec50) destroys those left for 600 steps, looking every 60.
    fn free(&mut self, live: &HashSet<u64>) {
        let now = self.count;
        let mut gone: Vec<_> = self.of.iter().filter(|(uid, _)| !live.contains(uid)).map(|(uid, o)| (o.3, *uid, o.0, o.1, o.2, o.4)).collect();
        gone.sort_unstable_by(|a, b| b.cmp(a));
        for (_, uid, k, from, before, total) in gone {
            self.of.remove(&uid);
            // (One seen in a single picture had no update: its display still has what the shot before left. Real vis_boss_diamondback_skull: the
            // Sun Temples' blasts at the boss, gone a step later, all have the glow of a full flight's end, 240 px across, from 450 on.)
            let age = now.saturating_sub(from);
            self.pool[k].push((if age == 0 { before } else { Some(age) }, now, total + age));
        }
        if now % 60 == 0 {
            for free in &mut self.pool {
                free.retain(|f| now < f.1 + 600);
            }
        }
    }

    /// The age (seconds) its display's last shot ended at, None: made for this one. True Sun God's blast in its first picture: a made one's wide
    /// glow has its prefab scale, a used one's the scale of its last shot's end (edge 195 / 260 px, 300 a step later; real vqd_ set, 53 of 54).
    fn used(&self, uid: u64) -> Option<f32> {
        self.of.get(&uid).and_then(|o| o.2).map(|a| a as f32 / FPS)
    }

    /// How long (seconds) its display was in use for other shots: what its scripts' clocks start with.
    fn before(&self, uid: u64) -> f32 {
        self.of.get(&uid).map_or(0.0, |o| o.4 as f32 / FPS)
    }

    /// A shot seen for the first time, with its display.
    fn add(&mut self, uid: u64, display: &str, wait: u64, fresh: bool) {
        let now = self.count;
        let k = match self.pools.get(display) {
            Some(k) => *k,
            None => {
                self.pool.push(Vec::new());
                self.pools.insert(display.to_string(), self.pool.len() - 1);
                self.pool.len() - 1
            }
        };
        let (before, total) = self.pool[k].pop().map_or((None, 0), |f| (f.0, f.2));
        self.of.insert(uid, (k, now, before, self.made, total));
        self.made += 1;
        let ready = match self.ready.get(display) {
            Some(r) => *r,
            None => *self.ready.entry(display.to_string()).or_insert(if fresh { now } else { now + wait }),
        };
        if ready > now && std::env::var_os("RRBTD6_NO_SHOTLOAD").is_none() {
            self.late.insert(uid, (now, ready));
        }
    }

    /// How many steps late its display came; None: not there yet.
    fn lateness(&self, uid: u64) -> Option<f32> {
        match self.late.get(&uid) {
            Some(&(_, ready)) if self.count < ready => None,
            Some(&(made, ready)) => Some((ready - made) as f32),
            None => Some(0.0),
        }
    }
}

#[test]
fn a_used_display_is_taken_again() {
    let mut l = ShotLoads::default();
    l.begin(40);
    l.add(1, "Blast", 2, false);
    l.add(2, "Blast", 2, false);
    l.begin(41);
    l.free(&[2].into_iter().collect());
    l.add(3, "Blast", 2, false);
    l.add(4, "Blast", 2, false);
    l.add(5, "Dart", 2, false);
    assert_eq!([2, 3, 4, 5].map(|u| l.used(u).is_none()), [true, false, true, true]);
}

/// A shot gone a step after it came leaves its display as it found it.
#[test]
fn a_display_without_an_update_keeps_its_scale() {
    let mut l = ShotLoads::default();
    l.begin(1);
    l.add(1, "Blast", 2, false);
    l.begin(37);
    l.free(&Default::default());
    for (step, uid) in [(38, 2), (39, 3), (40, 4)] {
        l.begin(step);
        l.add(uid, "Blast", 2, false);
        assert_eq!(l.used(uid).map(|a| (a * FPS).round()), Some(1.0));
        l.free(&Default::default());
    }
}

#[test]
fn the_oldest_shots_display_is_taken_first() {
    let mut l = ShotLoads::default();
    for (step, uid) in [(1, 1), (4, 2), (9, 3)] {
        l.begin(step);
        l.add(uid, "Blast", 2, false);
    }
    l.begin(10);
    l.free(&Default::default());
    l.begin(11);
    for uid in [4, 5, 6, 7] {
        l.add(uid, "Blast", 2, false);
    }
    assert_eq!([4, 5, 6, 7].map(|u| l.used(u).map(|a| (a * FPS).round())), [Some(3.0), Some(2.0), Some(1.0), None]);
    // (Each one's scripts go on where they were: 3 drawn steps for the first shot, 1 for the fourth.)
    l.begin(20);
    l.free(&Default::default());
    l.begin(21);
    l.add(8, "Blast", 2, false);
    assert_eq!((l.before(8) * FPS).round(), 4.0);
}

#[test]
fn shots_wait_for_their_display_to_load() {
    let mut l = ShotLoads::default();
    assert!(l.begin(40));
    l.add(1, "Old", 2, true);
    assert_eq!(l.lateness(1), Some(0.0));
    assert!(!l.begin(51));
    l.add(2, "ClusterBomb", 2, false);
    assert_eq!(l.lateness(2), None);
    // (The same step drawn again, as in a pause.)
    l.begin(51);
    assert_eq!(l.lateness(2), None);
    l.begin(52);
    l.add(3, "ClusterBomb", 2, false);
    assert_eq!((l.lateness(2), l.lateness(3)), (None, None));
    l.begin(53);
    l.add(4, "ClusterBomb", 2, false);
    assert_eq!((l.lateness(2), l.lateness(3), l.lateness(4)), (Some(2.0), Some(1.0), Some(0.0)));
    assert!(l.begin(1));
}

#[test]
fn first_looks_come_a_step_late() {
    let mut l = FirstLooks::default();
    let (a, b) = ([0.0, 0.0], [1.0, 0.0]);
    l.update(40, [(1, 7, a), (2, 7, a)].into_iter());
    assert!(l.late.is_empty());
    // The first pop to kind 3, with a child: the old one stands still, the child isn't there.
    l.update(41, [(1, 3, b), (2, 7, b), (5, 3, b)].into_iter());
    assert_eq!((l.late.get(&1), l.late.get(&5), l.late.len()), (Some(&Some((7, a))), Some(&None), 2));
    l.update(42, [(1, 3, b), (2, 3, b), (5, 3, b)].into_iter());
    assert!(l.late.is_empty());
    assert_eq!((l.pop_wait(), l.pop_wait()), (1.0, 0.0));
    // A new match starts over.
    l.update(1, [(1, 7, a)].into_iter());
    assert_eq!(l.pop_wait(), 1.0);
}

/// Where a tower's body looks (map angle): its Rotation, which the game's display always shows (real vb_* pictures: 271 of 271 bodies), not the
/// angle of its newest target. Against 722,099 recorded frames `game_rot` is right in 99.3 %, `angle` in 96.9 %. A tank's hull (its own base
/// rotation) stays with `angle`. RRBTD6_NO_SHOWNROT: `angle` for all.
fn facing(game: &Game, t: &game::Tower) -> f32 {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match t.game_rot {
        // (RotateToMiddleOfTargets turns the display alone, a Robo Monkey's body between its arms' targets: real vb_SuperMonkey_050,
        // body 258, arms 250.)
        Some(r) if !game.tier_of(t).is_some_and(|x| x.base_rotation || x.attacks.iter().any(|a| a.face_middle)) && !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_SHOWNROT").is_some()) => (r - 90.0).to_radians(),
        _ => t.angle,
    }
}

/// The hull under a turret (ChurchillBaseRotation: Churchill, Brickell's ship): its display shows Tower.Rotation, which the base turns by itself
/// (real va_CaptainChurchill_l20 180 -> 185.3 -> 190.3 -> 195.3, va_AdmiralBrickell_l20 180 -> 196.3).
fn hull_yaw(game: &Game, t: &game::Tower) -> Option<f32> {
    // (An Engineer Paragon's legs turn as it throws a sentry, and stay so.)
    let rot = if game.tier_of(t).is_some_and(|x| x.base_rotation) { Some(t.base_rot) } else { t.pab.hull_rot };
    rot.map(|r| game::shown_yaw((180.0 - r).to_radians()))
}

/// What stands on such a hull: a turret turns with it from its last aim; Brickell keeps her throw's rotation for its ignoreParentRotationTime
/// (RotateToTargetAttackOffset), then stands as the ship does.
fn on_hull_yaw(game: &Game, t: &game::Tower, attack: usize) -> Option<f32> {
    let tier = game.tier_of(t).filter(|x| x.base_rotation)?;
    let a = tier.attacks.get(attack)?;
    let rot = if a.offset_rot.is_some() {
        t.offset_aim.filter(|_| game.sim_elapsed <= t.offset_aim_until + 2).unwrap_or(t.base_rot)
    } else if a.turn_body {
        t.game_rot?
    } else {
        return None;
    };
    Some(game::shown_yaw((180.0 - rot).to_radians()))
}

/// A Heli's or plane's body: its movement's own rotation, also while it shoots (real vb_HeliPilot_000: 180 - the recorded HM rotation at every step).
/// A lean of `deg` degrees towards `v` (`Game::flyer_lean`) of a body drawn at `yaw`: the model's pitch and bank, and the yaw to draw it
/// at with them (its rotation is yaw x lean, `tilted` applies pitch, then bank, then yaw).
fn lean_tilt(v: [f32; 2], deg: f32, yaw: f32) -> ((f32, f32, f32), f32) {
    let ((s, c), (sy, cy), m) = (deg.to_radians().sin_cos(), yaw.sin_cos(), v[0].hypot(v[1]).max(1e-6));
    // (The way it leans in its own frame, x to its right and z ahead; the axis is across it.)
    let (x, z) = ((v[0] * cy - v[1] * sy) / m, (v[0] * sy + v[1] * cy) / m);
    let (ax, az) = (z, -x);
    let bank = (az * s).clamp(-1.0, 1.0).asin();
    let pitch = -(ax * s).atan2(c);
    let turn = (-ax * az * (1.0 - c)).atan2(c + ax * ax * (1.0 - c));
    ((pitch, bank, 1.0), yaw + turn)
}

fn heli_yaw(a: &game::AirUnit) -> f32 {
    let yaw = std::f32::consts::FRAC_PI_2 - a.angle;
    // (A banked one gets a whole rotation, not the table's: real vb_MonkeyAce_050 and its kin up to 0.16 degrees off the thirds, no Heli.)
    if a.bank != 0.0 || a.pitch != 0.0 { yaw } else { game::shown_yaw(yaw) }
}

/// Hovering AirUnit (Bloonscrapper x-x-3+) render position, height and heading; before the first
/// simulation tick initializes `hover`, falls back to the tower's own pad position at hover height.
fn hover_pose_of(pos: [f32; 2], game_rot: Option<f32>, hover: Option<&game::HoverState>) -> ([f32; 2], f32, f32) {
    match hover {
        Some(hv) => (hv.pos, if hv.z > 0.0 { hv.z } else { 250.0 }, hv.heading),
        None => (pos, 250.0, game_rot.unwrap_or(0.0)),
    }
}

fn hover_pose(t: &game::Tower) -> ([f32; 2], f32, f32) {
    hover_pose_of(t.pos, t.game_rot, t.hover.as_ref())
}

fn marker_at(game: &Game, picking: Option<usize>, selected: Option<usize>, in_map: bool, mouse: [f32; 2]) -> Option<[f32; 2]> {
    if picking.is_some() {
        return in_map.then_some(mouse);
    }
    let t = selected?;
    if game.is_necro(t) {
        // (Its own TargetGreen effect marks the chosen segment.)
        return None;
    }
    game.shows_point(t).then_some(game.towers[t].point).flatten()
}

/// This process's private memory in MB (Windows; 0 elsewhere), for RRBTD6_TIMING logs.
pub fn private_mb() -> u64 {
    #[cfg(windows)]
    {
        return crate::perf_overlay::private_mb().map(|mb| mb as u64).unwrap_or(0);
    }
    #[cfg(not(windows))]
    0
}

fn placement_radius(game: &Game, def: usize, insta: Option<[u8; 3]>) -> f32 {
    insta.and_then(|t| game.tower_tiers[def].as_ref()?.by_tiers(t)).map_or(game.tower_defs[def].1.range, |t| t.range)
}

/// The range display of a tower (or Insta Monkey) being placed at `at`.
fn placement_range(game: &Game, def: usize, insta: Option<[u8; 3]>, at: [f32; 2], ok: bool) {
    let d = &game.tower_defs[def].1;
    let (r, through, global) = insta
        .and_then(|t| game.tower_tiers[def].as_ref()?.by_tiers(t))
        .map_or((d.range, d.range_through, d.global), |t| (t.range, t.range_through, t.global));
    render3d::range_display(at, r, ok, &range_mesh::shape(game.areas(), at, game.stand_z(at), r, through, global));
}

/// The models of tower `def` in hand: tier 000 (a hero's level 1, "100"), or an Insta Monkey's own tier.
fn in_hand<'a>(game: &Game, index: &'a HashMap<String, String>, def: usize, insta: Option<[u8; 3]>) -> Option<&'a String> {
    let look = game.look_in_hand();
    let own = |key: &str| index.get(&hero_skins::look_key(index, key.to_owned(), look));
    let tier = insta.and_then(|t| {
        let key = format!("{}{}{}", t[0], t[1], t[2]);
        own(&key).or_else(|| own(game.tower_tiers[def].as_ref()?.model_from.get(&key)?))
    });
    let first = || own(&hero_skins::key(index, "100".to_owned(), game.worn_in_hand(def)));
    tier.or(own("000")).or_else(first)
}

/// "DartMonkey" -> "Dart Monkey".
pub fn spaced(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn overlay_mod_visuals(game:&Game,tiers:&mut [HashMap<String,String>],attacks:&mut [AttackIndex]){
    for (i,definitions) in game.tower_tiers.iter().enumerate(){if let Some(definitions)=definitions{
        for (key,model) in &definitions.visuals{
            tiers[i].insert(key.clone(),model.clone());
            // (A BTD6 mod's body: only the tower's own display changes, its attacks' displays stay: Tower.UpdatedModel.)
            if model.starts_with("as:"){continue;}
            tiers[i].remove(&format!("{key}_top"));
            attacks[i].remove(key);
        }
        for (key,arms) in &definitions.arms {
            attacks[i].insert(key.clone(),arms.iter().map(|(attack,model)|(model.clone(),[0.0;3],*attack as usize)).collect());
        }
        // Tier states a mod built (generate_tiers) are drawn as the existing state they look like.
        for (key,from) in &definitions.look_like{
            if tiers[i].contains_key(key){continue;}
            for suffix in ["","_top"]{
                if let Some(model)=tiers[i].get(&format!("{from}{suffix}")).cloned(){tiers[i].insert(format!("{key}{suffix}"),model);}
            }
            if let Some(sources) = definitions.attack_looks.get(key) {
                let mut displays = Vec::new();
                for (source, slot, dest) in sources {
                    for (model, off, _) in attacks[i].get(source).into_iter().flatten()
                        .filter(|(_, _, ai)| *ai == *slot as usize)
                    {
                        displays.push((model.clone(), *off, *dest as usize));
                    }
                }
                if !displays.is_empty() { attacks[i].insert(key.clone(), displays); }
            } else if let Some(display)=attacks[i].get(from).cloned(){
                attacks[i].entry(key.clone()).or_insert(display);
            }
        }
    }}
}

/// Where the extracted game data lives: a `local_extracted` folder next to the exe (portable
/// copies), next to a macOS app bundle (RustTD6.app/Contents/MacOS/<exe>), else in the working
/// directory, else the source tree's (development builds).
/// An app bundle is read-only, and the game saves beside its data. So on iOS the root is a folder in
/// Documents linking to each bundled item; an item it has itself (settings, the profile) stays its own. The
/// bundle's path changes on every install, so the links are made again each launch.
#[cfg(target_os = "ios")]
fn ios_root() -> Option<PathBuf> {
    let bundled = std::env::current_exe().ok()?.parent()?.join("local_extracted");
    let root = PathBuf::from(std::env::var_os("HOME")?).join("Documents").join("local_extracted");
    std::fs::create_dir_all(&root).ok()?;
    for entry in std::fs::read_dir(&bundled).ok()?.flatten() {
        let link = root.join(entry.file_name());
        // A link is replaced; anything else is the player's own file.
        if link.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
            let _ = std::fs::remove_file(&link);
        }
        if !link.exists() {
            let _ = std::os::unix::fs::symlink(entry.path(), &link);
        }
    }
    Some(root)
}

fn root() -> PathBuf {
    #[cfg(target_os = "ios")]
    if let Some(root) = ios_root() {
        return root;
    }
    let has_data = |p: &PathBuf| p.join("game").join("game.json").exists();
    let exe = std::env::current_exe().ok();
    let beside_exe = exe.as_ref().and_then(|e| e.parent().map(|d| d.join("local_extracted")));
    let beside_app = exe.as_ref().and_then(|e| e.ancestors().nth(4).map(|d| d.join("local_extracted")))
        .filter(|_| exe.as_ref().is_some_and(|e| e.ancestors().nth(3).is_some_and(|a| a.extension().is_some_and(|x| x == "app"))));
    let cwd = std::env::current_dir().ok().map(|d| d.join("local_extracted"));
    beside_exe
        .into_iter()
        .chain(beside_app)
        .chain(cwd)
        .find(has_data)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("local_extracted"))
}

/// Opt-in benchmark file overrides never affect ordinary play.
fn benchmark_input(name:&str)->Option<PathBuf>{
    (std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_FRAME_BENCH").is_some())
        .then(||std::env::var_os(name)).flatten().map(PathBuf::from)
}
/// The settings file: local_extracted/settings.json, or in an autotest RRBTD6_SETTINGS (a scratch
/// copy, so a test that picks a mode or hero doesn't change the shared one), or the benchmark's.
fn settings_path(root:&std::path::Path)->PathBuf{
    benchmark_input("RRBTD6_BENCH_SETTINGS")
        .or_else(||std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var_os("RRBTD6_SETTINGS")).map(PathBuf::from))
        .unwrap_or_else(||root.join("settings.json"))
}
fn simulation_path(root:&std::path::Path,relative:impl AsRef<std::path::Path>)->PathBuf{
    benchmark_input("RRBTD6_BENCH_SIM_DIR").unwrap_or_else(||root.to_path_buf()).join(relative)
}
/// The hero a profile plays: the saved one while the game has it, else Quincy (a new profile, or a mod's hero that is gone).
fn pick_hero(saved: Option<&str>, ids: &[&str]) -> Option<String> {
    saved.filter(|s| ids.contains(s)).or_else(|| ids.iter().copied().find(|&i| i == "Quincy")).or_else(|| ids.first().copied()).map(str::to_string)
}
/// `pick_hero` of the saved choice and the heroes under `root`. Every reader of the choice goes through here.
fn chosen_hero(root: &std::path::Path) -> Option<String> {
    let settings = read_settings(root);
    let heroes: Vec<serde_json::Value> = std::fs::read_to_string(root.join("ui/runtime/hero_shop.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    pick_hero(settings["hero"].as_str(), &heroes.iter().filter_map(|h| h["id"].as_str()).collect::<Vec<_>>())
}
#[cfg(test)]
mod hero_choice_tests {
    #[test]
    fn a_profile_always_has_a_hero() {
        let ids = ["Gwendolin", "Quincy", "Sauda"];
        let pick = |s| super::pick_hero(s, &ids);
        assert_eq!(pick(None).as_deref(), Some("Quincy"), "an empty profile");
        assert_eq!(pick(Some("")).as_deref(), Some("Quincy"));
        assert_eq!(pick(Some("ARemovedModsHero")).as_deref(), Some("Quincy"));
        assert_eq!(pick(Some("Sauda")).as_deref(), Some("Sauda"), "the player's choice stays");
        assert_eq!(super::pick_hero(None, &[]), None);
    }
    #[test]
    fn a_new_profiles_hero_for_a_room() {
        // What coop_session puts in PlayerProfile.hero, from a data folder with no settings yet.
        let root = std::env::temp_dir().join(format!("rrbtd6-hero-{}", std::process::id()));
        std::fs::create_dir_all(root.join("ui/runtime")).unwrap();
        std::fs::write(root.join("ui/runtime/hero_shop.json"), r#"[{"id":"Gwendolin"},{"id":"Quincy"}]"#).unwrap();
        let got = super::chosen_hero(&root);
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(got.as_deref(), Some("Quincy"));
    }
}
/// Volume sliders and preferences normally live in local_extracted/settings.json.
fn read_settings(root: &std::path::Path) -> serde_json::Value {
    // (Only an object: `v[key] = value` on anything else panics.)
    std::fs::read_to_string(settings_path(root)).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(serde_json::Value::is_object).unwrap_or(serde_json::json!({}))
}

fn load_settings(root: &std::path::Path) -> Option<[f32; 3]> {
    let v = read_settings(root);
    let three = |key: &str| v[key].as_array().map(|a| [0, 1, 2].map(|i| a.get(i).and_then(|x| x.as_f64()).unwrap_or(1.0).clamp(0.0, 1.0) as f32));
    let volumes = three("volumes")?;
    menus::note_volumes(volumes, three("volumes_unmuted"));
    Some(volumes)
}

/// Updates one key of local_extracted/settings.json, keeping the others.
/// A continued save's mods are for that match only ("continue this match with these mods"): the
/// player's own setup, kept in settings.json "mods_restore" while they're switched, comes back
/// when the match is left (or at the next start, after a crash). True if it was switched.
fn restore_own_mods(root: &std::path::Path) -> bool {
    let settings = read_settings(root);
    let Some(own) = settings.get("mods_restore").filter(|v| !v.is_null()).cloned() else { return false };
    let own: saved_games::ModSetup = serde_json::from_value(own).unwrap_or_default();
    save_setting(root, "mods", serde_json::json!(own.mods));
    save_setting(root, "mod_settings", own.settings);
    save_setting(root, "mods_restore", serde_json::Value::Null);
    save_setting(root, "mods_order", serde_json::Value::Null);
    true
}
fn save_setting(root: &std::path::Path, key: &str, value: serde_json::Value) {
    let mut v = read_settings(root);
    // ("advanced" keeps the keys a newer version saved in it: settings_migrations.rs.)
    settings_migrations::set(&mut v, key, value);
    // Through a temporary file that is on disk first: an interrupted write (power loss, a full
    // disk) keeps the old one.
    if let Err(e) = settings_recovery::write(&settings_path(root), &v) {
        shader_guard::save_failed(e);
    }
}

fn save_settings(root: &std::path::Path, v: [f32; 3]) {
    save_setting(root, "volumes", serde_json::json!(v));
    // (Only needed while something is muted, so a drag writes one setting.)
    let kept = menus::note_volumes(v, None);
    if v.contains(&0.0) { save_setting(root, "volumes_unmuted", serde_json::json!(kept)); }
}

/// Maps exported to local_extracted/maps/ (tools/assets/export_map.py), Monkey Meadow first.
fn map_keys(root: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join("maps"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("map.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.extend(mod_maps::catalog(root).into_keys());
    v.sort_by_key(|k| (k != "tutorial", k.clone()));
    v.dedup();
    v
}

/// The game data with `hero` in the shop's hero slot (the default hero if unknown) on map `map`
/// (game.json's own map if it isn't exported).
/// The models with the profile's Monkey Knowledge applied: game/game_mk.json, built by
/// tools/assets/build_mk.py for the item set its game_mk.key lists. When the key doesn't match the
/// owned items, one rebuild starts in the background (about 20 s, the launcher's Python) and the
/// base models are used until it's done.
/// The last Monkey Knowledge build failed (no Python, a half-done setup, a read-only folder): a
/// co-op start stops waiting for it and says so at once rather than after the whole wait.
static MK_BUILD_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MK_BUILDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How long a match's loading waits for that build. (Under the co-op host's own patience: this player's reason comes first.)
const KNOWLEDGE_WAIT: std::time::Duration = std::time::Duration::from_secs(180);
const _: () = assert!(KNOWLEDGE_WAIT.as_secs() + 30 <= rrbtd6_coop::LOADING.as_secs());
fn knowledge_json(root: &std::path::Path, owned: &std::collections::BTreeSet<String>) -> Option<std::sync::Arc<String>> {
    // (Only while a match loads with it: kept, it held another 44 MB.)
    static CACHE: std::sync::Mutex<Option<(String, std::sync::Weak<String>)>> = std::sync::Mutex::new(None);
    use MK_BUILDING as BUILDING;
    let key: String = owned.iter().map(|k| format!("{k}\n")).collect();
    let on_disk = std::fs::read_to_string(simulation_path(root, "game/game_mk.key")).unwrap_or_default().replace("\r\n", "\n");
    if on_disk == key {
        let mut c = CACHE.lock().ok()?;
        if let Some(j) = c.as_ref().filter(|(k, _)| *k == key).and_then(|(_, j)| j.upgrade()) {
            return Some(j);
        }
        let j = std::sync::Arc::new(packed::read_to_string(&simulation_path(root, "game/game_mk.json")).ok()?);
        *c = Some((key, std::sync::Arc::downgrade(&j)));
        return Some(j);
    }
    if !BUILDING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let install = root.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let script = install.join("tools/assets/build_mk.py");
        let python = [install.join("python/python.exe"), install.join("tools/.venv/Scripts/python.exe"), install.join("python/bin/python3")]
            .into_iter().find(|p| p.is_file()).unwrap_or_else(|| PathBuf::from("python"));
        let items = root.join("game/mk_items.json");
        let list: Vec<&String> = owned.iter().collect();
        if script.is_file() && std::fs::write(&items, serde_json::to_string(&list).unwrap_or_default()).is_ok() {
            MK_BUILD_FAILED.store(false, std::sync::atomic::Ordering::SeqCst);
            let root = root.to_path_buf();
            std::thread::spawn(move || {
                let mut cmd = std::process::Command::new(&python);
                // (No console window: CREATE_NO_WINDOW.)
                #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
                let ok = cmd.arg("-I").arg(&script).arg(&root).arg(&items)
                    .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
                eprintln!("Monkey Knowledge models rebuilt: {ok}");
                MK_BUILD_FAILED.store(!ok, std::sync::atomic::Ordering::SeqCst);
                BUILDING.store(false, std::sync::atomic::Ordering::SeqCst);
                // (The imported BTD6 mods' edits for this Knowledge: official_mods.py.)
                if ok { official_mods::refresh_in_background(&root); }
            });
        } else {
            MK_BUILD_FAILED.store(true, std::sync::atomic::Ordering::SeqCst);
            BUILDING.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }
    None
}

/// knowledge_json for a co-op room's set (none: the plain models), waiting up to `wait` for its build.
/// Err when it isn't ready: the match must not start then. With the plain models this player would be
/// in a different game from the others.
fn room_knowledge(root: &std::path::Path, owned: &std::collections::BTreeSet<String>, wait: std::time::Duration) -> Result<Option<std::sync::Arc<String>>, ()> {
    if owned.is_empty() {
        return Ok(None);
    }
    knowledge_json_wait(root, owned, wait).map(Some).ok_or(())
}
fn knowledge_json_wait(root: &std::path::Path, owned: &std::collections::BTreeSet<String>, wait: std::time::Duration) -> Option<std::sync::Arc<String>> {
    let start = std::time::Instant::now();
    // No build here (no build_mk.py: iOS): nothing to wait for.
    if !root.parent().is_some_and(|p| p.join("tools/assets/build_mk.py").is_file()) {
        return knowledge_json(root, owned);
    }
    loop {
        if let Some(j) = knowledge_json(root, owned) {
            return Some(j);
        }
        if start.elapsed() > wait {
            eprintln!("Monkey Knowledge models not ready");
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        // (A build that failed won't succeed by retrying: the player is told now, before the
        // next try starts another.)
        if MK_BUILD_FAILED.load(std::sync::atomic::Ordering::SeqCst) && !MK_BUILDING.load(std::sync::atomic::Ordering::SeqCst) {
            eprintln!("Monkey Knowledge models not ready: the build failed");
            return None;
        }
    }
}

/// {hero: {skin: {clip: its own}}}.
fn skin_sounds(root: &std::path::Path) -> serde_json::Value {
    std::fs::read(root.join("audio/skin_swaps.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The picked skin of `hero` on `game`, with the sounds it replaces.
fn set_hero_skin(game: &mut game::Game, root: &std::path::Path, hero: Option<&str>) {
    let swaps = skin_sounds(root);
    // RRBTD6_HERO_SKIN=<hero>=<skin>[,<hero>=<skin>...] (test only, needs RRBTD6_AUTOTEST): those, whatever is picked.
    let given = std::env::var_os("RRBTD6_AUTOTEST").and_then(|_| std::env::var("RRBTD6_HERO_SKIN").ok());
    let mut given = given.iter().flat_map(|v| v.split(',')).filter_map(|v| v.split_once('='));
    let (hero, skin) = match given.next() {
        Some((h, s)) => (Some(h), Some(s.to_owned())),
        None => (hero, hero_skin_of(root, hero)),
    };
    let skins = game::hero_skins::load(root);
    game.wear_skin(None, hero, skin.as_deref(), &skins);
    given.for_each(|(h, s)| game.wear_too(h, s, &skins));
    game.set_hero_skin(hero, skin, &swaps);
}

/// The skin picked for `hero` in the heroes menu (settings.json hero_skins): its placed TowerModel's
/// skinName, which FilterInHeroSkinId supports read (Sword of Power, She-Ra). Single player only.
fn hero_skin_of(root: &std::path::Path, hero: Option<&str>) -> Option<String> {
    read_settings(root)["hero_skins"][hero?].as_str().map(str::to_owned)
}

/// Where the tower at `at` of the list with the ids `was` is now. One added since stays where it is.
fn same_tower(was: &[u64], now: &[u64], at: Option<usize>) -> Option<usize> {
    match was.get(at?) {
        Some(id) => now.iter().position(|t| t == id),
        None => at.filter(|&t| t < now.len()),
    }
}
#[cfg(test)]
#[test]
fn the_selection_follows_its_tower() {
    // Sacrificed before it, added after it, gone itself, and one placed this frame.
    assert_eq!(same_tower(&[1, 2, 3, 9], &[9, 10], Some(3)), Some(0));
    assert_eq!(same_tower(&[1, 2], &[1, 2, 3], Some(1)), Some(1));
    assert_eq!(same_tower(&[1, 2], &[1], Some(1)), None);
    assert_eq!(same_tower(&[1, 2], &[1, 2, 3], Some(2)), Some(2));
    assert_eq!(same_tower(&[1, 2], &[1, 2], None), None);
}

/// RRBTD6_AUTOTEST_CLICKS=frame:Name,...: this frame's button, clicked in the next one.
/// `view`: what was drawn, "game" or a menu (coop_play.rs).
fn autotest_click(rel: u32, view: &str) {
    dead_buttons::frame(rel);
    walk::frame();
    let synth = std::env::var("RRBTD6_AUTOTEST_CLICKS").ok().and_then(|v| v.split(',').find_map(|e| {
        let (f, name) = e.split_once(':')?;
        (f.trim().parse::<u32>().ok() == Some(rel)).then(|| name.trim().to_string())
    }));
    if let Some(n) = &synth { eprintln!("autotest click {rel}: {n}"); }
    let (play_click, play_key) = coop_play::press(view);
    uitree::set_synth_click(synth.or(play_click));
    let key = std::env::var("RRBTD6_AUTOTEST_KEYS").ok().and_then(|v| v.split(',').find_map(|e| {
        let (f, name) = e.split_once(':')?;
        (f.trim().parse::<u32>().ok() == Some(rel)).then(|| name.trim().to_string())
    }));
    if let Some(k) = &key { eprintln!("autotest key {rel}: {k}"); }
    keybinds::set_synth_key(key.or(play_key));
    autotest_input(rel);
    controller::scripted(rel);
}

/// RRBTD6_AUTOTEST_INPUT=frame:click@x@y,frame:right@x@y,frame:move@x@y,frame:W*60,...: the mouse
/// and keys as a player's (window pixels), for buttons that aren't the game's own, such as a mod's.
/// A click or key is let go after three frames, or after the number of frames given after '*'.
/// Also frame:wheel@x@y@turns (up is positive), frame:drag@x@y@to_x@to_y*frames and the same as
/// frame:swipe@..., with a finger.
fn autotest_input(rel: u32) {
    use macroquad::autotest::{push, Input};
    static STEPS: std::sync::OnceLock<Vec<(u32, String, u32)>> = std::sync::OnceLock::new();
    let steps = STEPS.get_or_init(|| {
        if std::env::var_os("RRBTD6_AUTOTEST").is_none() { return Vec::new(); }
        std::env::var("RRBTD6_AUTOTEST_INPUT").unwrap_or_default().split(',').filter_map(|step| {
            let (f, what) = step.split_once(':')?;
            let (what, held) = what.split_once('*').map_or((what, 3), |(w, h)| (w, h.parse().unwrap_or(3)));
            Some((f.trim().parse().ok()?, what.trim().to_owned(), held))
        }).collect()
    });
    for (at, what, held) in steps {
        if let Some((kind, v)) = what.split_once('@').filter(|(k, _)| matches!(*k, "wheel" | "drag" | "swipe")) {
            let v: Vec<f32> = v.split('@').filter_map(|p| p.parse().ok()).collect();
            let finger = |phase, x, y| push(Input::Touch { phase, x, y });
            match (kind, &v[..]) {
                ("wheel", &[x, y, turns]) if rel == *at => { push(Input::Move(x, y)); push(Input::Wheel(if cfg!(windows) { turns * 120.0 } else { turns })); }
                (_, &[x, y, to_x, to_y]) if (*at..=*at + *held).contains(&rel) => {
                    use macroquad::miniquad::TouchPhase as T;
                    let t = (rel - *at) as f32 / (*held).max(1) as f32;
                    let (px, py) = (x + (to_x - x) * t, y + (to_y - y) * t);
                    let touch = kind == "swipe";
                    if rel == *at {
                        eprintln!("autotest input {rel}: {what}");
                        if touch { finger(T::Started, px, py) } else { push(Input::Move(px, py)); push(Input::Button { right: false, down: true }) }
                    } else if rel == *at + *held {
                        if touch { finger(T::Moved, px, py); finger(T::Ended, px, py) } else { push(Input::Move(px, py)); push(Input::Button { right: false, down: false }) }
                    } else if touch { finger(T::Moved, px, py) } else { push(Input::Move(px, py)) }
                }
                _ => {}
            }
            continue;
        }
        let (down, up) = (rel == *at, rel == *at + *held);
        if !down && !up { continue; }
        if down { eprintln!("autotest input {rel}: {what}"); }
        let mut parts = what.split('@');
        let kind = parts.next().unwrap_or_default();
        let at: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
        if let [x, y] = at[..] {
            if down { push(Input::Move(x, y)); }
            if kind != "move" { push(Input::Button { right: kind == "right", down }); }
            continue;
        }
        // ("Shift+4": the modifier goes down before the key and up after it.)
        let (shifted, kind) = kind.strip_prefix("Shift+").map_or((false, kind), |k| (true, k));
        let key = match kind {
            "W" => KeyCode::W, "A" => KeyCode::A, "S" => KeyCode::S, "D" => KeyCode::D, "R" => KeyCode::R,
            "1" => KeyCode::Key1, "2" => KeyCode::Key2, "3" => KeyCode::Key3,
            "4" => KeyCode::Key4, "5" => KeyCode::Key5, "6" => KeyCode::Key6, "7" => KeyCode::Key7, "8" => KeyCode::Key8,
            "9" => KeyCode::Key9, "0" => KeyCode::Key0, "Minus" => KeyCode::Minus, "Equal" => KeyCode::Equal,
            "LeftBracket" => KeyCode::LeftBracket, "RightBracket" => KeyCode::RightBracket,
            "Grave" => KeyCode::GraveAccent, "Escape" => KeyCode::Escape, "Space" => KeyCode::Space,
            _ => continue,
        };
        if shifted && down { push(Input::Key { key: KeyCode::LeftShift, down }); }
        push(Input::Key { key, down });
        if shifted && !down { push(Input::Key { key: KeyCode::LeftShift, down }); }
    }
}

/// The menus' part of an automatic run: RRBTD6_PRESENT_SHOTS, RRBTD6_AUTOTEST_CLICKS and
/// RRBTD6_AUTOTEST_PAD, with frames counted from the first one drawn.
fn autotest_menu_frame(path: &str, frames: u32) {
    if std::env::var("RRBTD6_PRESENT_SHOTS").is_ok_and(|v| v.split(',').any(|f| f.trim().parse() == Ok(frames))) {
        get_screen_data().export_png(&format!("{path}.{frames}.png"));
        if std::env::var_os("RRBTD6_AUTOTEST_STOPS").is_some() { controller::tell_stops(); }
    }
    autotest_click(frames, "front");
}

/// The plain game models' text, read for each match it is needed for (kept, it held 44 MB all along).
fn game_text(root: &std::path::Path) -> String {
    std::fs::read_to_string(simulation_path(root, "game/game.json"))
        .expect("The game data (local_extracted/game/game.json) is missing. Start RustTD6 through rrbtd6-launcher.exe: it extracts the data from your BTD6 install.")
}
fn game_data(root: &std::path::Path, json: &str, hero: Option<&str>, map: &str,local_mods:bool) -> data::GameData {
    game_data_with(root,json,hero,map,local_mods,local_mods)
}
/// `own_mods`: the player's enabled mods apply (off for a challenge that brings its own:
/// RuntimeModService.ResolveRunMods @0x18061b6f0 plays only the challenge's, OFFICIAL_MODS.md).
fn game_data_with(root: &std::path::Path, json: &str, hero: Option<&str>, map: &str,local_mods:bool,own_mods:bool) -> data::GameData {
    game_data_for(root,json,hero,map,local_mods,own_mods,None,None,&[])
}
type SoloChallenge = (String, rrbtd6_coop::Challenge, Vec<String>);
/// A match played solo, as it starts and restarts: a challenge's or Custom match's mode and rules decide
/// Monkey Knowledge, and its own mods replace the player's (`forced`: none of the player's either).
/// `knowledge`: the items played with (a saved game's own); None: the profile's.
fn solo_data(root: &std::path::Path, json: &str, hero: Option<&str>, map: &str, challenge: Option<&SoloChallenge>, forced: bool, knowledge: Option<&std::collections::BTreeSet<String>>) -> data::GameData {
    let mods = match challenge.filter(|s| !s.2.is_empty()) {
        Some(s) => modding::match_packages(root, &s.2, &s.1.mod_settings).unwrap_or_else(|e| { shader_guard::toast(format!("Challenge mods not applied: {e}")); Vec::new() }),
        None => Vec::new(),
    };
    game_data_for(root, json, hero, map, true, mods.is_empty() && !forced, challenge.map(|s| (s.0.as_str(), s.1.disable_mk)), knowledge, &mods)
}
/// A solo match's disablePowers rule and its rules' own seed.
fn solo_rules(game: &mut Game, challenge: Option<&SoloChallenge>) {
    if challenge.is_some_and(|s| s.1.disable_powers) {
        game.powers_rule = rrbtd6_coop::POWERS_OFF;
    }
    if let Some(seed) = challenge.and_then(|s| s.1.seed) {
        game.freeplay_seed = seed;
    }
}
/// `rules`: the match's own (mode, disableMK); else the saved difficulty and Monkey Knowledge as owned.
/// `mods`: a challenge's own, on the models with the Knowledge (which replace `json`).
#[allow(clippy::too_many_arguments)]
fn game_data_for(root: &std::path::Path, json: &str, hero: Option<&str>, map: &str,local_mods:bool,own_mods:bool,rules:Option<(&str,bool)>,knowledge:Option<&std::collections::BTreeSet<String>>,mods:&[rrbtd6_coop::ModPackage]) -> data::GameData {
    // Monkey Knowledge: the profile's owned items, in every mode but CHIMPS (as the game's knowledge
    // works); co-op's models come in `json` already (every player's knowledge, the loader above).
    let mode = rules.map_or_else(|| read_settings(root)["mode"].as_str().unwrap_or("Medium").to_string(), |r| r.0.to_string());
    // (A recorded pointer's scenario plays without it, as the recorder does.)
    let disable_mk = rules.is_some_and(|r| r.1) || pointer_play::wanted();
    // (Every player has all Monkey Knowledge, less the items switched off; DEVIATIONS.md.)
    let owned = knowledge.cloned().unwrap_or_else(|| if local_mods { local_profile::playing_knowledge(root) } else { local_profile::get(root).knowledge });
    let mk = (local_mods && !disable_mk && data::game_mode_of(&mode) != "Clicks" && !owned.is_empty()).then(|| knowledge_json(root, &owned)).flatten();
    if std::env::var_os("RRBTD6_AUTOTEST").is_some() { eprintln!("autotest: match mode {mode} knowledge {}", mk.is_some()); }
    let base = json;
    let json: &str = mk.as_deref().map(|s| s.as_str()).unwrap_or(json);
    let shared = modding::room_json(json, mods).unwrap_or_else(|e| { shader_guard::toast(format!("Challenge mods not applied: {e}")); None });
    let json: &str = shared.as_deref().unwrap_or(json);
    let models = modding::local_models(root, json, own_mods, false).unwrap_or_else(|error| {
        shader_guard::toast(format!("Mods not applied: {error}"));
        None
    });
    let mut d = match models {
        Some(modding::prebuilt::Models::Ready(data)) => *data,
        other => {
            let compiled = match &other {
                Some(modding::prebuilt::Models::Json(text)) => Some(text.as_str()),
                _ => None,
            };
            [compiled, Some(json), Some(base)].into_iter().flatten()
                .find_map(|j| serde_json::from_str(j).map_err(|e| eprintln!("game data doesn't load ({e}); trying the plain data")).ok())
                .expect("The game data (local_extracted/game/game.json) doesn't load. Start RustTD6 through rrbtd6-launcher.exe to extract it again.")
        }
    };
    if let Some(h) = hero.and_then(|h| d.heroes.iter().find(|x| x.id == h)).cloned() {
        if let Some(slot) = d.shop.iter_mut().find(|s| s.hero) {
            *slot = h;
        }
    }
    mod_runtime::load_modules(&modding::directory(root), &mut d.mod_scripts);
    boss_event::dress_wave_bosses(root, &mut d);
    // (Mod shaders, presentation only: a shader-only mod doesn't go through the content compile, so the
    // game data stays exactly as it was. A compiled content mod already carries them.)
    if local_mods && d.mod_shaders.is_empty() { d.mod_shaders = modding::shader_decls(root); }
    // The difficulty from settings.json ("mode"), Medium by default.
    d.mode = read_settings(root)["mode"].as_str().unwrap_or("Medium").to_string();
    if let Some(a) = bench::args() { d.mode = a.spec.difficulty.clone(); }
    d.map_difficulty = std::fs::read(root.join("ui/mapset.json")).ok()
        .and_then(|b| serde_json::from_slice::<Vec<serde_json::Value>>(&b).ok())
        .and_then(|rows| rows.into_iter().find(|r| r["id"].as_str().is_some_and(|id| frontend::map_key(id) == map)))
        .and_then(|r| r["difficulty"].as_u64()).map(|x| x as usize);
    // A Ninja Kiwi community custom map (custommap-<code>): built from its downloaded document.
    let mut custom_error: Option<String> = None;
    if let Some(code) = custom_maps::code_of(map) {
        d.map_difficulty = None;
        match custom_maps::load_map(root, &code) {
            // Its picture (custom_map_render.rs) as models/map_<key>, made once, before the map model loads.
            Ok(m) => { custom_map_render::ensure_model(root, map, &code); d.map = m; return d; }
            Err(e) => { eprintln!("custom map {code}: {e}; using the normal map data"); custom_error = Some(e); }
        }
    }
    if let Some(custom)=d.mod_maps.get(map){
        d.map_difficulty = None;
        // (Validated when the mod loaded; one that still doesn't load uses the normal map path.)
        match custom.validate().and_then(|()|serde_json::from_value(custom.data.clone()).map_err(|e|e.to_string())){
            Ok(m)=>{d.map=m;return d;}
            Err(e)=>{eprintln!("custom map {map}: {e}; using the normal map data");custom_error=Some(e);}
        }
    }
    match std::fs::read_to_string(simulation_path(root,PathBuf::from("maps").join(map).join("map.json"))).map(|s| serde_json::from_str(&s)) {
        Ok(Ok(m)) => d.map = m,
        Ok(Err(e)) => { eprintln!("map {map}: map.json doesn't load ({e}); using game.json's map"); d.map_error = Some(custom_error.unwrap_or_else(|| e.to_string())); }
        Err(e) => { eprintln!("map {map}: no map.json ({e}); using game.json's map"); d.map_error = Some(custom_error.unwrap_or_else(|| e.to_string())); }
    }
    d
}

fn win_size() -> (i32, i32) {
    if let Some((w, h)) = std::env::var("RRBTD6_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
        })
    {
        return (w, h);
    }
    if advanced::monitor_size().is_some_and(|[mw, mh]| mw < 1600 || mh < 900) {
        return (1280, 720);
    }
    (1600, 900)
}

/// The window and taskbar icon: RustTD6's own (assets/icon, from the master assets/icon/rusttd6.png
/// by tools/assets/make_icon.py; see DEVIATIONS.md "Language and branding").
fn game_icon() -> Option<miniquad::conf::Icon> {
    Some(miniquad::conf::Icon {
        small: *include_bytes!("../assets/icon/icon16.rgba"),
        medium: *include_bytes!("../assets/icon/icon32.rgba"),
        big: *include_bytes!("../assets/icon/icon64.rgba"),
    })
}

fn conf() -> macroquad::conf::Conf {
    if std::env::args().nth(1).as_deref()==Some("--audit-animation-codec"){
        let args:Vec<_>=std::env::args().collect();
        let result=(||->std::io::Result<()>{
            let root=args.get(2).ok_or_else(||std::io::Error::other("missing models directory"))?;
            let report=args.get(3).ok_or_else(||std::io::Error::other("missing report path"))?;
            let results=animation_storage::audit_candidates(std::path::Path::new(root))?;
            std::fs::write(report,serde_json::to_vec(&results)?)?;Ok(())
        })();
        if let Err(error)=result{eprintln!("codec audit failed: {error}");std::process::exit(1);}
        std::process::exit(0);
    }
    if std::env::args().nth(1).as_deref()==Some("--canonicalize-anims") {
        let Some(path)=std::env::args_os().nth(2) else {eprintln!("missing models directory");std::process::exit(2)};
        match runtime_anim_export::run(std::path::Path::new(&path)) {
            Ok(())=>std::process::exit(0),
            Err(error)=>{eprintln!("animation migration failed: {error}");std::process::exit(1)}
        }
    }
    // A room link opened while the game is running goes to that game; this copy stops.
    let link=links::from_args();
    if let Some(link)=&link{if links::forward(&root(),link){eprintln!("exit: the room link went to the game already running");std::process::exit(0);}}
    // Installed builds enter through the updater even when their EXE is opened directly. After the
    // tool modes above: setup runs this EXE as a tool (--canonicalize-anims) and must get the tool.
    if std::env::var_os("RRBTD6_AUTOTEST").is_none()&&!std::env::args().any(|a|a=="--from-launcher") {
        if let Some(dir)=std::env::current_exe().ok().and_then(|p|p.parent().map(std::path::Path::to_path_buf)) {
            let launcher=dir.join(if cfg!(windows){"rrbtd6-launcher.exe"}else{"rrbtd6-launcher"});
            if dir.join("version.json").is_file()&&launcher.is_file(){
                if std::process::Command::new(launcher).args(link.iter()).current_dir(dir).spawn().is_ok(){eprintln!("exit: the launcher starts the game");std::process::exit(0);}
            }
        }
    }
    #[cfg(not(target_os="ios"))]
    if std::env::var_os("RRBTD6_AUTOTEST").is_none(){crash_report::start_log(&root());}
    let adv = advanced::Advanced::load(&read_settings(&root()));
    let miniquad_conf=Conf {
        window_title: window_title().into(),
        // RRBTD6_WINDOW=WxH overrides the start size (any size works; the map always fits).
        window_width: win_size().0,
        window_height: win_size().1,
        high_dpi: true,
        sample_count: std::env::var("RRBTD6_MSAA").ok().and_then(|v| v.parse().ok()).unwrap_or(adv.msaa.max(1)),
        // Any window shape: render3d::layout frames the map and HUD as the game does.
        platform: miniquad::conf::Platform { window_aspect_ratio:None, swap_interval: Some(if adv.vsync { 1 } else { 0 }), ..Default::default() },
        icon: game_icon(),
        ..Default::default()
    };
    let mut conf:macroquad::conf::Conf=miniquad_conf.into();
    conf.draw_call_vertex_capacity=render3d::vertex_capacity();
    conf
}

/// The window title, with the version (VERSION at the repository root, through build.rs).
/// "58.1.838": the BTD6 version the data came from (major.minor), then our release number (VERSION "0.838").
pub(crate) fn client_version(root: &std::path::Path) -> String {
    let btd6 = std::fs::read_to_string(root.join("game_version.json")).ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["version"].as_str().map(str::to_owned)).unwrap_or_default();
    let btd6 = btd6.split('.').take(2).collect::<Vec<_>>().join(".");
    let release = env!("RRBTD6_VERSION").rsplit('.').next().unwrap_or_default();
    if btd6.is_empty() { env!("RRBTD6_VERSION").to_owned() } else { format!("{btd6}.{release}") }
}

/// "RustTD6 58.1.839": the title bar's text (client_version: the BTD6 version of the data, then our release number).
fn window_title() -> &'static str {
    static TITLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TITLE.get_or_init(|| format!("RustTD6 {}", client_version(&root())))
}

fn apply_display_mode(a: &advanced::Advanced) {
    miniquad::window::set_fullscreen(a.fullscreen);
}

/// Advanced > Window Size: the chosen preset (a windowed window only).
fn apply_window_size(a: &advanced::Advanced) {
    if let (false, Some([w, h])) = (a.fullscreen, a.window_size) {
        // A size chosen on a bigger screen doesn't hang off this one.
        let [w, h] = advanced::monitor_size().map_or([w, h], |[mw, mh]| [w.min(mw), h.min(mh)]);
        // macOS sizes a window in points with the title bar (28) counted in, where
        // request_new_screen_size sends pixels: on a Retina screen that doubled the chosen size.
        // Elsewhere set_window_size takes the client area in physical pixels (miniquad's Windows
        // window is DPI aware), so a size is the monitor's pixels; request_new_screen_size scales
        // by the display scaling first: 1920 x 1080 at 125% opened a 2400 x 1350 window.
        if cfg!(target_os = "macos") {
            miniquad::window::set_window_size(w, h + 28);
        } else {
            miniquad::window::set_window_size(w, h);
        }
        if std::env::var_os("RRBTD6_TIMING").is_some() {
            eprintln!("window size: asked {w} x {h}, dpi scale {}", miniquad::window::dpi_scale());
        }
    }
}

/// Minimized or behind another window, outside autotests (their window is hidden) and co-op
/// (its lockstep pacing).
fn in_background(autotest: bool, coop: bool) -> bool {
    !autotest && !coop && (miniquad::window::is_minimized() || miniquad::window::is_unfocused())
}

/// The frame rate while minimized or unfocused (`pace`).
const BACKGROUND_FPS: u32 = 30;

/// Ends a frame for the Advanced settings: "Show FPS" puts the frame rate in the window title
/// (twice a second; see DEVIATIONS.md), and the "FPS Limit" (0: none) sleeps out the rest of the
/// presentation interval, including submission and swap after this call.
fn pace(frame_t0: std::time::Instant, adv: &advanced::Advanced, pacer: &mut frame_pacer::FramePacer, legacy: bool, background: bool) {
    static SHOWN: std::sync::Mutex<(bool, f64)> = std::sync::Mutex::new((false, 0.0));
    platform::tint_title_bar();
    // (The mod shader watchdog's heartbeat; a match's frame then says whether an override drew.)
    shader_guard::beat_idle();
    if let Ok(mut shown) = SHOWN.lock() {
        let now = get_time();
        if adv.show_fps && now - shown.1 >= 0.5 {
            miniquad::window::set_window_title(&format!("{} - {} FPS", window_title(), get_fps()));
            *shown = (true, now);
        } else if !adv.show_fps && shown.0 {
            miniquad::window::set_window_title(window_title());
            shown.0 = false;
        }
    }
    // Minimized or behind another window: BACKGROUND_FPS at most (the sim still runs in real
    // time; only the redraws nobody sees drop).
    // (Advanced > Limit FPS In Background off: only a minimized window is capped.)
    audio::set_background_muted(adv.mute_background && background);
    let background = background && (adv.background_cap || miniquad::window::is_minimized());
    let cap = if background { if adv.fps_cap == 0 { BACKGROUND_FPS } else { adv.fps_cap.min(BACKGROUND_FPS) } } else { adv.fps_cap };
    // RRBTD6_FPS_LOG: the frame rate and window state once a second (checking the background cap).
    if std::env::var_os("RRBTD6_FPS_LOG").is_some() {
        static LOGGED: std::sync::Mutex<f64> = std::sync::Mutex::new(0.0);
        if let Ok(mut at) = LOGGED.lock() {
            let now = get_time();
            if now - *at >= 1.0 {
                *at = now;
                eprintln!("fps-log: {} fps, minimized {}, unfocused {}, cap {cap}", get_fps(), miniquad::window::is_minimized(), miniquad::window::is_unfocused());
            }
        }
    }
    if !legacy {
        pacer.wait(cap, frame_t0);
        return;
    }
    if cap == 0 {
        return;
    }
    let target = std::time::Duration::from_secs_f64(1.0 / cap as f64);
    let left = target.saturating_sub(frame_t0.elapsed());
    if left > std::time::Duration::from_millis(2) {
        std::thread::sleep(left - std::time::Duration::from_millis(1));
    }
    while frame_t0.elapsed() < target {
        std::hint::spin_loop();
    }
}

async fn tex(path: PathBuf) -> Option<Texture2D> {
    match load_texture(&path.to_string_lossy()).await {
        Ok(t) => {
            t.set_filter(FilterMode::Linear);
            Some(t)
        }
        Err(e) => {
            eprintln!("missing texture {}: {e}", path.display());
            None
        }
    }
}

/// The Heli's display height is 250 (HeliMovement), the sim's 40: the difference, drawn only.
const HELI_DISPLAY_RAISE: f32 = 210.0;
/// A display at `pos` in an air unit's height (250 for planes), moved back along the camera's tilt.
fn in_air(pos: [f32; 2], a: &game::AirUnit) -> [f32; 3] {
    let y = a.height + HELI_DISPLAY_RAISE;
    [pos[0], y, pos[1] - y / 60f32.to_radians().tan()]
}

/// The hand cursor's size in logical pixels (settings.json "cursor_px", f32 bits). The Hotkeys
/// screen sets it from the game's three cursor configs (HotkeysScreen.SetCursorConfig ->
/// Assets.Cursor.Config: frontend::CURSOR_PRESETS) or from our size slider (DEVIATIONS).
static CURSOR_PX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4200_0000);

pub(crate) fn set_cursor_px(px: f32) {
    let (lo, hi) = frontend::CURSOR_RANGE;
    CURSOR_PX.store(px.clamp(lo, hi).to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// The saved cursor size: "cursor_px"; else a "cursor_mode" preset (builds between the two);
/// else Normal.
fn saved_cursor_px(settings: &serde_json::Value) -> f32 {
    let (lo, hi) = frontend::CURSOR_RANGE;
    settings["cursor_px"].as_f64().map(|v| v as f32)
        .or_else(|| settings["cursor_mode"].as_u64().map(|m| frontend::CURSOR_PRESETS[(m as usize).min(2)]))
        .unwrap_or(frontend::CURSOR_PRESETS[0])
        .clamp(lo, hi)
}

/// The hand cursor: its largest source (setup's HandCursorHD / HandCursorDownHD, 4x the game's
/// 76 px softwareXLarge hand; else HandCursor76, else the 64 px hardware one), resized on the CPU
/// to the exact on-screen pixel size (premultiplied Lanczos3) and drawn 1:1 on the pixel grid.
struct Cursors {
    up: Option<image::RgbaImage>,
    down: Option<image::RgbaImage>,
    /// The fingertip, as a fraction of the source's size (the configs' hotspots: (25, 6) of 76).
    hot: [f32; 2],
    cache: Option<(u32, Texture2D, Texture2D)>,
    /// The game's picture of a controller's X, shown where X goes on a card.
    x: Option<Texture2D>,
}

impl Cursors {
    fn load(root: &std::path::Path) -> Cursors {
        let ui = root.join("ui");
        let open = |n: &str| image::open(ui.join(format!("{n}.png"))).ok().map(|i| i.to_rgba8());
        let x = image::open(root.join("sprites/Gamepad/XboxOne_WestButton.png")).ok().map(|i| {
            let i = i.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
            Texture2D::from_rgba8(i.width() as u16, i.height() as u16, &i)
        });
        for (up, down, hot) in [("HandCursorHD", "HandCursorDownHD", [25.0 / 76.0, 6.0 / 76.0]),
                                ("HandCursor76", "HandCursorDown76", [25.0 / 76.0, 6.0 / 76.0]),
                                ("HandCursor", "HandCursorDown", [21.0 / 64.0, 5.0 / 64.0])] {
            if let (Some(u), Some(d)) = (open(up), open(down)) {
                return Cursors { up: Some(u), down: Some(d), hot, cache: None, x };
            }
        }
        Cursors { up: None, down: None, hot: [0.0; 2], cache: None, x }
    }

    fn present(&self) -> bool { self.up.is_some() }

    /// `src` at `n` x `n` pixels: Lanczos3 on premultiplied colour (no dark or light fringe),
    /// back to straight alpha for the default blend.
    fn resized(src: &image::RgbaImage, n: u32) -> Texture2D {
        let mut pm = image::Rgba32FImage::new(src.width(), src.height());
        for (o, p) in pm.pixels_mut().zip(src.pixels()) {
            let a = p[3] as f32 / 255.0;
            *o = image::Rgba([p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a]);
        }
        let r = image::imageops::resize(&pm, n, n, image::imageops::FilterType::Lanczos3);
        let mut bytes = Vec::with_capacity((n * n * 4) as usize);
        for p in r.pixels() {
            let a = p[3].clamp(0.0, 1.0);
            let c = |v: f32| if a > 1e-4 { (v / a).clamp(0.0, 1.0) } else { 0.0 };
            bytes.extend([c(p[0]), c(p[1]), c(p[2]), a].map(|v| (v * 255.0 + 0.5) as u8));
        }
        let t = Texture2D::from_rgba8(n as u16, n as u16, &bytes);
        t.set_filter(FilterMode::Nearest);
        t
    }
}

fn draw_cursor(cursors: &mut Cursors) {
    if menu_background_mode() || no_cursor() { return; }
    let (Some(up), Some(down)) = (cursors.up.as_ref(), cursors.down.as_ref()) else { return };
    let dpi = screen_dpi_scale().max(0.25);
    let px = f32::from_bits(CURSOR_PX.load(std::sync::atomic::Ordering::Relaxed));
    let n = (px * dpi).round().max(1.0) as u32;
    if cursors.cache.as_ref().is_none_or(|c| c.0 != n) {
        cursors.cache = Some((n, Cursors::resized(up, n), Cursors::resized(down, n)));
    }
    let Some((_, tu, td)) = cursors.cache.as_ref() else { return };
    if let (Some(on), Some(x)) = (controller::hint(), &cursors.x) {
        let size = screen_height() * 0.045;
        draw_texture_ex(x, on.x - size * 0.4, on.y - size * 0.4, WHITE, DrawTextureParams { dest_size: Some(vec2(size, size * x.height() / x.width())), ..Default::default() });
    }
    let (mx, my) = controller::hand(mouse_position().into()).into();
    let held = is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right);
    let t = if held { td } else { tu };
    // In physical pixels: the fingertip on the pointer, the image on whole pixels.
    let x = (mx * dpi - cursors.hot[0] * n as f32).round() / dpi;
    let y = (my * dpi - cursors.hot[1] * n as f32).round() / dpi;
    draw_texture_ex(t, x, y, WHITE, DrawTextureParams {
        dest_size: Some(vec2(n as f32 / dpi, n as f32 / dpi)),
        ..Default::default()
    });
}

/// RRBTD6_DEV_KEYS=1: the developer keys F1-F6 (2D/3D view, placement overlay, next map / hero /
/// difficulty, music) work; off by default, so a player can't press them by accident.
fn dev_keys() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_DEV_KEYS").is_some())
}

/// RRBTD6_MENU_BACKGROUND=1: footage mode for the website header. It opens straight on the
/// home island, windowed, with no menu UI, popups or cursor and a fixed window title.
/// RRBTD6_NO_CURSOR: no hand cursor drawn (pictures for the website).
fn no_cursor() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_CURSOR").is_some() || std::env::var_os("RRBTD6_AUTOTEST").is_some())
}
pub(crate) fn menu_background_mode() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_MENU_BACKGROUND").is_some())
}

enum ProjDisplay {
    Sprite { tex: Texture2D, w: f32, h: f32, pivot: [f32; 2] },
    Mesh(render3d::Model),
    /// Every SpriteRenderer of the prefab (export_projectiles.py layers.json).
    Layers(Vec<ProjLayer>),
}

/// One sprite of a layered projectile prefab, in its sprite plane (x across, y along the flight).
struct ProjLayer {
    tex: Texture2D,
    /// Renderer.sortingOrder in its prefab.
    order: f32,
    w: f32,
    h: f32,
    pivot: [f32; 2],
    offset: [f32; 2],
    /// Degrees, plus `spin` degrees per second (CustomRotationSimple).
    angle: f32,
    /// Mirrored in x / y (SpriteRenderer flipX / flipY, or a mirroring parent).
    flip: [bool; 2],
    spin: f32,
    color: [u8; 4],
    /// OffsetTowardsCamera on it or above it: units towards the camera (same place on screen, other depth).
    raise: f32,
    /// Its place along the display's normal in the prefab (sprite_depths.json): decides what is drawn first, as in Unity.
    near: f32,
    /// Its material adds light (the plasma blasts' Sprites-Additive): the material's colour. That shader (a particle
    /// one) doesn't read the SpriteRenderer's own colour (True Sun God's glow stays yellow, the paragon sentry's shot white).
    add: Option<[f32; 4]>,
    /// It faces the camera (ProjSort::facing).
    facing: bool,
    /// The display's first scale animator moves it (sorting.json): the display's own scale counts once more (ProjSort::twice).
    twice: bool,
    /// The scale animators on it and its parents: their curves over `duration`, looping or held at their end.
    scale_anims: Vec<LayerAnim>,
    /// What their nodes' own scales make before the animators' first update (see scale_at).
    rest_scale: Option<f32>,
    /// CustomRotationAnimators on it and its parents: curve, degrees, from a random angle.
    turns: Vec<(LayerAnim, f32, bool)>,
    /// CustomRotationSimple's starting angle: random between these.
    spin_from: [f32; 2],
    frames: Option<LayerFrames>,
    /// A colour animator (UnpoppedArmyBloon's glow fades out in 0.3 s): Color.Lerp(from, to,
    /// curve) replaces the renderer's colour.
    color_anim: Option<(LayerAnim, [f32; 4], [f32; 4])>,
}

struct LayerAnim {
    duration: f32,
    keys: Vec<(f32, f32, f32, f32)>,
    looping: bool,
}

/// CustomSpriteFrameAnimator (58.2 Update @0x18186b0c0): the sprite's pictures at `fps`, in turn or each at random.
struct LayerFrames {
    pics: Vec<Texture2D>,
    fps: f32,
    looping: bool,
    random: bool,
    random_start: bool,
}

/// A number in 0..1 for a display's `n`th random choice (Unity's own Random in the game: another each run).
fn look_chance(seed: u64, n: u64) -> f32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ n.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ (h >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

impl ProjLayer {
    /// `scale`: the display's own, which its first scale animator counts once more. A display made this step hasn't had an update yet: its nodes
    /// have the prefab's scales (real vb_SuperMonkey_500 at 263, the newest blast's glow: 0.5 of its sprite, not 0.499 x 1.53). One used
    /// before (`used`) still has those its last shot ended with (`ShotLoads::used`).
    fn scale_at(&self, age: f32, scale: f32, used: Option<f32>) -> f32 {
        let first = age < 0.99 / FPS && !self.scale_anims.is_empty();
        if let Some(rest) = self.rest_scale.filter(|_| first && used.is_none()) {
            return rest;
        }
        let age = used.filter(|_| first).unwrap_or(age);
        self.scale_anims.iter().map(|a| a.at(age)).product::<f32>() * if self.twice { scale } else { 1.0 }
    }
    /// Degrees it has turned by itself.
    fn turned_at(&self, age: f32, seed: u64) -> f32 {
        let from = self.spin_from[0] + (self.spin_from[1] - self.spin_from[0]) * look_chance(seed, 0);
        from + self.spin * age + self.turns.iter().map(|(a, d, r)| a.at(age) * d + if *r { (look_chance(seed, 1) * 360.0).floor() } else { 0.0 }).sum::<f32>()
    }
    /// (An additive material's particle shader doesn't read the renderer's colour.)
    fn color_at(&self, age: f32) -> [u8; 4] {
        if self.add.is_some() {
            return [255; 4];
        }
        self.color_anim.as_ref().map_or(self.color, |(an, from, to)| {
            let t = an.at(age).clamp(0.0, 1.0);
            std::array::from_fn(|c| ((from[c] + (to[c] - from[c]) * t).clamp(0.0, 1.0) * 255.0) as u8)
        })
    }
    fn tex_at(&self, age: f32, seed: u64) -> &Texture2D {
        let Some(f) = self.frames.as_ref().filter(|f| !f.pics.is_empty()) else { return &self.tex };
        let n = f.pics.len();
        let first = if f.random_start { (look_chance(seed, 2) * n as f32) as usize % n } else { 0 };
        let steps = if f.fps > 0.0 { (age * f.fps) as usize } else { 0 };
        &f.pics[if f.random && steps > 0 { (look_chance(seed, 2 + steps as u64) * n as f32) as usize % n } else if f.looping { (first + steps) % n } else { (first + steps).min(n - 1) }]
    }
    fn animated(&self) -> bool {
        !self.scale_anims.is_empty() || self.color_anim.is_some() || self.frames.is_some()
    }
}

impl LayerAnim {
    /// The curve at `age` seconds (AnimationCurve.Evaluate: Hermite between keys).
    fn at(&self, age: f32) -> f32 {
        let t = if self.duration <= 0.0 { 1.0 } else if self.looping { (age / self.duration).fract() } else { (age / self.duration).min(1.0) };
        let keys = &self.keys;
        match keys.iter().position(|k| k.0 > t) {
            Some(0) => keys[0].1,
            Some(j) => {
                let (a, b) = (keys[j - 1], keys[j]);
                let dt = (b.0 - a.0).max(1e-6);
                let k = (t - a.0) / dt;
                if a.3 >= 1e9 || b.2 >= 1e9 {
                    return a.1;
                }
                let (k2, k3) = (k * k, k * k * k);
                (2.0 * k3 - 3.0 * k2 + 1.0) * a.1 + (k3 - 2.0 * k2 + k) * dt * a.3 + (3.0 * k2 - 2.0 * k3) * b.1 + (k3 - k2) * dt * b.2
            }
            None => keys.last().map_or(1.0, |k| k.1),
        }
    }
}

/// The overlayType of the mutators the simulation makes itself (by mutator id): SlowMaimMoabModel, StripChildrenModel, SyphonModel,
/// CamoBlockZoneModel, the submarine's AddTagToBloonModel, SilasApplyRimeModel (58.2's model values).
fn state_overlay(id: &str) -> Option<&'static str> {
    Some(match id {
        // (MaimBad: a BAD's, a boss' and a Miniboss' own mutator; real vq_Lych, vq_Vortex...: the group's sparks start with each.)
        "SlowMaimMoab" | "MaimBad" => "SniperStun",
        "StripChildren" => "BenjaminTrojan",
        "syphon:cash" => "BenjaminSyphon",
        "CamoBlock" => "CamoBlock",
        "ReactorDamage" => "MonkeySubRadiation",
        "Silas:Rime" => "RimeOverlay",
        _ => return None,
    })
}

/// The overlayTypes a bloon's mutators ask for.
/// (A state the simulation keeps apart from the effects only if the table has its type: an older install's data leaves it out.)
fn overlay_types<'a>(game: &'a Game, b: &'a game::Bloon, now: u64) -> impl Iterator<Item = &'a str> {
    let kept = b.effects.iter().filter(|e| e.overlay.is_empty()).filter_map(|e| state_overlay(&e.id).map(|o| game.worn_overlay(e.owner, o))).chain(b.stage_overlays(now).into_iter().flatten()).filter(|o| game.overlays.contains_key(*o));
    // (Syphon Funding's names its type itself; what a tower's model puts on has its skin's name already.)
    b.effects.iter().map(|e| if *e.id == *"syphon:cash" { game.worn_overlay(e.owner, &e.overlay) } else { &*e.overlay }).filter(|o| !o.is_empty()).chain(kept)
}

/// Sets whose Trophy Store looks the bloons, towers and Powers wear: every player's of the co-op match, in the order of their slots,
/// else one's own. True: the towers' are others now (`hero_skins::add_player_looks`).
fn dress(game: &mut Game, root: &std::path::Path, coop: Option<&rrbtd6_coop::MatchStart>) -> bool {
    let own;
    let mut players: Vec<(u8, &[String])> = match coop {
        Some(c) => c.room.players.iter().map(|p| (p.slot, p.profile.trophies.as_slice())).collect(),
        None => { own = local_profile::enabled_trophy_items(root); vec![(0, own.as_slice())] }
    };
    players.sort_by_key(|p| p.0);
    let towers: Vec<_> = players.iter().map(|p| (coop.map(|_| p.0), p.1)).collect();
    let players: Vec<&[String]> = players.into_iter().map(|p| p.1).collect();
    game.bloon_looks = trophy_cosmetics::BloonLooks::of_players(&game.bloon_looks, root, &players);
    let looks = trophy_cosmetics::MatchLooks::of_players(&game.dress.looks, root, &towers);
    let new = !std::sync::Arc::ptr_eq(&looks, &game.dress.looks);
    if new {
        game.wear_looks(looks);
    }
    new
}

/// The overlay prefabs a bloon shows: GameData.bloonOverlayData's prefab for the bloon's
/// BloonModel.overlayClass under each mutator overlayType it has (AlchemistGold on a Red:
/// RedRubberToGold; without that table: "<class><overlayType>", e.g. WhiteRegrowGlueBasic,
/// MiniLych's LychMini...), one per distinct overlay, lowest displayLayer first.
/// HYPOTHESIS: every distinct overlay it has shows at once. An enabled Trophy Store decal for the
/// bloon's overlay class (`Game::bloon_decal`) is one more, at its BloonDecal.layer.
/// `rig`: a boss's, whose own groups show the types they stand for (Rig::overlay).
fn bloon_overlays(game: &Game, d: &data::BloonDef, b: &game::Bloon, now: u64, rig: Option<&boss_look::Rig>) -> Vec<String> {
    let mut out: Vec<(i32, String)> = Vec::new();
    if d.overlay_class.is_empty() {
        return Vec::new();
    }
    if let Some((layer, name)) = game.bloon_decal(b) {
        out.push((*layer, name.clone()));
    }
    let class = if d.overlay_class == "MiniLych" { "LychMini" } else { d.overlay_class.as_str() };
    for overlay in overlay_types(game, b, now).filter(|o| rig.is_none_or(|r| r.overlay(o).is_none())) {
        let (layer, name) = match game.overlays.get(overlay) {
            Some(o) => match o.assets.get(d.overlay_class.as_str()) {
                Some(n) => (o.layer, n.clone()),
                None => continue,
            },
            None => (0, format!("{class}{overlay}")),
        };
        if !out.iter().any(|(_, n)| *n == name) {
            out.push((layer, name));
        }
    }
    out.sort_by_key(|(l, _)| *l);
    out.into_iter().map(|(_, n)| n).collect()
}

/// A unit step towards the camera (pitched 60 degrees): up, and back along the ground.
const TOWARDS_CAMERA: [f32; 2] = [0.866_025_4, 0.5];

/// How a projectile display is sorted (export_projectile_sorting.py): its Unity sorting layer (0 Default,
/// 1 Ground, 2 Projectiles, 3 Bloons, 5 ProjectilesOverBloons, ... 14 OverlayEffects), its order in the
/// prefab, and each renderer's kind and OffsetTowardsCamera.offset.
#[derive(Default)]
struct ProjSort {
    layer: u8,
    order: i32,
    renderers: Vec<(char, f32)>,
    /// Each sprite's additive material colour (None: drawn normally).
    adds: Vec<Option<[f32; 4]>>,
    /// Each sprite: moved by the display's first CustomScaleAnimator, which is below its root. UnityDisplayNode.set_Scale
    /// (@0x181880c30) also makes the display's scale that animator's RootScale, so it counts twice (True Sun God's glow).
    twice: Vec<bool>,
    /// UnityDisplayNode.isSprite (sprite_displays.json): it faces the camera instead of lying flat.
    facing: bool,
    /// Each sprite's place along the display's normal (sprite_depths.json; empty: all at 0).
    depths: Vec<f32>,
}

/// models/projectiles/sorting.json by display name; empty where the install has none yet (all as layer
/// "ProjectilesOverBloons", the drawing before it).
fn proj_sorting(root: &std::path::Path) -> &'static HashMap<String, ProjSort> {
    static S: std::sync::OnceLock<HashMap<String, ProjSort>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let text = std::fs::read_to_string(root.join("models").join("projectiles").join("sorting.json")).unwrap_or_default();
        let all: HashMap<String, Vec<(char, u8, i32, f32, Option<[f32; 4]>, bool)>> = serde_json::from_str(&text).unwrap_or_default();
        let facing: HashSet<String> = std::fs::read_to_string(root.join("models").join("projectiles").join("sprite_displays.json"))
            .ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let mut deep: HashMap<String, Vec<f32>> = std::fs::read_to_string(root.join("models").join("projectiles").join("sprite_depths.json"))
            .ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        all.into_iter().map(|(name, r)| {
            let facing = facing.contains(&name);
            let depths = deep.remove(&name).unwrap_or_default();
            // (Of what is drawn here; its particle systems have their own layers: the acid puddle's sprite lies under the bloons, its
            // bubbles over them, real vb_Alchemist_005. So do Perma Charge's boomerangs.)
            let top = r.iter().filter(|x| x.0 != 'p').max_by_key(|x| (x.1, x.2)).or_else(|| r.iter().max_by_key(|x| (x.1, x.2))).map_or((0, 0), |x| (x.1, x.2));
            (name, ProjSort { facing, depths, layer: top.0, order: top.1, adds: r.iter().filter(|x| x.0 == 's').map(|x| x.4).collect(), twice: r.iter().filter(|x| x.0 == 's').map(|x| x.5).collect(), renderers: r.into_iter().map(|x| (x.0, x.3)).collect() })
        }).collect()
    })
}

/// Unity draws renderers of one sorting order from the one farthest from the camera to the nearest: a young undead bloon's glow, 2.3 behind
/// the bloon in the prefab, lies under it (real vt_WizardMonkey_005 30, 120). Those equally far keep the order of the file. None: as they are.
fn layers_far_first(layers: &[ProjLayer], heading: f32) -> Option<Vec<usize>> {
    let key = |l: &ProjLayer| (l.order, l.offset, l.raise + l.near * if l.facing { 1.0 } else { TOWARDS_CAMERA[0] }, l.facing);
    far_first(layers.len(), |i| key(&layers[i]), heading)
}

fn far_first(n: usize, of: impl Fn(usize) -> (f32, [f32; 2], f32, bool), heading: f32) -> Option<Vec<usize>> {
    if !(1..n).any(|i| { let (a, b) = (of(i - 1), of(i)); a.0 == b.0 && (a.1 != b.1 || a.2 != b.2) }) {
        return None;
    }
    // How far towards the camera. (A sprite that faces it is as near all over.)
    let near = |i: usize| {
        let (_, o, raise, facing) = of(i);
        let up_screen = heading.sin() * o[1] - heading.cos() * o[0];
        ((raise - if facing { 0.0 } else { up_screen * TOWARDS_CAMERA[1] }) * 1000.0).round()
    };
    let mut all: Vec<usize> = (0..n).collect();
    all.sort_by(|&a, &b| of(a).0.total_cmp(&of(b).0).then(near(a).total_cmp(&near(b))));
    Some(all)
}

#[cfg(test)]
#[test]
fn equal_sprites_draw_far_first() {
    // (Order, offset, raise, facing.) An undead bloon and its glow: both face the camera, the glow 2.3 behind.
    let undead = [(0.0, [0.0, 0.0], 80.0, true), (0.0, [0.0, -1.33], 77.7, true)];
    assert_eq!(far_first(2, |i| undead[i], 0.0), Some(vec![1, 0]));
    // Two that lie flat: the one farther up the screen is farther away.
    let army = [(0.0, [0.0, 0.0], 80.0, false), (0.0, [0.0, -1.33], 80.0, false)];
    let down = -std::f32::consts::FRAC_PI_2;
    assert_eq!(far_first(2, |i| army[i], down), Some(vec![1, 0]));
    assert_eq!(far_first(2, |i| army[i], -down), Some(vec![0, 1]));
    // Side by side: as in the file. The sorting order comes first, and same places need no new order.
    assert_eq!(far_first(2, |i| army[i], 0.0), Some(vec![0, 1]));
    let ordered = [(0.0, [0.0, 0.0], 0.0, false), (1.0, [0.0, -1.33], 0.0, false)];
    assert_eq!(far_first(2, |i| ordered[i], down), None);
}

/// Draws a layered projectile at Unity (x, y, z), flying along `heading` (radians), `age` seconds
/// old. Bigger layers (glows) go first, under the smaller ones.
/// `scale`: the display's own, already applied about its place (ScaledAbout).
fn draw_layers(layers: &[ProjLayer], x: f32, y: f32, z: f32, scale: f32, heading: f32, age: f32, seed: u64, used: Option<f32>, mod_tint: Option<[u8; 3]>) {
    let order = layers_far_first(layers, heading);
    for i in 0..layers.len() {
        let l = &layers[order.as_ref().map_or(i, |o| o[i])];
        let a = heading + (l.angle + l.turned_at(age, seed)).to_radians();
        let (k, color, tex) = (l.scale_at(age, scale, used), l.color_at(age), l.tex_at(age, seed));
        // Sprite-plane offset: x across the flight, y along it.
        let (fx, fz) = (heading.cos(), heading.sin());
        let (rx, rz) = (fz, -fx);
        let (px, pz) = (x + rx * l.offset[0] + fx * l.offset[1], z + rz * l.offset[0] + fz * l.offset[1]);
        // SpriteRenderer flipX / flipY (and a mirroring parent): mirrored about the pivot.
        let (sx, sy) = (if l.flip[0] { -1.0 } else { 1.0 }, if l.flip[1] { -1.0 } else { 1.0 });
        let up = l.raise * TOWARDS_CAMERA[0];
        let color = mod_visual::multiply(color, mod_tint);
        if l.facing {
            let color = l.add.map_or(color, |c| std::array::from_fn(|n| (color[n] as f32 * c[n]).clamp(0.0, 255.0) as u8));
            let dv = pz - z;
            render3d::facing_sprite(tex, [px, y + dv * 0.5 + up + i as f32 * 0.01, z + dv * TOWARDS_CAMERA[0] - l.raise * TOWARDS_CAMERA[1]], l.w * k * sx, l.h * k * sy, l.pivot, [a.cos(), a.sin()], color, l.add.is_some());
            continue;
        }
        if let Some(c) = l.add {
            let color = std::array::from_fn(|n| (color[n] as f32 * c[n]).clamp(0.0, 255.0) as u8);
            render3d::flat_sprite_additive(tex, px, y + up + i as f32 * 0.01, pz - l.raise * TOWARDS_CAMERA[1], l.w * k * sx, l.h * k * sy, l.pivot, [a.cos(), a.sin()], color, false);
            continue;
        }
        render3d::flat_sprite_tinted(tex, px, y + up + i as f32 * 0.01, pz - l.raise * TOWARDS_CAMERA[1], l.w * k * sx, l.h * k * sy, l.pivot, [a.cos(), a.sin()], color);
    }
}

thread_local! {
    /// Mouse buttons a match's mods claim (`mod_input`), under the cursor over the map this frame
    /// (bit 1 << button code): the game's own handling below ignores them.
    static MOD_MOUSE_CLAIMS: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
fn mod_claimed(b: MouseButton) -> bool {
    let bit = match b { MouseButton::Right => 2, MouseButton::Middle => 4, _ => 0 };
    MOD_MOUSE_CLAIMS.with(|c| c.get() & bit != 0)
}
// (These shadow macroquad's for this file: a claimed button is not the game's.)
fn is_mouse_button_pressed(b: MouseButton) -> bool { !mod_claimed(b) && macroquad::input::is_mouse_button_pressed(b) }
#[allow(dead_code)]
fn is_mouse_button_down(b: MouseButton) -> bool { !mod_claimed(b) && macroquad::input::is_mouse_button_down(b) }
#[allow(dead_code)]
fn is_mouse_button_released(b: MouseButton) -> bool { !mod_claimed(b) && macroquad::input::is_mouse_button_released(b) }
/// A screen point for mods' mouse events (`mod_input`): its map position when over the map (as
/// the game's own `in_map` / `mouse_world`), the window position.
fn mod_spot(hud: Option<&Hud>, view: &View, cam: &Camera3D, view3d: bool, vw: f32, vh: f32, x: f32, y: f32) -> rrbtd6_coop::Spot {
    let p = vec2(x, y);
    let at = if view3d { render3d::pick_ground(cam, p, vw, vh).unwrap_or([1e9, 1e9]) } else { view.to_world(p) };
    let over_map = render3d::map_frame(vw, vh).contains(p) && !Hud::layout().shop.contains(p) && Hud::layout().map.contains(p)
        && !hud.is_some_and(|h| h.blocks(p)) && at.iter().all(|v| v.is_finite() && v.abs() <= 4096.0);
    rrbtd6_coop::Spot { at: if over_map { at } else { [0.0, 0.0] }, screen: [x.clamp(0.0, 16384.0), y.clamp(0.0, 16384.0)], over_map }
}

struct View {
    s: f32,
    ox: f32,
    oy: f32,
    zmax: f32,
    xmin: f32,
}

impl View {
    fn new(g: &Game) -> Self {
        let (lo, hi) = g.bounds;
        let frame=render3d::map_frame(screen_width(),screen_height());
        let (w, h) = (frame.w - Hud::panel_px(), frame.h);
        let s = (w / (hi[0] - lo[0])).min(h / (hi[1] - lo[1]));
        Self { s, ox: frame.x+(w - (hi[0] - lo[0]) * s) / 2.0, oy: frame.y+(h - (hi[1] - lo[1]) * s) / 2.0, zmax: hi[1], xmin: lo[0] }
    }
    fn to_screen(&self, p: [f32; 2]) -> Vec2 {
        vec2(self.ox + (p[0] - self.xmin) * self.s, self.oy + (self.zmax - p[1]) * self.s)
    }
    fn to_world(&self, v: Vec2) -> [f32; 2] {
        [(v.x - self.ox) / self.s + self.xmin, self.zmax - (v.y - self.oy) / self.s]
    }
}

/// Scene.PresentThrowawayEffects (VERIFIED-DECOMP 58.2 @0x18187a750): no effect where one of the same started less than 1/3 s ago in the
/// same cell (EffectAreaLimiter.ConvertPosToInt @0x18186de80: 5 x 5 of the 300 x 232 world; vis_supermonkey_000.fx: 38 sparks for 100
/// shots). `at`: x and z as displayed. Marks the cell if free.
fn area_free(cells: &mut HashMap<(String, i32, i32), f32>, fx: &str, at: [f32; 2], now: f32) -> bool {
    let cell = (fx.to_owned(), ((at[0] + 150.0) * 0.2) as i32, ((at[1] + 116.0) * 0.2) as i32);
    if cells.get(&cell).is_some_and(|&t| (0.0..1.0 / 3.0).contains(&(now - t))) {
        return false;
    }
    cells.insert(cell, now);
    true
}

async fn loading_task<F:std::future::Future>(future:F,front:&mut frontend::FrontEnd,hud:&mut Option<Hud>,audio:&mut audio::Audio,cap:u32)->F::Output{
    let mut future=Box::pin(future);
    let target=std::time::Duration::from_secs_f64(1.0/if cap==0{120}else{cap.min(120)} as f64);
    loop{
        let began=std::time::Instant::now();
        let result=future.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop()));
        if began.elapsed().as_millis()>16&&std::env::var_os("RRBTD6_TIMING").is_some(){eprintln!("loading work slice: {:.1} ms {}",began.elapsed().as_secs_f64()*1000.0,std::any::type_name::<F>());}
        if let std::task::Poll::Ready(value)=result{return value;}
        platform::tint_title_bar();
        shader_guard::beat_idle();
        if let Some(h)=hud.as_mut(){front.draw_loading(h);}
        audio.music(get_time());
        let remaining=target.saturating_sub(began.elapsed());if !remaining.is_zero(){std::thread::sleep(remaining);}
        next_frame().await;
    }
}

fn main() {
    // `--version`: prints the release and exits before any window opens or data loads (the AppImage's
    // smoke test in tools/package_appimage.sh).
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("RustTD6 {}", env!("RRBTD6_VERSION"));
        return;
    }
    // `--bench <scenario>`: the performance suite's run (bench.rs), through the autotest path.
    bench::init_env();
    platform::compat_test_env();
    mem_guard::limit_process();
    platform::lock_math();
    // A crash leaves a report in logs/crash-<seconds>.txt (crash_report.rs; the launcher offers it
    // on the next start), and on the main thread a dialog says so (the window would otherwise just
    // disappear). A panic off the main thread, in a loader or the simulation worker, gets a report
    // too and the game goes on where it can.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let saved = crash_report::save(&root(), info);
        default_hook(info);
        // (A mod's call that ran into a bug stops that mod and the game goes on: `mod_runtime::guarded`.)
        if !mod_runtime::in_guarded_call() { platform::crash_dialog(&platform::panic_reason(info), saved.as_deref()); }
    }));
    // Windows: no empty window while the data loads; the startup screens (or the menus, without them) show it.
    if std::env::var_os("RRBTD6_FRONT").is_none() && std::env::var_os("RRBTD6_AUTOTEST").is_none() && !menu_background_mode() {
        platform::hide_window_until_ready();
    }
    // RRBTD6_FORCE_GRAPHICS_FAILURE: the graphics failing at start, to check its message.
    graphics_fallback::forced();
    save_threads::finish_at_exit();
    macroquad::Window::from_config(conf(),presentation_check::wrap(async {
        game_main().await;
        // (Every way the game ends by itself leaves an "exit:" line: a log that just stops means the
        // program was stopped from outside. 2026-12-24: a co-op host the PC's memory guard had ended.)
        eprintln!("exit: the game's main loop ended");
    }));
    save_threads::finish();
}

/// The whole program: start-up, then the loop that handles input, steps the game and draws each picture.
async fn game_main() {
    if std::env::var_os("RRBTD6_MENU_SNAPSHOT_CHECK").is_some(){menus::verify_menu_snapshot();return;}
    platform::tint_title_bar();      // as early as the window exists, not after the loading
    crash_report::note_gpu();        // the graphics card, for a crash report
    let load_t0 = std::time::Instant::now();
    let mark = |what: &str| if std::env::var("RRBTD6_TIMING").is_ok() { eprintln!("load: {what} at {:.0} ms, {} MB", load_t0.elapsed().as_secs_f64() * 1e3, private_mb()) };
    let root = root();
    // SECTION: start-up: settings, saves, texts, window
    // (Before anything reads settings.json: a damaged one is replaced by its newest readable copy.
    // Not for a benchmark's own settings file.)
    if benchmark_input("RRBTD6_BENCH_SETTINGS").is_none() {
        settings_recovery::startup(&settings_path(&root));
    }
    // Settings > Language (lang.rs): every text table and font loaded after this is that language's.
    // (RRBTD6_LANGUAGE=<id>, automatic runs: that language instead of the saved one.)
    let asked = std::env::var("RRBTD6_LANGUAGE").ok().filter(|_| std::env::var_os("RRBTD6_AUTOTEST").is_some()).and_then(|v| v.parse().ok()).and_then(lang::by_id);
    lang::set_active(asked.map_or_else(|| lang::saved(&read_settings(&root)), |l| l.id));
    lang::init(&root.join("text"));
    // (Mod shaders: --safe-mode-shaders, and Safe Mode after a run that stopped responding.)
    shader_guard::startup(&root);
    // The RustTD6 Utility mod older clients installed is gone (built in now; DEVIATIONS.md): its
    // folder and its keys in settings.json.
    modding::remove_old_utility(&root);
    {
        let mut v = read_settings(&root);
        if settings_migrations::drop_old_utility(&mut v) {
            let _ = settings_recovery::write(&settings_path(&root), &v);
        }
    }
    // Mods made with BTD6's own Mod Editor, imported in the background (docs/dev/OFFICIAL_MODS.md).
    official_mods::refresh_in_background(&root);
    uitree::set_loc(menus::load_loc(&root.join("text").join("English.xml")));
    mem_report::on();
    render3d::init_compressed_textures();
    mark("json");
    let mut hero: Option<String> = chosen_hero(&root);
    let mut maps = map_keys(&root);
    // (RRBTD6_MAP=<map>: an autotest's map, over the saved one; also custommap-<code> for a
    // downloaded community map.)
    let env_map = std::env::var("RRBTD6_MAP").ok().filter(|m| maps.iter().any(|k| k == m)
        || custom_maps::code_of(m).is_some_and(|c| custom_maps::folder(&root).join(format!("{c}.json")).is_file()));
    let mut map_key: String = env_map.or_else(|| read_settings(&root)["map"].as_str().filter(|m| maps.iter().any(|k| k == m)).map(String::from)).unwrap_or_else(|| "tutorial".to_string());
    let mut game = Game::new(game_data(&root, &game_text(&root), hero.as_deref(), &map_key,true));
    set_hero_skin(&mut game, &root, hero.as_deref());
    dress(&mut game, &root, None);
    modding::apply_new_sandbox(&root,&mut game,true);
    if benchmark_input("RRBTD6_BENCH_SIM_DIR").is_some()&&benchmark_input("RRBTD6_BENCH_SETTINGS").is_some(){
        eprintln!("frame-bench-inputs: isolated mode={}",game.mode_name);
    }
    mark("audio");
    let mut audio = audio::Audio::new(&root);
    let saved_volumes = load_settings(&root);
    if let Some(v) = saved_volumes {
        audio.sfx_volume = audio::DEFAULT_SFX * v[1];
        audio.voice_volume = audio::DEFAULT_SFX * v[2];
        audio.set_music_volume(audio::DEFAULT_MUSIC * v[0]);
    }

    let mut adv = advanced::Advanced::load(&read_settings(&root));
    if std::env::var_os("RRBTD6_AUTOTEST").is_some() {
        adv.fullscreen = std::env::var("RRBTD6_FULLSCREEN").is_ok_and(|v| v == "1");
    }
    if menu_background_mode() {
        adv.fullscreen = false;
        adv.show_fps = false;
    }
    apply_display_mode(&adv);
    // (Autotests and the menu background keep their own window size.)
    if std::env::var_os("RRBTD6_AUTOTEST").is_none() && !menu_background_mode() {
        apply_window_size(&adv);
    }
    // Read only by the Windows fullscreen check below.
    #[cfg(target_os = "windows")]
    let mut display_pending = true;
    mark("hud");
    let mut hud = Hud::load(&root, &game).await;
    if let Some(h) = hud.as_mut() { h.apply_advanced(&adv); h.menus.match_map = map_key.clone(); }
    let startup_test = std::env::var_os("RRBTD6_STARTUP").is_some();
    // The menu background has no startup screens at all. "Skip Startup Screen" only skips the splash: the loading
    // screen and the title (with Start) still play.
    let mut startup = ((std::env::var_os("RRBTD6_FRONT").is_none() && std::env::var_os("RRBTD6_AUTOTEST").is_none() && !menu_background_mode()) || startup_test).then(|| {
        let version = crate::client_version(&root);
        let mut st = startup::Startup::new(&root, version, None);
        if adv.skip_startup { st.skip_startup(); }
        st
    });
    // Without the HUD's or the main menu's layouts nothing can be shown (not even the window): say so.
    let menu_ok = std::fs::read(root.join("ui/prefabs/MainMenuUI.json")).is_ok_and(|b| serde_json::from_slice::<serde::de::IgnoredAny>(&b).is_ok());
    if (hud.is_none() || !menu_ok) && platform::dialogs_allowed() {
        platform::message_box("RustTD6", &lang::ours("Some of RustTD6's game files are missing or damaged. Run setup again to repair them."), true);
        std::process::exit(1);
    }
    if startup.is_none() { platform::show_window(); }
    macro_rules! boot {
        ($step:expr, $label:expr, $work:expr) => {{
            if let (Some(screen), Some(h)) = (startup.as_mut(), hud.as_mut()) {
                screen.task(h, $step, $label, adv.fps_cap, $work).await
            } else { $work.await }
        }};
    }

    mark("terrain");
    // Bloon sprites (shared ones once) and shop icons, decoded in parallel.
    let sprites: Vec<Option<String>> = game.defs.iter().map(|d| d.display.first().map(|l| l.png.trim_end_matches(".png").to_string()).or(d.sprite.clone())).collect();
    let look_sprite = |d: &data::DamageDisplay| d.display.png.trim_end_matches(".png").to_string();
    // (The bosses' portraits only stand in for a missing model, but they stay among the sprites: where a sprite lies in the atlas decides how
    // the graphics card rounds its colours, up to 3 of 255.)
    let portrait = |s: &str| !s.contains('/');
    let mut uniq: Vec<String> = sprites.iter().flatten().cloned().chain(game.defs.iter().flat_map(|d| d.damage_displays.iter().map(look_sprite))).collect();
    uniq.sort();
    uniq.dedup();
    let sprite_path = |s: &str| if s.starts_with("bloon_displays/") { root.join(format!("{s}.png")) }
        // (A name without its atlas is a boss portrait: ui/boss_ui, tools/assets/export_boss_ui.py.)
        else if portrait(s) { root.join("ui/boss_ui").join(format!("{s}.png")) }
        else { root.join("sprites").join(format!("{s}.png")) };
    let mut paths: Vec<PathBuf> = uniq.iter().map(|s| sprite_path(s)).collect();
    // (58.0 keeps the Power towers' icons, BananaFarmerIcon and CaveMonkeyIcon, with the other
    // Power icons: PowerIcons, not MonkeyIcons.)
    paths.extend(game.tower_defs.iter().map(|(_, d)| {
        // (No icon: an empty path, which decodes to none without a "missing texture" line.)
        if d.icon.is_empty() {
            return PathBuf::new();
        }
        let file = format!("{}.png", d.icon);
        let monkey = root.join("sprites").join("MonkeyIcons").join(&file);
        let power = root.join("sprites").join("PowerIcons").join(&file);
        if !monkey.exists() && power.exists() { power } else { monkey }
    }));
    let decode_paths = paths.clone();
    let images = boot!(1, "Inflating Bloons...", load_work::spawn(move || render3d::decode_batch(&decode_paths)));
    // Every bloon sprite in one atlas: a crowd of mixed bloons stays one batch in painter's
    // order (separate textures broke it into thousands of draw calls).
    let bloon_images: Vec<_> = images[..uniq.len()].iter().map(|i| i.as_ref().map(render3d::drawn_size)).collect();
    // (RRBTD6_NO_BLOON_ATLAS: each from its own texture, to compare pictures.)
    let atlas = if std::env::var_os("RRBTD6_NO_BLOON_ATLAS").is_some() { None } else { render3d::build_atlas(&bloon_images.iter().map(Option::as_deref).collect::<Vec<_>>()) };
    // Controlled reference retains the old upload/lifetime behavior in the same build.
    let legacy_sprite_storage=std::env::var_os("RRBTD6_KEEP_SPRITE_DUPLICATES").is_some();
    let decoded_sprite_bytes:usize=images.iter().flatten().map(|i|i.bytes.len()).sum();
    // (Those the atlas holds are drawn from it; one that a bloon turning along the track or the 2D view draws by itself is read then.)
    let turning: HashSet<String> = game.defs.iter().filter(|d| d.rotate_to_follow_path).flat_map(|d| &d.damage_displays).map(look_sprite).collect();
    let loaded: Vec<Option<Texture2D>> = bloon_images.iter().enumerate()
        .map(|(i, im)| im.as_deref().filter(|_| atlas.as_ref().is_none_or(|a| a.uv[i].is_none()) || turning.contains(&uniq[i])).map(render3d::upload)).collect();
    drop(bloon_images);
    // The terrain image (11.8 Mpx on Monkey Meadow) is only drawn by the 2D view: loaded the
    // first time that view shows.
    let mut terrain: Option<Texture2D> = None;
    // SECTION: start-up: bloon, tower and terrain pictures
    let mut terrain_loaded = false;
    let tower_tex:Vec<Option<std::rc::Rc<Texture2D>>>=images[uniq.len()..].iter().zip(&paths[uniq.len()..]).map(|(img,path)|img.as_ref().and_then(|img|{
        if legacy_sprite_storage{Some(std::rc::Rc::new(render3d::upload(img)))}else{ui::shared_decoded_ui_texture(path,img)}
    })).collect();
    if std::env::var_os("RRBTD6_SPRITE_STORAGE_CHECK").is_some(){
        let mut checked=0;
        for ((img,path),texture) in images[uniq.len()..].iter().zip(&paths[uniq.len()..]).zip(&tower_tex){
            if let (Some(img),Some(texture))=(img,texture){
                assert_eq!(texture.get_texture_data().bytes,img.bytes,"decoded icon GPU pixels differ: {}",path.display());
                if !legacy_sprite_storage{assert!(std::rc::Rc::ptr_eq(texture,&ui::shared_decoded_ui_texture(path,img).unwrap()));}
                checked+=1;
            }
        }
        eprintln!("sprite-storage-check: {checked} icons match GPU pixels; {} decoded bytes released in optimized mode",decoded_sprite_bytes);
    }
    let cache: HashMap<&str, Option<Texture2D>> = uniq.iter().map(String::as_str).zip(loaded).collect();
    let bloon_tex: Vec<std::cell::OnceCell<Option<Texture2D>>> = sprites.iter().map(|s| match s.as_deref() {
        Some(s) => cache.get(s).cloned().flatten().map_or(std::cell::OnceCell::new(), |t| Some(t).into()),
        None => None.into(),
    }).collect();
    let bloon_pic = |k: usize| bloon_tex.get(k).and_then(|t| t.get_or_init(|| {
        let name = sprites[k].as_deref()?;
        let image = render3d::decode_batch(&[sprite_path(name)]).pop().flatten()?;
        Some(render3d::upload(&render3d::drawn_size(&image)))
    }).as_ref());
    let uv_of: HashMap<&str, Option<[f32; 4]>> = uniq.iter().map(String::as_str).zip(atlas.as_ref().map_or(vec![None; uniq.len()], |a| a.uv.clone())).collect();
    let bloon_uv: Vec<Option<[f32; 4]>> = sprites.iter().map(|s| s.as_deref().and_then(|s| uv_of.get(s).copied().flatten())).collect();
    // What a kind is drawn from: the atlas and its place there, or its own picture.
    let bloon_from = |k: usize| match (&atlas, bloon_uv.get(k).copied().flatten()) {
        (Some(a), Some(uv)) => Some((&a.tex, Some(uv))),
        _ => bloon_pic(k).map(|t| (t, None)),
    };
    // Each kind's damage states (BloonDef::damage_displays: a Ceramic's cracks), the same two.
    let look_tex: Vec<Vec<(Option<Texture2D>, Option<[f32; 4]>)>> = game.defs.iter().map(|d| d.damage_displays.iter().map(|l| {
        let name = look_sprite(l);
        (cache[name.as_str()].clone(), uv_of[name.as_str()])
    }).collect()).collect();
    let legacy_sprite_images=if legacy_sprite_storage{Some(images)}else{drop(images);None};
    // Keep the reference branch alive until exit; optimized play retains no CPU pixels.
    let _legacy_sprite_images=legacy_sprite_images;
    if std::env::var_os("RRBTD6_TIMING").is_some(){eprintln!("sprite-storage: decoded {} MiB, retained {} MiB",decoded_sprite_bytes/1048576,if legacy_sprite_storage{decoded_sprite_bytes/1048576}else{0});}

    mark("map model");
    let mut map_model = boot!(2, "Trimming the Gardens...", render3d::Model::load(&mod_maps::model_dir(&root,&map_key)));
    if map_model.is_none() {
        eprintln!("map model for {map_key} failed to load");
    }
    // A community custom map's props (custom_map_render.rs), drawn over its baked picture.
    let mut custom_props = match custom_maps::code_of(&map_key) { Some(c) => custom_map_render::Props::load(&root, &c).await, None => None };
    // Map props' idle animation (map_motion.rs). Its clock is game time since the map loaded, as
    // the effects': Unity's Animators run on scaled time (fast forward; paused behind a menu).
    let mut map_texts = map_texts::load(&mod_maps::model_dir(&root,&map_key));
    let mut map_night = map_texts::night(&mod_maps::model_dir(&root,&map_key));
    let mut map_motion = map_model.as_ref().and_then(|m| map_motion::MapMotion::load(&mod_maps::model_dir(&root,&map_key), m));
    let mut map_motion_clock = 0.0f32;
    let mut blinks: HashMap<u64, f64> = HashMap::default();
    // The same for what stands on the map (render3d's `blinks`): when each shuts its eyes next.
    let mut map_blinks: Vec<f64> = Vec::new();
    let visual_start = std::env::var("RRBTD6_VISUAL_START").ok().and_then(|v| v.parse::<u64>().ok());
    // (The step the last frame showed; whether the restart is done: on the first frame that moves on from it. A recording whose
    // restart was a step before the first one drawn here never met `start + 1`.)
    let mut visual_restarted = (0u64, false);
    // How many of game.logic.anims (PlayAnimationAction SetTriggers) map_motion has had.
    let mut map_anims_seen = 0usize;
    let mut map_anims_heard = 0;
    // Tower base models load when first needed (placed, in hand) or one per frame between
    // rounds in the background, not all at startup (about 0.8 s for every tower).
    let ntowers = game.tower_defs.len();
    let mut tower_models: Vec<Option<render3d::Model>> = (0..ntowers).map(|_| None).collect();
    let mut models_loaded = vec![false; ntowers];
    let mut instancer = instanced::Instancer::new();
    // SECTION: start-up: model caches (tiers, attack displays, planes, blimps, bosses)
    let mut shaders = anim::Shaders::new();
    // Per-tier display prefabs (tools/assets/export_dart_tiers.py): tier key ("030") -> model dir,
    // loaded on first use since each one is 8-18 MB of baked animation.
    // Attack displays (export_tower_tiers.py attack.json): per tier key, the models an attack
    // adds on the tower (Dartling guns, Super Monkey arms...): (model dir, offset, scale).
    let mut tower_visual_ids:Vec<_>=game.tower_defs.iter().enumerate().map(|(i,(id,_))|(id.clone(),game.tower_model(i).to_owned())).collect();
    let names:Vec<_>=tower_visual_ids.iter().map(|(_,model)|model.clone()).collect();
    let (mut tier_index,mut attack_index)=tower_metadata(&root,&names);
    overlay_mod_visuals(&game,&mut tier_index,&mut attack_index);hero_skins::add_player_looks(&game,&root,&mut tier_index,&mut attack_index);
    let mut tower_anims:Vec<Option<anim::AnimModel>>=(0..ntowers).map(|_|None).collect();
    let mut tier_anims: HashMap<(usize, String), Option<anim::AnimModel>> = HashMap::default();
    let mut tier_reserve = model_retire::Reserve::new(1);
    // Each tower body's current idle (clip, start): idle variants play out whole (anim.rs idle_pose).
    // (By tower and part: 0 the body, 1 its top, 2 / 3 a sub-tower's stand and turret, 4 its step look, 8 + n attack n's display.)
    let mut idle_picks: HashMap<(u64, usize), anim::IdlePick> = HashMap::default();
    // Each tower model drawn this frame: (tower, model dir) -> (clip, seconds, position, yaw), so
    // its particle systems can follow the joints they hang from (anim::AnimModel::attach_mats).
    let mut held_poses: HashMap<(u64, bool), Option<(usize, f32)>> = HashMap::default();
    let mut held_parts: HashMap<(u64, usize), Option<(usize, f32)>> = HashMap::default(); // (attacks' own displays)
    let mut model_poses: HashMap<(u64, String), (usize, f32, [f32; 3], f32)> = HashMap::default();
    // Spells' attack displays that are hidden this frame, and those that have ever been.
    let mut spell_hidden: HashSet<(u64, String)> = HashSet::default();
    let mut spells_shown: HashSet<(u64, String)> = HashSet::default();
    // Per tower: (seconds into its attack clip, its attack_t when last drawn). The Attack state
    // isn't interruptible (MonkeyAnimationController animationStates: Attack interruptibleBehaviour
    // 0, Glaive Dominus and Apex Plasma Master): a throw while the clip plays doesn't restart it,
    // so a tower that throws faster than its clip (Glaive Dominus: every 0.04 s, a 0.15 s clip)
    // plays it through instead of freezing on its first frames.
    // The bool: a throw came while it played, so it plays again from its end.
    let mut attack_phase: HashMap<u64, (f32, f32, bool)> = HashMap::default();
    // An air unit's parts that move when its shots call them, by tower: its display and since when (`air_made`), and how they stand.
    let mut air_moves: HashMap<u64, (f32, anim::Triggered)> = HashMap::default();
    // Air units' displays: the one shown and the drawing clock when it was made (their rotors turn from then).
    let mut air_made: HashMap<u64, (String, f32)> = HashMap::default();
    // Per tower: (throws seen, attack_t last frame), to pick among several attack clips.
    let mut throw_count: HashMap<u64, (u32, f32)> = HashMap::default();
    let mut prefetch = anim::Prefetch::default();
    let retire_predictions=std::env::var_os("RRBTD6_NO_PREDICTIVE_RETIRE").is_none();
    let mut prediction_key=None;
    // The tower panel's pictures for the tower pointed at, the one in hand and the selected one's next upgrades.
    let mut panel_key=None;
    let mut panel_names=Vec::<String>::new();
    let mut panel_art:Option<std::pin::Pin<Box<dyn std::future::Future<Output=Vec<(String,Option<ui::Sprite>)>>>>>=None;
    let mut predicted_models=Vec::<((usize,String),std::path::PathBuf)>::new();
    let mut predicted_effects=Vec::<String>::new();
    // The planes the next tiers fly, by name; the Ace Paragon's, which are read with the first Ace.
    const ACE_BOMBER:&str="AceParagonBomber";
    let mut predicted_air=Vec::<(String,std::path::PathBuf)>::new();
    // The projectile displays the selected tower's next upgrades (and its Paragon) or the tower in
    // hand would fire, warmed like the placed towers' so a new tier's first shot doesn't load them.
    let mut predicted_projectiles=Vec::<String>::new();
    // Scope preparation to the round's reachable displays; decoded jobs and
    // cooperative GPU uploads share a four-model staging limit.
    let mut warm_round=None;
    let mut warm_bloons=Vec::<String>::new();
    // Bloon types the warm list already covers (with what they pop into): a sandbox send mid-round
    // brings new ones (40 BADs: their damage states, ZOMGs, DDTs... each loaded at first sight).
    let mut warm_kinds=Vec::<bool>::new();
    let bloon_model_root=root.join("models").join("bloons");
    let background_assets=std::env::var_os("RRBTD6_NO_BACKGROUND_ASSETS").is_none();
    if !background_assets{
        // Preserve the previous four-job startup prefetch in A/B references.
        let mut names:Vec<_>=game.defs.iter().flat_map(|d|d.model.iter().chain(d.damage_models.iter().map(|m|&m.model))).collect();
        let mut names:Vec<String>=names.into_iter().cloned().collect();game.bloon_looks.add_models(&mut names);
        names.sort();names.dedup();
        for name in names{prefetch.request(bloon_model_root.join(name));}
    }
    // MOAB-class 3D displays and damage states, loaded when first seen.
    let mut bloon_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Sub-tower (sentry) stands and turrets, models/subtowers/<prefab>, loaded when first seen.
    let mut sub_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Heli Pilot air units by prefab name (models/air/<name>).
    let mut air_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Trophy Store tower props (the Monkey Village flags) by display name (models/props/<name>).
    let mut prop_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Trophy Store pets (pets.rs): each tower's pet by tower id, their random stream, the
    // simulation frame they were stepped to, the map's areas they walk among, and their models.
    let mut pet_states: HashMap<u64, pets::Pet> = HashMap::default();
    // Placement items' delayedReveal (trophy_cosmetics::TowerLooks::reveal_delay): seconds each tower
    // (id, kind) has left hidden, counted from when it's first seen.
    let mut reveal_left: HashMap<(u64, usize), f32> = HashMap::default();
    let mut pet_rng = pets::Rng::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64));
    let mut pet_frame: u64 = 0;
    let mut pet_areas: Option<(String, pets::MapAreas)> = None;
    let mut pet_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // The particle systems inside each pet's display (effects/pet_<display>: the Fox's burning
    // tail...), on its joints: tag by tower id; whether a display has any.
    let mut pet_fx: HashMap<u64, u64> = HashMap::default();
    // A boss display's own particle systems (BodySmokeFX, censer smoke...: effects/boss_<model>), by
    // bloon id: the effect tag; and per model whether it has such an effect.
    let mut boss_fx: HashMap<u64, (u64, String)> = HashMap::default();
    let mut boss_looks = boss_look::Looks::default();
    let mut snake_fx: Vec<SnakeFx> = Vec::new();
    // Per boss: its own overlay groups shown, each since which step.
    let mut boss_groups: HashMap<u64, Vec<(usize, u64)>> = HashMap::default();
    // Its fireballs, magma pools and portal (Game::boss_shows), by key: the effect's tag.
    let mut boss_shown: HashMap<(u64, String), u64> = HashMap::default();
    let mut boss_rock: Option<Option<anim::AnimModel>> = None;
    // Their particle systems (the fall's smoke trail, the landing's flash, dust and chunks), by the rock's step and place.
    let mut rock_fx: HashMap<(u64, u32, u32), u64> = HashMap::default();
    // The particle systems of the overlay prefabs the bloons show: (bloon, prefab) -> its effect's tag.
    let mut overlay_fx: HashMap<(u64, String), u64> = HashMap::default();
    let mut boss_fx_names: HashMap<String, Option<String>> = HashMap::default();
    // The particle systems inside a Bloonscrapper x-x-3+ hover's display (effects/air_<display>: the
    // wind circle, the jet flames), on its joints: (tag, display) by tower id; whether a display has any.
    let mut hover_fx: HashMap<u64, (u64, String)> = HashMap::default();
    // A sub-tower's display (as hover_fx) and whether it was made while the tower was away (Tower.Suspend).
    let mut sub_made: HashMap<u64, (String, bool)> = HashMap::default();
    // When each tower's body display was made (its model's folder, the effects' clock): its cape's own clip runs from then.
    let mut body_born: HashMap<u64, (Option<String>, f32)> = HashMap::default();
    let mut hover_fx_ok: HashMap<String, bool> = HashMap::default();
    // Each pet's Animator (models/pets/<display>/animator.json) by tower id; the controllers.
    let mut pet_anims: HashMap<u64, pets::PetAnimator> = HashMap::default();
    let mut pet_animator_defs: HashMap<String, Option<pets::AnimatorDef>> = HashMap::default();
    let mut pet_fx_names: HashMap<String, Option<String>> = HashMap::default();
    // Monkey Fan Club fans by prefab name (models/fans/<name>).
    let mut fan_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // A tier's extra displays with a mesh (models/extra/<name>: Mermonkey's bases, Arctic Wind's
    // snow, Superstorm's cloud), loaded when first seen; the meshless ones play as effects.
    let mut extra_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Tech Bot top (models/extra/PlaceableItemTechBot): per tower id, whether it had links last frame and when that changed.
    let mut techbot_state: HashMap<u64, (bool, f32, f32)> = HashMap::default();
    let mut techbot_pulse: HashSet<u64> = HashSet::default();
    // SECTION: start-up: what effects are playing, by tag (tower, projectile, hero effects)
    let mut techlink_done = false;
    // Live effect extras: tag -> (tower id, prefab name).
    let mut extra_fx_live: HashMap<u64, (u64, String)> = HashMap::default();
    // Corvus's spells' effects: (tag, what, the step it goes).
    let mut spell_live: Vec<(u64, game::SpellFx, u64)> = Vec::new();
    // Each Magic Barrier's animation state as shown.
    let mut barrier_states: HashMap<u64, i32> = HashMap::default();
    // Per extra display name: (has a mesh in models/extra, has an effect in effects/), looked up once.
    let mut extra_kind: HashMap<String, (bool, bool)> = HashMap::default();
    // Per sub-tower with a parent-attack effect: its attack_t last frame (a new throw restarts it).
    let mut parent_fx_seen: HashMap<u64, f32> = HashMap::default();
    // CreateEffectProjectileAfterTime: per (projectile uid, effect index) the age its effect is next due (-1 done).
    // Each tower's hand last frame (FlipFollowPath): a switch plays its effectOnFlip.
    let mut flip_seen: HashMap<u64, bool> = HashMap::default();
    // Live Jungle Vines (JungleVineEffect): (effect tag, where, stand-in list index, camo,
    // regrow, effectFrames left, degradeStep, stepCount, End frames left once released).
    let mut vines: Vec<(u64, [f32; 2], usize, bool, bool, i32, i32, i32, Option<i32>)> = Vec::new();
    let mut vine_tag: u64 = 0;
    let mut vine_clock: u64 = 0;
    // Towers showing a frozen platform (FreezeNearbyWater): tower id -> its effect.
    let mut ice_seen: HashMap<u64, String> = HashMap::default();
    // The portals of hooks in flight (owner, target) -> the effect's tag.
    let mut hook_portals: HashMap<(u64, u64), u64> = HashMap::default();
    // Submerge Subs: (submerged, how deep now, as of which sim step).
    let mut sub_sink: HashMap<u64, (bool, f32, u64)> = HashMap::default();
    // Pools showing under towers (CreateNearbyWater): (tower id, owner id) -> its two effects' tags.
    let mut pool_seen: HashMap<(u64, u64), [u64; 2]> = HashMap::default();
    // Towers showing their Vigilante buff display (tower id).
    let mut vig_seen: HashSet<u64> = HashSet::default();
    // Ability zone displays on the towers they buff: (tower id, display) -> its effect tag.
    let mut zone_seen: HashMap<(u64, String), u64> = HashMap::default();
    // Legend of the Night's immunity effects at the track ends are up.
    let mut immune_fx_on = false;
    // Each Great White effect's (pet, createdAt) -> the sim frame it exited (its Fall clip's start).
    let mut gw_exit: HashMap<(u64, i64), u64> = HashMap::default();
    // Spirit of the Forest's vines shown so far, per tower id.
    let mut spirit_shown: HashMap<u64, usize> = HashMap::default();
    // Towers whose ammo crate had arrived last frame (SniperAmmoSwap).
    let mut ammo_seen: HashSet<u64> = HashSet::default();
    let mut after_fx_seen: HashMap<(u64, usize), f32> = HashMap::default();
    let outline_scale: f32 = std::env::var("RRBTD6_OUTLINE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.7);
    mark("tower index");
    // Loads tower def `d`'s base models if not yet loaded.
    macro_rules! ensure_tower {
        ($d:expr) => {{
            let d: usize = $d;
            if !models_loaded[d] {
                models_loaded[d] = true;
                let dir = mod_assets::model(&root,game.tower_model(d));
                tower_models[d] = load_work::complete_asset(render3d::Model::load(&dir));
                tower_anims[d] = load_work::complete_asset(anim::AnimModel::load(&dir));
            }
        }};
    }
    if let Some(d) = game.tower_defs.iter().position(|(n, _)| n == "DartMonkey") {
        models_loaded[d] = true;
        let dir = mod_assets::model(&root,game.tower_model(d));
        tower_models[d] = boot!(3, "Training Monkeys...", render3d::Model::load(&dir));
        tower_anims[d] = boot!(4, "Preparing Darts...", anim::AnimModel::load(&dir));
    }
    boot!(4, "Preparing Darts...", fx::prepare_all(&root));
    if let Some(i) = &instancer { i.warm(); }
    let dart = game
        .tower_defs
        .iter()
        .position(|(n, _)| n == "DartMonkey")
        .and_then(|i| tower_models[i].as_ref())
        .and_then(|m| render3d::extract_part(m, "DartMonkeyDart"));
    // Projectile displays (tools/assets/export_projectiles.py): DisplayModel GUID -> sprite or mesh.
    let proj_root = root.join("models").join("projectiles");
    mark("projectiles");
    let mut proj_index: HashMap<String, String> = read_string_index(&proj_root.join("index.json"));
    // (A display's GUID -> "extra/<folder>": the full Bloon Traps'.)
    let extra_index: HashMap<String, String> = read_string_index(&root.join("models/extra/index.json"));
    proj_sorting(&root);
    mod_assets::register(&root,&mut proj_index);
    // Loaded when a projectile (or orbit) first shows them, not all at startup.
    let mut proj_displays: HashMap<String, ProjDisplay> = HashMap::default();
    let mut proj_tried: HashSet<String> = HashSet::default();
    // Bloons' animated overlay displays: which ones each shows, since which step.
    let mut overlay_since: HashMap<u64, Vec<(String, u64)>> = HashMap::default();
    // Mesh projectiles whose Animator plays on its own (models/projectiles/<name>/anim, meta
    // "timeline": the crates and Coffin Drop falling, tentacles rising, beasts thrashing, Blade
    // Trap turning), drawn posed by the projectile's age instead of their still mesh.
    let mut proj_anims: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Effects' own skinned models (effects/<name>/anim): the hero in DanD's and Sauda's leaps.
    let mut fx_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    // Each projectile's display swapped in when it was made (TurboMutator: Turbo Charge / Perma
    // Charge's projectileDisplay), by uid.
    let mut proj_look: HashMap<u64, Option<String>> = HashMap::default();
    // SECTION: start-up: projectile displays (load_proj)
    // MOAB Takedown ropes' chain links and hooks (models/extra/<name>), loaded when first drawn.
    let mut rope_displays: Option<HashMap<String, (Texture2D, RopeDisplay)>> = None;
    let mut mod_prop_models: HashMap<String, Option<anim::AnimModel>> = HashMap::default();
    async fn load_proj(dir: std::path::PathBuf) -> Option<ProjDisplay> {
        // (sorting.json lists the drawn sprites in layers.json's order.)
        let sort = dir.file_name().and_then(|n| n.to_str()).zip(dir.ancestors().nth(3)).and_then(|(n, root)| proj_sorting(root).get(n));
        let raises: Vec<f32> = sort
            .map(|s| s.renderers.iter().filter(|r| r.0 == 's').map(|r| r.1).collect()).unwrap_or_default();
        let _trace=load_work::Trace::new("projectile",&dir);
        if let Some(j) = std::fs::read_to_string(dir.join("layers.json")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) {
            let mut layers = Vec::new();
            for (li, l) in j["layers"].as_array().into_iter().flatten().enumerate() {
                let Some(t) = tex(dir.join(l["png"].as_str().unwrap_or(""))).await else { continue };
                let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
                let c = |i: usize| (f(&l["color"][i]).clamp(0.0, 1.0) * 255.0) as u8;
                let anim = |a: &serde_json::Map<String, serde_json::Value>| LayerAnim {
                    duration: a["duration"].as_f64().unwrap_or(1.0) as f32,
                    keys: a["keys"].as_array().into_iter().flatten().map(|k| (f(&k[0]), f(&k[1]), f(&k[2]), f(&k[3]))).collect(),
                    looping: a.get("loop").and_then(|v| v.as_bool()).unwrap_or(true),
                };
                let mut frames = None;
                if let Some(fr) = l["frames"].as_object() {
                    let mut pics = Vec::new();
                    for n in fr["pngs"].as_array().into_iter().flatten().filter_map(|n| n.as_str()) {
                        pics.extend(tex(dir.join(n)).await);
                    }
                    let on = |k: &str| fr.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
                    frames = Some(LayerFrames { pics, fps: f(&fr["fps"]), looping: on("loop"), random: on("random"), random_start: on("random_start") });
                }
                layers.push((f(&l["order"]), f(&l["w"]) * f(&l["h"]), ProjLayer {
                    tex: t,
                    order: f(&l["order"]),
                    w: f(&l["w"]),
                    h: f(&l["h"]),
                    pivot: [f(&l["pivot"][0]), f(&l["pivot"][1])],
                    offset: [f(&l["offset"][0]), f(&l["offset"][1])],
                    angle: f(&l["angle"]),
                    flip: [l["flip"][0].as_bool().unwrap_or(false), l["flip"][1].as_bool().unwrap_or(false)],
                    spin: f(&l["spin"]),
                    color: [c(0), c(1), c(2), c(3)],
                    raise: raises.get(li).copied().unwrap_or(0.0),
                    near: sort.and_then(|s| s.depths.get(li).copied()).unwrap_or(0.0),
                    add: sort.and_then(|s| s.adds.get(li).copied().flatten()),
                    twice: sort.is_some_and(|s| s.twice.get(li) == Some(&true)),
                    // RRBTD6_NO_FACESPRITES: they lie flat.
                    facing: sort.is_some_and(|s| s.facing) && std::env::var_os("RRBTD6_NO_FACESPRITES").is_none(),
                    scale_anims: l["scale_anims"].as_array().into_iter().flatten().filter_map(|a| a.as_object()).map(&anim).collect(),
                    rest_scale: l["rest_scale"].as_f64().map(|v| v as f32),
                    turns: l["turns"].as_array().into_iter().flatten().filter_map(|a| a.as_object())
                        .map(|a| (anim(a), f(&a["degrees"]), a["random"].as_bool().unwrap_or(false))).collect(),
                    spin_from: [f(&l["spin_from"][0]), f(&l["spin_from"][1])],
                    frames,
                    color_anim: l["color_anim"].as_object().map(|a| {
                        let col = |i: usize| std::array::from_fn(|c| f(&a["colors"][i][c]));
                        (anim(a), col(0), col(1))
                    }),
                }));
            }
            if !layers.is_empty() {
                layers.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)));
                return Some(ProjDisplay::Layers(layers.into_iter().map(|l| l.2).collect()));
            }
        }
        let meta: Option<serde_json::Value> = std::fs::read_to_string(dir.join("sprite.json")).ok().and_then(|s| serde_json::from_str(&s).ok());
        match meta {
            Some(m) => tex(dir.join("sprite.png")).await.map(|t| ProjDisplay::Sprite {
                tex: t,
                w: m["w"].as_f64().unwrap_or(3.0) as f32,
                h: m["h"].as_f64().unwrap_or(9.0) as f32,
                pivot: [m["pivot"][0].as_f64().unwrap_or(0.5) as f32, m["pivot"][1].as_f64().unwrap_or(0.5) as f32],
            }),
            None => render3d::Model::load(&dir).await.map(ProjDisplay::Mesh),
        }
    }
    fn projectile_art(tier:&data::Tier)->Vec<&str>{
        fn visit<'a>(p:&'a data::Proj,out:&mut Vec<&'a str>){
            out.extend(p.display.iter().map(String::as_str));
            out.extend(p.pierce_sprites.iter().map(String::as_str));
            for child in &p.on_contact{visit(&child.projectile,out);}
            for child in &p.on_exhaust{visit(&child.projectile,out);}
        }
        let mut out=Vec::new();
        for attack in &tier.attacks{for weapon in &attack.weapons{
            visit(&weapon.projectile,&mut out);
            if let Some(alt)=&weapon.alternate{visit(&alt.projectile,&mut out);}
            out.extend(weapon.crit.iter().flat_map(|c|c.display.iter().map(String::as_str)));
        }}
        if let Some(p)=&tier.preempt{visit(p,&mut out);}
        out.extend(tier.orbit.iter().flat_map(|o|o.display.iter().map(String::as_str)));
        out
    }
    /// The particle effects a tier's projectiles make (contact, exhaust, expiry and emission:
    /// the paragons' ExplosionXL, ~16 ms to load at first use).
    fn projectile_effects(tier:&data::Tier)->Vec<&str>{
        fn visit<'a>(p:&'a data::Proj,out:&mut Vec<&'a str>){
            for list in [&p.contact_fx,&p.exhaust_fx,&p.expire_fx,&p.emit_fx]{out.extend(list.iter().map(|(n,_)|n.as_str()));}
            out.extend(p.fraction_fx.iter().map(|f|f.0.as_str()));
            for child in &p.on_contact{visit(&child.projectile,out);}
            for child in &p.on_exhaust{visit(&child.projectile,out);}
        }
        let mut out=Vec::new();
        for attack in &tier.attacks{for weapon in &attack.weapons{
            visit(&weapon.projectile,&mut out);
            if let Some(alt)=&weapon.alternate{visit(&alt.projectile,&mut out);}
        }}
        if let Some(p)=&tier.preempt{visit(p,&mut out);}
        out
    }
    let mut warm_towers=Vec::<(u64,usize,[u8;3],Option<u32>)>::new();
    let keep_fallback_models=std::env::var_os("RRBTD6_KEEP_FALLBACK_MODELS").is_some();
    let mut warm_projectiles=Vec::<String>::new();
    let mut projectile_upload:Option<(String,std::pin::Pin<Box<dyn std::future::Future<Output=Option<ProjDisplay>>>>)>=None;
    let mut warm_effects=Vec::<String>::new();
    // Projectiles whose fraction effects are on: whether they move with it, whether they end with it.
    let mut fraction_fired=HashMap::<u64,(bool,bool)>::default();
    // SECTION: start-up: particle effects and the pop flipbook
    let mut effect_upload:Option<(String,std::pin::Pin<Box<dyn std::future::Future<Output=Option<particles::EffectDef>>>>)>=None;
    // Pop flipbook (Assets/Bloons/Graphics/Effects/Pop.prefab).
    let pop_dir = root.join("effects").join("pop");
    mark("pops");
    let pop_meta: Option<serde_json::Value> = crate::packed::read_to_string(&pop_dir.join("effect.json")).ok().and_then(|s| serde_json::from_str(&s).ok());
    let pop_frames = boot!(5, "Collecting Bananas...", async {
    let mut pop_frames: Vec<(Texture2D, f32, f32)> = Vec::new();
    if let Some(pm) = &pop_meta {
        for f in pm["frames"].as_array().cloned().unwrap_or_default() {
            if let Some(t) = tex(pop_dir.join(f["png"].as_str().unwrap_or(""))).await {
                pop_frames.push((t, f["w"].as_f64().unwrap_or(10.0) as f32, f["h"].as_f64().unwrap_or(10.0) as f32));
            }
        }
    }
    pop_frames
    });
    let pop_fps = pop_meta.as_ref().and_then(|m| m["fps"].as_f64()).unwrap_or(24.0) as f32;
    // (The flipbook has run out before the effect's 0.17 s: real vb_Mermonkey_500, a star 10 steps old is there but shows nothing.)
    let pop_life = (pop_meta.as_ref().and_then(|m| m["lifespan"].as_f64()).unwrap_or(0.17) as f32).min((pop_frames.len() as f32 - 0.01) / pop_fps);
    // (Position, start, size, roll: particles::pop_look. The prefab's own scale 0.9 is replaced by that size.)
    let mut pops: Vec<([f32; 2], f32, f32, f32)> = Vec::new();
    let mut tracers: Vec<(([f32; 2], [f32; 2]), f32)> = Vec::new();
    // The bounce tracer's sprite (effects/BouncingBulletTracer), loaded on first use.
    let mut bounce_tracer_tex: Option<Option<Texture2D>> = None;
    let mut beams: Vec<(([f32; 2], [f32; 2], data::LineFx), f32)> = Vec::new();
    // Lightning bolts on the map: which of its displays, and the step it is there from.
    let mut bolts: Vec<(game::Bolt, String, f32, u64)> = Vec::new();
    // The lines that follow the pointer (Game::pointer_lines): the drawn length and where it goes, (tower, weapon) -> .., showEndEffect.
    let mut pointer_lengths: HashMap<(u64, usize), (f32, f32, bool)> = HashMap::default();
    let mut pointer_lengths_at = 0u64;
    let mut beam_quads: HashMap<String, Option<render3d::BeamQuad>> = HashMap::default();
    // (RRBTD6_SHADER_TIME: only for picture tests, the real game's Time.time at step 0.)
    let shader_time_0 = std::env::var("RRBTD6_SHADER_TIME").ok().and_then(|v| v.parse::<f64>().ok());
    // Beam quads (LineEffectModel displays exported as a one-sided mesh): their texture, tint
    // and width from meta.json, drawn as a flat strip.
    let mut beam_strips: HashMap<String, Option<(Texture2D, [u8; 4], f32, bool)>> = HashMap::default();
    let mut mod_icon_cache = mod_visual::Icons::default();
    // Crossbow Master's "Crit!" (CritText.prefab): (where, when).
    // Effect prefabs (Unity particle systems): upgrade effects so far.
    let mut particles = particles::Particles::new(&root);
    // Powers' Fullscreen.Scene effects (CreateEffectOnPowerModel's EffectModel, fullscreen 1):
    // assetId -> lifespan. game.place_fx carries the asset and scale; these play as fullscreen
    // displays for their lifespan (Particles::spawn_fullscreen).
    // (game/effect_places.json: the fullscreen effects, and those at the map's middle wherever their tower is: Ground Zero, Tsar Bomba, Skeletor's
    // stun; real va_MonkeyAce_050 282, the blast at 0, 0, 0.)
    let effect_places: (Vec<String>, HashSet<String>) = {
        let v: serde_json::Value = std::fs::read_to_string(root.join("game").join("effect_places.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let names = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect::<Vec<_>>();
        let (mut full, mut centre) = (names("full"), names("centre").into_iter().collect::<HashSet<String>>());
        // (A hero skin's own display takes the place of the asset only; the EffectModel, its `fullscreen` with it, stays: real
        // skin_Psi_Psimbals_abilities 721, skin_Gwendolin_FirecrackerGwendolin_abilities 750.)
        for (from, to) in &particles::skin_effects(&root) {
            if full.contains(from) && !full.contains(to) {
                full.push(to.to_string());
            }
            if centre.contains(from) {
                centre.insert(to.to_string());
            }
        }
        (full, centre)
    };
    let power_fullscreen: HashMap<String, f32> = {
        let powers: serde_json::Value = std::fs::read_to_string(root.join("game").join("powers.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut m = HashMap::default();
        for p in powers.as_object().into_iter().flat_map(|o| o.values()) {
            for b in p["behaviors"].as_array().into_iter().flatten().filter(|b| b["type"] == "CreateEffectOnPowerModel") {
                let em = &b["effectModel"];
                if let (Some(id), Some(1), Some(l)) = (em["assetId"].as_str(), em["fullscreen"].as_i64(), em["lifespan"].as_f64()) {
                    m.insert(id.to_string(), l as f32);
                }
            }
        }
        // Every other fullscreen EffectModel (abilities': Absolute Zero, Tsar Bomba, Homeland Defense, Psionic Scream...).
        for n in effect_places.0.iter() {
            m.entry(n.clone()).or_insert(particles.effect_life(n).unwrap_or(2.0));
        }
        // The Blastapopoulos's overheat (OverheatTriggerModel.fullscreenEffect, for heatEffectDuration).
        for t in boss_logic::load(&root).values() {
            for b in t.behaviors.iter().filter(|b| b["type"] == "OverheatTriggerModel") {
                if let (Some(id), Some(l)) = (b["fullscreenEffect"].as_str(), b["heatEffectDuration"].as_f64()) {
                    m.insert(id.to_string(), l as f32);
                }
            }
        }
        m
    };
    // Full-screen emotes showing: (effect tag, when they end).
    let mut emote_fx_until: Vec<(u64, f64)> = Vec::new();
    // Paragon purchases in progress (game.sacrifices): the effect data, the Paragon's "during"
    // effect tag, each orb (tag, start, direction, distance, scale), finished.
    let mut sacrifices: Vec<(game::Sacrifice, data::SacrificeFx, u64, Vec<(u64, [f32; 2], [f32; 2], f32, f32)>, bool)> = Vec::new();
    // ParagonTower.CreateDegreeText effects: (tag, the sim frame their lifespan ends).
    let mut degree_texts: Vec<(u64, u64)> = Vec::new();
    // Abilities' effects that go with the ability's end (Game::ability_fx): tag, tower, ability, of a transformation's wait, whether it
    // has been seen under way, whether its end has been.
    let mut ability_fx: Vec<(u64, u64, String, bool, bool, bool)> = Vec::new();
    let mut tech_trails: HashMap<(u64, u64), u64> = HashMap::default();
    // A line's start and end effects (Game::line_tips): their tag and prefab, and the step they go at.
    let mut line_tips: HashMap<(u64, usize, usize), (u64, String, u64)> = Default::default();
    let mut fx_tag: u64 = 0xFA00_0000_0000_0000;
    // Eject effects that follow their tower (EffectModel.useTransformPosition): (effect tag, tower id).
    let mut eject_follow: Vec<(u64, u64)> = Vec::new();
    // EffectAreaLimiter.grid: when each throwaway effect last started in each 5 x 5 cell.
    let mut effect_cells: HashMap<(String, i32, i32), f32> = HashMap::default();
    // Tier effects that follow their model's joints: (tower, model dir) -> (tag, effect).
    let mut attached_fx: HashMap<(u64, String), (u64, String)> = HashMap::default();
    particles.ambient_fx = adv.ambient_fx;
    particles.spawn_ambient(&map_key);
    // Particle systems inside tower prefabs (export_particles.py tiers:<Tower>): model dir ->
    // effect, per tower type; and which models' effects each placed tower is playing.
    let mut tier_fx: Vec<HashMap<String, String>> = game
        .tower_defs
        .iter()
        .map(|(name, def)| {
            let name=def.model.as_deref().unwrap_or(name);
            tier_effects(&root, name)
        })
        .collect();
    macro_rules! refresh_mod_models {($front:ident) => {{
        let ids:Vec<_>=game.tower_defs.iter().enumerate().map(|(i,(id,_))|(id.clone(),game.tower_model(i).to_owned())).collect();
        mod_assets::register(&root,&mut proj_index);
        if ids!=tower_visual_ids {
            let names:Vec<_>=ids.iter().map(|(_,model)|model.clone()).collect();let worker_root=root.clone();
            let (tiers,attacks,effects)=loading_task(load_work::spawn(move||{
                let (tiers,attacks)=tower_metadata(&worker_root,&names);
                let effects=names.iter().map(|name|tier_effects(&worker_root,name)).collect::<Vec<HashMap<String,String>>>();
                (tiers,attacks,effects)
            }),&mut $front,&mut hud,&mut audio,adv.fps_cap).await;
            tier_index=tiers;attack_index=attacks;tier_fx=effects;
            overlay_mod_visuals(&game,&mut tier_index,&mut attack_index);hero_skins::add_player_looks(&game,&root,&mut tier_index,&mut attack_index);
            models_loaded=vec![false;ids.len()];tower_models=(0..ids.len()).map(|_|None).collect();tower_anims=(0..ids.len()).map(|_|None).collect();
            tier_anims.clear();idle_picks.clear();tower_visual_ids=ids;
        }
    }};}
    // SECTION: start-up: tags of the effects that follow towers, projectiles, pools, beasts
    let mut tower_fx: HashMap<u64, Vec<String>> = HashMap::default();
    // Particle systems inside projectile prefabs (export_particles.py projectiles): projectile
    // display name -> effect; the projectiles whose effect is playing (tagged by uid).
    let mut proj_fx: HashMap<String, String> = read_string_index(&root.join("effects").join("proj_index.json"));
    // (Its rings close in and lock on by a clip, without a particle system, so it isn't in that list: real
    // skin_Rosalia_RosaliaTinkerfairy_abilities 243 to 262, gone at 721.)
    if crate::packed::exists(&root.join("effects/ScatterMissileTarget/effect.json")) {
        proj_fx.entry("ScatterMissileTarget".into()).or_insert_with(|| "ScatterMissileTarget".into());
    }
    let mut proj_fx_live: HashSet<u64> = HashSet::default();
    // The arrows along the track between rounds (game/track_arrows.rs; display only).
    let arrow_data: Option<game::track_arrows::ArrowData> = std::fs::read_to_string(root.join("game").join("track_arrows.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let arrow_tex = match &arrow_data {
        Some(_) => tex(root.join("game").join("track_arrow.png")).await,
        None => None,
    };
    let mut track_arrows = game::track_arrows::TrackArrows::default();
    /// Tags of projectile effects, apart from tower ids.
    const PROJ_FX_TAG: u64 = 1 << 62;
    // The animation state each Bloon Trap's own sprites (its light) were last put in, by projectile uid.
    let mut trap_lights: HashMap<u64, i32> = HashMap::default();
    const WHILE_FX_TAG: u64 = 1 << 61;
    let mut while_fx_live: HashMap<u64, ([f32; 2], Option<u64>)> = HashMap::default();
    /// With PROJ_FX_TAG: an orbiting glaive's effect (tower id << 8 | glaive), apart from projectile uids.
    const ORBIT_FX_TAG: u64 = 1 << 61;
    /// With PROJ_FX_TAG: a projectile's ScaleProjectileOverTime effect (projectile uid).
    const SCALE_FX_TAG: u64 = 1 << 59;
/// Jungle Vines' displays (main.rs `vines`).
const VINE_FX_TAG: u64 = 1 << 58;
/// Under PROJ_FX_TAG: the effect a mod's tower, or with BLOON_LOOK its bloon, is drawn as, by its id.
const LOOK_FX_TAG: u64 = 1 << 57;
const BLOON_LOOK: u64 = 1 << 56;
/// With LOOK_FX_TAG: one of the tower's attacks, its number + 1 from here up.
const ARM_LOOK: u32 = 48;
/// A vine's back display (drawn under the bloons).
const VINE_BACK: u64 = 1 << 40;
/// Frozen platforms under towers on frozen water (tower id).
const ICE_FX_TAG: u64 = 1 << 56;
/// Vigilante buff displays (tower id).
const VIG_FX_TAG: u64 = 1 << 55;
/// Ability zone displays on towers.
const ZONE_FX_TAG: u64 = 1 << 54;
/// Legend of the Night's track-end immunity effects.
const IMMUNE_FX_TAG: u64 = (1 << 53) | 1;
/// Spirit of the Forest's vines (tower id).
const SPIRIT_FX_TAG: u64 = 1 << 52;
/// A projectile's CreateEffectOnExhaustFractionModel effect that ends with it (| its uid).
const FRACTION_FX_TAG: u64 = 1 << 51;
/// A pointer line's effects (| tower id * 16 | weapon * 2 | 1 at its end).
const LINE_FX_TAG: u64 = 1 << 49;
/// A player's full-screen co-op emote (| their slot).
const EMOTE_FX_TAG: u64 = 1 << 50;
/// The vines' End clips (JungleVineWrapEnd 0.25 s, JungleVineGrowEnd 0.367 s): frames they
/// stay after the grab ends.
const VINE_END_FRAMES: i32 = 23;
    // NecromancerTargetTrackWithinRange.StartDraw: its display (TargetGreen) on the chosen spawn
    // segment while the tower is selected.
    const NECRO_FX_TAG: u64 = (1 << 62) - 1;
    const POINT_FX_TAG: u64 = (1 << 62) - 2;
    let mut point_fx: Option<([f32; 2], u64)> = None;
    // Its flight path's dots and points (Game::path_marks): whose, where, how many dots stand and since which step.
    const PATH_FX_TAG: u64 = (1 << 62) - 3;
    // The selected Beast Handler's dots: its lines, each dot's (tag, from, to, step share, start), and the step they began.
    const BEAST_DOT_TAG: u64 = (1 << 62) - (1 << 20);
    let mut beast_fx: Option<(u64, Vec<(bool, [f32; 2], [f32; 2])>, Vec<(u64, [f32; 2], [f32; 2], f32, f32)>, u64)> = None;
    // The ring of a Darkshift being aimed.
    const RING_FX_TAG: u64 = (1 << 62) - 4;
    const BIRD_FX_TAG: u64 = (1 << 62) - 5;
    let mut bird_fx: Option<[f32; 2]> = None;
    const OLD_POINT_FX_TAG: u64 = (1 << 62) - 6;
    // A Tech Bot's or Banana Farmer Pro's links: the marked towers, then the lines' dots.
    const LINK_FX_TAG: u64 = (1 << 62) - (1 << 21);
    let mut link_fx: (Vec<[f32; 2]>, Vec<[f32; 2]>) = Default::default();
    let mut old_point_fx: Option<[f32; 2]> = None;
    let mut point_bad = false; // (POINT_FX_TAG shows the invalid mark)
    let mut ring_fx: Option<(String, [f32; 2], f32)> = None;
    let mut path_fx: Option<(u64, (Vec<[f32; 2]>, Vec<[f32; 2]>, bool), usize, u64)> = None;
    let mut necro_fx: Option<[f32; 2]> = None;
    let mut cursors = boot!(6, "Waking the Sun God...", async { Cursors::load(&root) });
    if cursors.present() {
        show_mouse(false);
    }

    if let (Some(h), Some(v)) = (hud.as_mut(), saved_volumes) {
        h.menus.volumes = v;
    }
    if hud.is_none() {
        eprintln!("missing local_extracted/ui/prefabs: run tools/assets/dump_ui_prefab.py (see tools/build_local_assets.sh)");
    }
    let mut view3d = map_model.is_some() && std::env::var("RRBTD6_2D").is_err();
    let mut scratch = Vec::new();

    let mut placing: Option<usize> = None;
    // InputManager's placement state: entityPositionWorld, cursorMode, lastValidPosition (placing.rs).
    let mut hand = placing::Hand::default();
    // wasDownOnScene, downSelection and the hold on a selected tower (selecting.rs).
    let mut selecting = selecting::Selecting::default();
    // RRBTD6_PLACE_PLAY (automatic runs): a recorder scenario's pointer (pointer_play.rs).
    let mut pointer_play = pointer_play::PointerPlay::from_env();
    let mut selected: Option<usize> = None;
    // (The tower whose line was heard as it was selected, and whether a shop was open: sounds.rs.)
    let mut voiced: (Option<u64>, bool) = (None, false);
    // (RRBTD6_FRONT_GAME select=n: taken once the match has loaded, which clears the selection.)
    let mut autotest_select: Option<usize> = None;
    // The removeable clicked on the map, and the model parts hidden for those bought so far.
    let mut selected_removeable: Option<usize> = None;
    // Where it was tapped (RemovablePanel sits on the selection's point).
    let mut removeable_tap: [f32; 2] = [0.0, 0.0];
    // A selected map machine (MapGizmo) and, for Dark Dungeons' statue, each fire's lighting count
    // and the real time it was last seen lit (DarkDungeonsStatue.OnFireActivated's
    // realtimeSinceStartup).
    let mut selected_gizmo: Option<usize> = None;
    let mut statue_fire_seen: [(u32, f64); 2] = [(0, 0.0); 2];
    let mut statue_lit = false;
    // Taps on the map's props (map_clicks.rs).
    let mut map_taps = map_clicks::MapClicks::default();
    let mut rec_taps = rec_taps::Taps::read();
    // What its events switch, play and sound (map_props.rs).
    let mut map_objects = map_props::MapProps::default();
    let mut map_turns = map_props::Turns::default();
    let mut map_turns_at = 0.0f32;
    let mut memory_guard = mem_guard::MemGuard::default();
    let mut hidden_parts: Vec<usize> = Vec::new();
    // Parts of a just-bought removeable still shown, with the map clock they go at.
    let mut hide_pending: Vec<(usize, f32)> = Vec::new();
    // Removeables' sales the display has played (sold_anims / sold_fx), and what is still to come:
    // a sold animation's end (its scene path) and effects (name, position) with their map clock.
    let mut sold_seen: Vec<bool> = Vec::new();
    let mut begun_seen: Vec<bool> = Vec::new();
    let mut sold_map = String::new();
    let mut ships_seen: Option<(String, (i32, u32))> = None;
    // SECTION: what the player holds or picks: placing, merging, abilities, sold towers' effects
    let mut sold_stops: Vec<(String, f32)> = Vec::new();
    let mut sold_fx_pending: Vec<(String, [f32; 3], Option<[f32; 4]>, f32)> = Vec::new();
    // CreateObjectOnRemoveableSold parts still to show, with the map clock they show at.
    let mut show_pending: Vec<(usize, f32)> = Vec::new();
    // "Set Target": the tower whose aim point the next map click sets.
    let mut picking: Option<usize> = None;
    // A Beast Handler pet move in progress: (handler id, leash slot) and whether its helper
    // message is up.
    // (Rosalia's Jump too, as slot JUMP.)
    const JUMP: usize = usize::MAX;
    let mut pet_pick: Option<(u64, usize)> = None;
    let mut pet_pick_was = false;
    let mut mod_pick_was: Option<(String, String)> = None;
    // A tower-targeted ability (Overclock) waiting for the player to click a tower.
    let mut ability_pick: Option<String> = None;
    // The tower whose own button or key started that aim (its id); None from the ability bar: the first ready one.
    let mut ability_tower: Option<u64> = None;
    // The first point of an ability used along a line (the Ace Paragon's Carpet Bomb).
    let mut ability_from: Option<[f32; 2]> = None;
    // Co-op: a patrol pick's first point (single player holds it on the tower).
    let mut patrol_from: Option<[f32; 2]> = None;
    // OverclockInput: the helper message shows InvalidTarget after a click on a banned tower.
    let mut ability_invalid: Option<&'static str> = None;
    // Support Chinook's Redeploy: the tower picked first (RedeployInput.CursorDown; its id, the match goes on meanwhile), then its
    // drop point.
    let mut redeploy_pick: Option<u64> = None;
    // InputManager.EnterCustomMode / ExitCustomMode: the ability being aimed last frame (its message).
    let mut pick_was: Option<String> = None;
    // OverclockInput.targetImages: the selectionObjectPath marker's tag on each tower it may pick.
    let mut pick_markers: HashMap<u64, u64> = HashMap::default();
    // BeastHandlerMergeInput: (source handler id, leash slot, the MergeCIData's tower ids, fixed
    // as the mode begins), the mode last frame, and CannotMergeToTower pending.
    let mut merge_pick: Option<(u64, usize, Vec<u64>)> = None;
    let mut merge_was = false;
    let mut merge_invalid = false;
    // A Geraldo shop item in hand: the next map click uses it there.
    let mut item_pick: Option<usize> = None;
    // The mode all these picks are (InputManager's custom mode), and the message it put up.
    let mut aim = aiming::Aiming::default();
    let mut point_msg = false;
    // A Power picked in the Powers menu, used on the next map click.
    let mut power_pick: Option<String> = None;
    // The tower in hand is an Insta Monkey at these tiers, and it was just taken (its first release over the
    // menu keeps it: InputManager.PrimeInsta 58.2 @0x180dbbf80, CheckPrimesOnCursorUp @0x180db4860).
    let mut placing_insta: Option<[u8; 3]> = None;
    mark("rest");
    if std::env::var_os("RRBTD6_SHARED_ASSET_CHECK").is_some(){ui::verify_shared_ui_textures(&root);render3d::verify_cooperative_upload().await;}
    if std::env::var_os("RRBTD6_RENDER_CHECK").is_some(){anim::verify_draw_submission(&root).await;render3d::verify_sprite_submission().await;}
    if std::env::var_os("RRBTD6_PREFETCH_CHECK").is_some(){anim::verify_prefetch(&root).await;}
    if std::env::var_os("RRBTD6_INSTANCE_CHECK").is_some(){instanced::verify(&root).await;}
    if std::env::var_os("RRBTD6_TEXT_CACHE_CHECK").is_some(){uitree::verify_text_layout_cache(&root).await;}
    if std::env::var_os("RRBTD6_PARTICLE_TEXTURE_CHECK").is_some(){particles::verify_texture_sharing(&root).await;}
    if std::env::var_os("RRBTD6_UPGRADE_PREP_CHECK").is_some(){particles::verify_upgrade_preparation(&root).await;}
    if std::env::var_os("RRBTD6_SHADOW_TEXTURE_CHECK").is_some(){anim::verify_shadow_sharing(&root).await;}
    if std::env::var_os("RRBTD6_MAP_BATCH_CHECK").is_some(){render3d::verify_map_batching(&root).await;}
    if std::env::var_os("RRBTD6_STATIC_MAP_CHECK").is_some(){render3d::verify_static_maps(&root).await;}
    if std::env::var_os("RRBTD6_MESH_INSTANCE_CHECK").is_some(){render3d::verify_mesh_instancing(&root).await;}
    if std::env::var_os("RRBTD6_PIPELINE_BATCH_CHECK").is_some(){render3d::verify_pipeline_batching().await;}
    // RRBTD6_PIPELINE_BREAK: macroquad's forced batch break on every material switch, as before.
    if std::env::var_os("RRBTD6_PIPELINE_BREAK").is_some(){macroquad::set_pipeline_break(true);}
    if std::env::var_os("RRBTD6_BCT_CHECK").is_some(){render3d::verify_bct(&root).await;}
    let mortar_target = tex(root.join("sprites").join("IngameUi").join("MortarTarget.png")).await;
    let mut speed = 1u32;
    let mut coop_config:Option<rrbtd6_coop::MatchStart>=None;
    let mut coop_runtime:Option<coop_game::Runtime>=None;
    let mut sent_upgrade=coop_game::SentUpgrade::default();
    // This player's Named Monkey names were sent to the current co-op match.
    let mut monkey_names_sent=false;
    // Co-op placement areas: when the current placement began (their fade-in).
    let mut coop_area_fade: Option<f64> = None;
    // Co-op start PlaceTowerHere hint deadline (shown 5 s after dismissing the Co-op popup).
    let mut coop_area_hint_until: Option<f64> = None;
    // The co-op players last seen away (to say who dropped or came back).
    let mut coop_away_seen: Vec<u8> = Vec::new();
    let mut coop_without = 0.0;
    let mut coop_away_sent = 0.0;
    // Co-op: the match's last frame and when it came, to say who a standing match waits for.
    let mut coop_moved = (0u64, 0.0f64);
    let mut coop_error:Option<String>=None;
    // A co-op match that couldn't start on this game (its map, its starting cash, its areas): the
    // Disconnected popup says why, with Home only (nothing to rejoin), and the game under it stops.
    let mut coop_unstartable=false;
    // "Connection was lost: you now follow ..." and until when: the notices of the same moment don't take its place.
    let mut coop_followed:Option<(String,f64)>=None;
    // The match stopped by itself (its connection gone for good, or it couldn't go on): the
    // Disconnected popup is over it (coop_lost.rs) and its rejoin ticket stays.
    let mut coop_lost=false;
    let mut coop_mouse_at=0.0f64;
    let mut coop_collect_at=0.0f64;
    let mut coop_last_pointer: Option<[f32; 2]> = None;
    // Mods' key and mouse events (`mod_input`): nothing is captured until a match's script listens.
    let mut mod_capture=mod_input::Capture::default();
    // Mods' camera, look and pointer lock, as this player sees them (`mod_camera`).
    let mut mod_view=mod_camera::View::default();
    let mut wide=wide_view::WideView::new();
    // SPIKE: the mod presentation layer (`mod_present`).
    let mut mod_present=mod_present::Layer::default();
    let mut present_from: Option<u32> = None;
    let mut present_keys: u128;
    let mut present_texts: Vec<mod_present::Text>;
    let mut present_effects: Vec<mod_present::Effect>;
    let mut coop_test_stage=0u8;
    // This match's rejoin ticket went as it ended.
    let mut coop_ticket_gone = false;
    // RRBTD6_COOP_TEST_PATHS=<paths, e.g. 2222200>: the playtest tower's upgrades in that order, one
    // a frame from frame 20 (how many are done here), and no selling or donating after.
    let mut coop_test_paths=0usize;
    let mut coop_test_position=None;
    let mut sprite_batch = render3d::SpriteBatch::new();
    let mut bloon_order: Vec<([f32; 2], usize)> = Vec::new();
    let mut first_looks = FirstLooks::default();
    // Per hovering tower: the display it is drawn with (another one's idle starts anew).
    let mut hover_shown: HashMap<u64, String> = HashMap::default();
    // The step the match's first Carpet Bomb plane was made at (its display had to load).
    let mut bomber_first: Option<u64> = None;
    // Each one's smoke and trail: (the step it was made in, its place among that step's) -> tag.
    let mut bomber_fx: HashMap<(u64, usize), u64> = HashMap::default();
    let mut shot_loads = ShotLoads::default();
    // A replayed recording's own bloon ids per sim frame (RRBTD6_PLAY_REC): (id, name, distance), for the drawing order.
    let mut rec_bloon_ids: HashMap<u64, Vec<(u64, String, f32)>> = HashMap::default();
    let mut sim_stats: (f64, u64, f64) = (0.0, 0, 0.0);
    // Advanced > Show Performance Stats (perf_overlay.rs).
    let mut perf = perf_overlay::PerfOverlay::default();
    // (Autotest screenshots leave it out; RRBTD6_PERF_OVERLAY=1 puts it in one.)
    let perf_env = std::env::var("RRBTD6_PERF_OVERLAY").is_ok_and(|v| v == "1");
    // SECTION: test settings from the environment (RRBTD6_...): replays, placement map, front end
    // (A replayed recording's picture: the world as of the step just taken, not the one before it that a threaded step's view shows.)
    let mut sim_shots_done = 0u64;
    // RRBTD6_PLAY_SELECT=<step>:<x>:<y>:<until>,.. (with RRBTD6_PLAY_REC): the tower standing nearest x, y (our coordinates) is
    // selected from that sim step on, as the recorder's `select`.
    let play_select: Vec<[f64; 4]> = std::env::var("RRBTD6_PLAY_SELECT").unwrap_or_default().split(',')
        .filter_map(|s| s.split(':').map(|v| v.parse().ok()).collect::<Option<Vec<f64>>>()?.try_into().ok()).collect();
    let mut rec_game: Option<game::rec_replay::Borrowed> = None;
    let sync_sim = std::env::var_os("RRBTD6_SYNC_SIM").is_some() || std::env::var_os("RRBTD6_FIXED_CLOCK").is_some() || std::env::var_os("RRBTD6_PLAY_REC").is_some();
    let mut sim_worker = sim_thread::SimWorker::new();
    let mut acc = 0.0f32;
    // Movement between two steps (glide.rs), and the time that was left over after the last frame's steps.
    let mut glide = glide::Glide::new();
    let mut auto_start = bench::args().is_some() || read_settings(&root)["auto_start"].as_bool().unwrap_or(true);
    // The selected tower stays the same one whatever left the list before it (sacrifices, planes, expired Sentries):
    // `selected` and `picking` are places in the list as it was in `tower_ids`. After every step, HUD action and hotkey.
    let mut tower_ids: Vec<u64> = Vec::new();
    macro_rules! follow_towers {
        () => {
            game.removed.clear();
            if !tower_ids.iter().copied().eq(game.towers.iter().map(|t| t.id)) {
                let now: Vec<u64> = game.towers.iter().map(|t| t.id).collect();
                selected = same_tower(&tower_ids, &now, selected);
                picking = same_tower(&tower_ids, &now, picking);
                tower_ids = now;
            }
        };
    }
    // The real game back from the sim thread (sim_thread): its steps' accumulator and timings, and
    // expired sentries moving the selection, as after inline steps.
    macro_rules! join_sim {
        () => {
            if sim_worker.running() {
                glide.forget();
                let done = frame_parts::timed(|p| &mut p.wait, || sim_worker.finish(&mut game));
                frame_parts::add(|p| { p.sim += done.stats.0; p.steps += done.stats.1; p.worst = p.worst.max(done.stats.2); });
                acc = done.acc;
                sim_stats.0 += done.stats.0;
                sim_stats.1 += done.stats.1;
                sim_stats.2 = sim_stats.2.max(done.stats.2);
                follow_towers!();
            }
        };
    }
    let mut show_placement = std::env::var("RRBTD6_PLACEMAP").is_ok();
    // An open full-screen menu (the game is paused behind it) and one requested this frame.
    let mut menu: Option<(menus::Menu, menus::Backdrop)> = None;
    // (Autotest: the last menu logged as open.)
    let mut autotest_menu_logged: Option<menus::Menu> = None;
    let mut open_menu: Option<menus::Menu> = None;
    // Whether the window was in the background last frame (Pause When Unfocused fires on the change).
    let mut was_background = false;
    // A room link opened while playing (links.rs): its code while the game asks about it.
    let mut link_offer: Option<String> = None;
    // RRBTD6_MENU=pause|upgrades: autotest opens that menu shortly before its screenshot.
    let autotest_menu = match std::env::var("RRBTD6_MENU").as_deref() {
        Ok("pause") => Some(menus::Menu::Pause),
        Ok("upgrades") => Some(menus::Menu::Upgrades),
        // (The selected tower's, or the first hero placed.)
        Ok("hero_levels") => Some(menus::Menu::HeroLevels),
        Ok("victory") => Some(menus::Menu::Victory),
        Ok("defeat") => Some(menus::Menu::Defeat),
        // (The co-op victory screen with two test players: RRBTD6_COOP_ME=<slot> is whose view,
        // RRBTD6_COOP_NAME the second player's name.)
        Ok("coop_victory") => Some(menus::Menu::CoopVictory),
        // (The same two players, out of lives.)
        Ok("coop_defeat") => Some(menus::Menu::CoopDefeat),
        // (The rank screen, then one of each reward's.)
        Ok("level_up") => Some(menus::Menu::LevelUp),
        _ => None,
    };
    let mut coop_view_test: Option<coop_end::CoopEndView> = None;
    // Victory / defeat screens: shown once when the game ends; Review Map hides them until the
    // next click.
    let mut end_shown = false;
    // What of this match is in the profile's statistics (lifetime.rs).
    let mut stats_run = lifetime::Run::default();
    let mut review = review::Review::default();
    let mut force_won = false;
    // The front end (main menu -> map -> difficulty -> mode). Autotests start in the game unless
    // RRBTD6_FRONT=main|maps|difficulty|modes asks for a front-end screenshot.
    let mut pause_options_test=if std::env::var_os("RRBTD6_AUTOTEST").is_some(){std::env::var("RRBTD6_PAUSE_OPTIONS").ok()}else{None};
    let mut options_back_test=if std::env::var_os("RRBTD6_AUTOTEST").is_some(){std::env::var("RRBTD6_OPTIONS_BACK_FRAME").ok().and_then(|s|s.parse::<u32>().ok())}else{None};
    let mut front = frontend::FrontEnd::new(&root);
    // Room links (rrbtd6://join/...): this run's, and any opened while it runs.
    if std::env::var_os("RRBTD6_AUTOTEST").is_none() {
        links::register(&root);
        front.link_inbox = links::listen(&root);
        front.pending_join = links::from_args().and_then(|l| links::join_code(&l));
    }
    boot!(8,"Trimming the Gardens...",async{menus::warm_menu_snapshot();});
    if startup.is_some() {
        let mut names=boot!(8,"Trimming the Gardens...",front.prepare_home_entry());
        if std::env::var_os("RRBTD6_NO_TITLE_PRELOAD").is_none(){names.extend(startup::title_sprites(&root));}
        let preparation=hud.as_ref().map(|h|h.sprites.prepare(&names));
        let (plane, prepared) = boot!(8, "Trimming the Gardens...", async {
            let plane = anim::AnimModel::load(&root.join("models/startup_plane")).await;
            let prepared = match preparation { Some(work) => work.await, None => Vec::new() };
            (plane, prepared)
        });
        if let Some(h) = hud.as_mut() { h.sprites.install_prepared(prepared); }
        if let Some(screen) = startup.as_mut() { screen.set_plane(plane); }
    }
    let front_shot = std::env::var("RRBTD6_FRONT").ok();
    front.screen = match front_shot.as_deref() {
        Some("maps") => frontend::Screen::Maps,
        Some("heroes") => frontend::Screen::Heroes,
        Some("loading") => frontend::Screen::Loading,
        Some("monkeys") => frontend::Screen::Monkeys,
        Some("difficulty") => frontend::Screen::Difficulty,
        Some("custommatch") => frontend::Screen::Difficulty,
        // custommaps: the map select as a single-player Custom match's map picker.
        Some("custommaps") => frontend::Screen::Maps,
        Some("modes") => frontend::Screen::Modes,
        Some("modes_hard") => {front.preview_hard_modes();frontend::Screen::Modes}
        Some("settings") => frontend::Screen::Settings,
        Some("advanced") => frontend::Screen::Advanced,
        Some("hotkeys") => frontend::Screen::Hotkeys,
        Some("extras") => frontend::Screen::Extras,
        Some("language") => frontend::Screen::Language,
        // content / creator: the Mods page on the Content Browser / Creator Hub (Social's Play / Create).
        Some("content") => {front.mods_entry=1;frontend::Screen::Menu(frontend::MenuPage::Mods)}
        Some("creator") => {front.mods_entry=2;frontend::Screen::Menu(frontend::MenuPage::Mods)}
        Some(name) => frontend::MenuPage::from_name(name).map(frontend::Screen::Menu).unwrap_or(frontend::Screen::Main),
        _ => frontend::Screen::Main,
    };
    if front_shot.as_deref() == Some("custommatch") { front.preview_custom_match(); }
    if front_shot.as_deref() == Some("custommaps") { front.preview_custom_match(); front.screen = frontend::Screen::Maps; }
    // RRBTD6_MAP_TIER=<0..3>[:<page>]: the map select's difficulty tab (and its page; a large one
    // is the tab's last).
    if let Some(v) = std::env::var("RRBTD6_MAP_TIER").ok() {
        let (t, p) = v.split_once(':').map_or((v.as_str(), "0"), |(t, p)| (t, p));
        if let (Ok(t), Ok(p)) = (t.parse(), p.parse()) { front.set_map_tier(t, p); }
    }
    // RRBTD6_MAP_SEARCH=<text>: its search panel open with this text (empty: just open).
    if let Ok(text) = std::env::var("RRBTD6_MAP_SEARCH") { front.set_map_search(text); }
    // (Autotest home shots: every home motion model loaded first, so frame counts and
    // RRBTD6_HOME_INTERACT_FRAME start from the finished island, not the static scene pose.)
    if std::env::var_os("RRBTD6_AUTOTEST").is_some() && front_shot.as_deref() == Some("main") && startup.is_none() { front.prepare_home_entry().await; }
    let mut in_front = std::env::var("RRBTD6_AUTOTEST").is_err() || front_shot.is_some() || startup_test;
    if let Some(v) = saved_volumes {
        front.sliders[..3].copy_from_slice(&v);
    }
    // Advanced settings (FPS limit / counter, render scale) and the 3D view's offscreen target.

    front.adv = adv.clone();
    let mut binds = keybinds::Keybinds::load(&read_settings(&root));
    front.binds = binds.clone();
    let mut view_rt: Option<(RenderTarget, u32, u32)> = None;
    let mut frame_t0 = std::time::Instant::now();
    // Mod shaders' stall detector (shader_guard); runs once a mod override has drawn.
    let mut shader_stalls = shader_guard::Detector::default();
    let mut shader_stalls_seen = false;
    let mut frame_pacer = frame_pacer::FramePacer::default();
    let legacy_pacing = std::env::var_os("RRBTD6_LEGACY_FRAME_PACING").is_some();
    {
        let px = saved_cursor_px(&read_settings(&root));
        set_cursor_px(px);
        front.cursor_px = px;
    }
    // SECTION: next map to load; which towers an autotest buys
    // A map to load at the top of the next frame (front end Play, N key).
    let mut pending_map: Option<String> = None;
    // (A continued save's mods left switched by a crash: the player's own come back.)
    restore_own_mods(&root);
    // Single-player map saves (saved_games.rs): the match's, and a Continue being loaded.
    let mut save_meta: Option<std::sync::Arc<saved_games::Meta>> = None;
    let mut pending_continue: Option<saved_games::Save> = None;
    // A community challenge being played solo: game.json's mode name and its rules.
    // (mode, rules, mod ids of a challenge that brings mods)
    let mut solo_challenge: Option<(String, rrbtd6_coop::Challenge, Vec<String>)> = None;
    // A boss event's game being started (its family, elite, spawn rounds): Game::boss_game at load.
    let mut solo_boss: Option<rrbtd6_coop::ChallengeBoss> = None;
    // The boss game's beaten tiers already put in the player's save (Profile::boss_tiers, boss_records).
    let mut boss_tracker = boss_records::Tracker::default();
    // The single-player Custom match's setup (it plays as a `solo_challenge` and has its own save slot).
    let mut solo_custom: Option<saved_games::CustomSetup> = None;

    // Self-test: place towers at the first valid spots near the track, play, screenshot, exit.
    let autotest = std::env::var("RRBTD6_AUTOTEST").ok();
    let presentation_check=autotest.is_some()&&std::env::var_os("RRBTD6_PRESENTATION_CHECK").is_some();
    let late_tower=if autotest.is_some(){std::env::var("RRBTD6_LATE_TOWER").ok().and_then(|s|{
        let (name,frame)=s.split_once(':')?;
        Some((game.tower_defs.iter().position(|(id,_)|id==name)?,frame.parse::<u32>().ok()?))
    })}else{None};
    let late_preview=late_tower.is_some()&&std::env::var_os("RRBTD6_LATE_PREVIEW").is_some();
    let upgrade_case=if autotest.is_some(){std::env::var("RRBTD6_UPGRADE_CASE").ok().and_then(|s|{
        let v:Vec<usize>=s.split(':').map(str::parse).collect::<Result<_,_>>().ok()?;
        (v.len()==4&&v[2]<3).then(||(v[0],v[1] as u32,v[2],v[3] as u32))
    })}else{None};
    let mut bench_run:Option<bench::Run>=None;
    let mut frame_capture=frame_bench::Capture::from_env();
    let bench_steps=if autotest.is_some()&&frame_capture.is_some(){Some(std::env::var("RRBTD6_BENCH_STEPS").ok().and_then(|v|v.parse::<u32>().ok()).unwrap_or(2).clamp(1,60))}else{None};
    // (A --bench game runs on real time, as play does: its effects must too, or they outlive their shots below 60 FPS and pile up.)
    let bench_play=bench::args().is_some()&&(bench_steps.is_none()||std::env::var_os("RRBTD6_BENCH_REALTIME").is_some());
    if bench_steps.is_some(){game.lives=1.0e12;}
    let bench_round=if bench_steps.is_some(){std::env::var("RRBTD6_BENCH_ROUND").ok().and_then(|r|r.parse::<usize>().ok())}else{None};
    let bench_spawn:Option<(String,usize)>=std::env::var("RRBTD6_BENCH_SPAWN").ok().and_then(|v|{let (a,b)=v.split_once(':')?;Some((a.to_string(),b.parse().ok()?))});
    let bench_warmup=std::env::var("RRBTD6_BENCH_WARMUP").ok().and_then(|v|v.parse::<u32>().ok()).unwrap_or(300);
    let gallery = std::env::var("RRBTD6_GALLERY").is_ok();
    mark("loop");
    let mut front_open_after=autotest.as_ref().and_then(|_|std::env::var("RRBTD6_FRONT_OPEN_AFTER").ok()).and_then(|v|{let (frame,page)=v.split_once(':')?;Some((frame.parse::<u32>().ok()?,frontend::MenuPage::from_name(page)?))});
    let mut frames = 0u32;
    let mut refresh_models_after_menu=false;
    let mut music_place:(Option<String>,(String,String))=(Some(String::new()),Default::default());
    let mut boss_music:(Option<String>,Option<String>)=(None,None);
    let frontend_timing=std::env::var("RRBTD6_TIMING").is_ok();
    let (mut frontend_samples,mut frontend_cpu,mut frontend_max)=(0u32,0.0f64,0.0f64);
    let mut hud_time = 0.0f64;
    // CPU time spent submitting bloons (autotest log).
    let mut bloon_time = 0.0f64;
    // Our CPU time per frame and the time spent in next_frame (GPU submit, swap).
    let (mut cpu_time, mut flip_time) = (0.0f64, 0.0f64);
    // RRBTD6_TOWERS: tower indices (tower_defs order) the autotest cycles through, default "0";
    // letters count on from 10 (a = 10). Or comma-separated tower names ("MonkeySub,Mermonkey").
    let by_name: Vec<usize> = std::env::var("RRBTD6_TOWERS")
        .map(|s| s.split(',').filter_map(|n| game.tower_defs.iter().position(|(x, _)| x == n.trim())).collect())
        .unwrap_or_default();
    let autotest_towers: Vec<usize> = std::env::var("RRBTD6_TOWERS")
        .ok()
        .filter(|_| by_name.is_empty())
        .ok_or(())
        .map(|s| {
            s.bytes()
                .filter_map(|b| match b {
                    b'0'..=b'9' => Some(usize::from(b - b'0')),
                    b'a'..=b'z' => Some(usize::from(b - b'a') + 10),
                    _ => None,
                })
                .filter(|&d| d < game.tower_defs.len())
                .collect()
        })
        .ok()
        .filter(|v: &Vec<usize>| !v.is_empty())
        .or((!by_name.is_empty()).then(|| by_name.clone()))
        .unwrap_or_else(|| vec![0]);
    // SECTION: autotest: buys towers and heroes, upgrades, sets levels and cash
    if autotest.is_some() {
        // (RRBTD6_SEED before the towers are bought: some draw as they are, the Druid's Spirit of the Forest.)
        if let Some(seed) = std::env::var("RRBTD6_SEED").ok().and_then(|v| v.parse::<i32>().ok()) {
            game.freeplay_seed = seed;
        }
        if let Some(c) = std::env::var("RRBTD6_CASH").ok().and_then(|v| v.parse().ok()) {
            game.cash = c;
        }
        // RRBTD6_LIVES: starting lives (tools/sweep.py's late-game runs keep playing).
        if let Some(l) = std::env::var("RRBTD6_LIVES").ok().and_then(|v| v.parse().ok()) {
            game.lives = l;
        }
        let mut placed = 0;
        // RRBTD6_PLACE: comma-separated track distances to place towers next to (one each; default 3).
        let spots: Vec<f32> = std::env::var("RRBTD6_PLACE")
            .ok()
            .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
            .filter(|v: &Vec<f32>| !v.is_empty())
            .unwrap_or_else(|| vec![300.0, 520.0, 700.0]);
        // RRBTD6_PLACE_AT: "x,y;x,y;..." exact positions (the clone's: the game's y negated), as a
        // SimRecorder scenario places them, instead of next to track distances.
        let at: Vec<[f32; 2]> = std::env::var("RRBTD6_PLACE_AT").ok().map(|s| s.split(';').filter_map(|p| {
            let v: Vec<f32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (v.len() == 2).then(|| [v[0], v[1]])
        }).collect()).unwrap_or_default();
        for p in &at {
            if game.place(autotest_towers[placed % autotest_towers.len()], *p) {
                placed += 1;
            } else {
                eprintln!("autotest: RRBTD6_PLACE_AT {:?} refused for {} (off the map, on the track or an obstacle, or no cash)", p, game.tower_defs[autotest_towers[placed % autotest_towers.len()]].0);
            }
        }
        'outer: for &d in if at.is_empty() && bench::args().is_none() && pointer_play.is_none() { &spots[..] } else { &[] } {
            let c = game.track.pos(d);
            // Further out when the near ring has no room (water towers need the pond).
            'ring: for r in [24.0f32, 40.0, 60.0, 90.0, 130.0] {
                for k in 0..48 {
                    let a = k as f32 / 48.0 * std::f32::consts::TAU;
                    let p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
                    if game.place(autotest_towers[placed % autotest_towers.len()], p) {
                        placed += 1;
                        if placed == spots.len() { break 'outer; }
                        break 'ring;
                    }
                }
            }
        }
        // RRBTD6_PATHS also upgrades the first towers straight away.
        if let Ok(s) = std::env::var("RRBTD6_PATHS") {
            for t in 0..game.towers.len() {
                for path in s.bytes().filter_map(|b| b.checked_sub(b'0').map(usize::from)).filter(|&p| p < 3) {
                    // (A Sun Temple sacrifices the towers after it: they're gone from the list.)
                    while t < game.towers.len() && game.upgrade(t, path) {}
                }
            }
        }
        // RRBTD6_TIERS=<302,040,...>: the placed towers' tiers, in order (as a recording's "id": "SniperMonkey-302").
        for (t, tiers) in std::env::var("RRBTD6_TIERS").iter().flat_map(|s| s.split(',')).enumerate() {
            for (path, n) in tiers.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').enumerate() {
                for _ in 0..n { if t < game.towers.len() { game.upgrade(t, path); } }
            }
        }
        // RRBTD6_HERO_LEVEL=<n>: each placed hero at that level (looks only; no xp / abilities bought).
        if let Some(lv) = std::env::var("RRBTD6_HERO_LEVEL").ok().and_then(|v| v.parse::<u8>().ok()) {
            for t in 0..game.towers.len() {
                if game.towers[t].sub.is_none() && game.hero_def(game.towers[t].def).is_some() {
                    game.towers[t].tiers[0] = lv;
                }
            }
        }
        // RRBTD6_GERALDO_LEVEL=<n>: each placed Geraldo at that level (his shop's items unlocked).
        if let Some(lv) = std::env::var("RRBTD6_GERALDO_LEVEL").ok().and_then(|v| v.parse::<u8>().ok()) {
            for t in 0..game.towers.len() {
                if game.towers[t].sub.is_none() && game.tower_defs[game.towers[t].def].0 == "Geraldo" {
                    game.towers[t].tiers[0] = lv;
                    let r = game.round as i32;
                    game.geraldo_unlock_items(t, r, false);
                }
            }
        }
        // RRBTD6_USE: "<what>@<where>;..." Geraldo items (by name) or Powers ("power:<id>"),
        // used at once, for checking their visuals. <where> is "x,y", "t<d>" (on the track at
        // distance d) or "n<d>" (the first spot near track distance d that takes it; for an item
        // used on a tower, the tower nearest that distance).
        if let Ok(s) = std::env::var("RRBTD6_USE") {
            let powers: serde_json::Value = std::fs::read_to_string(root.join("game").join("powers.json")).ok()
                .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            for entry in s.split(';').filter(|e| !e.trim().is_empty()) {
                let (what, wh) = entry.split_once('@').unwrap_or((entry, "n300"));
                let (what, wh) = (what.trim(), wh.trim());
                let ok_at = |game: &Game, p: [f32; 2]| -> bool {
                    if let Some(id) = what.strip_prefix("power:") {
                        game.power_ok(id, &powers[id]["behaviors"], p)
                    } else {
                        game.geraldo_items().iter().position(|it| it.name == what).is_some_and(|i| game.item_spot_ok(i, p))
                    }
                };
                let spot = if let Some(d) = wh.strip_prefix('t').and_then(|d| d.parse::<f32>().ok()) {
                    Some(game.track.pos(d))
                } else if let Some(d) = wh.strip_prefix('n').and_then(|d| d.parse::<f32>().ok()) {
                    let c = game.track.pos(d);
                    (0..240).map(|i| {
                        let (r, a) = (i as f32 * 0.6, i as f32 * 2.4);
                        [c[0] + r * a.cos(), c[1] + r * a.sin()]
                    }).find(|&p| ok_at(&game, p))
                } else {
                    let v: Vec<f32> = wh.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    (v.len() == 2).then(|| [v[0], v[1]])
                };
                let used = spot.is_some_and(|p| if let Some(id) = what.strip_prefix("power:") {
                    game.use_power(id, &powers[id]["behaviors"], p)
                } else {
                    game.geraldo_items().iter().position(|it| it.name == what).is_some_and(|i| game.use_item(i, p))
                });
                eprintln!("autotest: use {what} at {spot:?}: {used}");
            }
        }
        // RRBTD6_NECRO_PICK: each Necromancer's spawn segment set at the track nearest it.
        if std::env::var("RRBTD6_NECRO_PICK").is_ok() {
            for t in 0..game.towers.len() {
                if game.is_necro(t) {
                    let p = game.towers[t].pos;
                    game.necro_select(t, p);
                }
            }
        }
        // RRBTD6_GALLERY=<tower>: that tower in a grid of tiers (RRBTD6_GALLERY_TIERS, comma
        // list, default every path's 1-5 plus 000), no bloons, for checking models.
        if let Ok(name) = std::env::var("RRBTD6_GALLERY") {
            game.towers.clear();
            game.cash = 1e12;
            if let Some(def) = game.tower_defs.iter().position(|(n, _)| *n == name) {
                let tiers: Vec<String> = std::env::var("RRBTD6_GALLERY_TIERS")
                    .map(|s| s.split(',').map(str::to_string).collect())
                    .unwrap_or_else(|_| ["000", "100", "200", "300", "400", "500", "010", "020", "030", "040", "050", "001", "002", "003", "004", "005"].map(String::from).to_vec());
                // 6 x 3 grid over the middle of the map, each spot nudged until placement works.
                let mut k = 0;
                'grid: for gy in 0..3 {
                    for gx in 0..6 {
                        if k >= tiers.len() {
                            break 'grid;
                        }
                        let c = [-150.0 + gx as f32 * 48.0, -70.0 + gy as f32 * 60.0];
                        let spot = (0..40).map(|i| {
                            let (r, a) = (i as f32 * 1.5, i as f32 * 2.4);
                            [c[0] + r * a.cos(), c[1] + r * a.sin()]
                        }).find(|&p| game.place(def, p));
                        if spot.is_some() {
                            // (The placed tower itself, not a pet it made: Corvus's Spirit.)
                            let t = (0..game.towers.len()).rev().find(|&i| game.towers[i].def == def && game.towers[i].sub.is_none()).unwrap_or(game.towers.len() - 1);
                            let b = tiers[k].as_bytes();
                            // (A hero's level key, "1000" = level 10: tiers [level, 0, 0].)
                            game.towers[t].tiers = if b.len() > 3 {
                                [(tiers[k].parse::<u32>().unwrap_or(100) / 100).min(255) as u8, 0, 0]
                            } else {
                                [b[0] - b'0', b[1] - b'0', b[2] - b'0']
                            };
                            game.towers[t].angle = -std::f32::consts::FRAC_PI_2;
                            k += 1;
                        }
                    }
                }
                eprintln!("autotest: gallery {name}: {k} of {}", tiers.len());
            }
        }
        if let Some(a)=bench::args(){bench::setup(&mut game,&a.spec);bench_run=Some(bench::Run::new(a));frame_parts::start();}
        // RRBTD6_PARAGON: the three placed towers become 5-0-0, 0-5-0 and 0-0-5, then the
        // first buys its Paragon.
        if std::env::var("RRBTD6_PARAGON").is_ok() && game.towers.len() >= 3 {
            for (i, k) in [[5, 0, 0], [0, 5, 0], [0, 0, 5]].into_iter().enumerate() {
                game.towers[i].tiers = k;
            }
            if std::env::var("RRBTD6_PARAGON").as_deref() == Ok("popup") {
                open_menu = Some(menus::Menu::Paragon);
            } else if std::env::var("RRBTD6_PARAGON").as_deref() == Ok("ready") {
                // Tiers set only: the panel offers the Paragon.
            } else {
                eprintln!("autotest: paragon {}", game.buy_paragon(0, 0.0));
                // RRBTD6_PARAGON_DEGREE=d: the bought Paragon at degree d (its display level).
                if let Some(d) = std::env::var("RRBTD6_PARAGON_DEGREE").ok().and_then(|v| v.parse::<u32>().ok()) {
                    let def = game.towers[0].def;
                    if let Some(base) = game.tower_tiers[def].as_ref().and_then(|x| x.paragon.as_ref()).map(|p| p.tier.clone()) {
                        game.towers[0].paragon = Some((d.clamp(1, 100), std::sync::Arc::new(game.paragon_tier(&base, d.clamp(1, 100)))));
                    }
                }
            }
            for tw in &game.towers {
                eprintln!("autotest: tower {} tiers {:?} sub {} paragon {:?}", game.tower_defs[tw.def].0, tw.tiers, tw.sub.is_some(), tw.paragon.as_ref().map(|p| p.0));
            }
        }
        // RRBTD6_UPGRADES="5,2,0;0,5,0": buys the placed towers' upgrades, a path count each in turn.
        if let Ok(v) = std::env::var("RRBTD6_UPGRADES") {
            let placed: Vec<u64> = game.towers.iter().filter(|t| t.sub.is_none()).map(|t| t.id).collect();
            for (id, want) in placed.into_iter().zip(v.split(';')) {
                for (path, n) in want.split(',').filter_map(|x| x.trim().parse::<usize>().ok()).enumerate().take(3) {
                    for _ in 0..n {
                        let Some(t) = game.towers.iter().position(|t| t.id == id) else { break };
                        if !game.upgrade(t, path) { eprintln!("autotest: upgrade {want} path {path} refused"); break; }
                        game.step();
                    }
                }
            }
        }
        // RRBTD6_MODE=Point|Pursuit|...: targeting mode for every placed tower.
        if let Some(m) = std::env::var("RRBTD6_MODE").ok().and_then(|v| game::TargetMode::parse(&v)) {
            for tw in &mut game.towers {
                tw.target = m;
            }
        }
        eprintln!("autotest: placed {placed} towers, cash {}", game.cash);
        for (i, tw) in game.towers.iter().enumerate() {
            eprintln!("autotest: tower {i} at {:?}", tw.pos);
        }
        // RRBTD6_SELECT=n: which placed tower starts selected (default the first; a gallery's too).
        let placed = if gallery && std::env::var_os("RRBTD6_SELECT").is_some() { placed.max(game.towers.len()) } else { placed };
        let pick = std::env::var("RRBTD6_SELECT").ok().and_then(|v| v.parse().ok()).unwrap_or(0).min(placed.max(1) - 1);
        selected = (placed > 0 && std::env::var("RRBTD6_NOSELECT").is_err()).then_some(pick);
        // RRBTD6_ROUND=n: start at round n (40: first MOAB); past the mode's last round, in
        // freeplay (the victory screen's Freeplay).
        if let Some(r) = std::env::var("RRBTD6_ROUND").ok().and_then(|v| v.parse::<usize>().ok()) {
            if r > game.total_rounds() {
                game.start_freeplay();
            }
            game.round = r.clamp(1, game.total_rounds()) - 1;
        }
        // RRBTD6_BOSS=<family>[:<elite 0|1>[:<spawn rounds, comma separated>]] (autotest looks only): a boss event
        // game as the menus start one (the recorder's `# boss` header); RRBTD6_SEED=n sets the random seed.
        if let Ok(s) = std::env::var("RRBTD6_BOSS") {
            let mut it = s.split(':');
            let family = it.next().unwrap_or("Vortex").to_string();
            let elite = it.next() == Some("1");
            // (Third field: the tier 1-5 to start at, or the spawn rounds, comma separated.)
            let third = it.next().unwrap_or("1");
            let spawn_rounds: Vec<i32> = if third.contains(',') { third.split(',').filter_map(|v| v.parse().ok()).collect() } else { vec![39, 59, 79, 99, 119] };
            let tier_round = if third.contains(',') { None } else { third.parse::<usize>().ok().filter(|t| (1..=5).contains(t)).map(|t| spawn_rounds[t - 1] as usize) };
            // (The data beside the exe when there is some, as the game itself reads it; else the build's checkout.)
            let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("local_extracted")));
            let built = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
            let root_buf = beside.filter(|d| d.join("game/bosses.json").is_file()).unwrap_or(built);
            let root = root_buf.as_path();
            game.set_boss_game(Some(crate::game::BossGame {
                family, elite, spawn_rounds, current: None, challenge: true,
                tiers: std::sync::Arc::new(boss_logic::load(root)),
                curves: std::sync::Arc::new(boss_logic::load_curves(root)),
                minions: std::sync::Arc::new(boss_logic::load_minions(root)),
                ..Default::default()
            }));
            // (RRBTD6_BOSS=<family>:<elite>:<tier>: that tier's spawn round, past the mode's round count.)
            // (start_round returns at once from round >= total_rounds(): the mode's end moves past the boss round.)
            if let Some(r) = tier_round {
                if r + 1 >= game.total_rounds() { game.end_round = r + 2; }
                game.round = r;
            }
            // (The recorder's lives cap, so leaks don't end the look.)
            if std::env::var_os("RRBTD6_LIVES").is_none() { game.lives = 1e6; }
            game.lives_max = Some(1e6);
        }
        // SECTION: autotest: seed, a recording played back (RRBTD6_PLAY_REC), bosses, powers
        if let Some(seed) = std::env::var("RRBTD6_SEED").ok().and_then(|v| v.parse::<i32>().ok()) {
            game.freeplay_seed = seed;
        }
        if let Some(round)=bench_round{
            let degree=std::env::var("RRBTD6_BENCH_DEGREE").ok().and_then(|v|v.parse::<u32>().ok()).unwrap_or(20).clamp(1,100);
            round_bench::setup(&mut game,round,degree);selected=None;auto_start=false;
            // RRBTD6_BENCH_SPAWN=<bloon>:<n>: only those, sent at spacing 0 when the warm-up ends
            // (the round itself is round 1's few Reds).
            if bench_spawn.is_some(){game.round=0;}
        }
        // RRBTD6_FIXED_CLOCK=1: every frame lasts 1/60 s for the effects and animations too, the steps run inline and
        // none is put off, so two runs of one scene give the same picture. For before/after pictures.
        if std::env::var_os("RRBTD6_FIXED_CLOCK").is_some() { macroquad::time::use_fixed_clock(); }
        // RRBTD6_PLAY_REC=<file.rec> (with RRBTD6_SIMFRAMES=<n>, RRBTD6_MAP=<its map>, no RRBTD6_TOWERS): the recording replayed
        // by the regression test's own body (game/rec_replay.rs, data from RRBTD6_REC_DATA or local_extracted beside the exe)
        // up to sim frame n, and that game drawn frozen. Debug only.
        if let Ok(rec) = std::env::var("RRBTD6_PLAY_REC") {
            let n = std::env::var("RRBTD6_SIMFRAMES").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(300);
            if std::env::var_os("RRBTD6_REC_DATA").is_none() {
                if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("local_extracted"))) {
                    unsafe { std::env::set_var("RRBTD6_REC_DATA", d) };
                }
            }
            crate::platform::lock_math();
            // (The last RRBTD6_PLAY_LEAD sim frames (default 150) are drawn one by one, so the effects that play at frame n
            // were spawned and timed as in play. The replay takes each of those steps: rec_replay.rs Borrowed.)
            let lead = std::env::var("RRBTD6_PLAY_LEAD").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(150);
            match game::rec_replay::Borrowed::start(&rec, n.saturating_sub(lead)) {
                Some((r, g)) => {
                    game = g;
                    rec_game = Some(r);
                    // (Another match than the one the pick was put on; a recording's own is in RRBTD6_HERO_SKIN.)
                    set_hero_skin(&mut game, &root, None);
                    if let Ok(text) = std::fs::read_to_string(&rec) {
                        let mut at = None;
                        for l in text.lines() {
                            let mut f = l.split(' ');
                            match f.next() {
                                Some("F") => at = f.next().and_then(|v| v.parse::<u64>().ok()).filter(|s| *s + 2 >= game.sim_elapsed && *s <= n + 2),
                                Some("B") => if let (Some(s), Some(Ok(id)), Some(name), Some(Ok(d))) = (at, f.next().map(str::parse), f.next(), f.next().map(str::parse)) {
                                    rec_bloon_ids.entry(s).or_default().push((id, name.to_owned(), d));
                                },
                                _ => {}
                            }
                        }
                    }
                    // (The replay queued every one-shot effect of its 300 frames for the first drawn frame: dropped, so the
                    // picture shows the effects that are playing at this frame, not all of them at once.)
                    game.sacrifices.clear();
                    game.upgrade_fx.clear();
                    game.spell_fx.clear();
                    // (A picture within the lead of the start keeps the start towers' placement stars; the real game's are over by its
                    // visual restart, after 2 s of standing still.)
                    if n > lead || std::env::var_os("RRBTD6_VISUAL_START").is_some() {
                        game.place_fx.clear();
                        // (One made at a height comes this way too: the Wizard Lord Phoenix's blast, at 250.)
                        game.hit_fx.clear();
                        game.hit_lives.clear();
                        // (Real vb_MortarMonkey_050: the flash of the throw a step before the restart plays from the restart.)
                        game.muzzle_fx.clear();
                        game.eject_shots.clear();
                    }
                    // (A hero's drop-in is over by then: real skin_Quincy_*_l01 12 to 29 shoots. One of a higher level was raised last: his
                    // level-up is under way and starts again, _l03 to _l20.)
                    if std::env::var_os("RRBTD6_VISUAL_START").is_some() {
                        for i in 0..game.towers.len() {
                            if game.hero_def(game.towers[i].def).is_some() {
                                let raised = game.towers[i].tiers[0] > 1;
                                game.towers[i].show = raised.then(|| (game.upgrade_show(i), 0.0));
                            }
                        }
                    }
                    game.shot_fx.clear();
                    game.line_shows.clear();
                    game.line_tips.clear();
                    game.ability_fx.clear();
                    game.vine_fx.clear();
                    game.text_fx.clear();
                    game.sfx.clear();
                    game.pops.clear();
                    game.cash_pops.clear();
                    game.hit_texts.clear();
                    game.tracers.clear();
                    game.beams.clear();
                    game.bolts.clear();
                    bolts.clear();
                    game.bursts.clear();
                    game.removed.clear();tower_ids=game.towers.iter().map(|t|t.id).collect();
                    // (The replay's tower list has no chosen hero at the front, as the menu's game has: the displays are read again
                    // in its order. Without this Quincy got Ezili's model folder and no picture.)
                    tower_visual_ids = game.tower_defs.iter().enumerate().map(|(i, (id, _))| (id.clone(), game.tower_model(i).to_owned())).collect();
                    let names: Vec<_> = tower_visual_ids.iter().map(|(_, model)| model.clone()).collect();
                    (tier_index, attack_index) = tower_metadata(&root, &names);
                    overlay_mod_visuals(&game, &mut tier_index, &mut attack_index);
                    hero_skins::add_player_looks(&game, &root, &mut tier_index, &mut attack_index);
                    tier_fx = names.iter().map(|name| tier_effects(&root, name)).collect();
                    models_loaded = vec![false; names.len()];
                    tower_models = (0..names.len()).map(|_| None).collect();
                    tower_anims = (0..names.len()).map(|_| None).collect();
                    tier_anims.clear();
                    idle_picks.clear();
                    air_made.clear(); air_moves.clear();
                    // (The replayed game is another one than the menu's: it puts its test skins on itself.)
                    if std::env::var_os("RRBTD6_HERO_SKIN").is_some() { set_hero_skin(&mut game, &root, None); }
                    eprintln!("autotest: play_rec sim frame {} projectiles {} bloons {} towers {} carpet planes {}", game.sim_elapsed, game.projectiles.len(), game.bloons.len(), game.towers.len(), game.carpet_bombers().len());
                }
                None => eprintln!("autotest: play_rec: the recording ended before sim frame {n}"),
            }
        } else if std::env::var_os("RRBTD6_NOSTART").is_none() { game.start_round(); }
        if std::env::var_os("RRBTD6_BOSS").is_some() && std::env::var_os("RRBTD6_NOSTART").is_none() {
            eprintln!("autotest: boss: round index {} active {} bloons {} boss event {}", game.round, game.round_active, game.bloons.len(),
                game.boss_game.as_ref().is_some_and(|b| b.current.is_some()));
        }
        // RRBTD6_MAP_ACTIONS="click:<name>;sell:<removeable name>;...": map props tapped (the name
        // the simulation gets, Map.InteractableClicked) and obstacles bought, in order (map
        // events and their prop animations, map_motion.rs).
        if let Ok(s) = std::env::var("RRBTD6_MAP_ACTIONS") {
            for entry in s.split(';').filter(|e| !e.trim().is_empty()) {
                let ok = match entry.trim().split_once(':') {
                    Some(("click", name)) => game.map_click(name),
                    Some(("sell", name)) => (0..64).find(|&i| game.removeable(i).is_some_and(|r| r.name == name)).is_some_and(|i| game.sell_removeable(i)),
                    _ => false,
                };
                eprintln!("autotest: map action {entry}: {ok}");
            }
        }
        // RRBTD6_SANDBOX=<bloon>: the sandbox menu open, RRBTD6_SANDBOX_COUNT (10) of that bloon sent
        // RRBTD6_SANDBOX_SPACING (0.3) apart.
        if let Ok(b) = std::env::var("RRBTD6_SANDBOX") {
            if let Some(h) = hud.as_mut() {
                if std::env::var_os("RRBTD6_SELECT").is_some() {
                    h.sandbox.open = true;
                } else {
                    h.toggle_sandbox(&mut selected);
                }
            }
            let count = std::env::var("RRBTD6_SANDBOX_COUNT").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
            let spacing = std::env::var("RRBTD6_SANDBOX_SPACING").ok().and_then(|v| v.parse().ok()).unwrap_or(0.3);
            game.sandbox_spawn(&b, false, false, false, count, spacing);
        }
        if std::env::var_os("RRBTD6_HUD_POWERS").is_some() {
            if let Some(h) = hud.as_mut() {
                h.toggle_powers();
            }
        }
        if std::env::var_os("RRBTD6_HUD_GERALDO").is_some() {
            if let Some(h) = hud.as_mut() {
                if let Some(idx) = game.towers.iter().position(|tw| tw.sub.is_none() && game.tower_defs[tw.def].0 == "Geraldo") {
                    selected = Some(idx);
                    h.geraldo.open_for = Some(game.towers[idx].id);
                    h.geraldo.set_open(true);
                }
            }
        }
        // RRBTD6_HUD_SPELLBOOK: the first Corvus selected with his spellbook open (its spell
        // RRBTD6_SPELLBOOK_PICK=<CorvusSpellType> selected in the info panel).
        if std::env::var_os("RRBTD6_HUD_SPELLBOOK").is_some() {
            if let Some(h) = hud.as_mut() {
                if let Some(idx) = game.towers.iter().position(|tw| tw.sub.is_none() && game.tower_defs[tw.def].0 == "Corvus") {
                    selected = Some(idx);
                    h.spellbook.open_for = Some(game.towers[idx].id);
                    h.spellbook.set_open(true);
                    h.spellbook.pick(std::env::var("RRBTD6_SPELLBOOK_PICK").ok().and_then(|v| v.parse().ok()));
                }
            }
        }
        speed = std::env::var("RRBTD6_SPEED").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    }
    // RRBTD6_BENCH_SPEED: a frame bench's game speed (with real-time stepping).
    if let Some(s)=std::env::var("RRBTD6_BENCH_SPEED").ok().and_then(|v|v.parse().ok()){speed=s;}
    // (RRBTD6_CORVUS_CAST's casts done, a bit per listed spell.)
    let mut corvus_cast_done: u64 = 0;

    // What the last match's loading screen loaded (towers' first tiers, MOABs), so that the next match starts as fast; whether anything
    // else of a match may still be loaded; since when the menu is up; the pictures that let go of something, the longest one's ms.
    const MENU_KEEPS_SECS: f64 = 3.0;
    let mut match_warm: (HashSet<(usize, String)>, HashSet<String>) = Default::default();
    let mut match_leftovers = false;
    let mut menu_since: Option<f64> = None;
    let mut menu_freeing = (0u32, 0.0f64);
    let mut frames_swept = 0.0f64;
    #[cfg(not(target_os = "ios"))]
    let mut discord=discord_status::Status::new(autotest.is_none()&&discord_status::players_run(std::env::vars_os().map(|(k,_)|k))&&bench::args().is_none());

    // SECTION: main loop, once per picture: mod updates, window
    loop {
        if let Some(id) = text_check::next_language(frames) {
            lang::switch(id);
            if let Some(h) = hud.as_mut() {
                h.fonts = ui::Fonts::load(&root, &[("Btd6FontTitleSDF", "fonts/title"), ("Btd6FontBodySDF", "fonts/body")]).await;
            }
        }
        // (Normally joined before the HUD; a frame that ended early still gets its real game back.)
        glide.restore(&mut game);
        join_sim!();
        controller::frame(controller::Place::now(startup.is_some(), in_front.then_some(front.screen), menu.as_ref().map(|m| m.0)));
        MOD_MOUSE_CLAIMS.with(|c| c.set(0));
        mod_capture.tick();
        // A mod's pointer lock goes whenever the match isn't in front (menus, home) or the window
        // lost focus; the match's frame takes it again (`mod_camera`).
        if mod_view.locked && (in_front || menu.is_some() || miniquad::window::is_unfocused()) {
            mod_view.locked = false;
            macroquad::input::set_cursor_grab(false);
        }
        if in_front || menu.is_some() { mod_view.last_mouse = None; }
        // What plays here: the title theme on the menus; in a game its map's music, or the
        // jukebox playlist when the Settings jukebox tick is on (jukebox::place_music).
        {
            let place=(!in_front).then(||map_key.clone());
            if music_place.0!=place{music_place=(place.clone(),frontend::jukebox::place_music(&root,place.as_deref()));}
            // The boss on the track (BossBloonManager.currentBoss) and its music.
            let boss=game.boss_game.as_ref().filter(|b|b.current.is_some()).map(|b|b.family.clone());
            if boss_music.0!=boss{boss_music=(boss.clone(),boss.as_deref().and_then(|f|frontend::jukebox::boss_music(&root,f)));}
            audio.set_place(&audio::Place{track:&music_place.1,in_game:!in_front,use_jukebox:frontend::jukebox::use_jukebox(&root),
                jukebox_screen:front.screen==frontend::Screen::Menu(frontend::MenuPage::Jukebox),
                switched:game.logic.music.as_deref(),boss:boss_music.1.as_deref()});
        }
        // (Auto-update mods: the setting, and whether a match or co-op room is on; mod_updates.rs.)
        mod_updates::set_state(&root,adv.auto_update_mods,!in_front||front.coop_in_room());
        // (Discord status: the screen or the match, once a second; discord_status.rs.)
        #[cfg(not(target_os = "ios"))]
        if let Some(link)=discord.joined(){links::open(link);}
        #[cfg(not(target_os = "ios"))]
        if discord.due(adv.discord_status) {
            use discord_status::Place;
            let activity=if in_front {
                discord.left_match();
                let editor=hud.as_ref().and_then(|h|if h.challenge_editor.is_open(){Some(Place::ChallengeEditor)}else{h.mod_editor.is_open().then_some(Place::ModEditor)});
                let place=if startup.is_some(){Place::Startup}else{editor.unwrap_or(Place::Screen(front.screen))};
                discord_status::outside(place,front.mods_entry,front.coop_players(),front.coop_code())
            } else {
                let coop=coop_config.as_ref().map(|c|front.coop_players().unwrap_or(c.room.players.len()));
                let names=discord.names(&map_key,||{
                    let mods:Vec<String>=match (&coop_config,&solo_custom){
                        (Some(c),_)=>c.room.mods.iter().map(|m|m.id.clone()).collect(),
                        (None,Some(c)) if c.community.is_none()||!c.mods.is_empty()=>c.mods.clone(),
                        _=>modding::enabled(&root).into_iter().collect(),
                    };
                    let english=hud.as_ref().map(|h|&h.menus.loc);
                    discord_status::match_names(&root,english.unwrap_or(&Default::default()),&map_key,front.map_id(&map_key),&mods)
                });
                let custom=solo_custom.as_ref().is_some_and(|c|c.community.is_none())||coop_config.as_ref().is_some_and(|c|c.room.settings.custom_mode.is_some()||c.room.settings.challenge.as_ref().is_some_and(|x|x.boss.is_none()));
                discord_status::playing(&names,&discord_status::Playing{
                    map_key:&map_key,mode_name:&game.mode_name,round:(game.round+1).min(game.total_rounds()),coop,
                    rules:if custom{Some("Custom rules")}else{solo_challenge.as_ref().filter(|_|solo_boss.is_none()).map(|_|"Challenge")},
                    boss:game.boss_game.as_ref().map(|b|(b.family.as_str(),b.elite)),
                })
            };
            discord.set(activity);
        }
        // A transition is captured on the frame that requested it, before any clear.
        #[cfg(target_os = "windows")]
        if display_pending {
            display_pending = false;
        } else {
            let fullscreen = miniquad::window::is_fullscreen();
            if adv.fullscreen != fullscreen {
                adv.fullscreen = fullscreen;
                front.adv = adv.clone();
                if autotest.is_none() {
                    save_setting(&root, "advanced", serde_json::to_value(&adv).unwrap_or_default());
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        if is_key_pressed(KeyCode::F11) {
            adv.fullscreen = !adv.fullscreen;
            apply_display_mode(&adv);
            front.adv = adv.clone();
            if autotest.is_none() { save_setting(&root, "advanced", serde_json::to_value(&adv).unwrap_or_default()); }
        }
        // SECTION: loading a map: match rules (mods, challenge, boss, co-op), new Game
        // Load on the next frame so the old menu/map remains intact during the fade.
        if let Some(k) = pending_map.take() {
            local_profile::randomize_trophies(&root);
            prediction_key=None;predicted_models.clear();predicted_effects.clear();predicted_air.clear();
            warm_round=None;warm_kinds.clear();warm_towers.clear();warm_projectiles.clear();projectile_upload=None;warm_effects.clear();effect_upload=None;
            while !front.loading_open_done() {
                if let Some(h) = hud.as_mut() { front.draw_loading(h); }
                audio.music(get_time());
                next_frame().await;
            }
            map_key = k;
            save_setting(&root, "map", serde_json::json!(map_key));
            let worker_root=root.clone();let worker_map=map_key.clone();
            // Co-op: this player's own lobby hero in their shop.
            let worker_hero=match &coop_config{
                Some(c)=>c.room.players.iter().find(|p|p.slot==front.coop_slot()).map(|p|p.profile.hero.clone()).filter(|h|!h.is_empty()),
                None=>hero.clone(),
            };
            let worker_local=coop_config.is_none();
            // (A Custom match forces its own setup: its mods or none, never the player's.)
            let worker_solo=solo_challenge.clone().filter(|_|coop_config.is_none());
            let worker_forced=solo_custom.as_ref().is_some_and(|c|c.is_own()||(c.community.is_some()&&pending_continue.is_some()));
            let worker_mods=coop_config.as_ref().map(|c|c.room.mods.clone()).unwrap_or_default();
            if let Some(c)=&coop_config{
                // (Who plays what, by seat: a report from the other player's computer says which seat it was. No names.)
                let seats=c.room.players.iter().map(|p|format!("{}{} {}",p.slot+1,if p.slot==front.coop_slot(){" (this)"}else{""},if p.profile.skin.is_empty(){&p.profile.hero}else{&p.profile.skin})).collect::<Vec<_>>().join(", ");
                let seats=format!("{}, {seats}",frontend::coop_menu::division_name(c.room.settings.division).unwrap_or("?"));
                eprintln!("co-op players: {seats}");crash_report::note("co-op",&seats);
                eprintln!("co-op match: map {}, {} rules, room mods [{}]",c.room.settings.map,if c.room.settings.custom_mode.is_some()||c.room.settings.challenge.is_some(){"Custom"}else{"Standard"},c.room.mods.iter().map(|m|format!("{} {}",m.id,m.version)).collect::<Vec<_>>().join(", "));}
            let worker_mode=coop_config.as_ref().map(|c|c.room.settings.custom_mode.clone().or_else(||frontend::coop_menu::mode_name(c.room.settings.difficulty,c.room.settings.mode)).unwrap_or_else(||["Easy","Medium","Hard"][c.room.settings.difficulty.min(2) as usize].to_owned()));
            // Co-op: the host's Monkey Knowledge rule (DEVIATIONS.md; a match is apart from the
            // profiles): every item for everyone, or none.
            // (A Custom match's disableMK: none either.)
            // (Solo: a community challenge's rules, community_index.rs.)
            let worker_challenge=coop_config.as_ref().and_then(|c|c.room.settings.challenge.clone()).or_else(||solo_challenge.as_ref().map(|s|s.1.clone()));
            let worker_mode=worker_mode.or_else(||solo_challenge.as_ref().map(|s|s.0.clone()));
            let worker_boss=solo_boss.clone().filter(|_|coop_config.is_none());
            let game_rules_boss=worker_challenge.as_ref().and_then(|c|boss_event::from_rules(&root,c));
            let worker_knowledge:std::collections::BTreeSet<String>=coop_config.as_ref().filter(|c|c.room.settings.knowledge==rrbtd6_coop::KNOWLEDGE_ALL&&!c.room.settings.challenge.as_ref().is_some_and(|x|x.disable_mk))
                .map(|_|local_profile::all_knowledge(&root)).unwrap_or_default();
            let coop_mk=!worker_knowledge.is_empty();
            // P-DOUBLECASH: single player the settings' Double Cash; co-op each player's own
            // (PlayerProfile.double_cash, every peer from the same room).
            let worker_double=adv.double_cash_enabled;
            let worker_fast=match &coop_config{Some(c)=>c.room.players.iter().min_by_key(|p|p.slot).is_some_and(|p|p.profile.fast_track),None=>adv.fast_track_enabled};
            let worker_players=coop_config.as_ref().map_or(1,|c|c.room.players.len());
            // P-SAVEKNOWLEDGE (VERIFIED-DECOMP 58.2, the loading coroutine @0x180841fd0, at 0x180843580: InGame.ActiveKnowledge =
            // the save's activeKnowledge, or the profile's when it has none): a saved game goes on with the items it was made with.
            let solo_set:std::collections::BTreeSet<String>=pending_continue.as_ref().filter(|_|coop_config.is_none()).and_then(|s|s.knowledge.as_ref()).map(|k|k.iter().cloned().collect())
                .unwrap_or_else(||local_profile::playing_knowledge(&root));
            let worker_set=solo_set.clone();
            let worker_wants=coop_config.is_none()&&!solo_set.is_empty()&&match &solo_challenge{
                Some(c)=>!c.1.disable_mk&&data::game_mode_of(&c.0)!="Clicks",None=>read_settings(&root)["mode"].as_str()!=Some("CHIMPS")};
            let worker_coop_double=coop_config.as_ref().map(|c|{let mut d=[false;4];for p in &c.room.players{d[p.slot as usize%4]=p.profile.double_cash;}d}).unwrap_or([false;4]);
            let (map_error,no_knowledge);
            (game,map_error,no_knowledge)=loading_task(load_work::spawn(move||{
                // Every client must start from the same models: wait for this set's build.
                // (Test: RRBTD6_AUTOTEST + RRBTD6_COOP_TEST_SLOW_LOAD=<s>: a computer that builds that long.)
                if let Some(s)=std::env::var_os("RRBTD6_AUTOTEST").and_then(|_|std::env::var("RRBTD6_COOP_TEST_SLOW_LOAD").ok()).and_then(|v|v.parse().ok()){std::thread::sleep(std::time::Duration::from_secs(s));}
                let mk=room_knowledge(&worker_root,&worker_knowledge,KNOWLEDGE_WAIT);
                let no_knowledge=mk.is_err();let mk=mk.unwrap_or_default();
                // (Solo too: a set just changed is still being built, and the match would start without it. Held until the match has read it.)
                let solo_mk=worker_wants.then(||knowledge_json_wait(&worker_root,&worker_set,KNOWLEDGE_WAIT));
                let no_knowledge=no_knowledge||solo_mk.as_ref().is_some_and(|m|m.is_none());
                let plain=if mk.is_none(){game_text(&worker_root)}else{String::new()};
                let base=mk.as_deref().map(|s|s.as_str()).unwrap_or(&plain);
                let shared=match modding::room_json(base,&worker_mods){Ok(v)=>v,Err(error)=>{shader_guard::toast(format!("Room mods not applied: {error}"));None}};
                // (Co-op: the data without the player's own hero, the same on every player's
                // machine; the hero goes into the shop after (Game::coop_local_hero).)
                let mut loaded=if worker_local{solo_data(&worker_root,base,worker_hero.as_deref(),&worker_map,worker_solo.as_ref(),worker_forced,Some(&worker_set))}
                    else{game_data_with(&worker_root,shared.as_deref().unwrap_or(base),None,&worker_map,false,false)};
                if let Some(mode)=worker_mode{loaded.mode=mode;}
                loaded.challenge=worker_challenge;
                let map_error=loaded.map_error.take();
                let mut game=Game::new(loaded);
                solo_rules(&mut game,worker_solo.as_ref());
                // (InGameData.SetupBoss: a boss event's game.)
                if let Some(b)=worker_boss{game.set_boss_game(Some(boss_event::set_up(&worker_root,&b)));}
                // (The match rules' boss: a custom match's or a boss room's, the same on every peer.)
                if game.boss_game.is_none()&&let Some(b)=game_rules_boss.as_ref(){game.set_boss_game(Some(b.clone()));}
                if !worker_local&&let Some(h)=&worker_hero{game.coop_local_hero(h);}
                modding::apply_new_sandbox(&worker_root,&mut game,worker_local);
                // P-FASTTRACK first (its cash is doubled too): single player the settings', co-op the first player's.
                game.apply_fast_track(worker_fast,worker_players);
                game.apply_double_cash(worker_local&&worker_double,worker_coop_double);
                (game,map_error,no_knowledge)
            }),&mut front,&mut hud,&mut audio,adv.fps_cap).await;
            // (Every match the menus start, a saved game that goes on too. Co-op: each player's below.)
            if coop_config.is_none(){set_hero_skin(&mut game,&root,hero.as_deref());}
            refresh_mod_models!(front);
            // RRBTD6_FRONT_GAME (autotest): a game the menus started jumps on, as
            // "round=38;cash=n;lives=n;speed=10;place=SuperMonkey,NinjaMonkey;paths=01" (towers next
            // to track distances 300 / 520 / 700..., each upgraded along the paths in order).
            if autotest.is_some()&&coop_config.is_none()&&let Ok(spec)=std::env::var("RRBTD6_FRONT_GAME"){
                for (k,v) in spec.split(';').filter_map(|kv|kv.split_once('=')) {
                    match k {
                        "round"=>if let Ok(r)=v.parse::<usize>(){game.round=r.clamp(1,game.total_rounds())-1;},
                        "cash"=>if let Ok(c)=v.parse(){game.cash=c;},
                        "lives"=>if let Ok(l)=v.parse(){game.lives=l;},
                        "speed"=>if let Ok(n)=v.parse(){speed=n;},
                        // beaten=<tier>: the boss tiers up to this one count as beaten.
                        "beaten"=>if let (Ok(t),Some(b))=(v.parse::<u32>(),game.boss_game.as_mut()){b.defeated=(1u8<<t.min(5))-1;},
                        "select"=>autotest_select=v.parse::<usize>().ok().filter(|&n|n<game.towers.len()),
                        // (An entry may carry an upgrade code or hero level and a position, as a
                        // recording's: "SniperMonkey-050@-61.4:-28.1", "Quincy^10@62:-38".)
                        "place"=>for (i,entry) in v.split(',').enumerate() {
                            let (name,at)=entry.split_once('@').map_or((entry,None),|(n,p)|(n,p.split_once(':').and_then(|(x,y)|Some([x.parse::<f32>().ok()?,y.parse::<f32>().ok()?]))));
                            let (name,level)=name.split_once('^').map_or((name,0u8),|(n,l)|(n,l.parse().unwrap_or(0)));
                            let (name,code)=name.rsplit_once('-').filter(|(_,c)|c.len()==3&&c.bytes().all(|b|b.is_ascii_digit())).unwrap_or((name,""));
                            let Some(def)=game.tower_defs.iter().position(|(x,_)|x==name.trim()) else{continue};
                            if let Some(at)=at {
                                if !game.place(def,at){eprintln!("autotest: {name} not placed at {at:?}");continue;}
                                let t=game.towers.len()-1;
                                for (path,n) in code.bytes().take(3).enumerate(){for _ in 0..n.saturating_sub(b'0'){game.upgrade(t,path);}}
                                for _ in 1..level{if !game.upgrade(t,0){game.towers[t].tiers[0]=level;break;}}
                                continue;
                            }
                            let c=game.track.pos(300.0+220.0*i as f32);
                            'ring: for r in [24.0f32,40.0,60.0,90.0,130.0,180.0,240.0] { for k in 0..48 {
                                let a=k as f32/48.0*std::f32::consts::TAU;
                                if game.place(def,[c[0]+r*a.cos(),c[1]+r*a.sin()]){break 'ring;}
                            }}
                        },
                        // paragon=<degree>: the first three towers (one type) made its Paragon at that degree.
                        // paragon=popup: their confirmation popup instead.
                        "paragon"=>if v=="popup"&&game.towers.len()>=3 {
                            for (i,k) in [[5,0,0],[0,5,0],[0,0,5]].into_iter().enumerate(){game.towers[i].tiers=k;}
                            autotest_select=Some(0);
                            open_menu=Some(menus::Menu::Paragon);
                        } else if let Ok(d)=v.parse::<u32>()&&game.towers.len()>=3 {
                            for (i,k) in [[5,0,0],[0,5,0],[0,0,5]].into_iter().enumerate(){game.towers[i].tiers=k;}
                            let bought=game.buy_paragon(0,0.0);
                            let def=game.towers[0].def;
                            if let Some(base)=game.tower_tiers[def].as_ref().and_then(|x|x.paragon.as_ref()).map(|p|p.tier.clone()){
                                game.towers[0].paragon=Some((d.clamp(1,100),std::sync::Arc::new(game.paragon_tier(&base,d.clamp(1,100)))));
                            }
                            eprintln!("autotest: front game paragon {bought} degree {d}");
                        },
                        "spawn"=>for name in v.split(',') {
                            if !game.debug_spawn(name.trim(),1,0.0){eprintln!("autotest: {name} not spawned");}
                        },
                        // (A boss as a mod's round sends it: with its rules, not `spawn`'s bare bloon.)
                        "boss"=>if !game.debug_emit(v.trim()){eprintln!("autotest: {v} not sent");},
                        "paths"=>for t in 0..game.towers.len() {
                            for path in v.bytes().filter_map(|b|b.checked_sub(b'0').map(usize::from)).filter(|&p|p<3) {
                                while t<game.towers.len()&&game.upgrade(t,path) {}
                            }
                        },
                        _=>{}
                    }
                }
                eprintln!("autotest: front game map {map_key} round {} towers {} boss {:?}",game.round+1,game.towers.len(),game.boss_game.as_ref().map(|b|(&b.family,b.elite,&b.spawn_rounds)));
            }
            // SECTION: loading a map: terrain, HUD, saved game or last round
            terrain = None;
            terrain_loaded = false;
            if let Some(h) = hud.as_mut() { front.draw_loading(h); }
            next_frame().await;
            map_model = loading_task(render3d::Model::load(&mod_maps::model_dir(&root,&map_key)),&mut front,&mut hud,&mut audio,adv.fps_cap).await;
            custom_props = match custom_maps::code_of(&map_key) { Some(c) => custom_map_render::Props::load(&root, &c).await, None => None };
            map_texts = map_texts::load(&mod_maps::model_dir(&root,&map_key));
            map_night = map_texts::night(&mod_maps::model_dir(&root,&map_key));
            map_motion = map_model.as_ref().and_then(|m| map_motion::MapMotion::load(&mod_maps::model_dir(&root,&map_key), m));
            map_motion_clock = 0.0;
            body_born.clear();
            held_poses.clear();
            held_parts.clear();
            ships_seen = None;
            map_anims_seen = 0;
            map_objects.reset();
            map_turns = Default::default();
            particles.spawn_ambient(&map_key);
            if let Some(h) = hud.as_mut() { front.draw_loading(h); }
            next_frame().await;
            hud = loading_task(Hud::load(&root, &game),&mut front,&mut hud,&mut audio,adv.fps_cap).await;
            // A new Hud's menus start at full volume: the settings' sliders are one set.
            if let Some(h) = hud.as_mut() { h.apply_advanced(&adv); h.menus.volumes = [front.sliders[0], front.sliders[1], front.sliders[2]]; h.menus.match_map = map_key.clone(); }
            // (Co-op's Auto Start is the room's: a solo match takes the player's own again.)
            if coop_config.is_none()&&bench::args().is_none(){auto_start=read_settings(&root)["auto_start"].as_bool().unwrap_or(true);}
            // (InGame.CreateMapSave: single-player matches but sandbox; not co-op or challenges. Not in
            // an autotest, unless RRBTD6_AUTOTEST_SAVES (tools/sweep.py, in its own data folder).)
            save_meta=(coop_config.is_none()&&(solo_challenge.is_none()||solo_custom.is_some())&&!game.sandbox&&((autotest.is_none()&&std::env::var_os("RRBTD6_AUTOTEST").is_none())||std::env::var_os("RRBTD6_AUTOTEST_SAVES").is_some())).then(||{
                let settings=read_settings(&root);let mods=saved_games::ModSetup::now(&root).described(&root,solo_custom.as_ref());
                // (The mods of every stretch of the match: a continued save's, then these.)
                let mut mod_history=pending_continue.as_ref().map(|s|s.mod_history.clone()).unwrap_or_default();
                if mod_history.last().is_none_or(|(_,m)|!m.same(&mods)){mod_history.push((pending_continue.as_ref().map_or(game.round,|s|s.round),mods.clone()));}
                let mode=solo_custom.as_ref().map_or_else(||settings["mode"].as_str().unwrap_or("Medium").to_owned(),|c|c.mode.clone());
                std::sync::Arc::new(saved_games::Meta{map:map_key.clone(),mode,hero:hero.clone(),
                    fingerprint:saved_games::fingerprint(&solo_set.iter().cloned().collect::<Vec<_>>()),knowledge:solo_set.iter().cloned().collect(),mods,mod_history,custom:solo_custom.clone()})
            });
            if let Some(m)=&save_meta{saved_games::start_last_round(&m.key(),pending_continue.as_ref());}
            // (Without the models of the save's Knowledge it would be another game: the save stays as it is.)
            if no_knowledge&&coop_config.is_none()&&pending_continue.take_if(|s|s.knowledge.is_some()).is_some(){
                save_meta=None;
                let name=hud.as_ref().and_then(|h|h.menus.loc.get("Monkey Knowledge").cloned()).unwrap_or_else(||"Monkey Knowledge".into());
                front.saved_game_note(&crate::lang::ours_fmt("This saved game can't be continued: {0}",&[&name]));
            }
            if let Some(s)=pending_continue.take(){
                // MapSaveLoader.LoadMapSaveData; the next round waits for the player.
                let mut restored=game.clone();
                match saved_games::restore(&mut restored,&s){
                    Ok(())=>{game=restored;game.loaded_save=true;speed=1;acc=0.0;saved_games::dump(&game,"loaded");}
                    Err(e)=>{
                        // (The new match on the map would write over it as a round ends: kept aside.)
                        eprintln!("saved game: {e}");
                        let kept=saved_games::set_aside(&root,&s.custom.as_ref().map_or_else(||s.map.clone(),saved_games::CustomSetup::key));
                        let mut body=crate::lang::ours_fmt("This saved game can't be continued: {0}",&[&e]);
                        if kept.is_some(){body=format!("{body}\n\n{}",crate::lang::ours("The old file is kept beside your saves as a .damaged.json copy."));}
                        front.saved_game_note(&body);
                    }
                }
            }
            saved_games::set_map_broken(map_error.is_some());
            if coop_config.is_none() {
                // (A boss event is a challenge with a boss; its game counts, a player's challenge doesn't.)
                let mods = save_meta.as_ref().map_or_else(|| saved_games::ModSetup::of(&read_settings(&root)).mods.is_empty(), |m| m.mods.mods.is_empty() && m.mod_history.iter().all(|(_, m)| m.mods.is_empty()))
                    && solo_challenge.as_ref().is_none_or(|c| c.2.is_empty());
                let own = custom_maps::code_of(&map_key).is_none() && (solo_challenge.is_none() || solo_boss.is_some());
                stats_run = lifetime::Run::new(lifetime::Rules::alone(&game, mods, own));
                // (IncrementGamesPlayed: not a loaded save, whose counts are in the profile already.)
                stats_run.loaded = game.loaded_save;
                if !game.loaded_save { lifetime::begin(&root, stats_run.rules); }
            }
            if coop_config.is_none()&&map_error.is_some(){
                shader_guard::toast(lang::ours("This map's files couldn't be loaded. Run setup again to repair them."));
            }
            if let Some(config)=&coop_config{'coop_start:{
                // (Never another map in its place: the players would be in different games.)
                if let Some(e)=&map_error{
                    eprintln!("Co-op match couldn't start: map {}: {e}",config.room.settings.map);
                    coop_error=Some(crate::lang::ours_fmt("The match couldn't start: this game couldn't load the room's map ({0}).",&[&config.room.settings.map]));front.coop_stop();coop_unstartable=true;coop_lost=true;acc=0.0;break 'coop_start;
                }
                // (Never without the room's Monkey Knowledge either: the same.)
                if no_knowledge{
                    eprintln!("Co-op match couldn't start: no Monkey Knowledge models for the room's set");
                    coop_error=Some(crate::lang::ours(if MK_BUILD_FAILED.load(std::sync::atomic::Ordering::SeqCst){"The match couldn't start: this game couldn't build its Monkey Knowledge data. Run setup again, or turn Monkey Knowledge off for the match."}else{"The match couldn't start: this game's Monkey Knowledge data isn't ready. Wait a minute, then join again."}).into());front.coop_stop();coop_unstartable=true;coop_lost=true;acc=0.0;break 'coop_start;
                }
                // (The room's boss: a player whose data lacks its family (boss_event::from_rules
                // gives none) would play without it and leave the others' game; refused like a
                // missing map.)
                if let Some(b)=config.room.settings.challenge.as_ref().and_then(|c|c.boss.as_ref()).filter(|_|game.boss_game.is_none()){
                    eprintln!("Co-op match couldn't start: no data for the room's boss {}",b.family);
                    coop_error=Some(crate::lang::ours_fmt("The match couldn't start: this game doesn't have the room's boss ({0}).",&[&b.family]));front.coop_stop();coop_unstartable=true;coop_lost=true;acc=0.0;break 'coop_start;
                }
                game.freeplay_seed=config.seed;
                if std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()&&autotest.is_some()&&!drive::on(){
                    // (Custom rules give their own cash: a boss test's.)
                    if config.room.settings.challenge.as_ref().is_none_or(|c|c.cash<0){game.cash=10000.0;}coop_test_stage=0;coop_test_paths=0;
                    let kind=std::env::var("RRBTD6_COOP_TEST_TOWER").unwrap_or_else(|_|"DartMonkey".into());
                    let def=game.tower_defs.iter().position(|(id,_)|id==&kind).unwrap();
                    let c=game.track.pos(180.0);let mut spots:Vec<[f32;2]>=Vec::new();
                    for r in [24.0f32,36.0,48.0,64.0]{for k in 0..32{
                        let angle=k as f32/32.0*std::f32::consts::TAU;let p=[c[0]+r*angle.cos(),c[1]+r*angle.sin()];
                        if game.can_place(def,p)&&spots.iter().all(|q|(p[0]-q[0]).hypot(p[1]-q[1])>=24.0){spots.push(p);}
                    }}
                    coop_test_position=spots.get(front.coop_slot() as usize).copied();
                }
                // (A room whose mods make the match's starting cash invalid: the match stops with
                // the reason, rather than every player crashing.)
                let mut runtime=match coop_game::Runtime::new(config.room.players.iter().map(|p|p.slot).collect(),&mut game){
                    Ok(runtime)=>runtime,
                    Err(e)=>{eprintln!("Co-op match couldn't start: {e}");coop_error=Some(crate::lang::ours_fmt("The match couldn't start: {0}.",&[&e.trim_end_matches('.')]));front.coop_stop();coop_unstartable=true;coop_lost=true;acc=0.0;break 'coop_start;}
                };
                // Each player's hero (a known one only) and the Powers' behaviours.
                let skins=game::hero_skins::load(&root);
                let skin_sounds=skin_sounds(&root);
                for p in &config.room.players{
                    let slot=p.slot as usize;
                    if game.player_skins.len()<=slot{game.player_skins.resize(slot+1,None);}
                    game.player_skins[slot]=(!p.profile.skin.is_empty()).then(||p.profile.skin.clone());
                    let worn=game.player_skins[slot].clone();
                    game.wear_skin(Some(p.slot),Some(&p.profile.hero),worn.as_deref(),&skins);
                    game.set_player_skin_sounds(p.slot,&p.profile.hero,&p.profile.skin,&skin_sounds);
                    if game.heroes.iter().any(|h|h.id==p.profile.hero){runtime.replica.heroes[p.slot as usize]=Some(p.profile.hero.clone());}
                }
                if let Some(h)=hud.as_ref(){runtime.replica.powers=h.powers.all_behaviors();}
                // The division's placement areas (game/coop_areas.json; Free For All has none).
                let slots:Vec<u8>=config.room.players.iter().map(|p|p.slot).collect();
                let division=frontend::coop_menu::division_name(config.room.settings.division).unwrap_or("FreeForAll");
                game.powers_rule=if config.room.settings.challenge.as_ref().is_some_and(|c|c.disable_powers){rrbtd6_coop::POWERS_OFF}else{config.room.settings.powers};
                let areas=std::fs::read(root.join("game").join("coop_areas.json")).map_err(|e|e.to_string())
                    .and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).map_err(|e|e.to_string()))
                    .and_then(|j|game::coop_areas::CoopAreas::load(&j,division,&slots));
                let mut area_error=None;
                match areas{
                    Ok(a)=>game.coop_areas=Some(a),
                    Err(e)=>{eprintln!("Co-op areas: {e}");if division!="FreeForAll"{area_error=Some(format!("Co-op areas: {e}"));}}
                }
                // The match as it begins, for a Restart (coop_game.rs).
                runtime.replica.start=Some(Box::new(game.clone()));runtime.states.ready(&runtime.replica);
                front.coop_send(rrbtd6_coop::Command::Loaded(runtime.replica.digest(&game)));
                coop_unstartable=area_error.is_some();coop_lost=coop_unstartable;
                coop_runtime=Some(runtime);coop_error=area_error;speed=1;auto_start=true;acc=0.0;
                // Auto start is on in a match; a player who has switched it off before (the saved choice) turns it off at the start.
                if read_settings(&root)["auto_start"].as_bool()==Some(false){front.coop_input(rrbtd6_coop::Action::AutoStart{value:false});}
                // UiCoopManager.ShowYourAreaOnLoadPopup: queued after any mode popup (e.g. CHIMPS), skipped on rejoin.
                coop_area_hint_until = None;
                {
                    let s = &config.room.settings;
                    // (A boss room's rules are the plain ones and its boss.)
                    let plain = s.custom_mode.is_none() && s.challenge.as_ref().is_none_or(|c| c.boss.is_some() && rrbtd6_coop::Challenge { boss: None, ..c.clone() } == rrbtd6_coop::Challenge::default());
                    let mods = config.room.mods.is_empty();
                    stats_run = lifetime::Run::new(lifetime::Rules::coop(&game, mods, plain && custom_maps::code_of(&map_key).is_none()));
                    stats_run.rejoining = front.coop_rejoining();
                    if !stats_run.rejoining { lifetime::begin(&root, stats_run.rules); }
                }
                if !front.coop_rejoining() && let Some(h) = hud.as_mut() {
                    h.mode_popup.start_coop(&game.difficulty, &game.mode_name);
                }
                // Each match: the names go again (the HUD, with the others' names, is new).
                monkey_names_sent=false;
            }}
            // SECTION: loading a map: models the first seconds need, co-op start
            // Behind the loading screen, load what the first seconds of play would otherwise load
            // on the fly (a hitch as the map appears): every tower's base model, each shop tower's
            // first-tier model (the one in hand when placing) and the MOAB-class models. The
            // background threads stage them; the loading screen keeps drawing in between.
            // Only selectable towers and co-op players' lobby heroes need warm models. Other heroes and
            // towers excluded by this mode stay lazy until they can actually be used.
            let mut shop: Vec<usize> = game.shop.iter().filter_map(|item|game.tower_defs.iter().position(|(id,_)|*id==item.id)).collect();
            if let Some(config) = &coop_config {
                for p in &config.room.players {
                    if let Some(d) = game.tower_defs.iter().position(|(id,_)| *id == p.profile.hero) {
                        if !shop.contains(&d) { shop.push(d); }
                    }
                }
            }
            let warm_tier_dirs = |d: usize| -> Vec<String> {
                let mut dirs = Vec::new();
                if let Some(dir) = in_hand(&game, &tier_index[d], d, None) {
                    dirs.push(dir.clone());
                }
                // Empowered Heroes MK places co-op heroes directly at level 3.
                if game.hero_def(d).is_some() && coop_mk {
                    if let Some(dir) = tier_index[d].get(&hero_skins::look_key(&tier_index[d], hero_skins::key(&tier_index[d], "300".to_owned(), game.worn_in_hand(d)), game.look_in_hand())) {
                        if !dirs.contains(dir) { dirs.push(dir.clone()); }
                    }
                }
                dirs
            };
            let warm: Vec<(usize, String)> = shop.iter().flat_map(|&d| warm_tier_dirs(d).into_iter().map(move |dir| (d, dir))).collect();
            match_leftovers = std::env::var_os("RRBTD6_KEEP_MATCH").is_none();
            match_warm.0 = warm.iter().cloned().collect();
            let warm: Vec<(usize, String)> = warm.into_iter().filter(|key| !tier_anims.contains_key(key)).collect();
            for (d, dir) in &warm {
                prefetch.request(mod_assets::tier(&root,game.tower_model(*d),dir));
            }
            if dress(&mut game, &root, coop_config.as_ref()) { hero_skins::add_player_looks(&game, &root, &mut tier_index, &mut attack_index); }
            let moabs: Vec<String> = {
                let mut v: Vec<String> = game.defs.iter().flat_map(|d| d.model.iter().cloned().chain(d.damage_models.iter().map(|m| m.model.clone()))).collect();
                game.bloon_looks.add_models(&mut v);
                v.sort();
                v.dedup();
                match_warm.1 = v.iter().cloned().collect();
                v.retain(|m| !bloon_models.contains_key(m));
                v
            };
            for (k, (d, dir)) in warm.iter().enumerate() {
                for (upcoming_d, upcoming_dir) in warm.iter().skip(k).take(4){
                    if !tier_anims.contains_key(&(*upcoming_d,upcoming_dir.clone())){prefetch.request(mod_assets::tier(&root,game.tower_model(*upcoming_d),upcoming_dir));}
                }
                if !tier_anims.contains_key(&(*d, dir.clone())) {
                    let path = mod_assets::tier(&root,game.tower_model(*d),dir);
                    tier_anims.insert((*d, dir.clone()),loading_task(prefetch.load_cooperative(&path),&mut front,&mut hud,&mut audio,adv.fps_cap).await);
                }
                mark(&format!("warm tower {}",game.tower_defs[*d].0));
                if let Some(h) = hud.as_mut() { front.draw_loading(h); }
                next_frame().await;
            }
            for (index,m) in moabs.iter().enumerate() {
                for upcoming in moabs.iter().skip(index).take(4){prefetch.request(bloon_model_dir(&root, upcoming));}
                let path = bloon_model_dir(&root, m);
                bloon_models.insert(m.clone(),loading_task(prefetch.load_cooperative(&path),&mut front,&mut hud,&mut audio,adv.fps_cap).await);
                mark(&format!("warm bloon {m}"));
                if let Some(h) = hud.as_mut() { front.draw_loading(h); }
                next_frame().await;
            }
            if let Some(h) = hud.as_mut() { front.draw_loading(h); }
            next_frame().await;
            front.finish_loading();
            placing = None;
            selected = autotest_select.take();
        }
        // SECTION: co-op: messages of the replica (emotes, cash requests), desync, end
        if let Some(runtime)=coop_runtime.as_mut().filter(|_|coop_error.is_none()){
            let selected_id=selected.and_then(|t|game.towers.get(t)).map(|t|t.id);
            let picking_id=picking.and_then(|t|game.towers.get(t)).map(|t|t.id);
            let paragon_id=hud.as_ref().and_then(|h|game.towers.get(h.menus.paragon_tower)).map(|t|t.id);
            // (Test: RRBTD6_AUTOTEST + RRBTD6_COOP_TEST_REFUSED=<frame>: the match stops there as a
            // closed seat would stop it, for the Disconnected popup; =@<file>: as soon as that is there, for the reason in it.)
            let refused=autotest.is_some()&&std::env::var("RRBTD6_COOP_TEST_REFUSED").ok().and_then(|v|v.parse::<u32>().ok()).is_some_and(|f|frames==f);
            let stopped=autotest.is_some().then(||std::env::var("RRBTD6_COOP_TEST_REFUSED").ok()).flatten().and_then(|v|std::fs::read_to_string(v.strip_prefix('@')?).ok()).filter(|w|!w.is_empty());
            if let Err(error)=runtime.caught(&mut game,|r,g|r.update(g,&mut front,get_frame_time())).and_then(|r|if let Some(why)=stopped{Err(why)}else if refused{Err("Your co-op position was closed in your last game, unable to rejoin.".to_owned())}else{Ok(r)}){
                // (Out of the match without leaving it: no goodbye, the ticket kept for Rejoin.)
                // (A closed seat can't be rejoined: its ticket goes, and the popup gives the reason.)
                if rrbtd6_coop::seat_closed(&error){frontend::FrontEnd::coop_forget_rejoin(&root);}
                eprintln!("Co-op stopped: {error} (player {}, frame {}, round {}, away {:?})",front.coop_slot()+1,runtime.replica.frame,game.round+1,front.coop_away());coop_error=Some(error);
                // (Out of the match: InGame.Quit's counts.)
                if let Some(h)=hud.as_ref(){let me=front.coop_slot();stats_run.report(&game,&h.named,me,Some(runtime.replica.gifted[me as usize%4]),runtime.catching_up,None).send(&root);}
                // (Cut off on an end screen: the others can still go on from there, so there is a match to rejoin.)
                if std::mem::take(&mut coop_ticket_gone){front.coop_keep_rejoin();}
                front.coop_suspend();coop_lost=true;
            }
            if let Some(h)=hud.as_mut(){
                for (slot,id) in std::mem::take(&mut runtime.replica.emotes){h.coop_emote(slot,&id);}
                // A full-screen emote: its effect in the world emote layer, at the world origin
                // (the map's middle), until its displayDuration ends (then the player's next one starts).
                for (slot,fx,secs) in h.coop_emotes_step(front.coop_away()){
                    let tag=EMOTE_FX_TAG|slot as u64;
                    particles.kill(tag);
                    particles.spawn_display(&fx,[0.0,0.0,0.0],1.0,0.0,false,Some(tag));
                    emote_fx_until.retain(|(t,_)|*t!=tag);
                    emote_fx_until.push((tag,get_time()+secs as f64));
                }
            }
            // Named Monkeys: this player's names go to the room once the match runs; the others'
            // are kept for their towers' panels.
            if !monkey_names_sent{
                monkey_names_sent=true;
                for (key,name) in local_profile::get(&root).monkey_names{front.coop_input(rrbtd6_coop::Action::MonkeyName{key,name});}
            }
            for (slot,key,name) in std::mem::take(&mut runtime.replica.monkey_names){
                if let Some(h)=hud.as_mut(){h.named.player_names.entry(slot).or_default().insert(key,name);}
            }
            for (slot,_cost) in std::mem::take(&mut runtime.replica.continues){
                if slot==front.coop_slot(){let _=local_profile::pay_continue(&root);}
            }
            for (from, to, amount) in std::mem::take(&mut runtime.replica.donations) {
                let me = front.coop_slot();
                if to == me {
                    ui_sound::play("CoopPlayerSliderPanel.cashReceivedSound", 1.0, "CoopPlayerSliderPanel.ReceivedCash");
                    if let Some(h) = hud.as_mut() {
                        h.coop_message(from, &hud::money(amount));
                    }
                } else if from == me {
                    audio::queue_ui_sound("UISell", 0.9, 0.0);
                }
            }
            for slot in std::mem::take(&mut runtime.replica.cash_requests) {
                if slot != front.coop_slot() && !hud.as_ref().is_some_and(|h| h.coop_muted(slot)) {
                    ui_sound::play("CoopPlayerSliderPanel.alertSound", 1.0, "CoopPlayerSliderPanel.ReceivedNotification");
                }
            }
            // A co-op match is apart from the profiles (DEVIATIONS.md): the room's Powers are
            // infinite, none is taken from anyone's own.
            runtime.replica.powers_used.clear();
            let created=runtime.replica.placed.drain(..).filter(|(slot,_)|*slot==front.coop_slot()).map(|(_,id)|id).last();
            // (P-PLACENOSELECT: nor is a tower put down in co-op selected, and none starts aiming.)
            selected=created.filter(|_|placing::selects_placed()).or(selected_id).and_then(|id|game.towers.iter().position(|t|t.id==id));
            picking=picking_id.and_then(|id|game.towers.iter().position(|t|t.id==id));
            // (The Paragon question stays with its tower when a partner sells another; that tower gone, it closes.)
            if let (Some(h),Some(id))=(hud.as_mut(),paragon_id){h.menus.paragon_tower=game.towers.iter().position(|t|t.id==id).unwrap_or(usize::MAX);}
            // Restarted: nothing held of the old game stays (selection, end screen, effects).
            if std::mem::take(&mut runtime.replica.restarted){
                (placing,selected,picking,ability_pick)=(None,None,None,None);
                coop_area_hint_until = None;
                pops.clear();end_shown=false;review=review::Review::default();
                refresh_models_after_menu=true;
                if !std::mem::take(&mut runtime.resynced) && !runtime.catching_up && let Some(h) = hud.as_mut() {
                    h.mode_popup.start(&game.mode_name, game.sandbox, game.round, game.cash);
                    h.mode_popup.start_coop(&game.difficulty, &game.mode_name);
                    h.named.clear();
                    stats_run.restart();
                    lifetime::begin(&root, stats_run.rules);
                }
            }
            // The others' "Game Restarted" / "Game Continued" (not while replaying a rejoin's or resync's frames).
            for (slot,continued) in std::mem::take(&mut runtime.replica.resumed){
                if slot!=front.coop_slot()&&!runtime.catching_up&&!runtime.resynced&& let Some(h)=hud.as_mut(){h.coop_resumed(continued);}
            }
            // Who is disconnected goes into the match, for whose autoplay counts.
            if get_time()>coop_away_sent+1.0&&front.coop_running()&&!runtime.catching_up
                && let Some((slot,away))=runtime.replica.away_change(front.coop_slot(),front.coop_away())
            {
                front.coop_input(rrbtd6_coop::Action::Away{slot,away});coop_away_sent=get_time();
            }
            // (The switch shown and toggled here is this player's own.)
            game.removed.clear();tower_ids=game.towers.iter().map(|t|t.id).collect();speed=runtime.replica.speed as u32;auto_start=runtime.replica.autoplay[front.coop_slot() as usize];
            // The victory screen's Freeplay doesn't wait for a player whose game is gone.
            if get_time() > coop_without + 1.0
                && let Some(gone) = runtime.replica.freeplay_without(&game, front.coop_slot(), front.coop_away())
            {
                eprintln!("co-op: Freeplay is asked for without player {}", gone + 1);
                front.coop_input(rrbtd6_coop::Action::FreeplayWithout { slot: gone });
                coop_without = get_time();
            }
            if coop_play::on()&&front.coop_running()&&!coop_lost{
                let slot=front.coop_slot();let players:Vec<u8>=coop_config.iter().flat_map(|c|c.room.players.iter().map(|p|p.slot)).collect();
                let (inputs,command)=coop_play::drive(&mut game,&runtime.replica,slot,&players,runtime.catching_up,&mut selected);
                for action in inputs{front.coop_input(action);}
                if let Some(c)=command{front.coop_send(c);}
            }else if std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()&&autotest.is_some()&&!drive::on()&&front.coop_running(){
                let slot=front.coop_slot();let own=game.towers.iter().find(|t|runtime.replica.owns(slot,t.id)&&t.sub.is_none()).map(|t|t.id);
                if coop_test_stage==0&&runtime.replica.frame>=5{if let Some(at)=coop_test_position{front.coop_input(rrbtd6_coop::Action::Place{kind:std::env::var("RRBTD6_COOP_TEST_TOWER").unwrap_or_else(|_|"DartMonkey".into()),at});coop_test_stage=1;}}
                else if coop_test_stage==1&&runtime.replica.frame>=20&&let Ok(paths)=std::env::var("RRBTD6_COOP_TEST_PATHS"){
                    let paths:Vec<u8>=paths.bytes().filter_map(|b|b.checked_sub(b'0')).filter(|&p|p<3).collect();
                    if let (Some(tower),Some(&path))=(own,paths.get(coop_test_paths)){front.coop_input(rrbtd6_coop::Action::Upgrade{tower,path});coop_test_paths+=1;}
                    else if own.is_some(){coop_test_stage=2;}
                }
                else if coop_test_stage==3&&std::env::var_os("RRBTD6_COOP_TEST_PATHS").is_some(){}
                else if coop_test_stage==1&&runtime.replica.frame>=20{if let Some(tower)=own{front.coop_input(rrbtd6_coop::Action::Upgrade{tower,path:0});coop_test_stage=2;}}
                else if coop_test_stage==2&&runtime.replica.frame>=30{if slot==0{front.coop_input(rrbtd6_coop::Action::StartRound);}coop_test_stage=3;}
                else if coop_test_stage==3&&runtime.replica.frame>=100{if slot==1{if let Some(tower)=own{front.coop_input(rrbtd6_coop::Action::Sell{tower});}}coop_test_stage=4;}
                else if coop_test_stage==4&&runtime.replica.frame>=120{if slot==0{front.coop_input(rrbtd6_coop::Action::Donate{to:1,amount:100.0});}else if slot==1{front.coop_input(rrbtd6_coop::Action::RequestCash);}coop_test_stage=5;}
            }
        }
        // SECTION: front end (menus before a game): draw, then act on its choice
        // Front end: the menus before a game.
        if in_front {
            audio::set_sound_speed(1.0);
            if let (Some(st), Some(h)) = (startup.as_mut(), hud.as_mut()) {
                // Title music only on the title screen, fading out after Start (TitleScreen
                // .TransitionToMainMenu); the main menu's playlist carries on from there.
                let full = audio::DEFAULT_MUSIC * front.sliders[0];
                match st.title_music() {
                    Some(f) => { audio.set_music_volume(full * f); audio.music(get_time()); }
                    None => audio.set_music_volume(0.0),
                }
                if st.transitioning_home() { front.draw_home_underlay().await; }
                if st.draw(h) {
                    startup = None;
                    crash_report::menu_reached(&root);
                    audio.set_music_volume(full);
                    front.finish_startup();
                } else {
                    draw_cursor(&mut cursors);
                    if let (true, Some(path)) = (startup_test, &autotest) {
                        frames += 1;
                        if frames >= std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420) {
                            get_screen_data().export_png(path);
                            eprintln!("autotest: startup screenshot");
                            break;
                        }
                    }
                    pace(frame_t0, &adv, &mut frame_pacer, legacy_pacing, in_background(autotest.is_some(), coop_runtime.is_some()));
                    next_frame().await;
                    frame_t0 = std::time::Instant::now();
                    continue;
                }
            }
            if front_open_after.is_some_and(|(frame,_)|frames>=frame){
                if let Some((_,page))=front_open_after.take(){front.screen=frontend::Screen::Menu(page);}
            }
            let front_t0=frontend_timing.then(std::time::Instant::now);
            let mut act = None;
            if options_back_test.is_some_and(|n|frames>=n) {options_back_test=None;front.request_back();}
            if let Some(h) = hud.as_mut() {
                act = h.draw_front(&mut front).await;
            }
            if let Some(t0)=front_t0 {
                let elapsed=t0.elapsed().as_secs_f64()*1000.0;
                frontend_samples+=1;frontend_cpu+=elapsed;frontend_max=frontend_max.max(elapsed);
                if frontend_samples==100 {
                    eprintln!("frontend: draw CPU avg {:.3} ms max {:.3} ms (100 frames)",frontend_cpu/100.0,frontend_max);
                    (frontend_samples,frontend_cpu,frontend_max)=(0,0.0,0.0);
                }
            }
            // RRBTD6_FRONT_PLAY=<map>:<mode>: autotest picks that game from the front end.
            if let Some((m, md)) = std::env::var("RRBTD6_FRONT_PLAY").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.to_string(), b.to_string()))) {
                if frames >= 5 {
                    act = Some(frontend::FrontAction::Play { map: m, mode: md });
                }
            }
            // RRBTD6_FRONT_PLAY_CUSTOM=<map>: autotest starts a single-player Custom match there
            // (Standard rules, as its Start button with nothing edited).
            if let Ok(m) = std::env::var("RRBTD6_FRONT_PLAY_CUSTOM") && frames == 5 {
                // (<map>[:<mode>[:nomk][:nopowers]] for its rules.)
                let mut parts = m.split(':');
                let map = parts.next().unwrap_or_default().to_string();
                let name = parts.next().unwrap_or("Medium");
                let mode = community_index::mode_name(name, "Standard").and_then(|m| if name.eq_ignore_ascii_case("CHIMPS") { community_index::mode_name("Hard", "Clicks") } else { Some(m) }).unwrap_or_else(|| "Medium".into());
                let mut challenge = rrbtd6_coop::Challenge::default();
                for p in parts {
                    match p { "nomk" => challenge.disable_mk = true, "nopowers" => challenge.disable_powers = true, _ => {} }
                }
                act = Some(frontend::FrontAction::PlayCustom(community_index::Planned { map, mode, challenge, mods: Vec::new() }));
            }
            // RRBTD6_FRONT_CONTINUE=<map>: autotest continues that map's save from the front end
            // (once: a refused save leaves its note open on the front end).
            if let Ok(m) = std::env::var("RRBTD6_FRONT_CONTINUE") && frames == 5 {
                act = Some(frontend::FrontAction::Continue { map: m, mods: None });
            }
            match act {
                Some(frontend::FrontAction::Coop(config))=>{
                    solo_challenge=None;solo_custom=None;solo_boss=None;boss_tracker.start(0);
                    (placing,selected,picking,ability_pick)=(None,None,None,None);
                    front.begin_loading();pending_map=Some(frontend::room_map_key(&root,&config.room.settings.map));
                    coop_config=Some(config);coop_runtime=None;coop_error=None;monkey_names_sent=false;
                    coop_last_pointer=None;coop_collect_at=0.0;
                    (end_shown,menu)=(false,None);review=review::Review::default();speed=1;auto_start=false;acc=0.0;in_front=false;
                }
                Some(frontend::FrontAction::PlayBoss(start)) => {
                    // A boss event (BossEventScreenPlayPanel.StartNewSinglePlayerGame): the event's
                    // rules for this game, the boss set up at load; "any hero" is the hero picked.
                    front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                    // (Its save slot, one per boss: the new game replaces a saved one, asked before.)
                    saved_games::remove(&root,&saved_games::boss_key(&start.family));
                    solo_custom=Some(saved_games::CustomSetup{rules:start.planned.challenge.clone(),mode:start.planned.mode.clone(),map:start.planned.map.clone(),mods:start.planned.mods.clone(),
                        event:Some(start.boss()),community:None});
                    solo_boss=Some(start.boss());boss_tracker.start(0);
                    let mut rules=start.planned.challenge;
                    community_index::resolve_hero(&mut rules,hero.as_deref().unwrap_or(""));
                    solo_challenge=Some((start.planned.mode,rules,start.planned.mods));
                    front.begin_loading();
                    pending_map = Some(start.planned.map);
                    (end_shown, menu) = (false, None); review = review::Review::default();
                    in_front = false;
                }
                Some(frontend::FrontAction::PlayChallenge(planned,code)) => {
                    // A community challenge: its map, mode and rules for this game only (the
                    // saved mode stays the player's); "any hero" is the hero picked.
                    front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                    // (ChallengeEditorPlay.StartNewGame 58.2 @0x180c7f6e0: the saved challenge goes, whichever it was.)
                    saved_games::remove(&root,saved_games::CHALLENGE_KEY);
                    solo_custom=Some(saved_games::CustomSetup{rules:planned.challenge.clone(),mode:planned.mode.clone(),map:planned.map.clone(),mods:planned.mods.clone(),event:None,community:Some(code)});
                    let mut rules=planned.challenge;
                    community_index::resolve_hero(&mut rules,hero.as_deref().unwrap_or(""));
                    solo_challenge=Some((planned.mode,rules,planned.mods));solo_boss=None;
                    front.begin_loading();
                    pending_map = Some(planned.map);
                    (end_shown, menu) = (false, None); review = review::Review::default();
                    in_front = false;
                }
                Some(frontend::FrontAction::PlayCustom(planned)) => {
                    // The Custom match (the maps screen's button): a challenge played solo with
                    // its own save slot; the new game replaces the saved one (asked before).
                    saved_games::remove(&root,saved_games::CUSTOM_KEY);
                    front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                    let setup=saved_games::CustomSetup{rules:planned.challenge.clone(),mode:planned.mode.clone(),map:planned.map.clone(),mods:planned.mods.clone(),event:None,community:None};
                    let mut rules=planned.challenge;
                    community_index::resolve_hero(&mut rules,hero.as_deref().unwrap_or(""));
                    solo_challenge=Some((planned.mode,rules,planned.mods));solo_custom=Some(setup);solo_boss=None;
                    front.begin_loading();
                    pending_map = Some(planned.map);
                    (end_shown, menu) = (false, None); review = review::Review::default();
                    in_front = false;
                }
                Some(frontend::FrontAction::ContinueCustom(key)) => {
                    // The Custom match's save: its whole setup (rules, map, mods) comes back with
                    // it, whatever the player's mods are; no mod choice.
                    match saved_games::open_custom(&root,&key){
                        Err(e)=>{eprintln!("saved game: {key}: {e}");front.saved_game_unreadable(key,&saved_games::unreadable_body());}
                        Ok(None)=>front.saved_game_note(&crate::lang::ours("This saved game is gone.")),
                        Ok(Some(s)) if let Some(body)=s.custom.as_ref().and_then(|c|s.mods.missing_body(&root,&c.mods,|k|lang::load_table(&root.join("text/English.xml")).remove(k)))=>front.saved_game_note(&body),
                        Ok(Some(s))=>{
                            let setup=s.custom.clone().unwrap_or_else(||unreachable!("load_custom keeps saves with a setup"));
                            let mut rules=setup.rules.clone();
                            if s.hero.is_some(){hero=s.hero.clone();}
                            community_index::resolve_hero(&mut rules,hero.as_deref().unwrap_or(""));
                            front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                            solo_challenge=Some((setup.mode.clone(),rules,setup.mods.clone()));
                            // (InGameData.SetupBoss from the save's metaData. The tiers beaten before are in the profile.)
                            solo_boss=setup.event.clone();
                            boss_tracker.start(s.boss.as_ref().map_or(0,|b|b.defeated));
                            pending_map=Some(setup.map.clone());solo_custom=Some(setup);pending_continue=Some(s);
                            front.begin_loading();
                            (end_shown, menu) = (false, None); review = review::Review::default();
                            in_front = false;
                        }
                    }
                }
                Some(frontend::FrontAction::Continue { map, mods }) => {
                    // (Our own map save. One that another build wrote loads if this
                    // one's data still has all of it (`restore`); its Monkey Knowledge comes with it; another mod setup is
                    // the player's choice, saved_games::mod_choice.)
                    match saved_games::open(&root,&map){
                        Err(e)=>{eprintln!("saved game: {map}: {e}");front.saved_game_unreadable(map.clone(),&saved_games::unreadable_body());}
                        Ok(None)=>front.saved_game_note(&crate::lang::ours("This saved game is gone.")),
                        Ok(Some(s))=>'cont:{
                            let current=saved_games::ModSetup::now(&root);
                            let installed:Vec<String>=modding::Catalog::scan(&modding::directory(&root)).entries.iter().filter_map(|e|e.manifest.as_ref().ok().map(|m|m.id.clone())).collect();
                            let missing_any=s.mods.mods.iter().any(|m|!installed.contains(m));
                            // (The catalogue's index only when a saved mod isn't installed.)
                            let index=missing_any.then(||rrbtd6_coop::codes::https_get(mod_catalog::INDEX_URL,mod_catalog::MAX_INDEX).and_then(|b|mod_catalog::parse_index(&b)).ok()).flatten();
                            let listed:Vec<String>=index.as_ref().map(|i|i.mods.iter().map(|m|m.id.clone()).collect()).unwrap_or_default();
                            let choice=saved_games::mod_choice(&s.mods,&current,&installed,&listed);
                            let use_saved=match (&choice,mods){
                                (saved_games::ModChoice::Same,_)=>false,
                                (saved_games::ModChoice::Differ{saved_available,..},None)=>{
                                    front.saved_game_mod_choice(map.clone(),&saved_games::mod_choice_body(&s.mods,&choice),*saved_available);break 'cont;
                                }
                                (saved_games::ModChoice::Differ{saved_available,..},Some(saved))=>saved&&*saved_available,
                            };
                            if use_saved{
                                // Download the missing ones from the mod catalogue, then switch to
                                // the save's setup (as the Mod Manager's FrontAction::Mods does).
                                if let (saved_games::ModChoice::Differ{missing,..},Some(index))=(&choice,&index){
                                    for id in missing{
                                        let Some(entry)=index.mods.iter().find(|m|&m.id==id)else{continue};
                                        if let Err(e)=rrbtd6_coop::codes::https_get(&entry.download,entry.size).and_then(|b|mod_catalog::install_bytes(&modding::directory(&root),entry,&b)){
                                            front.saved_game_note(&crate::lang::ours_fmt("The mod {0} couldn't be downloaded: {1}",&[id,&e]));break 'cont;
                                        }
                                    }
                                }
                                // (For this match only: restore_own_mods puts the player's back.)
                                if read_settings(&root).get("mods_restore").is_none_or(|v|v.is_null()){save_setting(&root,"mods_restore",serde_json::to_value(&current).unwrap_or_default());}
                                save_setting(&root,"mods",serde_json::json!(s.mods.mods));
                                save_setting(&root,"mod_settings",s.mods.settings.clone());
                                if !s.mods.order.is_empty(){save_setting(&root,"mods_order",serde_json::json!(s.mods.order));}
                                front.refresh_maps(&root);maps=map_keys(&root);if let Some(h)=hud.as_mut(){h.sprites.refresh_mod_files(&root);}tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();
                            }
                            solo_challenge=None;solo_custom=None;solo_boss=None;
                            front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                            front.begin_loading();
                            save_setting(&root, "mode", serde_json::json!(s.mode));
                            if s.hero.is_some(){hero=s.hero.clone();}
                            pending_map = Some(map);pending_continue=Some(s);
                            (end_shown, menu) = (false, None); review = review::Review::default();
                            in_front = false;
                        }
                    }
                }
                Some(frontend::FrontAction::Play { map, mode }) => {
                    // (ModeButton.OverrideSavedGame: a new game replaces the map's save.)
                    saved_games::remove(&root,&map);
                    solo_challenge=None;solo_custom=None;solo_boss=None;
                    front.coop_stop();coop_config=None;coop_runtime=None;coop_error=None;monkey_names_sent=false;
                    front.begin_loading();
                    save_setting(&root, "mode", serde_json::json!(mode));
                    pending_map = Some(map);
                    (end_shown, menu) = (false, None); review = review::Review::default();
                    in_front = false;
                }
                Some(frontend::FrontAction::Quit) => { eprintln!("exit: Quit in the menus"); break; }
                // Settings > Language (LocalizationManager.UpdateLanguageAsync: every text object
                // relocalized, fonts swapped): saved, the display index rebuilt (texts already on
                // screen are drawn in the new language, lang::display) and the fonts reloaded.
                Some(frontend::FrontAction::Language(id)) => {
                    save_setting(&root, "language", serde_json::json!(id));
                    lang::switch(id);
                    if let Some(h) = hud.as_mut() {
                        h.fonts = ui::Fonts::load(&root, &[("Btd6FontTitleSDF", "fonts/title"), ("Btd6FontBodySDF", "fonts/body")]).await;
                    }
                }
                Some(frontend::FrontAction::ReturnToPause) => {
                    in_front=false;
                    if autotest.is_some(){eprintln!("autotest: options returned to retained pause menu: {}",menu.is_some());}
                }
                Some(frontend::FrontAction::SelectSkin { hero: id, skin }) => {
                    let mut skins = read_settings(&root)["hero_skins"].as_object().cloned().unwrap_or_default();
                    skins.insert(id, serde_json::json!(skin));
                    save_setting(&root, "hero_skins", serde_json::Value::Object(skins));
                }
                Some(frontend::FrontAction::SelectHero(id)) => {
                    save_setting(&root, "hero", serde_json::json!(id));
                    hero = Some(id);
                }
                Some(frontend::FrontAction::Volume(v)) => {
                    audio.sfx_volume = audio::DEFAULT_SFX * v[1];
                    audio.voice_volume = audio::DEFAULT_SFX * v[2];
                    audio.set_music_volume(audio::DEFAULT_MUSIC * v[0]);
                    if let Some(h) = hud.as_mut() {
                        h.menus.volumes = v;
                    }
                    save_settings(&root, v);
                }
                Some(frontend::FrontAction::Mods(ids))=>{save_setting(&root,"mods",serde_json::json!(ids));mod_merge::prepare(&root);front.refresh_maps(&root);maps=map_keys(&root);if let Some(h)=hud.as_mut(){h.sprites.refresh_mod_files(&root);}tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();}
                Some(frontend::FrontAction::ModSettings(settings))=>{save_setting(&root,"mod_settings",serde_json::json!(settings));}
                Some(frontend::FrontAction::Jukebox(change))=>{
                    save_setting(&root,"jukebox",serde_json::json!(change.tracks.iter().map(|(id,_)|id).collect::<Vec<_>>()));
                    audio.set_jukebox(&change);
                }
                Some(frontend::FrontAction::Advanced(a)) => {
                    if a.fullscreen != adv.fullscreen {
                        apply_display_mode(&a);
                        #[cfg(target_os = "windows")]
                        { display_pending = true; }
                    }
                    if a.window_size != adv.window_size {
                        apply_window_size(&a);
                    }
                    // Ambient Map Effects turned on / off: the map's tagged ambient effects go or
                    // start again (MapLoader.ToggleAllAmbientFx, particles::Particles::spawn_ambient).
                    let ambient_changed = a.ambient_fx != adv.ambient_fx;
                    let mods_changed = a.all_mods_off != adv.all_mods_off;
                    adv = a;
                    particles.ambient_fx = adv.ambient_fx;
                    if ambient_changed {
                        particles.toggle_ambient(&map_key);
                    }
                    if let Some(h) = hud.as_mut() { h.apply_advanced(&adv); }
                    save_setting(&root, "advanced", serde_json::to_value(&adv).unwrap_or_default());
                    // The all-mods switch: the same refresh as changing the mod list.
                    if mods_changed {front.refresh_maps(&root);maps=map_keys(&root);if let Some(h)=hud.as_mut(){h.sprites.refresh_mod_files(&root);}tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();}
                }
                Some(frontend::FrontAction::Hotkeys(b)) => {
                    save_setting(&root, "hotkeys", b.to_json());
                    binds = b;
                }
                Some(frontend::FrontAction::CursorPx(px)) => {
                    set_cursor_px(px);
                    save_setting(&root, "cursor_px", serde_json::json!(px));
                }
                None => {}
            }
            // SECTION: front end: a finished match's models, projectiles and effects go, one a picture
            // (Not while the options are open over a running match, nor once the next match is on its way. What every match
            // loads behind its loading screen stays: `match_warm`. RRBTD6_KEEP_MATCH: everything stays, to compare.)
            if !in_front || pending_map.is_some() || front.over_match() { menu_since = None; }
            else if match_leftovers {
                let since = *menu_since.get_or_insert_with(get_time);
                if get_time() - since > MENU_KEEPS_SECS {
                    let t0 = std::time::Instant::now();
                    predicted_models.clear(); predicted_effects.clear(); predicted_projectiles.clear(); predicted_air.clear(); prediction_key = None;
                    projectile_upload = None; effect_upload = None;
                    let staged = prefetch.retire(|_| false);
                    use model_retire::one_goes;
                    match_leftovers = one_goes(&mut tier_anims, |k| match_warm.0.contains(k)) || one_goes(&mut bloon_models, |k| match_warm.1.contains(k))
                        || one_goes(&mut sub_models, |_| false) || one_goes(&mut air_models, |_| false) || one_goes(&mut fan_models, |_| false)
                        || one_goes(&mut prop_models, |_| false) || one_goes(&mut extra_models, |_| false) || one_goes(&mut proj_anims, |_| false)
                        || one_goes(&mut fx_models, |_| false) || one_goes(&mut mod_prop_models, |_| false)
                        || if let Some(name) = proj_displays.keys().next().cloned() { proj_displays.remove(&name); proj_tried.remove(&name); true } else { particles.one_def_goes() }
                        || staged > 0;
                    menu_freeing.0 += 1;
                    menu_freeing.1 = menu_freeing.1.max(t0.elapsed().as_secs_f64() * 1e3);
                    if !match_leftovers {
                        if mem_report::on() { eprintln!("memory: the match's models gone in {} pictures, the longest {:.2} ms", menu_freeing.0, menu_freeing.1); }
                        menu_freeing = (0, 0.0);
                    }
                }
            }
            // (Their textures and posed frames, as during a match.)
            render3d::retire_textures(get_time());
            if get_time() - frames_swept >= 1.0 { frames_swept = get_time(); anim::sweep_frames(); }
            // SECTION: front end: what its choice starts; end of that picture
            if let Some(h) = hud.as_mut() { h.draw_shader_guard(&root); }
            draw_cursor(&mut cursors);
            audio.music(get_time());
            if let Some(path) = &autotest {
                frames += 1;
                autotest_menu_frame(path, frames);
                if frames >= std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420) {
                    get_screen_data().export_png(path);
                    eprintln!("autotest: front-end screenshot; music {:?}", audio.track());
                    break;
                }
            }
            pace(frame_t0, &adv, &mut frame_pacer, legacy_pacing, in_background(autotest.is_some(), coop_runtime.is_some()));
            next_frame().await;
            frame_t0 = std::time::Instant::now();
            continue;
        }
        // SECTION: background loading of models and effects for the coming round
        let cpu_t0 = get_time();
        let perf_sim0 = sim_stats.0;
        frame_parts::tag("other");
        if let Some(run) = bench_run.as_mut() {
            while let Some(ui) = run.event(&mut game) {
                match ui {
                    bench::Ui::Hold(d) => { placing = d; if d.is_some() { selected = None; } }
                    bench::Ui::Select(id) => selected = id.and_then(|id| game.towers.iter().position(|t| t.id == id)),
                    bench::Ui::Pause(true) => open_menu = Some(menus::Menu::Pause),
                    bench::Ui::Pause(false) => menu = None,
                }
            }
        }
        frame_parts::tag("prepare");
        if background_assets&&view3d {
            let round_key=(game.round,game.round_active);
            if warm_kinds.len()!=game.defs.len(){warm_kinds=vec![false;game.defs.len()];}
            let new_kind=game.present_kinds().any(|k|!warm_kinds[k]);
            if warm_round!=Some(round_key)||new_kind{
                warm_round=Some(round_key);warm_bloons=game.upcoming_bloon_models();warm_bloons.retain(|m|!m.starts_with("as:"));
                for k in game.present_kinds(){warm_kinds[k]=true;}
            }
            warm_bloons.retain(|name|!bloon_models.contains_key(name));
            for name in warm_bloons.iter().take(4){prefetch.request(bloon_model_dir(&root, name));}
            let boss_model_root=root.join("models").join("bosses");
            let extra_model_root=root.join("models").join("extra");
            if let Some((path,model))=prefetch.advance_where(|p|p.parent()==Some(bloon_model_root.as_path())||p.parent()==Some(boss_model_root.as_path())||(p.parent()==Some(extra_model_root.as_path())&&p.file_name().and_then(|n|n.to_str()).is_some_and(|n|warm_bloons.iter().any(|w|w==n)))){
                // (Never nothing over a model that is there: a boss looked for among the bloons did that, and was drawn flat.)
                if let Some(name)=path.file_name().and_then(|n|n.to_str())&&(model.is_some()||!bloon_models.contains_key(name)){bloon_models.insert(name.to_owned(),model);}
            }
            // The selected tower's next tiers (and the tower in hand), uploaded ahead too: an
            // upgrade or placement then finds its model ready instead of uploading it that frame.
            if let Some((path,model))=prefetch.advance_where(|p|predicted_models.iter().any(|(_,w)|w==p)){
                if let Some((key,_))=predicted_models.iter().find(|(_,w)|*w==path){tier_anims.insert(key.clone(),model);}
            }
            if let Some((path,model))=prefetch.advance_where(|p|predicted_air.iter().any(|(_,w)|w==p)){
                if let Some(i)=predicted_air.iter().position(|(_,w)|*w==path){
                    let (name,_)=predicted_air.swap_remove(i);
                    if model.is_some(){if name==ACE_BOMBER{extra_models.insert(name,model);}else{air_models.insert(name,model);}}
                }
            }
            let changed=warm_towers.len()!=game.towers.len()||game.towers.iter().zip(&warm_towers)
                .any(|(t,key)|*key!=(t.id,t.def,t.tiers,t.paragon.as_ref().map(|p|p.0)));
            if changed{
                warm_towers.clear();warm_towers.extend(game.towers.iter().map(|t|(t.id,t.def,t.tiers,t.paragon.as_ref().map(|p|p.0))));
                warm_projectiles=game.towers.iter().filter_map(|t|game.tier_of(t)).flat_map(projectile_art)
                    .filter_map(|id|proj_index.get(id)).cloned().collect();
                warm_projectiles.sort();warm_projectiles.dedup();
                warm_effects=warm_projectiles.iter().filter_map(|name|proj_fx.get(name)).cloned()
                    .chain(game.towers.iter().filter_map(|t|game.tier_of(t)).flat_map(projectile_effects).map(str::to_owned)).collect();
                warm_effects.sort();warm_effects.dedup();
            }
            // One in-flight display, polled once per frame. The same loader and
            // texture data serve both preparation and immediate first-use draws.
            if projectile_upload.is_none(){
                if let Some(name)=warm_projectiles.iter().chain(predicted_projectiles.iter()).find(|name|!proj_tried.contains(*name)){
                    projectile_upload=Some((name.clone(),Box::pin(load_proj(mod_assets::projectile(&root,name)))));
                }
            }
            if let Some((name,task))=projectile_upload.as_mut(){
                let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
                if let std::task::Poll::Ready(display)=task.as_mut().poll(&mut cx){
                    proj_tried.insert(name.clone());
                    if let Some(display)=display{proj_displays.insert(name.clone(),display);}
                    projectile_upload=None;
                }
            }
            if effect_upload.is_none(){
                if let Some(name)=warm_effects.iter().map(String::as_str).chain(predicted_effects.iter().map(String::as_str))
                    .chain(predicted_projectiles.iter().filter_map(|n|proj_fx.get(n)).map(String::as_str)).find(|name|!particles.is_prepared(name)){
                    effect_upload=Some((name.to_owned(),Box::pin(particles::EffectDef::load_cooperative(particles::effect_dir(&root.join("effects"),name)))));
                }
            }
            if let Some((name,task))=effect_upload.as_mut(){
                let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
                if let std::task::Poll::Ready(def)=task.as_mut().poll(&mut cx){
                    particles.retain_prepared(name.clone(),def);effect_upload=None;
                }
            }
        }
        frame_parts::tag("other");
        // SECTION: pause when the window isn't in front; the open menu's picture (menu_frame!)
        // Advanced > Pause When Unfocused: the window just lost focus or was minimized.
        let background_now = miniquad::window::is_minimized() || miniquad::window::is_unfocused();
        if background_now && !was_background && !in_front && menu.is_none() && game.match_result.is_none() && !game.game_over
            && adv.pauses_unfocused(coop_runtime.is_some(), autotest.is_some() || std::env::var_os("RRBTD6_AUTOTEST").is_some()) {
            open_menu = Some(menus::Menu::Pause);
        }
        was_background = background_now;
        // A room link opened while playing: the game pauses and asks whether to join it.
        if !in_front && link_offer.is_none() {
            if let Some(code) = front.link_inbox.as_ref().and_then(|i| i.try_recv().ok()).and_then(|l| links::join_code(&l)) {
                if let Some(h) = hud.as_mut() { h.offer_link(&code, coop_runtime.is_some()); }
                link_offer = Some(code);
                if menu.is_none() { open_menu = Some(menus::Menu::Pause); }
            }
        }
        // In co-op a menu doesn't stop the match (TimeManager.Update(isCoop, reviewMapMode) @0x180c09810, VERIFIED-DECOMP:
        // only coopPaused does): the pause screen and the Paragon question show over the game as it goes on.
        let live_menu = coop_runtime.is_some() && !in_front && matches!(menu, Some((menus::Menu::Pause | menus::Menu::Paragon, _)));
        // The co-op popups a lost connection brings (coop_lost.rs), over the match or over whatever menu is open
        // (PopupScreen's popups are above the menus).
        macro_rules! coop_popups { () => {
        // CoopReconnectingPopup's Home -> Quit Game? -> OK: out of the match for good, as the
        // Disconnected popup's Quit.
        let mut coop_quit = false;
        if let Some(h) = hud.as_mut() {
            if coop_runtime.is_none() || coop_lost { h.coop_rejoining.show(false); }
            coop_quit = h.draw_coop_rejoining();
        }
        if coop_quit && let Some(h) = hud.as_mut() {
            h.coop_lost.close();
            frontend::FrontEnd::coop_forget_rejoin(&root);
            front.return_home();
            if restore_own_mods(&root){front.refresh_maps(&root);maps=map_keys(&root);h.sprites.refresh_mod_files(&root);tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();}
            in_front = true;
            coop_config = None; coop_runtime = None; coop_error = None; coop_area_hint_until = None; coop_lost = false;
            (placing, selected, picking, ability_pick) = (None, None, None, None);
            acc = 0.0; end_shown = false; review = review::Review::default(); menu = None;
        }
        if coop_lost && let Some(h) = hud.as_mut() {
            if !h.coop_lost.is_open() {
                let can = front.coop_ticket_saved() && !coop_unstartable;
                h.coop_lost.open(can, if can { "" } else { coop_error.as_deref().unwrap_or("") });
            }
            let (mut home, mut forget) = (false, false);
            if h.coop_lost.rejoining() {
                front.coop_poll();
                if front.coop_prepared() { home = true; }
                else if let Some(e) = front.coop_failure() { front.coop_suspend(); h.coop_lost.rejoin_failed(front.coop_ticket_saved(), &e); }
            }
            match h.draw_coop_lost() {
                Some(coop_lost::LostChoice::Rejoin) => {
                    if !front.coop_rejoin_now() {
                        let e = front.coop_failure().or_else(|| coop_error.clone()).unwrap_or_default();
                        front.coop_suspend();
                        h.coop_lost.rejoin_failed(front.coop_ticket_saved(), &e);
                    }
                }
                Some(coop_lost::LostChoice::Quit) => { home = true; forget = true; }
                None => {}
            }
            if home {
                h.coop_lost.close();
                if forget {
                    // (CoopDisconnectedPopup.QuitToMenu: this match is over for this player.)
                    frontend::FrontEnd::coop_forget_rejoin(&root);
                    front.return_home();
                    if restore_own_mods(&root){front.refresh_maps(&root);maps=map_keys(&root);h.sprites.refresh_mod_files(&root);tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();}
                } else {
                    // (The rejoined match loads from there: FrontAction::Coop.)
                    front.home_screen();
                }
                in_front = true;
                coop_config = None; coop_runtime = None; coop_error = None; coop_area_hint_until = None; coop_lost = false; coop_unstartable = false;
                (placing, selected, picking, ability_pick) = (None, None, None, None);
                acc = 0.0; end_shown = false; review = review::Review::default(); menu = None;
            }
        }
        } }
        // The open menu's frame, to the next frame: here, or once the game under it is drawn.
        macro_rules! menu_frame { () => { if let Some((kind, backdrop)) = &menu {
            let kind = *kind;
            // (The HUD, not drawn now, may have left input off: a menu opened over the Reconnecting popup.)
            uitree::block_input(false);
            if live_menu { controller::curtain(); } else { clear_background(BLACK); backdrop.draw(); }
            // (The Level Up screens take Escape as "next" themselves.)
            // (And under the pause screen's Restart popup, Escape only cancels that.)
            let asking = kind == menus::Menu::Pause && hud.as_ref().is_some_and(|h| h.menus.continue_popup.is_open());
            // The connection is coming back, or gone for good: its popup is over the menu, which takes nothing meanwhile.
            // (Not "Rejoining..." over the won match's screen: nothing there waits for it.)
            let cut_off = coop_lost || kind != menus::Menu::CoopVictory && coop_runtime.as_ref().is_some_and(|r| front.coop_reconnecting() || r.catching_up);
            if let Some(h) = hud.as_mut() { h.coop_rejoining.show(cut_off && !coop_lost); }
            let mut close = is_key_pressed(KeyCode::Escape) && kind != menus::Menu::LevelUp && !asking && !cut_off;
            // The end screens show the HUD as it is, sharp over the blurred map and under the
            // screen's Lightbox (the real VictoryUI / DefeatUI frames: the HUD unchanged there).
            // The co-op victory screen's players, this frame.
            if matches!(kind, menus::Menu::CoopVictory | menus::Menu::CoopDefeat) {
                if let Some(h) = hud.as_mut() {
                    h.coop_end_view = coop_view_test.clone().or_else(|| coop_runtime.as_ref().zip(coop_config.as_ref()).map(|(r, cfg)| r.replica.end_view(&game, cfg, front.coop_slot(), front.coop_away(),
                        h.menus.trophy_reward, |s, hero| front.coop_hero_icon(s, hero))));
                }
                // Freeplay started (everyone pressed it): the victory screen goes. (A loss later in Freeplay keeps its own.)
                if kind == menus::Menu::CoopVictory && game.freeplay && !game.won {
                    if let Some(h) = hud.as_mut() { h.mode_popup.freeplay(); }
                    close = true;
                    end_shown = false; review = review::Review::default();
                }
            }
            // A co-op partner continued (or restarted) the match: the Defeat screen goes for everyone.
            if matches!(kind, menus::Menu::Defeat | menus::Menu::CoopDefeat) && !game.game_over && game.match_result.is_none() {
                close = true;
                if let Some(h) = hud.as_mut() { h.menus.continue_popup.dismiss(); }
                end_shown = false; review = review::Review::default();
            }
            if matches!(kind, menus::Menu::Victory | menus::Menu::Defeat | menus::Menu::CoopVictory | menus::Menu::CoopDefeat) {
                if let Some(h) = hud.as_mut() {
                    uitree::block_input(true);
                    let _ = h.draw(&game, None, None, speed, auto_start);
                    uitree::block_input(false);
                }
            }
            if let Some(h) = hud.as_mut() {
                // MusicItem.locKey names the track; else a name made from the clip id.
                h.menus.track_name = audio.track_loc().and_then(|k| h.menus.loc.get(k).cloned())
                    .unwrap_or_else(|| h.menus.track_display(audio.track()));
                h.menus.jukebox_controls = audio.jukebox_controls();
                h.menus.loop_on = audio.loop_track;
                h.menus.shuffle_on = audio.shuffle;
                h.menus.private_coop(coop_runtime.is_some());
                if link_offer.is_some(){uitree::block_input(true);}
                if kind!=menus::Menu::Pause||coop_runtime.is_none()||cut_off{h.coop_quit_ask.close();}
                let quit_asking=h.coop_quit_ask.is_open();
                if quit_asking{uitree::block_input(true);close=false;}
                // (The others' "Game Continued" / "Game Restarted" comes over whatever is open: PopupScreen.ShowPopup.)
                // (Not over the Defeat screen: that goes with the same Continue, the notice then shows over the match.)
                let told=h.coop_notice.is_open()&&!cut_off&&!matches!(kind,menus::Menu::Defeat|menus::Menu::CoopDefeat);
                if told{uitree::block_input(true);close=false;}
                // The support popup over the pause screen (its Store: PauseScreen.StoreClicked ->
                // MenuManager.OpenStore; DEVIATIONS.md "Store and purchases"): the screen takes nothing meanwhile.
                let support=h.support_open();
                if support{uitree::block_input(true);close=false;}
                if cut_off{uitree::block_input(true);}
                let mut actions=h.draw_menu(kind, &game, auto_start);
                if support||cut_off{actions.clear();}
                if cut_off{uitree::block_input(false);}
                if actions.iter().any(|a|matches!(a,menus::MenuAction::Store)){h.open_support();close=false;}
                if h.support_open(){
                    let s=hud::Hud::canvas_scale();
                    let full=uitree::R{min:Vec2::ZERO,size:vec2(screen_width()/s,screen_height()/s)};
                    // Either choice closes it, back to the pause screen (the store can't be used).
                    if let Some(support_popup::SupportChoice::Webstore)=h.draw_support(full,screen_height()/s,s){support_popup::open_webstore();}
                }
                if link_offer.is_some(){
                    // (The menu under it takes nothing meanwhile.)
                    actions.clear();close=false;
                    match h.draw_link_offer(){
                        Some(rejoin_popup::RejoinChoice::Rejoin)=>{
                            // Out of this game (a co-op match stays rejoinable), into the room from home.
                            front.coop_suspend();
                            front.pending_join=link_offer.take();
                            actions.push(menus::MenuAction::Home);
                        },
                        Some(rejoin_popup::RejoinChoice::No)=>{link_offer=None;},
                        None=>{},
                    }
                    uitree::block_input(false);
                }
                // PauseScreen.TryQuitToMenu @0x180904d80: in a co-op match Home asks first.
                if quit_asking{
                    actions.clear();close=false;
                    match h.draw_coop_popup(true){
                        Some(rejoin_popup::RejoinChoice::Rejoin)=>actions.push(menus::MenuAction::Home),
                        Some(rejoin_popup::RejoinChoice::No)=>{},
                        None=>{},
                    }
                    uitree::block_input(false);
                }else if kind==menus::Menu::Pause&&coop_runtime.is_some()&&coop_error.is_none()
                    && actions.iter().any(|a|matches!(a,menus::MenuAction::Home))
                {
                    actions.retain(|a|!matches!(a,menus::MenuAction::Home));close=false;
                    h.coop_ask_quit();
                }
                if told{
                    actions.clear();close=false;
                    h.draw_coop_popup(false);
                    uitree::block_input(false);
                }
                if kind==menus::Menu::Pause {
                    if let Some(name)=pause_options_test.take() {
                        actions.push(if name=="hotkeys" {menus::MenuAction::Hotkeys}else{menus::MenuAction::Advanced});
                    }
                }
                // SECTION: menu actions: resume, restart, home, settings
                for a in actions {
                    match a {
                        menus::MenuAction::Close => close = true,
                        menus::MenuAction::Hotkeys | menus::MenuAction::Advanced => {
                            let screen=if matches!(a,menus::MenuAction::Hotkeys){frontend::Screen::Hotkeys}else{frontend::Screen::Advanced};
                            front.open_game_options(screen,backdrop.clone());in_front=true;
                        }
                        menus::MenuAction::ToggleAuto => {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::AutoStart{value:!auto_start});save_setting(&root, "auto_start", serde_json::json!(!auto_start));}
                            else{auto_start = !auto_start;save_setting(&root, "auto_start", serde_json::json!(auto_start));}
                        }
                        menus::MenuAction::Track(d) => audio.skip_track(d),
                        menus::MenuAction::DragAndDrop(v) => save_setting(&root, "drop_and_lock", serde_json::json!(!v)),
                        menus::MenuAction::DisableNudge(on) => save_setting(&root, "disable_nudge_mode", serde_json::json!(on)),
                        menus::MenuAction::PetSounds(on) => save_setting(&root, "pet_sounds_muted", serde_json::json!(!on)),
                        menus::MenuAction::Store => {}
                        menus::MenuAction::ToggleLoop => {audio.loop_track = !audio.loop_track;save_setting(&root,"jukebox_loop",serde_json::json!(audio.loop_track));}
                        menus::MenuAction::ToggleShuffle => if audio.toggle_shuffle() {save_setting(&root,"jukebox_shuffle",serde_json::json!(audio.shuffle));}
                        menus::MenuAction::Volume(v) => {
                            audio.sfx_volume = audio::DEFAULT_SFX * v[1];
                            audio.voice_volume = audio::DEFAULT_SFX * v[2];
                            audio.set_music_volume(audio::DEFAULT_MUSIC * v[0]);
                            front.sliders[..3].copy_from_slice(&v);
                            save_settings(&root, v);
                        }
                        menus::MenuAction::Home => {
                            // (InGame.Quit @0x180dda230: what the match counted since the last time.)
                            stats_run.report(&game,&h.named,front.coop_slot(),coop_runtime.as_ref().map(|r|r.replica.gifted[front.coop_slot() as usize%4]),coop_runtime.as_ref().is_some_and(|r|r.catching_up),None).send(&root);
                            in_front = true;
                            front.return_home();
                            if restore_own_mods(&root){front.refresh_maps(&root);maps=map_keys(&root);h.sprites.refresh_mod_files(&root);tower_visual_ids.clear();proj_displays.clear();proj_tried.clear();proj_anims.clear();extra_models.clear();extra_kind.clear();mod_prop_models.clear();projectile_upload=None;prefetch=anim::Prefetch::default();warm_projectiles.clear();warm_towers.clear();}
                            coop_config=None;coop_runtime=None;coop_error=None;coop_area_hint_until=None;
                            (placing, selected, picking, ability_pick) = (None, None, None, None);
                            acc = 0.0;
                            end_shown = false; review = review::Review::default();
                            close = true;
                        }
                        menus::MenuAction::Restart | menus::MenuAction::RetryLastRound => {
                            // (SummaryScreen.OnConfirmRetryLastRound 58.2 @0x180b92210: the last round's map save, loaded into
                            // this match. Solo: a co-op match never sends it.)
                            let retry=save_meta.as_ref().filter(|_|matches!(a,menus::MenuAction::RetryLastRound)).and_then(|m|saved_games::retry_last_round(&m.key()));
                            // Co-op: everyone's match restarts in the frame it lands (coop_game.rs).
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Restart);}
                            // (A new match has the profile's Knowledge, also after a saved game with other items: loaded as from the
                            // menus then, as its models may have to be built first.)
                            let other_set=coop_config.is_none()&&retry.is_none()&&save_meta.as_ref().is_some_and(|m|m.knowledge!=local_profile::playing_knowledge(&root).into_iter().collect::<Vec<_>>());
                            if other_set{
                                if let Some(m)=&save_meta{saved_games::remove(&root,&m.key());saved_games::start_last_round(&m.key(),None);}
                                front.begin_loading();
                                pending_map=Some(map_key.clone());
                                (placing, selected, speed, acc) = (None, None, 1, 0.0);
                                end_shown = false; review = review::Review::default();
                            }else if coop_runtime.is_none(){
                            // (InGame.Restart @0x180abf410: RemoveCurrentMapSave.)
                            if let Some(m)=&save_meta&&retry.is_none(){saved_games::remove(&root,&m.key());saved_games::start_last_round(&m.key(),None);}
                            // (A solo challenge or boss event restarts with its rules and its boss, as it loaded.)
                            let mut loaded=solo_data(&root,&game_text(&root),hero.as_deref(),&map_key,solo_challenge.as_ref(),solo_custom.as_ref().is_some_and(saved_games::CustomSetup::is_own),save_meta.as_ref().map(|m|m.knowledge.iter().cloned().collect()).as_ref());
                            if coop_config.is_none()&&let Some((mode,rules,_))=&solo_challenge{loaded.mode=mode.clone();loaded.challenge=Some(rules.clone());}
                            game = Game::new(loaded);
                            particles.new_match();
                            solo_rules(&mut game,solo_challenge.as_ref());
                            if coop_config.is_none()&&let Some(b)=&solo_boss{game.set_boss_game(Some(boss_event::set_up(&root,b)));}
                            if coop_config.is_none()&&game.boss_game.is_none()&&let Some((_,rules,_))=&solo_challenge{game.set_boss_game(boss_event::from_rules(&root,rules));}
                            if coop_config.is_none() { set_hero_skin(&mut game, &root, hero.as_deref()); }
            refresh_models_after_menu=true;
                            modding::apply_new_sandbox(&root,&mut game,coop_config.is_none());
                            game.apply_fast_track(coop_config.is_none()&&adv.fast_track_enabled,1);game.apply_double_cash(coop_config.is_none()&&adv.double_cash_enabled,[false;4]);
                            if let Some(s)=&retry{
                                let mut restored=game.clone();
                                match saved_games::restore(&mut restored,s){
                                    Ok(())=>{game=restored;game.loaded_save=true;saved_games::dump(&game,"retry-last-round");}
                                    Err(e)=>eprintln!("Retry Last Round: {e}"),
                                }
                            }
                            pops.clear();
                            (placing, selected, speed, acc) = (None, None, 1, 0.0);
                            end_shown = false; review = review::Review::default();
                            // (A restart starts the match again: InGame.StartMatch -> CheckGameType.)
                            h.named.clear();
                            stats_run.restart();
                            if retry.is_none() { lifetime::begin(&root, stats_run.rules); } else { stats_run.loaded = true; }
                            if retry.is_none() { h.mode_popup.start(&game.mode_name, game.sandbox, game.round, game.cash); }
                            if std::env::var_os("RRBTD6_AUTOTEST").is_some(){eprintln!("autotest: restart map {map_key} round {} towers {} boss {:?}",game.round+1,game.towers.len(),game.boss_game.as_ref().map(|b|(&b.family,b.elite)));}
                            }
                            close = true;
                        }
                        menus::MenuAction::BuyParagon(extra) => {
                            if coop_runtime.is_some(){
                                if let Some(tw)=game.towers.get(h.menus.paragon_tower){front.coop_input(rrbtd6_coop::Action::Paragon{tower:tw.id,extra});}
                            }else{game.buy_paragon(h.menus.paragon_tower, extra);}
                            close = true;
                        }
                        menus::MenuAction::Freeplay => {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Freeplay);}else{game.start_freeplay();h.mode_popup.freeplay();}
                            // (The co-op screen stays until everyone has pressed it.)
                            if kind != menus::Menu::CoopVictory {
                                end_shown = false; review = review::Review::default();
                                close = true;
                            }
                        }
                        menus::MenuAction::ReviewMap => {
                            review.enter();
                            close = true;
                        }
                        menus::MenuAction::Continue => {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Continue);}
                            // (DefeatScreen.RunContinue @0x180b73400 -> the bridge's ContinueAction, in the
                            // simulation: no map save is involved; Lose already removed it.)
                            else{game.continue_after_defeat();saved_games::dump(&game,"defeat-continue");
                            end_shown = false; review = review::Review::default();
                            close = true;}
                        }
                    }
                }
            }
            // While a mod camera is active the pause menu has "Reset camera" (not BTD6's:
            // docs/DEVIATIONS.md): the stock camera until the mod's next `camera` (`mod_camera`).
            if kind == menus::Menu::Pause && mod_view.engaged() && !mod_view.stock {
                let r = Rect::new(16.0, 16.0, 210.0, 46.0);
                let over = r.contains(mouse_position().into());
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(18, 28, 40, if over { 240 } else { 205 }));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, WHITE);
                draw_text("Reset camera", r.x + 20.0, r.y + 31.0, 28.0, WHITE);
                controller::asked_for(r, r, "Reset camera", None);
                if over && !cut_off && is_mouse_button_pressed(MouseButton::Left) { mod_view.stock = true; close = true; }
            }
            if std::mem::take(&mut refresh_models_after_menu){refresh_mod_models!(front);}
            // The upgrade screen goes once its Closed clip has played (Menus::close_upgrades).
            if close && kind == menus::Menu::Upgrades {
                if let Some(h) = hud.as_mut() { close = h.menus.close_upgrades(); }
            }
            if close && kind == menus::Menu::HeroLevels {
                if let Some(h) = hud.as_mut() { close = h.menus.hero_in_game.close(); }
            }
            if close {
                menu = None;
            }
            if cut_off { coop_popups!(); }
            audio.music(get_time());
            draw_cursor(&mut cursors);
            if let Some(path) = &autotest {
            if std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()&&std::env::var_os("RRBTD6_COOP_TEST_DONE").is_some_and(|p|std::path::Path::new(&p).exists()){
                get_screen_data().export_png(path);break;
            }
                frames += 1;
                // (RRBTD6_PRESENT_SHOTS go on behind a menu too: the end screens of whole games.)
                let rel = frames - present_from.unwrap_or(0);
                if present_from.is_none_or(|f| f <= frames) && std::env::var("RRBTD6_PRESENT_SHOTS").is_ok_and(|v| v.split(',').any(|f| f.parse::<u32>().ok() == Some(rel))) {
                    get_screen_data().export_png(&format!("{path}.{rel}.png"));
                }
                drive::state(&mut game, drive::Outside { menu: Some(format!("{kind:?}")), speed: &mut speed, auto_start, selected, placing, picking: false }, |_| Vec2::ZERO);
                autotest_click(rel, &format!("{kind:?}")); // (The end screens' buttons.)
                if let Some(run) = bench_run.as_mut().filter(|r| !r.scripted()) { run.stopped(&format!("the {kind:?} screen opened")); break; }
                if autotest_menu_logged != Some(kind) { eprintln!("autotest: menu {kind:?} open at frame {rel}, unix time {:.2}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())); autotest_menu_logged = Some(kind); }
                if frames >= std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420) {
                    get_screen_data().export_png(path);
                    eprintln!("autotest: menu screenshot");
                    break;
                }
            }
            pace(frame_t0, &adv, &mut frame_pacer, legacy_pacing, in_background(autotest.is_some(), coop_runtime.is_some()));
            next_frame().await;
            frame_t0 = std::time::Instant::now();
            continue;
        } } }
        // SECTION: camera of this picture, mod camera, sounds' listener
        if !live_menu { menu_frame!(); }
        clear_background(Color::from_rgba(30, 40, 30, 255));
        let view = View::new(&game);
        // The 3D view spans the whole window, as in BTD6: the shop panel is drawn over the
        // map's right edge (the camera's orthographicSize fits the height; at 16:9 the terrain
        // reaches past the panel).
        let (vw, vh) = (screen_width(), screen_height());
        let (lo3, hi3) = game.bounds;
        // The in-game camera looks at the world origin on every map (terrain meshes aren't
        // always centred on it: Town Centre's reaches further left).
        // RRBTD6_LOOK=x,z (debug, with RRBTD6_ZOOM): centre the camera there.
        let look = std::env::var("RRBTD6_LOOK").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some([a.parse().ok()?, b.parse().ok()?])
        });
        if game::world::scale() != 1.0 {
            // A larger world (a mod's `world` edit): the wheel and the middle button move over it.
            let (mx, my) = mouse_position();
            let spot = mod_spot(hud.as_ref(), &view, &wide.camera(vw, vh), view3d, vw, vh, mx, my);
            wide.update(spot.over_map.then_some(spot.at), hud::wheel_notches());
        }
        let stock_cam = || if game::world::scale() != 1.0 { wide.camera(vw, vh) } else { render3d::camera(look.unwrap_or([0.0, 0.0]), vw, vh) };
        let cam = stock_cam();
        // A mod camera (`mod_camera`): this player's, as last frame showed it (the input below
        // picks what was seen); re-posed after the steps for drawing. Without one, the stock
        // camera as before.
        let mod_slot = if coop_runtime.is_some() { front.coop_slot() as usize } else { 0 };
        let mod_cams = mod_view.engaged() || game.mod_runtime.camera.cameras.iter().chain(&mod_present.camera.cameras).any(Option::is_some);
        let cam = match mod_view.shown.filter(|_| mod_cams && !mod_view.stock) { Some(p) => p.camera(&cam), None => cam };
        fx::set_camera(&cam);
        fx::set_now(None);
        if frames%30==10&&std::env::var_os("RRBTD6_VIEWPORT_CHECK").is_some(){
            for p in [[0.0,0.0],[-100.0,-60.0],[100.0,60.0],[-100.0,60.0],[100.0,-60.0]]{
                let s=render3d::to_screen(&cam,[p[0],0.0,p[1]],vw,vh);
                let back=render3d::pick_ground(&cam,s,vw,vh).expect("map point outside fitted viewport");
                assert!((vec2(back[0],back[1])-vec2(p[0],p[1])).length()<0.02,"resized map input mismatch");
            }
            let a=render3d::to_screen(&cam,[-100.0,0.0,0.0],vw,vh);let b=render3d::to_screen(&cam,[100.0,0.0,0.0],vw,vh);
            let r=render3d::map_frame(vw,vh);
            assert!(((b.x-a.x)/r.w-100.0/(render3d::ORTHO_SIZE*1.5)).abs()<0.0001);
            eprintln!("viewport-check: {vw}x{vh}, uniform native framing and five input round trips passed");
        }
        shaders.forward = (cam.target - cam.position).normalize();
        anim::set_outline_depth(particles.any_live());
        render3d::set_hull_material(&shaders);
        if dev_keys() && is_key_pressed(KeyCode::F1) && map_model.is_some() {
            view3d = !view3d;
        }

        // Input.
        // Hotkeys (keybinds.rs, rebindable in Settings > Hotkeys); none while a sandbox text
        // field is being typed in.
        if let Some(h)=hud.as_mut(){h.mod_ui.sync(&game, selected, game.mod_view_slot());}
        let mod_modal=hud.as_ref().is_some_and(|h|h.mod_ui.modal());
        binds.muted = live_menu||review.active||mod_modal||hud.as_ref().is_some_and(|h| h.sandbox.typing()||h.named.editing()||h.mode_popup.is_open()||h.coop_notice.is_open());
        // Mods' pointer lock and look (`mod_camera`), before anything reads the pointer: while
        // locked it is pinned to the map's centre (clicks and picks there), the raw movement
        // turning a look-mode camera. Released for a text field, popup or mod modal, focus lost,
        // the game over, and by Escape (until the mod asks again).
        let lock_centre = render3d::map_frame(vw, vh).center();
        if mod_cams || mod_view.locked || game.mod_runtime.camera.locks.iter().chain(&mod_present.camera.locks).any(Option::is_some) {
            // (Locked last frame: this frame's moves are raw movement from that pin.)
            let held = mod_view.locked;
            mod_capture.pin = held.then(|| (lock_centre.x * screen_dpi_scale(), lock_centre.y * screen_dpi_scale()));
            let blocked = binds.muted || hud.as_ref().is_some_and(|h| h.temple_blocks()) || game.game_over || miniquad::window::is_unfocused();
            if mod_view.locked && is_key_pressed(KeyCode::Escape) { mod_view.lock_escaped = true; }
            let want = mod_view.lock_wanted(mod_present.camera.locks.get(mod_slot).and_then(Option::as_ref).or(game.mod_runtime.camera.locks.get(mod_slot).and_then(Option::as_ref))) && !blocked;
            let delta = mod_view.pointer_delta(mouse_position(), (lock_centre.x, lock_centre.y));
            if want != mod_view.locked { mod_view.locked = want; macroquad::input::set_cursor_grab(want); }
            if mod_view.locked {
                macroquad::input::set_mouse_position(lock_centre.x, lock_centre.y);
                mod_view.resync = Some((lock_centre.x, lock_centre.y));
            }
            if let Some(l) = mod_view.look.as_mut() {
                if !blocked { l.turn(delta.0, delta.1); }
                let now = [l.yaw, l.pitch];
                if mod_view.sent_look != Some(now) { mod_capture.batch.look = Some(now); mod_view.sent_look = Some(now); }
            }
        }
        // SECTION: keys: mod-claimed keys, play / fast forward
        // Mod API 2 input (`mod_input`): claimed keys aren't the game's hotkeys in a match; claimed
        // buttons aren't its clicks over the map (`is_mouse_button_pressed` above).
        binds.claimed.clear();
        if !live_menu && !game.mod_input_claims.is_empty() {
            binds.claimed.extend(game.mod_input_claims.claimed_keys().filter_map(mod_input::to_keycode));
            let (mx, my) = mouse_position();
            if mod_spot(hud.as_ref(), &view, &cam, view3d, vw, vh, mx, my).over_map {
                let mask = (1..3u8).filter(|b| game.mod_input_claims.button(*b).is_some()).fold(0, |m, b| m | 1 << b);
                MOD_MOUSE_CLAIMS.with(|c| c.set(mask));
            }
        }
        // The controller's buttons, as clicks, keys and hotkeys (controller.rs).
        let pad = if live_menu { Default::default() } else { controller::play(|| controller_field::Field { game: &game, hud: hud.as_ref(), coop: coop_runtime.as_ref(), cam: view3d.then_some(&cam), flat: &view, size: vec2(vw, vh), selected, placing, placing_insta,
            aiming: ability_pick.is_some() || picking.is_some() || pet_pick.is_some() || merge_pick.is_some() || item_pick.is_some() || power_pick.is_some(), popup: selected_removeable.is_some() || selected_gizmo.is_some() }) };
        if pad.pause { open_menu = Some(menus::Menu::Pause); }
        if let (Some(why), Some(h)) = (pad.refused, hud.as_mut()) { h.refuse(why); }
        if let (Some(i), Some(h)) = (pad.mark, hud.as_mut()) { h.mark_tile(i); }
        if let Some(d) = pad.tower.and_then(|id| game.tower_defs.iter().position(|(n, _)| *n == id)) {
            (placing, selected) = (Some(d), None);
            // (Taken without a press: the next release off the map drops it.)
            hand.prime();
            hand.scrolled();
            if let Some(h) = hud.as_mut() { h.show_tile(game.shop.iter().position(|s| s.id == game.tower_defs[d].0)); }
        }
        if game.sandbox {
            let mut acts = Vec::new();
            for (a, _, _) in keybinds::SANDBOX.iter() {
                if let (true, Some(h)) = (binds.pressed(a), hud.as_ref()) {
                    acts.push(h.sandbox.spawn(&a["send:".len()..]));
                }
            }
            for (a, s) in [
                ("clear_bloons", sandbox::SandboxAction::ClearBloons),
                ("clear_towers", sandbox::SandboxAction::ClearTowers),
                ("reset_damage", sandbox::SandboxAction::ResetDamage),
                ("reset_cooldowns", sandbox::SandboxAction::ResetCooldowns),
            ] {
                if binds.pressed(a) {
                    acts.push(s);
                }
            }
            for (key,kind) in [("set_cash",sandbox::Resource::Cash),("set_health",sandbox::Resource::Lives)]{
                if binds.pressed(key){if let Some(h)=hud.as_mut(){h.sandbox.edit_resource(kind,&game);}}
            }
            for a in acts {
                if matches!(a, sandbox::SandboxAction::ClearTowers) {
                    selected = None;
                }
                a.apply(&mut game);
            }
        }
        // Play / fast forward: the Go button (start the round, or toggle fast forward).
        if binds.pressed("play") {
            if coop_runtime.is_some(){front.coop_input(if game.round_active{rrbtd6_coop::Action::Speed{value:if speed==1{3}else{1}}}else{rrbtd6_coop::Action::StartRound});}
            else if game.round_active || game.sandbox {
                speed = if speed == 1 { 3 } else { 1 };
            } else {
                game.start_round();
            }
        }
        // SECTION: keys: tower panel, abilities, hero, next map (developer keys)
        // The tower panel's keys: they press its buttons.
        if selected.is_some() && let Some(h) = hud.as_mut() {
            use crate::hud::TowerKey;
            for (bind, key) in [("special", TowerKey::Special), ("special2", TowerKey::Special2),
                ("merge_beast", TowerKey::MergeBeast), ("centered_path", TowerKey::CenteredPath)] {
                if binds.pressed(bind) { h.tower_key = Some(key); }
            }
        }
        if let Some(h) = hud.as_mut() {
            // (TowerSelectionMenu.OnUpdate @0x180eda280: a panel with a shop or spellbook only.)
            h.inventory_key = (0..16).find(|k| selected.is_some() && binds.pressed(&format!("inventory{}", k + 1)));
        }
        // Dev keys (not BTD6's), only with RRBTD6_DEV_KEYS: F1 2D/3D view, F2 placement map,
        // F3 next map, F4 next hero, F5 next difficulty, F6 music on / off.
        if dev_keys() && is_key_pressed(KeyCode::F2) {
            show_placement = !show_placement;
        }
        // Tower hotkeys (InGame.CheckShortcutKeys @0x180dcad80): a press primes the tower, the one in
        // hand too; a held key takes it again once the hand is empty. One that can't be bought does
        // nothing.
        let pending_cash = coop_runtime.as_ref().map_or(0.0, |r| r.pending_cash());
        for (id, _) in keybinds::TOWER_DEFAULTS.iter() {
            let action = format!("tower:{id}");
            if placing::hotkey_takes(binds.pressed(&action), !live_menu && binds.held(&action), placing.is_none()) {
                if let Some(d) = game.tower_defs.iter().position(|(n, _)| n == id).filter(|&d| placing::buyable(&game, d, pending_cash)) {
                    (placing, placing_insta) = (Some(d), None);
                    selected = None;
                    hand.prime();
                }
            }
        }
        if ability_pick.is_none() { ability_tower = None; }
        // Activated abilities 1-12 in the ability bar's order.
        let groups = game.ability_menu();
        for (k, g) in groups.iter().enumerate().take(12) {
            if binds.pressed(&format!("ability{}", k + 1)) && g.ready > 0 {
                if let Some(runtime)=&coop_runtime{if let Some(action)=runtime.replica.ability(&game,front.coop_slot(),&g.name){
                    if game.ability_targets_tower(&g.name)||game.ability_targets_point(&g.name){ability_pick=Some(g.name.clone());}else{front.coop_input(action);}
                }}
                else if game.ability_targets_tower(&g.name) || game.ability_targets_point(&g.name) {
                    ability_pick = Some(g.name.clone());
                } else if game.player_ability(&g.name) {
                    // The player's activations, for the end screens' Abilities Used.
                    game.stats.abilities += 1;
                }
            }
        }
        // A Power's key presses its button, the menu open or not: it goes in the hand in place of what was there.
        if !live_menu && let Some(h) = hud.as_ref() {
            let row = keybinds::GAMEPLAY.iter().chain(keybinds::MONKEYS_ADVANCED.iter()).find(|r| r.0.starts_with("power:") && binds.pressed(r.0));
            if let Some(id) = row.map(|r| r.0.trim_start_matches("power:")) {
                powers_menu::PowersMenu::tick();
                if h.powers.takes(&game, id) {
                    (placing, placing_insta) = (None, None);
                    power_pick = Some(id.to_owned());
                }
                if autotest.is_some() { eprintln!("autotest power key {id}: in hand {power_pick:?}, round {}", if game.round_active { "running" } else { "not running" }); }
            }
        }
        // Selected Tower Ability 1-3: the selected tower's own, in its order.
        if let Some(t) = selected {
            for k in 0..3 {
                if !binds.pressed(&format!("selected_ability{}", k + 1)) { continue; }
                let Some(name) = game.tower_ability_name(t, k) else { continue };
                let targets = game.ability_targets_tower(&name) || game.ability_targets_point(&name);
                if let Some(runtime)=&coop_runtime{
                    if let Some(action)=runtime.replica.tower_ability(&game,front.coop_slot(),t,&name){
                        if targets{(ability_pick,ability_tower)=(Some(name),Some(game.towers[t].id));}else{front.coop_input(action);}
                    }
                } else if targets {
                    if game.tower_ability_menu(t).iter().any(|g| g.name == name && g.ready > 0) { (ability_pick, ability_tower) = (Some(name), Some(game.towers[t].id)); }
                } else if game.own_ability(t, &name) {
                    game.stats.abilities += 1;
                }
            }
        }
        // Hero: pick up the hero in the shop's hero slot (only blocked once this player placed theirs).
        let hero_placed = coop_runtime.as_ref().is_some_and(|r| r.pending_hero())
            || game.towers.iter().any(|t| game.hero_def(t.def).is_some() && game.is_mine(t.id));
        // HandleHeroShorcutKey @0x180dd4270: with the hero out, the press drops the hand and selects the
        // hero (the next one, from a hero already selected).
        if binds.pressed("hero") && hero_placed {
            (placing, picking, ability_pick, merge_pick) = (None, None, None, None);
            let mine: Vec<usize> = (0..game.towers.len()).filter(|&t| game.towers[t].sub.is_none() && game.hero_def(game.towers[t].def).is_some() && game.is_mine(game.towers[t].id)).collect();
            if let Some(t) = placing::hero_to_select(&mine, selected) {
                selected = Some(t);
                game.select_voice(t);
                ui_sound::play("TowerSelectionMenu.returnSound", 1.0, "TowerSelectionMenu.SelectTower");
            }
        } else if !hero_placed && placing::hotkey_takes(binds.pressed("hero"), !live_menu && binds.held("hero"), placing.is_none()) {
            let slot = game.shop.iter().find(|s| s.hero).map(|s| s.id.clone());
            if let Some(d) = (0..game.tower_defs.len()).find(|&d| Some(&game.tower_defs[d].0) == slot.as_ref() && placing::buyable(&game, d, pending_cash)) {
                (placing, placing_insta) = (Some(d), None);
                hand.prime();
            }
        }
        // D: next difficulty (Shift+D: previous), only before anything is done. Saved to settings.json.
        if dev_keys()&&coop_runtime.is_none()&&is_key_pressed(KeyCode::F5) && game.untouched() {
            let order = ["Easy", "Medium", "Hard", "Impoppable", "CHIMPS"];
            let cur = order.iter().position(|m| *m == game.mode_name).unwrap_or(1);
            let back = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let next = order[(cur + if back { order.len() - 1 } else { 1 }) % order.len()];
            save_setting(&root, "mode", serde_json::json!(next));
            game = Game::new(game_data(&root, &game_text(&root), hero.as_deref(), &map_key,coop_config.is_none()));
            particles.new_match();
            if coop_config.is_none() { set_hero_skin(&mut game, &root, hero.as_deref()); }
            refresh_mod_models!(front);
            modding::apply_new_sandbox(&root,&mut game,coop_config.is_none());
            game.apply_fast_track(coop_config.is_none()&&adv.fast_track_enabled,1);game.apply_double_cash(coop_config.is_none()&&adv.double_cash_enabled,[false;4]);
            eprintln!("difficulty: {next}");
        }
        // N: next map (Shift+N: previous), only before anything is placed. Saved to settings.json.
        if dev_keys()&&coop_runtime.is_none()&&is_key_pressed(KeyCode::F3) && maps.len() > 1 && game.untouched() {
            let cur = maps.iter().position(|k| *k == map_key).unwrap_or(0);
            let back = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            pending_map = Some(maps[(cur + if back { maps.len() - 1 } else { 1 }) % maps.len()].clone());
        }
        // H: next hero (Shift+H: previous), like choosing one before a game; only before
        // anything is placed. Saved to settings.json.
        if dev_keys()&&coop_runtime.is_none()&&is_key_pressed(KeyCode::F4) && game.untouched() {
            let ids: Vec<String> = game.heroes.iter().map(|h| h.id.clone()).collect();
            if !ids.is_empty() {
                let cur = game.shop.iter().find(|s| s.hero).and_then(|s| ids.iter().position(|h| *h == s.id)).unwrap_or(0);
                let back = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                let next = (cur + if back { ids.len() - 1 } else { 1 }) % ids.len();
                hero = Some(ids[next].clone());
                save_setting(&root, "hero", serde_json::json!(ids[next]));
                game = Game::new(game_data(&root, &game_text(&root), hero.as_deref(), &map_key,coop_config.is_none()));
            particles.new_match();
                if coop_config.is_none() { set_hero_skin(&mut game, &root, hero.as_deref()); }
            refresh_mod_models!(front);
                modding::apply_new_sandbox(&root,&mut game,coop_config.is_none());
                game.apply_fast_track(coop_config.is_none()&&adv.fast_track_enabled,1);game.apply_double_cash(coop_config.is_none()&&adv.double_cash_enabled,[false;4]);
                hud = load_work::complete_asset(Hud::load(&root, &game));
                if let Some(h) = hud.as_mut() { h.apply_advanced(&adv); h.menus.volumes = [front.sliders[0], front.sliders[1], front.sliders[2]]; }
                placing = None;
                selected = None;
            }
        }
        // SECTION: Escape and pause, late placement in co-op, pointer over the map
        let modal_ui = live_menu || mod_modal || hud.as_ref().is_some_and(|h| h.sandbox.typing() || h.named.editing() || h.temple_blocks() || h.mode_popup.is_open()
            || h.coop_rejoining.is_open() || h.coop_lost.is_open());
        let active_pick = placing.is_some() || ability_pick.is_some() || picking.is_some()
            || pet_pick.is_some() || merge_pick.is_some() || item_pick.is_some()
            || power_pick.is_some() || game.mod_runtime.pick_for(game.mod_view_slot()).is_some();
        if !modal_ui && is_key_pressed(KeyCode::Escape) && !active_pick {
            // (MenuManager.ProcessEscape 58.2 @0x1818152a0: with something chosen and no mode on (InputManager.InAnyMode
            // @0x180dbaf50: an open shop or spellbook is none) one CancelSelection @0x180db4850, so Geraldo's shop goes with his panel.)
            if selected.is_some() || selected_removeable.is_some() || selected_gizmo.is_some() {
                selected = None;
                selected_removeable = None;
                selected_gizmo = None;
            } else if hud.as_ref().is_some_and(|h| h.powers.open) {
                if let Some(h) = hud.as_mut() { h.toggle_powers(); }
            } else {
                open_menu = Some(menus::Menu::Pause);
            }
        } else if !modal_ui && menu.is_none() && binds.pressed("quick_restart") {
            // InGame.QuickRestart @0x180dd9d90: the Restart question over the game, without the pause
            // screen. (Not in co-op: a match restarts only after a defeat, coop_game.rs.)
            if coop_runtime.is_none() && let Some(h) = hud.as_mut() {
                h.menus.ask_quick_restart();
                open_menu = Some(menus::Menu::Pause);
            }
        } else if !modal_ui && menu.is_none() && binds.pressed("pause") {
            // The Pause hotkey (HotkeysData.Default: BackQuote); Escape stays the back key above.
            open_menu = Some(menus::Menu::Pause);
        }
        if is_key_pressed(KeyCode::Escape) || wide.right_click() {
            placing = None;
        }
        let preview=late_tower.filter(|(_,frame)|late_preview&&frames>=frame.saturating_sub(8)&&frames<*frame);
        if let Some((def,_))=preview{placing=Some(def);placing_insta=None;}
        let (mx, my) = mouse_position();
        let mouse_world = if preview.is_some(){[0.0,0.0]}else if view3d {
            render3d::pick_ground(&cam, vec2(mx, my), vw, vh).unwrap_or([1e9, 1e9])
        } else {
            game.pops.clear();
            game.bursts.clear();
            game.tracers.clear();
            view.to_world(vec2(mx, my))
        };
        // (Past the co-op bound, |v| <= 4096 in `Action::valid`, is off the map: a mod camera
        // looking just below the horizon picks ground thousands of units away, and sending that
        // ended co-op matches with "Invalid match input".)
        let mouse_world = if mouse_world.iter().all(|v| v.is_finite() && v.abs() <= 4096.0) { mouse_world } else { [1e9, 1e9] };
        let mouse_world = pointer_play.as_ref().and_then(|p| p.ground()).unwrap_or(mouse_world);
        let in_map = preview.is_some()||(render3d::map_frame(vw,vh).contains(vec2(mx,my)) && !live_menu && !Hud::layout().shop.contains(vec2(mx,my)) && Hud::layout().map.contains(vec2(mx,my)) && !hud.as_ref().is_some_and(|h| h.blocks(vec2(mx, my)))
            // (A mod camera's sky, or past the world's edge, is off the map.)
            && mouse_world[0] < 1e8);
        // InGame.IsCursorInWorld: inside the map rectangle, whatever is drawn on it. A controller keeps
        // its own path (panels are off the map for it, and leaving it doesn't cancel).
        let pad_drives = controller::driving();
        let in_world = if pad_drives { in_map } else { preview.is_some() || render3d::map_frame(vw,vh).contains(vec2(mx,my)) && Hud::layout().map.contains(vec2(mx,my)) && !Hud::layout().shop.contains(vec2(mx,my)) && !live_menu && !modal_ui };
        hand.sample(placing, placing::Input { held: is_mouse_button_down(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Left), in_world,
            at: (mouse_world[0] < 1e8).then_some(mouse_world), on_button: hud.as_ref().is_some_and(|h| h.over_placement_button(vec2(mx, my))) });
        if let Some(p) = pointer_play.as_mut() { p.saw(mouse_world, in_world); }
        // (InputManager.cursorActive: the cursor's over the map; FollowTouchSetting reads it.)
        // (A replayed recording's pictures: the recorder keeps the mouse out of the game, so this window's stays out too. It steered the
        // Heli and the Dartlings.)
        let replayed = autotest.is_some() && std::env::var_os("RRBTD6_PLAY_REC").is_some();
        game.cursor = None;
        if in_map && mouse_world[0] < 1e8 && !replayed {
            if coop_runtime.is_some(){
                let now = get_time();
                let moved = coop_last_pointer.is_none_or(|p| (p[0] - mouse_world[0]).hypot(p[1] - mouse_world[1]) > 0.25);
                if moved && now - coop_mouse_at >= 0.1 {
                    front.coop_input(rrbtd6_coop::Action::Pointer { at: mouse_world });
                    coop_last_pointer = Some(mouse_world);
                    coop_mouse_at = now;
                }
                if placing.is_none()
                    && game.projectiles.iter().any(|p| p.spec.cash.is_some())
                    && (moved || now - coop_collect_at >= 0.25)
                {
                    front.coop_input(rrbtd6_coop::Action::Collect { at: mouse_world });
                    coop_collect_at = now;
                }
            }else{game.pointer = Some(mouse_world);game.cursor = Some(mouse_world);}
        }
        picking = picking.filter(|&t| t < game.towers.len() && placing.is_none());
        // SECTION: click with something picked: Geraldo's items, powers, removables
        if picking.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click()) {
            picking = None;
        }
        if ability_pick.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click() || placing.is_some()) {
            ability_pick = None;
        }
        pet_pick = pet_pick.filter(|&(id, slot)| placing.is_none() && game.towers.iter().position(|t| t.id == id).is_some_and(|t| if slot == JUMP { game.rosalia_menu(t).is_some() } else { game.pet_move_state(t, slot).is_some() }));
        if pet_pick.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click()) {
            pet_pick = None;
        }
        merge_pick = merge_pick.filter(|(id, _, _)| placing.is_none() && game.towers.iter().any(|t| t.id == *id));
        if merge_pick.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click()) {
            merge_pick = None;
        }
        if item_pick.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click() || placing.is_some()) {
            item_pick = None;
        }
        if power_pick.is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click() || placing.is_some()) {
            power_pick = None;
        }
        if game.mod_runtime.pick_for(game.mod_view_slot()).is_some() && (is_key_pressed(KeyCode::Escape) || wide.right_click() || placing.is_some()) {
            game.mod_cancel_pick(game.mod_view_slot());
        }
        // (The Cancel and Confirm buttons' click, asked once a frame.)
        let place_click = hud.as_mut().and_then(|h| h.placement_click());
        // PrimeCustomInput @0x180dbbea0 drops every other mode first (CancelAllPlacementActions), so the newest one stays.
        macro_rules! aim_modes { () => {{
            use aiming::Mode;
            let id = |t: usize| game.towers.get(t).map(|t| t.id);
            [picking.and_then(id).map(Mode::Point), ability_pick.clone().map(Mode::Ability), merge_pick.as_ref().map(|m| Mode::Merge(m.0, m.1)),
                pet_pick.map(|(id, slot)| Mode::Pet(id, slot)), item_pick.map(Mode::Item), power_pick.clone().map(Mode::Power),
                game.mod_runtime.pick_for(game.mod_view_slot()).map(|_| Mode::Mod)].into_iter().flatten().collect::<Vec<_>>()
        }}; }
        macro_rules! aim_drop { ($gone:expr) => { match $gone {
            aiming::Mode::Point(_) => picking = None,
            aiming::Mode::Ability(_) => (ability_pick, redeploy_pick) = (None, None),
            aiming::Mode::Merge(..) => merge_pick = None,
            aiming::Mode::Pet(..) => pet_pick = None,
            aiming::Mode::Item(_) => item_pick = None,
            aiming::Mode::Power(_) => power_pick = None,
            aiming::Mode::Mod => game.mod_cancel_pick(game.mod_view_slot()),
        } }; }
        let modes = aim_modes!();
        if modes.len() > 1 && let Some(old) = aim.mode().filter(|m| modes.contains(m)).cloned() {
            aim_drop!(old);
        }
        // (BloodSacrificeInput.Update: its tower gone, the mode ends.)
        if ability_pick.as_deref().is_some_and(|n| game.any_ability(n).is_none()) { ability_pick = None; }
        // (The picked tower gone meanwhile: one is picked anew.)
        redeploy_pick = redeploy_pick.filter(|&id| ability_pick.is_some() && game.towers.iter().any(|t| t.id == id));
        // CancelClicked @0x180db47f0: any mode.
        if matches!(place_click, Some(hud::PlaceClick::Cancel)) {
            for m in aim_modes!() { aim_drop!(m); }
        }
        let (pressed, released, held) = hand.button();
        let selected_tower = selected.and_then(|t| game.towers.get(t)).map(|t| t.id);
        let (step, select) = aim.frame(aim_modes!().pop(), selected_tower, aiming::Input { pressed, released, held, on_map: in_map, in_world, pad: pad_drives });
        if let Some(to) = select { selected = to.and_then(|id| game.towers.iter().position(|t| t.id == id)); }
        // (InputManager.InAnyMode, before this frame's click ends a mode: that click selects nothing when it is let go.)
        let in_mode = placing.is_some() || picking.is_some() || ability_pick.is_some() || merge_pick.is_some() || pet_pick.is_some()
            || item_pick.is_some() || power_pick.is_some() || game.mod_runtime.pick_for(game.mod_view_slot()).is_some();
        if step.leave {
            for m in aim_modes!() { aim_drop!(m); }
        }
        if let Some(req) = game.mod_runtime.pick_for(game.mod_view_slot()).cloned().filter(|_| step.click) {
            if coop_runtime.is_some() {
                front.coop_input(rrbtd6_coop::Action::ModPick { owner: req.owner.clone(), tag: req.tag.clone(), at: mouse_world });
                game.mod_cancel_pick(game.mod_view_slot());
            } else {
                game.mod_map_pick(&req.owner, &req.tag, mouse_world);
            }
        } else if let Some(id) = power_pick.clone().filter(|_| step.click) {
            // PowersMenu.PowerUseSuccess (@0x180ae14c0): Btd6Player.ConsumePower(id, 1). HYPOTHESIS
            // P-SANDBOXNOCONSUME: sandbox's menu has dontUsePlayerInventory, so nothing is used up.
            let behaviors = hud.as_ref().and_then(|h| h.powers.behaviors(&id)).cloned();
            if coop_runtime.is_some() {
                // Sent; co-op Powers are the room's, infinite (nothing is taken from the profile).
                // (As alone, one that can't be used there stays in the hand.)
                if behaviors.is_some_and(|b| game.power_ok(&id, &b, mouse_world)) {
                    front.coop_input(rrbtd6_coop::Action::Power { id: id.clone(), at: mouse_world });
                    power_pick = None;
                }
            } else if behaviors.is_some_and(|b| game.queue_power(&id, &b, mouse_world)) {
                if !game.sandbox {
                    let _ = local_profile::update(&root, |p| {
                        if let Some(n) = p.powers.get_mut(&id) {
                            *n = n.saturating_sub(1);
                        }
                    });
                }
                power_pick = None;
            }
        } else if let Some(i) = item_pick.filter(|_| step.click) {
            // A spot it can't be used keeps it in hand (co-op too: the other copies would refuse it, and it was gone from the hand).
            if coop_runtime.is_some() {
                if game.item_spot_ok(i, mouse_world) {
                    front.coop_input(rrbtd6_coop::Action::Item { index: i as u16, at: Some(mouse_world) });
                    item_pick = None;
                }
            } else if game.use_item(i, mouse_world) {
                item_pick = None;
            }
        } else if let Some((name, min)) = ability_pick.clone().and_then(|n| game.ability_line_min(&n).map(|m| (n, m))).filter(|_| step.click) {
            // ParagonCarpetBombSelectMultiPoint.OnValidPositionCursorUp (VERIFIED-DECOMP 58.2 @0x180e056b0): the
            // first press sets the start, the next one minPathDistance or more away uses it.
            match ability_from {
                None => ability_from = Some(mouse_world),
                Some(from) if game::paragon_abilities::line_long_enough(from, mouse_world, min) => {
                    if let Some(runtime) = &coop_runtime {
                        if let Some(rrbtd6_coop::Action::Ability { tower, index, .. }) = runtime.replica.ability(&game, front.coop_slot(), &name) {
                            front.coop_input(rrbtd6_coop::Action::AbilityLine { tower, index, from, to: mouse_world });
                        }
                    } else if game.player_ability_line(&name, from, mouse_world) {
                        game.stats.abilities += 1;
                    }
                    ability_pick = None;
                }
                _ => {}
            }
        // SECTION: click with an ability or merge picked (OverclockInput, DeployInput)
        } else if let Some(name) = ability_pick.clone().filter(|n| if redeploy_pick.is_none() && game.ability_picks_on_press(n) { step.press } else { step.click }) {
            // OverclockInput.CursorUp (VERIFIED-DECOMP @0x180aad200): a tower in the valid list
            // gets it and the mode ends; another tower only sets the helper message to
            // InvalidTarget and empty ground does nothing: the mode stays.
            let mut keep = false;
            let from = ability_tower.and_then(|id| game.towers.iter().position(|x| x.id == id));
            if let Some(runtime)=&coop_runtime{
                let slot=front.coop_slot();
                if let Some(mut action)=from.map_or_else(||runtime.replica.ability(&game,slot,&name),|t|runtime.replica.tower_ability(&game,slot,t,&name)){
                    if let rrbtd6_coop::Action::Ability{at,target,..}=&mut action{
                        if game.ability_is_redeploy(&name){
                            match redeploy_pick.and_then(|id|game.towers.iter().position(|t|t.id==id)){
                                None=>{keep=true;match game.tower_at(mouse_world){Some(t) if game.ability_target_valid(&name,t)=>redeploy_pick=Some(game.towers[t].id),Some(t)=>ability_invalid=Some(game.ability_refused(&name,t)),None=>{}}}
                                Some(t)=>{if game.redeploy_drop_ok(t,mouse_world){*at=Some(mouse_world);*target=Some(game.towers[t].id);}else{keep=true;}}
                            }
                        }
                        else if game.ability_targets_point(&name){if game.ability_place_ok(&name,mouse_world)&&game.ability_spot_ok(from,&name,mouse_world){*at=Some(mouse_world);}else{keep=true;}}
                        else{*target=game.tower_at(mouse_world).filter(|&t|game.ability_target_valid(&name,t)).map(|t|game.towers[t].id);keep=target.is_none();ability_invalid=game.tower_at(mouse_world).filter(|_|keep).map(|t|game.ability_refused(&name,t));}
                        if at.is_some()||target.is_some(){front.coop_input(action);}
                    }
                }
            }else if game.ability_is_redeploy(&name) {
                // RedeployInput (VERIFIED-DECOMP): CursorDown @0x180e0b1c0 takes a listed tower within
                // 20; then placement mode: a refused spot keeps the mode (TryPlace), a valid one sends both.
                match redeploy_pick.and_then(|id| game.towers.iter().position(|t| t.id == id)) {
                    None => match game.tower_at(mouse_world) {
                        Some(t) if game.ability_target_valid(&name, t) => (keep, redeploy_pick) = (true, Some(game.towers[t].id)),
                        Some(t) => (keep, ability_invalid) = (true, Some(game.ability_refused(&name, t))),
                        None => keep = true,
                    },
                    Some(t) => {
                        if game.redeploy_from(from, &name, t, mouse_world) {
                            game.stats.abilities += 1;
                        } else {
                            keep = true;
                        }
                    }
                }
            }else if game.ability_targets_point(&name) && !game.ability_place_ok(&name, mouse_world) {
                // (Placement mode: a refused spot keeps it.)
                keep = true;
            }else if game.ability_targets_point(&name) {
                if match from { Some(o) => game.own_ability_at(o, &name, mouse_world), None => game.player_ability_at(&name, mouse_world) } {
                    game.stats.abilities += 1;
                } else {
                    // (Out of Darkshift's reach, or no place to stand: TryPlace keeps the mode.)
                    keep = true;
                }
            } else {
                match game.tower_at(mouse_world) {
                    Some(t) if game.ability_target_valid(&name, t) => {
                        if match from { Some(o) => game.own_ability_on(o, &name, t), None => game.player_ability_on(&name, t) } {
                            game.stats.abilities += 1;
                        }
                    }
                    Some(t) => (keep, ability_invalid) = (true, Some(game.ability_refused(&name, t))),
                    None => keep = true,
                }
            }
            if !keep {
                ability_pick = None;
                redeploy_pick = None;
            }
        } else if let Some((id, slot, list)) = merge_pick.clone().filter(|_| step.click) {
            // BeastHandlerMergeInput.CursorUp (VERIFIED-DECOMP @0x180a3e520): of the towers within
            // 20 of the click (DistanceSquared <= 400), the nearest in the list (a later one at an
            // equal distance wins) gets the merge (TowerToSimulation.ApplyCustomInputData ->
            // BeastHandlerLeash.ApplyCustomInputData's Contribute) and the mode ends; with only
            // unlisted towers there, SetHelperMessage(CannotMergeToTower, -1); the mode stays.
            let mut best: Option<(usize, f32)> = None;
            let mut other = false;
            for (i, t) in game.towers.iter().enumerate() {
                let d = (t.pos[0] - mouse_world[0]).powi(2) + (t.pos[1] - mouse_world[1]).powi(2);
                if d > 400.0 {
                    continue;
                }
                if !list.contains(&t.id) {
                    other = true;
                } else if best.is_none_or(|(_, b)| !(b < d)) {
                    best = Some((i, d));
                }
            }
            match (best, game.towers.iter().position(|t| t.id == id)) {
                (Some((dst, _)), Some(src)) if slot == usize::MAX => {
                    if coop_runtime.is_some() {
                        front.coop_input(rrbtd6_coop::Action::Tower{tower: id, change: rrbtd6_coop::TowerChange::RegrowLink{farm: game.towers[dst].id}});
                    } else {
                        game.regrow_link(src, dst);
                    }
                    merge_pick = None;
                }
                (Some((dst, _)), Some(src)) => {
                    if coop_runtime.is_some() {
                        front.coop_input(rrbtd6_coop::Action::Tower{tower: id, change: rrbtd6_coop::TowerChange::Merge{slot: slot as u8, into: game.towers[dst].id}});
                    } else {
                        game.merge_beast(src, slot, dst);
                    }
                    merge_pick = None;
                }
                _ if slot == usize::MAX => ability_invalid = other.then_some("InvalidTarget"),
                _ => merge_invalid = other,
            }
        } else if let Some((id, slot)) = pet_pick.filter(|_| step.click) {
            // DeployInput (VERIFIED-DECOMP IsPositionValid @0x180a59dd0): a valid point applies the
            // custom input (BeastHandlerLeash.ApplyCustomInputData) and the mode ends; an invalid
            // one keeps it.
            if let Some(t) = game.towers.iter().position(|t| t.id == id) {
                if slot == JUMP {
                    // (Rosalia's Jump, the same input.)
                    if game.rosalia_jump_ok(t, mouse_world) {
                        if coop_runtime.is_some() {
                            front.coop_input(rrbtd6_coop::Action::Tower{tower: id, change: rrbtd6_coop::TowerChange::Jump{at: mouse_world}});
                        } else {
                            game.rosalia_jump(t, mouse_world);
                        }
                        pet_pick = None;
                    }
                } else if coop_runtime.is_some() {
                    // (The point is checked here as DeployInput does; the replica applies it.)
                    if game.pet_move_state(t, slot).is_some() && game.pet_move_ok(t, slot, mouse_world) {
                        front.coop_input(rrbtd6_coop::Action::Tower{tower: id, change: rrbtd6_coop::TowerChange::MovePet{slot: slot as u8, at: mouse_world}});
                        pet_pick = None;
                    }
                } else if game.move_pet(t, slot, mouse_world) {
                    pet_pick = None;
                }
            }
        } else if let Some(t) = picking.filter(|_| step.click) {
            // (A point outside a range-locked attack's range isn't taken: the picker stays open.)
            if game.towers[t].target == game::TargetMode::Patrol && game.patrol_model(t).is_some() {
                // P-PATROL: SelectMultiPointInput takes two points, each checked by IsPositionValid
                // (OnInvalidPositionCursorUp keeps the input open), then ApplyTargetTypeData.
                if game.patrol_point_allowed(t, mouse_world) {
                    let first = if coop_runtime.is_some() { patrol_from } else { game.towers[t].patrol_stage };
                    if coop_runtime.is_none() {
                        game.patrol_click(t, mouse_world);
                    } else if let Some(from) = first {
                        front.coop_input(rrbtd6_coop::Action::Tower { tower: game.towers[t].id, change: rrbtd6_coop::TowerChange::Patrol { from, to: mouse_world } });
                    } else {
                        patrol_from = Some(mouse_world);
                    }
                    if first.is_some() {
                        picking = None;
                    }
                } else {
                    ability_invalid = Some("InvalidTarget");
                }
            } else if !game.is_necro(t) && !game.point_allowed(t, mouse_world) {
                // SelectPointInput.OnInvalidPositionCursorUp @0x180e10330: the InvalidTarget message, and the mode stays.
                ability_invalid = Some("InvalidTarget");
            } else {
                if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Point{tower:game.towers[t].id,at:mouse_world});}else if game.is_necro(t){game.necro_select(t, mouse_world);}else{game.set_point(t, mouse_world);}
                picking = None;
            }
        // SECTION: placing a tower (InputManager.Update): cursor, nudge, TryPlace
        } else if let Some(def) = placing {
            // InputManager.Update, in placing.rs. Lock & Drop is Game.DropAndLock, Disable Nudge Mode Game.DisableNudgeMode.
            let lock = hud.as_ref().is_some_and(|h| !h.menus.drag_and_drop);
            let snapping = adv.tower_snapping && snapping_on();
            let button = place_click.map(|c| matches!(c, hud::PlaceClick::Confirm));
            let done = placing::frame(&mut hand, placing::Frame { pad: pad_drives, lock, snapping, far: TOWER_SNAPPING_DISTANCE,
                no_nudge: hud.as_ref().is_some_and(|h| h.menus.no_nudge),
                cancel_on_leave: preview.is_none(), taken: hud.as_ref().is_some_and(|h| h.mod_ui.blocks(vec2(mx, my))), button }, &mut |ask| {
                let (at, spot) = match ask {
                    placing::Ask::Free(at) => return spot_free(&game, coop_runtime.as_ref(), def, placing_insta, at),
                    placing::Ask::Snapped => { audio::queue_ui_sound("UISnap", 1.0, 0.0); return false; }
                    placing::Ask::Place(at, spot) => (at, spot),
                };
                if let Some(runtime) = coop_runtime.as_mut() {
                    // Never drop the tower or send Action::Place when local checks already reject it.
                    if runtime.place_ok(&game, def, at, placing_insta) && at.iter().all(|v| v.abs() <= 4096.0) {
                        let before = front.coop_sequence();
                        let kind = game.tower_defs[def].0.clone();
                        front.coop_input(match placing_insta {
                            Some(tiers) => rrbtd6_coop::Action::Insta { kind, tiers, at },
                            None => rrbtd6_coop::Action::Place { kind, at },
                        });
                        if front.coop_sequence() > before {
                            runtime.queue_place(&game, front.coop_sequence(), def, at, placing_insta);
                        }
                        return true;
                    }
                    if let Some(h) = hud.as_mut() {
                        let cost = game.place_cost_after(def, at, runtime.pending_free(&game.tower_defs[def].0));
                        let (key, fallback) = if placing_insta.is_none() && (game.cash - runtime.pending_cash()) < cost {
                            ("NotEnoughCash", "Not enough cash")
                        } else {
                            ("InvalidLocation", "Can't place tower there")
                        };
                        let msg = h.menus.loc.get(key).cloned().unwrap_or_else(|| fallback.to_owned());
                        h.helper.set(&msg, 1.5);
                    }
                    // (A free spot: it was the cash.)
                    spot
                } else if match placing_insta { Some(tiers) => game.place_insta(def, tiers, at), None => game.place(def, at) } {
                    let t = game.towers.len() - 1;
                    if placing::selects_placed() { selected = Some(t); }
                    voiced.0 = Some(game.towers[t].id);
                    true
                } else {
                    // A free spot without the cash empties the hand (CreateTowerAt gives nothing back).
                    spot && placing_insta.is_none() && !game.can_place_now(def, at, 0.0, 0, false)
                }
            });
            if done.entered { selected = None; }
            if done.empty { placing = None; }
        }
        // (ExitCustomMode @0x180db9a90: the tower is selected again.)
        let selected_tower = selected.and_then(|t| game.towers.get(t)).map(|t| t.id);
        if let Some(to) = aim.after(aim_modes!().pop(), selected_tower) { selected = to.and_then(|id| game.towers.iter().position(|t| t.id == id)); }
        // SECTION: selecting a tower, a removable or a map machine (CursorDown / CursorUp: on the release)
        let was = selected.map(game::Pick::Tower).or(selected_removeable.map(game::Pick::Removeable)).or(selected_gizmo.map(game::Pick::Gizmo));
        let did = selecting.frame(selecting::Input { pressed, released, held, on_scene: in_map, in_mode, dt: get_frame_time() }, was,
            || game.select_at(mouse_world), |t| game.picked_owner(t));
        let (mut real_tap, mut prop_tap) = (false, None::<Vec<i64>>);
        // A replayed recording's own taps, for our pictures of it (rec_taps.rs).
        while let Some(tap) = rec_taps.next(game.sim_elapsed as u64) {
            match tap {
                rec_taps::Tap::Select(p) => {
                    let pick = game.select_at(p);
                    if let Some(game::Pick::Tower(t)) = pick { selected = Some(t); }
                    selected_removeable = if let Some(game::Pick::Removeable(i)) = pick { Some(i) } else { None }.filter(|&i| !game.removeable_disabled(i));
                    selected_gizmo = if let Some(game::Pick::Gizmo(i)) = pick { Some(i) } else { None }.filter(|&i| !game.gizmo_disabled(i, statue_lit));
                    removeable_tap = p;
                }
                rec_taps::Tap::Panel(press) => if let Some(h) = hud.as_mut() { h.removable_panel.forced = Some(press); },
                rec_taps::Tap::Props(ids) => prop_tap.get_or_insert_with(Vec::new).extend(ids),
            }
        }
        if let selecting::Did::SceneHit(change) = did {
            // With the sandbox's bloon menu open, a click on the map only closes it: towers can't be
            // selected from that screen.
            let menu_open = game.sandbox && hud.as_ref().is_some_and(|h| h.sandbox.owns_map_press(get_time()));
            if game.sandbox {
                if let Some(h) = hud.as_mut() { h.sandbox.scene_hit(); }
            }
            // BasePowersMenu.OnSceneHit (58.2 @0x180e48b60): it closes the Powers menu too, whatever it picks.
            if let Some(h) = hud.as_mut().filter(|h| h.powers.open && !h.powers.using_tray) {
                h.toggle_powers();
            }
            if menu_open {
                selected_removeable = None;
                selected_gizmo = None;
            } else {
                if let Some(now) = change {
                    selected = if let Some(game::Pick::Tower(t)) = now { Some(t) } else { None };
                    selected_removeable = if let Some(game::Pick::Removeable(i)) = now { Some(i) } else { None }.filter(|&i| !game.removeable_disabled(i));
                    // A map machine's area (MapGizmoToSimulation, a MapInteractable): its popup.
                    selected_gizmo = if let Some(game::Pick::Gizmo(i)) = now { Some(i) } else { None }.filter(|&i| !game.gizmo_disabled(i, statue_lit));
                    if selected_removeable.is_some() || selected_gizmo.is_some() { removeable_tap = mouse_world; }
                    // CreateSoundOnSelected: a hero says something when clicked.
                    if let Some(t) = selected {
                        game.select_voice(t);
                        // TowerSelectionMenu.SelectTower's returnSound.
                        ui_sound::play("TowerSelectionMenu.returnSound", 1.0, "TowerSelectionMenu.SelectTower");
                    }
                }
                real_tap = true;
            }
        }
        // A map prop (InteractableClick / click sequence): its name to the simulation. OnClickHandler.OnSceneHit
        // (58.2 @0x180524a30) looks at the prop under the pointer only, not at what the click selects.
        if real_tap || prop_tap.is_some() {
            let defs = game.map_clicks().to_vec();
            let open = |h: &game::map_logic::ClickHandlerDef| map_motion.as_ref().and_then(|m| m.tappable(&h.path)).unwrap_or(!h.shut);
            let mut hit = Vec::new();
            if real_tap { hit.extend(map_taps.tap(&game.logic.def.props, &defs, map_objects.off(), &open, mouse_world, get_time(), game.steps())); }
            if let Some(ids) = prop_tap.take() { hit.extend(map_taps.activate(&game.logic.def.props, &defs, ids, get_time())); }
            for i in hit {
                if coop_runtime.is_some() {
                    front.coop_input(rrbtd6_coop::Action::MapClick { index: i as u16 });
                } else {
                    game.map_click(&defs[i].name);
                }
            }
            // PlayAnimationOnClick: the tapped props' own animation (this client only).
            for (effect, at) in std::mem::take(&mut map_taps.effects) {
                particles.spawn_scene(&effect, at, None);
            }
            for (id, any, same) in std::mem::take(&mut map_taps.sounds) {
                audio::queue_map_played(&map_key, &id, any, if speed > 1 && !same { MAP_SOUND_FAST } else { 1.0 });
            }
            for (path, trigger) in std::mem::take(&mut map_taps.anims) {
                if let Some(motion) = &mut map_motion {
                    motion.set_trigger(&path, &trigger);
                }
            }
        }
        if placing.is_none() {
            placing_insta = None;
        }
        if placing.is_some() {
            selected = None;
        }
        // (P-SELECTBLOCKED: Tower.SetSelectionBlocked deselects it.)
        if selected.is_some_and(|t| t >= game.towers.len() || game.selection_blocked(t)) {
            selected = None;
        }
        // Upgrade path hotkeys, change targeting (Shift: backwards), sell (only on own towers in co-op).
        if let Some(t) = selected.filter(|&t| coop_runtime.as_ref().is_none_or(|r| r.replica.owns(front.coop_slot(), game.towers[t].id))) {
            for (a, path) in [("upgrade1", 0), ("upgrade2", 1), ("upgrade3", 2)] {
                if binds.pressed(a) {
                    if game.next_is_paragon(t, path) && game.paragon_quote(t).is_some() {
                        if let Some(h) = hud.as_mut() {
                            h.menus.paragon_tower = t;
                        }
                        open_menu = Some(menus::Menu::Paragon);
                    } else if !game.temple_prompt(t, path).is_some_and(|two| hud.as_mut().is_some_and(|h| h.open_temple(game.towers[t].id, path, two, game.temple_amounts(t)))) {
                        if coop_runtime.is_some(){if sent_upgrade.fresh(game.towers[t].id,path as u8,game.towers[t].tiers,get_time()){front.coop_input(rrbtd6_coop::Action::Upgrade{tower:game.towers[t].id,path:path as u8});}}
                        else{game.upgrade(t, path);}
                    }
                }
            }
            follow_towers!(); // (After an upgrade that took towers from the list.)
        }
        if let Some(t) = selected.filter(|&t| coop_runtime.as_ref().is_none_or(|r| r.replica.owns(front.coop_slot(), game.towers[t].id))) {
            // ChangeTargeting (Tab) / ReverseChangeTargeting (Ctrl+Tab).
            let back = binds.pressed("reverse_targeting");
            if back || binds.pressed("targeting") {
                let mode=game.cycle_target(t, back);
                if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Target{tower:game.towers[t].id,mode:coop_game::target_code(mode)});}else{game.set_target(t, mode);}
            }
            // (InGame.SellTower: nothing for a blockSelling tower, Game::sell_ui.)
            if binds.pressed("sell") && !game.sell_blocked(t) {
                if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Sell{tower:game.towers[t].id});}else{game.sell_ui(t);}
                selected = None;
            }
        }
        // Bananas are collected by moving the cursor over them.
        if coop_runtime.is_none()&&in_map && placing.is_none() {
            game.collect_cash(mouse_world);
        }
        // RRBTD6_COLLECT: autotests pick up every landed banana.
        if autotest.is_some() && std::env::var("RRBTD6_COLLECT").is_ok() {
            let at: Vec<[f32; 2]> = game.projectiles.iter().filter(|p| p.spec.cash.is_some()).map(|p| p.pos).collect();
            for p in at {
                game.collect_cash(p);
            }
        }

        // SECTION: mod key and mouse events
        // Mods' key and mouse events (`mod_input`): only while a script listens, the window has
        // focus and no menu, popup or text field is open. Single player applies the frame's batch
        // here, before its steps; co-op sends it (at most every 0.1 s) and every player applies it
        // at the frame's start.
        {
            let (keys, mouse) = (game.mod_runtime.listens("on_key"), game.mod_runtime.listens("on_mouse"));
            let open = open_menu.is_some() || binds.muted || hud.as_ref().is_some_and(|h| h.temple_blocks());
            let active = (keys || mouse) && !open && !miniquad::window::is_unfocused() && !game.game_over;
            let moves = mouse && !game.mod_input_claims.moves.is_empty();
            // (While locked, every event is at the pinned centre.)
            let locked = mod_view.locked.then_some(lock_centre);
            mod_capture.frame(active, keys, mouse, moves, |x, y| { let p = locked.unwrap_or(vec2(x, y)); mod_spot(hud.as_ref(), &view, &cam, view3d, vw, vh, p.x, p.y) });
            // (SPIKE: the presentation layer's live keys, under the same rule as capture's: no
            // menu, focus, a match on. Its sim script need not listen to keys.)
            present_keys = if !open && !miniquad::window::is_unfocused() && !game.game_over && mod_present.active() { mod_present::keys_held() } else { 0 };
            // SPIKE debug (autotest only): RRBTD6_PRESENT_KEYS=W:120-240,D:200-260 holds those mod
            // keys over those rendered frames (counted from the layer's first active frame) for
            // the presentation layer (as held keys; nothing goes to `on_key`).
            if mod_present.active() { present_from.get_or_insert(frames); }
            if let Some(spec) = autotest.as_ref().and(std::env::var("RRBTD6_PRESENT_KEYS").ok()).filter(|_| mod_present.active()) {
                let frames = frames - present_from.unwrap_or(frames);
                for item in spec.split(',') {
                    let Some((name, range)) = item.split_once(':') else { continue };
                    let Some((from, to)) = range.split_once('-').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?))) else { continue };
                    let Some(&(code, _)) = mod_input::KEYS.iter().find(|k| k.1.eq_ignore_ascii_case(name)) else { continue };
                    if (from..to).contains(&frames) && mod_present.active() { present_keys |= 1u128 << code; }
                }
            }
            // (SPIKE: the batch also carries the presentation modules' messages, `mod_present`.)
            if coop_runtime.is_some() {
                if get_time() - mod_capture.sent_at >= 0.1 {
                    let messages = mod_present.take_messages();
                    if let Some((events, dropped, look)) = mod_capture.batch.take().or_else(|| (!messages.is_empty()).then(Default::default)) {
                        front.coop_input(rrbtd6_coop::Action::ModInput { events, dropped, look, messages }); mod_capture.sent_at = get_time();
                    }
                }
            } else {
                let messages = mod_present.take_messages();
                if let Some((events, dropped, look)) = mod_capture.batch.take().or_else(|| (!messages.is_empty()).then(Default::default)) {
                    game.mod_input(0, &events, dropped, look, &messages);
                }
            }
        }
        // SECTION: simulation steps (Game::step), fixed step, co-op batches
        // Fixed-step simulation (P-TIME).
        let left_before = acc;
        // (Not under a co-op match that couldn't start: it isn't a solo game.)
        if coop_runtime.is_none()&&!coop_unstartable{
            // (RRBTD6_BENCH_REALTIME: a bench stepped like play, from the frame's real time.)
            let realtime=bench_steps.is_some()&&std::env::var_os("RRBTD6_BENCH_REALTIME").is_some();
            if let Some(steps)=bench_steps.filter(|_|!realtime){acc=if bench_round.is_some()&&frames<bench_warmup{0.0}else{(steps as f32+0.01)/FPS};}
            else if realtime&&bench_round.is_some()&&frames<bench_warmup{acc=0.0;}
            else{acc += get_frame_time().min(0.25) * speed as f32;}
            // (A mode popup pauses a solo match; co-op only stops for its own pause, mode_popup::holds.)
            if hud.as_ref().is_some_and(|h| h.mode_popup.holds(false)) { acc = 0.0; }
            // (RRBTD6_PLACE_PLAY: one step a frame.)
            if pointer_play.is_some() { acc = 1.01 / FPS; }
            // (RRBTD6_PLAY_REC: the replayed game stays at its frame.)
            if autotest.is_some() && std::env::var_os("RRBTD6_PLAY_REC").is_some() {
                let n = std::env::var("RRBTD6_SIMFRAMES").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(300);
                // (RRBTD6_PLAY_LEFT: the part of a step left over after every frame's steps, which glide.rs draws. A real
                // picture without the recorder's `visual_seed` has one of its own, the same in the whole run.)
                let left = std::env::var("RRBTD6_PLAY_LEFT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).clamp(0.0, 0.99);
                acc = (if game.sim_elapsed < n { 1.0 + left } else { left }) / FPS;
            }
        }
        // The owed steps (sim_thread::run_steps; STEP_BUDGET under load). Co-op keeps its lockstep
        // timing (no budget, inline). RRBTD6_NO_STEP_BUDGET: every owed step, as before.
        let budget = coop_runtime.is_none() && (bench_steps.is_none() || std::env::var_os("RRBTD6_BENCH_REALTIME").is_some()) && std::env::var_os("RRBTD6_NO_STEP_BUDGET").is_none() && std::env::var_os("RRBTD6_FIXED_CLOCK").is_none();
        let step_job = sim_thread::StepJob { acc, budget, auto_start, root: root.clone(), save: save_meta.clone(), recorded: coop_runtime.is_none() && stats_run.rules.recorded };
        // Off co-op (and without mod scripts) the owed steps run on the sim thread while the world is
        // drawn from a copy (`Game::view`); the real game is back before the HUD (join_sim).
        // RRBTD6_SYNC_SIM=1: here, inline.
        let threaded_steps = coop_runtime.is_none() && !sync_sim && !game.mod_runtime.active();
        if threaded_steps && step_job.acc >= 1.0 / FPS {
            let view = frame_parts::timed(|p| &mut p.copy, || game.view());
            sim_worker.start(&mut game, view, step_job.clone());
        } else if !threaded_steps {
            let done = if let Some(r) = rec_game.as_mut() {
                if step_job.acc >= 1.0 / FPS { game = r.step(game); }
                sim_thread::StepDone { acc: step_job.acc % (1.0 / FPS), stats: (0.0, 0, 0.0) }
            } else { sim_thread::run_steps(&mut game, &step_job) };
            acc = done.acc;
            sim_stats.0 += done.stats.0;
            sim_stats.1 += done.stats.1;
            sim_stats.2 = sim_stats.2.max(done.stats.2);
        }
        // SECTION: after the steps: removed towers, models needed now, mod camera and presentation
        // Expired sentries: the last tower takes the slot (or the later ones shift down).
        // (With the steps on their thread `game` is the copy they began with; join_sim follows them.)
        follow_towers!();
        for &[from, x, y, until] in &play_select {
            let now = game.sim_elapsed as f64;
            if now == from && selected.is_none() {
                let far = |t: &game::Tower| (t.pos[0] as f64 - x).hypot(t.pos[1] as f64 - y);
                selected = (0..game.towers.len()).min_by(|&a, &b| far(&game.towers[a]).total_cmp(&far(&game.towers[b])));
            } else if now == until { selected = None; }
        }
        // F6 (dev keys only) mutes / unmutes the music.
        if dev_keys() && is_key_pressed(KeyCode::F6) {
            audio.set_music_volume(if audio.music_volume > 0.0 { 0.0 } else { 0.4 });
        }
        // A hero selected talks (not the one just placed: it has its own line), a shop or spellbook opening rustles.
        let sel_id = selected.and_then(|t| game.towers.get(t)).map(|t| t.id);
        let shop = hud.as_ref().is_some_and(|h| h.geraldo.open || h.spellbook.open);
        if let Some(t) = selected.filter(|&t| t < game.towers.len()) {
            if sel_id != voiced.0 { game.select_voice(t); }
            if shop && !voiced.1 { game.shop_sound(t); }
        }
        voiced = (sel_id, shop);
        audio.set_loops(&map_key, &game.turning_areas(), game.sim_elapsed as u64, game.match_result.is_some(), get_time());
        for (clip, group) in boss_looks.heard.drain(..) {
            game.animator_sound(clip, group);
        }
        // (Delayed clips wait on the game's scaled time: audio.rs sound_clock.)
        audio::set_sound_speed(if !live_menu && matches!(menu, Some((menus::Menu::Pause, _))) { 0.0 } else { speed as f32 });
        audio.play(&mut game.sfx, get_time());
        game.snd.fast = speed > 1;
        audio.music(get_time());

        if let Some(h)=hud.as_mut().filter(|_|retire_predictions){
            let key=[selected.filter(|&t|t<game.towers.len()),game.tower_at(mouse_world)].map(|t|t.map(|t|{let t=&game.towers[t];(t.id,t.def,t.tiers)}));
            if panel_key!=Some((key,placing)){
                panel_key=Some((key,placing));panel_names.clear();
                if let Some((_,def,tiers))=key[0]{
                    for path in 0..3{
                        let mut next=tiers;next[path]=next[path].saturating_add(1);
                        if game.tower_tiers[def].as_ref().is_some_and(|t|t.by_tiers(next).is_some()){panel_names.extend(h.panel_art(&game,def,next));}
                    }
                }
                if let Some((_,def,tiers))=key[1]{panel_names.extend(h.panel_art(&game,def,tiers));}
                if let Some(d)=placing{panel_names.extend(h.panel_art(&game,d,[u8::from(game.hero_def(d).is_some()),0,0]));}
                panel_names.sort();panel_names.dedup();
            }
            if panel_art.is_none()&&!panel_names.is_empty(){panel_art=Some(h.sprites.prepare(&std::mem::take(&mut panel_names)));}
            if let Some(task)=panel_art.as_mut(){
                let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
                if let std::task::Poll::Ready(done)=task.as_mut().poll(&mut cx){
                    for (name,_) in done.iter().filter(|(_,s)|s.as_ref().is_some_and(|s|s.tex.width()>=1024.0)){h.sprites.portrait_used(name);}
                    h.sprites.install_prepared(done);panel_art=None;
                }
            }
        }
        // Background loads: the models the selected tower's next upgrades show, and the
        // tower in hand's first tier, so upgrading / placing doesn't wait on the disk.
        if retire_predictions{
            let picked=selected.filter(|&t|t<game.towers.len());
            let key=(picked.map(|t|{let t=&game.towers[t];(t.id,t.def,t.tiers,t.paragon.as_ref().map(|p|p.0))}),placing,placing_insta);
            if prediction_key!=Some(key){
                prediction_key=Some(key);predicted_models.clear();predicted_effects.clear();predicted_projectiles.clear();predicted_air.clear();
                // A tier's look: its model, what its attacks add on the tower, the effects that hang on both, its shots' effects, its plane.
                macro_rules! ahead {($def:expr,$dir:expr,$key:expr,$tier:expr)=>{{
                    let def:usize=$def;
                    for dir in $dir.into_iter().chain(attack_displays(&attack_index[def],$key).map(|(d,_,_)|d)){
                        predicted_models.push(((def,dir.clone()),mod_assets::tier(&root,game.tower_model(def),dir)));
                        predicted_effects.extend(tier_fx[def].get(dir).cloned());
                    }
                    if let Some(tier)=$tier{
                        predicted_effects.extend(projectile_effects(tier).into_iter().map(str::to_owned));
                        predicted_effects.extend(tier.temple.iter().map(|t|t.fx.clone().unwrap_or_else(||"SunTempleTransformationFx".into())));
                        for name in tier.air.iter().filter_map(|a|a.display.as_ref()).chain(tier.hover.iter().filter_map(|h|h.display.as_ref())){
                            let path=root.join("models").join("air").join(name);
                            if path.join("meta.json").is_file(){predicted_air.push((name.clone(),path));}
                        }
                    }
                }}}
                if let Some(t)=picked{
                    let tw=&game.towers[t];
                    if let Some(tt)=game.tower_tiers[tw.def].as_ref(){
                        for path in 0..3{
                            let mut tiers=tw.tiers;tiers[path]+=1;
                            if let Some(tier)=tt.by_tiers(tiers){
                                predicted_projectiles.extend(projectile_art(tier).into_iter().filter_map(|id|proj_index.get(id)).cloned());
                            }
                        }
                        if tw.paragon.is_none()&&tw.tiers.iter().any(|&x|x>=5){
                            if let Some(pd)=tt.paragon.as_ref(){
                                predicted_projectiles.extend(projectile_art(&pd.tier).into_iter().filter_map(|id|proj_index.get(id)).cloned());
                            }
                        }
                    }
                    let hero=game.hero_def(tw.def).is_some();
                    for path in 0..3{
                        if game.next_upgrade(t,path).is_none(){continue;}
                        let effect=match (hero,tw.tiers[path]){
                            (true,19..)=>"HeroUpgradeEffectLv20",(true,_)=>"HeroUpgradeEffect",
                            (false,4..)=>"UpgradeEffectTier5",_=>"UpgradeEffect",
                        };
                        if !predicted_effects.iter().any(|e|e==effect){predicted_effects.push(effect.to_owned());}
                        if !hero && game.next_is_paragon(t, path) { continue; }
                        let mut tiers=tw.tiers;tiers[path]+=1;
                        let key=format!("{}{}{}",tiers[0],tiers[1],tiers[2]);
                        let key=hero_skins::look_key(&tier_index[tw.def],hero_skins::key(&tier_index[tw.def],key,game.worn(tw)),game.look_of(tw.id));
                        ahead!(tw.def,tier_index[tw.def].get(&key),&key,game.tier_as(tw,tiers));
                    }
                }
                if let Some(d)=placing{
                    if let Some(tier)=game.tower_tiers[d].as_ref().and_then(|tt|placing_insta.and_then(|x|tt.by_tiers(x)).or(tt.by_tiers([0,0,0])).or(tt.by_tiers([1,0,0]))){
                        predicted_projectiles.extend(projectile_art(tier).into_iter().filter_map(|id|proj_index.get(id)).cloned());
                        let key=placing_insta.map_or(if tier_index[d].contains_key("000"){"000".to_owned()}else{"100".to_owned()},|t|format!("{}{}{}",t[0],t[1],t[2]));
                        let key=hero_skins::look_key(&tier_index[d],hero_skins::key(&tier_index[d],key,game.worn_in_hand(d)),game.look_in_hand());
                        ahead!(d,in_hand(&game,&tier_index[d],d,placing_insta),&key,Some(tier));
                    }
                    if game.hero_def(d).is_some(){predicted_effects.push("HeroPlacementEffect".into());}
                    if game.tower_defs[d].0=="MonkeyAce"{predicted_air.push((ACE_BOMBER.into(),mod_assets::extra(&root,ACE_BOMBER)));}
                }
            }
            predicted_models.retain(|(key,_)|!tier_anims.contains_key(key));
            predicted_air.retain(|(name,_)|!air_models.contains_key(name)&&!(name==ACE_BOMBER&&extra_models.contains_key(name)));
            prefetch.retire(|path|path.parent()==Some(bloon_model_root.as_path())||path.parent()==Some(root.join("models").join("bosses").as_path())||(path.parent()==Some(root.join("models").join("extra").as_path())&&path.file_name().and_then(|n|n.to_str()).is_some_and(|n|warm_bloons.iter().any(|w|w==n)))||predicted_models.iter().any(|(_,wanted)|wanted==path)||predicted_air.iter().any(|(_,wanted)|wanted==path));
            for path in predicted_models.iter().map(|(_,p)|p).chain(predicted_air.iter().map(|(_,p)|p)){prefetch.request_path(path);}
        }else if let Some(t) = selected.filter(|&t| t < game.towers.len()) {
            let tw = &game.towers[t];
            for path in 0..3 {
                let mut k = tw.tiers;
                k[path] += 1;
                if let Some(dir) = tier_index[tw.def].get(&hero_skins::look_key(&tier_index[tw.def], hero_skins::key(&tier_index[tw.def], format!("{}{}{}", k[0], k[1], k[2]), game.worn(tw)), game.look_of(tw.id))) {
                    if !tier_anims.contains_key(&(tw.def, dir.clone())) {
                        prefetch.request(mod_assets::tier(&root,game.tower_model(tw.def),dir));
                    }
                }
            }
        }
        // The model in hand: tier 000 (heroes: level 1, "100"), loaded now so it shows at once.
        if let Some(d) = placing {
            if let Some(dir) = in_hand(&game, &tier_index[d], d, placing_insta).cloned() {
                if !tier_anims.contains_key(&(d, dir.clone())) {
                    let path = mod_assets::tier(&root,game.tower_model(d),&dir);
                    tier_anims.insert((d, dir), prefetch.load(&path));
                }
            }
        }
        // The mod camera after the steps (`mod_camera`): blended to this frame's render time
        // (single player: the steps owed, `acc`; co-op: its own clock). Its billboards' basis.
        // SPIKE: the presentation layer's frame (`mod_present`): its eye replaces the mod camera's.
        mod_present.sync(&game.mod_runtime);
        // (SPIKE debug: RRBTD6_PRESENT_OFF skips `on_frame`, to time the layer against no layer.)
        mod_present.pull(&mut game.mod_runtime);
        // (Under the sim thread the drawn world is the one after the last frame's steps, and so is its left-over time.)
        glide.shift(&mut game, if threaded_steps { left_before } else { acc });
        let (present_eye, texts, effects) = if mod_present.active() && std::env::var_os("RRBTD6_PRESENT_OFF").is_none() {
            let sps = if coop_runtime.is_some() { FPS as f64 } else { FPS as f64 * speed as f64 };
            let input = mod_present::Input { slot: mod_slot, dt: get_frame_time() as f64, now: get_time(), look: mod_view.look.map(|l| [l.yaw, l.pitch]), keys: present_keys, sps, screen: [screen_width(), screen_height()] };
            let drawn = mod_present.frame(&game, &input);
            // (Its looks and floating texts: the game's look store, which only the renderer reads.)
            game.mod_runtime.visuals.apply(drawn.visuals);
            (drawn.eye, drawn.texts, drawn.effects)
        } else { (None, Vec::new(), Vec::new()) };
        present_texts = texts;
        present_effects = effects;
        // RRBTD6_VISUAL_START=<sim step>: SimRecorder's `visual_restart` happened at that step of the RRBTD6_PLAY_REC recording. The
        // shaders' clock (100 s there), the map's animations and its ambient effects count from it, as in the real game's picture.
        if let Some(start) = visual_start {
            let n = game.sim_elapsed.saturating_sub(start) as f32;
            macroquad::time::set_fixed_clock(100.0 + n as f64 / 60.0);
            map_motion_clock = n / 60.0;
            // (The boss's map effects are there in the first picture too: its own call is after the drawing.)
            particles.set_boss_map(game.boss_event().map(|b| b.family.as_str()), &map_key, || game.boss_spawn_point().map(|p| [p[0], 0.0, p[1]]));
            if n == 0.0 && game.sim_elapsed == start { particles.spawn_ambient(&map_key); }
            if visual_restarted.0 == 0 && n > 0.0 { particles.restart_lasting(n as u32); }
            // (Before the frame's update.)
            if !visual_restarted.1 && visual_restarted.0 >= start && game.sim_elapsed > visual_restarted.0 {
                visual_restarted.1 = true;
                particles.restart_lasting((game.sim_elapsed - start) as u32);
            }
            visual_restarted.0 = game.sim_elapsed;
        }
        let mod_pose = if mod_cams || game.mod_runtime.camera.cameras.iter().chain(&mod_present.camera.cameras).any(Option::is_some) {
            let t = mod_view.render_time(game.sim_elapsed, coop_runtime.is_none().then_some(acc * FPS), get_time());
            mod_view.update(mod_present.camera.cameras.get(mod_slot).and_then(Option::as_ref).or(game.mod_runtime.camera.cameras.get(mod_slot).and_then(Option::as_ref)), game.sim_elapsed, t)
                .map(|mut p| {
                    // SPIKE debug: RRBTD6_PRESENT_LOG prints each frame's sim eye and layer eye.
                    if std::env::var_os("RRBTD6_PRESENT_LOG").is_some() { eprintln!("present-log frame {} step {} keys {present_keys:#x} sim_eye {:.2?} layer_eye {:.2?} req {:?}", frames - present_from.unwrap_or(0), game.sim_elapsed, p.eye.to_array(), present_eye,
                        game.mod_runtime.camera.cameras.get(mod_slot).and_then(Option::as_ref).map(|s| (s.seq, s.request.eye))); }
                    if let Some(e) = present_eye { p.eye = vec3(e[0], e[1], e[2]); } p })
        } else { None };
        let cam = match mod_pose { Some(p) => p.camera(&stock_cam()), None => cam };
        if mod_cams || mod_pose.is_some() {
            fx::set_camera(&cam);
            fx::set_now(Some(shader_time_0.map_or(map_motion_clock, |t| (t + game.sim_elapsed as f64 / 60.0) as f32)));
            shaders.forward = (cam.target - cam.position).normalize();
            anim::set_outline_depth(particles.any_live());
            render3d::set_hull_material(&shaders);
            let basis = mod_pose.map(|p| p.basis());
            sprite_batch.set_basis(basis.map(|b| (b.0, b.1)));
            render3d::set_mod_view(basis);
        }
        // (The stock view's offsets for its 60 degree look: things drawn at a height move back
        // along it so they stand over their ground spot. A mod camera draws them where they are.)
        let tan60 = if mod_pose.is_some() { f32::INFINITY } else { 60f32.to_radians().tan() };
        // Review Map shows no bloons and no shots (InGame.StartMapReview @0x180de14b0: ClearBloons, DestroyAllProjectiles).
        // Only the picture: the map is drawn from a copy without them, so the match (a Continue, a Freeplay, a saved game, the
        // other player's game in co-op) stays as it is. Swapped back before the HUD.
        review.swap_picture(&mut game);
        // SECTION: 3D picture: loads the models the towers and shots need
        if view3d {
            for t in &game.towers {
                let wrath = wrath_look(&game, t);
                for m in game.fan_display(t).into_iter().chain(t.look.as_ref().map(|l| &l.0)).chain(t.morph.as_ref().and_then(|m| m.1.as_ref())).chain(wrath.as_ref()) {
                    if !fan_models.contains_key(m) {
                        let model = ["fans", "subtowers", "extra"]
                            .into_iter()
                            .find_map(|dir| prefetch.load(&root.join("models").join(dir).join(m)));
                        fan_models.insert(m.clone(), model);
                    }
                }
                for m in [
                    air_display(&game, t, false),
                    air_display(&game, t, true),
                    game.tier_of(t).and_then(|tr| tr.air.as_ref()).and_then(|a| a.display_b.as_ref()),
                    game.tier_of(t).and_then(|tr| tr.air.as_ref()).and_then(|a| a.boost_display_b.as_ref()),
                    game.tier_of(t).and_then(|tr| tr.hover.as_ref()).and_then(|h| h.display.as_ref()),
                    game.spirit_look(t),
                ]
                .into_iter()
                .flatten()
                .chain(t.sub.as_ref().and_then(|s| s.spec.drone.as_ref()).iter().flat_map(|d| d.lights.iter().flatten()))
                {
                    if !air_models.contains_key(m) {
                        // (An Ace Paragon's Goliath Doomship is exported as a tier model of its tower: models/<tower>/tiers/<name>.)
                        let tower_dir = game.tower_defs[t.def].0.clone();
                        let model = prefetch.load(&root.join("models").join("air").join(m))
                            .or_else(|| prefetch.load(&root.join("models").join(&tower_dir).join("tiers").join(m)));
                        air_models.insert(m.clone(), model);
                    }
                }
                // The Ace Paragon's Carpet Bomb planes (models/extra/AceParagonBomber), loaded once an Ace is on the map.
                if game.tower_defs[t.def].0 == "MonkeyAce" && !extra_models.contains_key("AceParagonBomber") {
                    extra_models.insert("AceParagonBomber".to_string(), prefetch.load(&crate::mod_assets::extra(&root, "AceParagonBomber")));
                }
                // The Tech Bot's rotating top (TechBotLink's display; the tower's own base is the legs).
                if let Some(top) = techbot_top(game.tower_defs[t.def].0.as_str(), &t.tier_key()) {
                    if !extra_models.contains_key(&top) {
                        let m = prefetch.load(&crate::mod_assets::extra(&root, &top));
                        extra_models.insert(top, m);
                    }
                }
                for ex in game.tier_of(t).map(|tr| tr.extras.as_slice()).unwrap_or(&[]) {
                    // (A Paragon's at its display level: ParagonAssetSwapModel.)
                    let name = game.paragon_display(t, &ex.name).unwrap_or_else(|| ex.name.clone());
                    let extra_dir = crate::mod_assets::extra(&root, &name);
                    let kind = *extra_kind.entry(name.clone()).or_insert_with(|| {
                        (extra_dir.join("meta.json").is_file(), !name.starts_with("mod:") && crate::packed::exists(&root.join("effects").join(&name).join("effect.json")))
                    });
                    if !extra_models.contains_key(&name) && kind.0 {
                        extra_models.insert(name.clone(), prefetch.load(&extra_dir));
                    }
                }
                if let Some(s) = t.sub.as_ref().filter(|s| !s.spec.squad) {
                    let base = game.sub_base(t);
                    for m in [&s.spec.base, &s.spec.model, &base].into_iter().flatten() {
                        if !sub_models.contains_key(m) {
                            sub_models.insert(m.clone(), prefetch.load(&root.join("models").join("subtowers").join(m)));
                        }
                    }
                    continue;
                }
                // A Paragon also has its attack display on top ("paragon_top").
                let (base, top) = model_keys(&game, t, &tier_index[t.def]);
                for dir in attack_displays(&attack_index[t.def], &base).map(|x| &x.0).chain(game.might_hand(t).map(|h| h.1)) {
                    let key = (t.def, dir.clone());
                    if !tier_anims.contains_key(&key) {
                        let path = mod_assets::tier(&root,game.tower_model(t.def),dir);
                        tier_anims.insert(key, prefetch.load(&path));
                    }
                }
                for k in std::iter::once(base).chain(top) {
                    if let Some(dir) = tier_index[t.def].get(&k) {
                        let key = (t.def, dir.clone());
                        if !tier_anims.contains_key(&key) {
                            let path = mod_assets::tier(&root,game.tower_model(t.def),dir);
                            tier_anims.insert(key, prefetch.load(&path));
                        }
                    }
                }
            }
            // Tier models no tower shows any more go after a while (the shop's own first-tier models stay ready to place).
            tier_reserve.tick(get_time(), &mut tier_anims, |_, used| {
                for (d, index) in tier_index.iter().enumerate() {
                    used.extend(["000", "100", "300"].iter().filter_map(|k| index.get(*k)).map(|dir| (d, dir.clone())));
                }
                used.extend(predicted_models.iter().map(|(key, _)| key.clone()));
                for t in game.towers.iter().filter(|t| t.sub.is_none()) {
                    let (base, top) = model_keys(&game, t, &tier_index[t.def]);
                    used.extend(attack_displays(&attack_index[t.def], &base).into_iter().map(|(dir, _, _)| (t.def, dir.clone())));
                    used.extend(game.might_hand(t).map(|h| (t.def, h.1.clone())));
                    used.extend(std::iter::once(base).chain(top).filter_map(|k| tier_index[t.def].get(&k)).map(|dir| (t.def, dir.clone())));
                }
                // (A missing model's `None` stays: it only says not to look again.)
            }, |m| m.is_some(), &mut Vec::new());
            render3d::retire_textures(get_time());
            // Tier/skin art above is the real display. Load base fallback art only
            // when that display is unavailable, preserving the original fallback.
            for i in 0..game.towers.len(){
                let t=&game.towers[i];if t.sub.as_ref().is_some_and(|s|!s.spec.squad){continue;}
                let ready=tier_index[t.def].get(&model_keys(&game,t,&tier_index[t.def]).0)
                    .and_then(|dir|tier_anims.get(&(t.def,dir.clone()))).is_some_and(|m|m.is_some());
                if keep_fallback_models||!ready{ensure_tower!(game.towers[i].def);}
            }
            if let Some(d)=placing.filter(|&d|game.tower_tiers[d].as_ref().is_some_and(|t|t.squad.is_some())){
                for (o,tiers,_) in game.in_hand(d,[0.0;2]){
                    if let Some(dir)=tier_index[o].get(&tiers)&&!tier_anims.contains_key(&(o,dir.clone())){
                        tier_anims.insert((o,dir.clone()),prefetch.load(&mod_assets::tier(&root,game.tower_model(o),dir)));
                    }
                }
            }
            if let Some(d)=placing{
                let ready=in_hand(&game,&tier_index[d],d,placing_insta)
                    .and_then(|dir|tier_anims.get(&(d,dir.clone()))).is_some_and(|m|m.is_some());
                if keep_fallback_models||!ready{ensure_tower!(d);}
            }
            for b in &game.bloons {
                if let Some(m) = game.bloon_model(b) {
                    if !bloon_models.contains_key(m) {
                        let path = bloon_model_dir(&root, m);
                        bloon_models.insert(m.to_string(), prefetch.load(&path));
                    }
                }
            }
            // Render scale: the 3D view goes to an offscreen target of the scaled size (with
            // depth), drawn to the screen after (sharpened if on).
            // Mods' shader overrides (mod_shaders): built on a new match, on for the world pass only.
            // A `post` hook draws the world view from the offscreen target (single-sampled, so
            // without MSAA while it is on).
            let post = mod_shaders::begin_world(&game, &root, acc, speed as f32);
            // (RRBTD6_WORLD_RT: test of the edge smoothing. The real game's 4 samples lie mirrored to a window's: Unity draws into a target.)
            let world_rt = std::env::var_os("RRBTD6_WORLD_RT").is_some();
            // (Eclipse of Fimbulwinter darkens the whole view: from the target as well.)
            // (The strongest of those that ask for it, as RenderFeatureManager's: an ability's or the map's own.)
            let night = game.night().map(|(k, tint)| (k, tint, 0.3)).into_iter().chain(map_night).max_by(|a, b| a.0.total_cmp(&b.0));
            let world_rt = world_rt || night.is_some();
            fx::set_own_alpha(night.is_some());
            let scaled = adv.render_scale != 1.0 || post || world_rt;
            // (At full scale the offscreen view for `post` keeps the window's map viewport, so it
            // frames the world exactly as the direct path does.)
            let world_viewport = if adv.render_scale != 1.0 { None } else { cam.viewport };
            if scaled {
                let (w, h) = (((vw * screen_dpi_scale() * adv.render_scale) as u32).max(1), ((vh * screen_dpi_scale() * adv.render_scale) as u32).max(1));
                if view_rt.as_ref().is_none_or(|r| r.1 != w || r.2 != h) {
                    let rt = render_target_ex(w, h, RenderTargetParams { sample_count: if world_rt && !post { adv.msaa.max(1) as i32 } else { 1 }, depth: true });
                    rt.texture.set_filter(FilterMode::Linear);
                    view_rt = Some((rt, w, h));
                }
                // SECTION: 3D picture: camera, terrain, map parts and props
                set_camera(&Camera3D {
                    position: cam.position,
                    target: cam.target,
                    up: cam.up,
                    fovy: cam.fovy,
                    aspect: cam.aspect,
                    projection: cam.projection,
                    z_near: cam.z_near,
                    z_far: cam.z_far,
                    render_target: view_rt.as_ref().map(|r| r.0.clone()),
                    viewport: world_viewport,
                    ..Default::default()
                });
                clear_background(Color::from_rgba(30, 40, 30, 255));
            } else {
                set_camera(&cam);
            }
            // Parts of what has been bought; a new game gives them back. A sale just made keeps
            // them for HideObjectOnRemoveableSold.delay (its WaitUntilHide; the sim has already
            // destroyed the removeable): Cracked's rock stays 3 s.
            if hidden_parts != game.logic.hide_parts {
                // (A save resumed on a map just loaded, clock 0, starts with them gone.)
                if game.logic.hide_parts.starts_with(&hidden_parts) && map_motion_clock > 0.0 {
                    for &p in &game.logic.hide_parts[hidden_parts.len()..] {
                        let delay = game.logic.def.removeables.iter().find(|r| r.hide.contains(&p)).map_or(0.0, |r| r.hide_delay);
                        if delay > 0.0 {
                            hide_pending.push((p, map_motion_clock + delay));
                        } else if let Some(m) = &mut map_model {
                            m.set_source_hidden(p, true);
                        }
                    }
                } else if let Some(m) = &mut map_model {
                    hide_pending.clear();
                    hidden_parts.iter().for_each(|&p| m.set_source_hidden(p, false));
                    game.logic.hide_parts.iter().for_each(|&p| m.set_source_hidden(p, true));
                }
                hidden_parts = game.logic.hide_parts.clone();
            }
            if let Some(m) = &mut map_model {
                hide_pending.retain(|&(p, at)| map_motion_clock < at || { m.set_source_hidden(p, true); false });
            }
            // A removeable's display-side sale scripts (PlayAnimationOnRemoveableSold: Cracked's
            // pickaxe worker for clipLength; PlayEffectOnRemoveableSold after its delay). A new game
            // (a sale undone) stops them; a save resumed on a map just loaded skips them.
            {
                let defs = &game.logic.def.removeables;
                let sold: Vec<bool> = (0..defs.len()).map(|i| game.logic.removeable_sold(i)).collect();
                if sold_map != map_key || sold.len() != sold_seen.len() || sold.iter().zip(&sold_seen).any(|(now, was)| *was && !*now) {
                    if let (Some(m), Some(motion)) = (&mut map_model, &mut map_motion) {
                        for (path, _) in sold_stops.drain(..) { motion.stop_sold(m, &path); }
                    }
                    sold_stops.clear();
                    sold_fx_pending.clear();
                    show_pending.clear();
                    sold_map.clone_from(&map_key);
                    sold_seen = vec![false; sold.len()];
                    begun_seen = vec![false; sold.len()];
                    if map_motion_clock <= 0.0 { sold_seen = sold.clone(); }
                    // (Created objects: back to hidden, or shown at once for sales a resumed save had.)
                    if let Some(m) = &mut map_model {
                        for (i, def) in defs.iter().enumerate() {
                            def.show.iter().for_each(|&p| m.set_source_hidden(p, !(sold_seen[i] && sold[i])));
                            def.start_show.iter().for_each(|&p| m.set_source_hidden(p, true));
                        }
                    }
                }
                // (A RoundRemoveable's removal: Three Mines Around's miners at work.)
                for (i, def) in defs.iter().enumerate().filter(|(_, d)| d.rounds > 0) {
                    let begun = game.removeable_rounds(i).is_some();
                    if begun != begun_seen[i] {
                        begun_seen[i] = begun;
                        if let Some(m) = &mut map_model { def.start_show.iter().for_each(|&p| m.set_source_hidden(p, !begun)); }
                        if let (Some(m), Some(motion)) = (&mut map_model, &mut map_motion) {
                            for a in &def.start_anims {
                                if begun { motion.play_sold(m, &a.path, a.pos, a.rot, map_motion_clock); } else { motion.stop_sold(m, &a.path); }
                            }
                        }
                        if begun && map_motion_clock > 0.0 { audio::queue_removeable_started(&map_key, def.id, if speed > 1 { MAP_SOUND_FAST } else { 1.0 }); }
                    }
                }
                for (i, def) in defs.iter().enumerate() {
                    if !sold[i] || sold_seen[i] { continue; }
                    sold_seen[i] = true;
                    audio::queue_removeable_sold(&map_key, def.id, if speed > 1 { MAP_SOUND_FAST } else { 1.0 });
                    for a in &def.sold_anims {
                        if let (Some(m), Some(motion)) = (&mut map_model, &mut map_motion) {
                            let played = motion.play_sold(m, &a.path, a.pos, a.rot, map_motion_clock);
                            if autotest.is_some() { eprintln!("autotest: sold anim {} played {played} at {map_motion_clock}", a.path); }
                            if played {
                                sold_stops.retain(|(p, _)| p != &a.path);
                                sold_stops.push((a.path.clone(), map_motion_clock + a.length));
                            }
                        }
                    }
                    for f in &def.sold_fx {
                        sold_fx_pending.push((f.effect.clone(), f.pos, f.rot, map_motion_clock + f.delay));
                    }
                    show_pending.extend(def.show.iter().map(|&p| (p, map_motion_clock + def.show_delay)));
                }
                if let Some(m) = &mut map_model {
                    show_pending.retain(|&(p, at)| map_motion_clock < at || { m.set_source_hidden(p, false); false });
                }
                if let (Some(m), Some(motion)) = (&mut map_model, &mut map_motion) {
                    // (Update @0x181829ad0: SetActive(false) once Time.time - trigger > clipLength.)
                    sold_stops.retain(|(path, at)| map_motion_clock <= *at || { motion.stop_sold(m, path); false });
                }
                sold_fx_pending.retain(|(name, at, rot, when)| map_motion_clock < *when || { particles.spawn_scene(name, *at, *rot); false });
            }
            // What the map's events switched on and off, played and sounded since the last frame.
            if map_motion_clock <= 0.0 {
                map_objects.reset();
                map_turns.reset(map_model.as_mut());
            }
            for id in std::mem::take(&mut map_taps.turns) {
                if let (Some(m), Some(d)) = (&map_model, game.logic.def.props.iter().find(|h| h.id == id).and_then(|h| h.turn.as_ref())) { map_turns.tap(id, d, m); }
            }
            if let Some(m) = &mut map_model {
                map_turns.update(|id| game.logic.def.props.iter().find(|h| h.id == id)?.turn.as_ref(), m, (map_motion_clock - map_turns_at).max(0.0));
            }
            map_turns_at = map_motion_clock;
            for cue in map_objects.update(&game.logic, map_motion_clock) {
                match cue {
                    map_props::Cue::Part(p, hide) => if let Some(m) = &mut map_model { m.set_source_hidden(p, hide || game.logic.hide_parts.contains(&p)) },
                    map_props::Cue::Off(off) => particles.switch_objects(&map_key, &off),
                    map_props::Cue::Shade(prop, paths, under, v) => if let Some(m) = &map_model { m.shade(&prop, &paths, under, v) },
                    map_props::Cue::Effect(go) => particles.play_placed(&map_key, go),
                    map_props::Cue::Sound(id, any, same) => audio::queue_map_played(&map_key, &id.to_string(), any, if speed > 1 && !same { MAP_SOUND_FAST } else { 1.0 }),
                }
            }
            if let Some(motion) = &mut map_motion {
                for path in &game.logic.def.round_anims { motion.set_param(path, "RoundIsActive", if game.round_active { 1.0 } else { 0.0 }); }
            }
            map_anims_heard = game.map_anim_sounds(map_anims_heard);
            // Settings > Map Decorations changed (render3d::sync_decorations).
            if let Some(m) = &mut map_model { m.sync_decorations(); }
            if let (Some(m), Some(motion)) = (&mut map_model, &mut map_motion) {
                // PlayAnimationAction SetTriggers since the last frame (a shorter list: a new game).
                if game.logic.anims.len() < map_anims_seen {
                    motion.reset();
                    map_anims_seen = 0;
                }
                for (path, label) in &game.logic.anims[map_anims_seen..] {
                    if map_anims_seen == 0 { motion.settle(path); }
                    motion.set_trigger(path, label);
                }
                map_anims_seen = game.logic.anims.len();
                // Ship Capture's ships and planks: in place at once in a new match and after a skipped round.
                if let Some((anims, now)) = game.ship_anims() {
                    let snap = !ships_seen.as_ref().is_some_and(|(map, (r, sets))| *map == map_key && *sets == now.1 && (*r..=*r + 1).contains(&now.0));
                    for (path, on) in anims {
                        motion.set_param(path, "Arriving", if on { 1.0 } else { 0.0 });
                        if snap { motion.set_trigger(path, if on { "SnapToArrival" } else { "SnapToLeaving" }); }
                    }
                    if ships_seen.as_ref().is_none_or(|x| x.1 != now || x.0 != map_key) { ships_seen = Some((map_key.clone(), now)); }
                } else { ships_seen = None; }
                motion.update(m, map_motion_clock);
                particles.follow_rigs(&map_key, motion);
                // The clips' own sound events (a tapped critter's, Carved's frog).
                for map_motion::ClipSound(_, names, volume, chance, limit) in motion.take_sounds() {
                    if rand::gen_range(0.0, 1.0) > chance { continue; }
                    let name = &names[rand::gen_range(0, names.len() as i32) as usize];
                    game.map_clip_sound(name, volume, limit);
                }
            }
            frame_parts::tag("map");
            if let Some(m) = map_model.as_mut() { m.pulse(map_motion_clock); }
            if let Some(m) = map_model.as_mut().filter(|m| !m.blinks.is_empty()) {
                let (now, wait) = (get_time(), || rand::gen_range(300, 700) as f64 / 60.0);
                if map_blinks.len() != m.blinks.len() { map_blinks = m.blinks.iter().map(|_| now + wait()).collect(); }
                for (parts, next) in m.blinks.clone().into_iter().zip(&mut map_blinks) {
                    if now >= *next + 0.1 { *next = now.max(*next + wait()); }
                    let shut = now >= *next && particles::visual_seed().is_none();
                    parts.into_iter().for_each(|p| m.set_source_hidden(p, !shut));
                }
            }
            // The grass and the ground first, the towers' shadows over them whatever their height, then the rest of the map.
            let map_split = map_model.as_ref().is_some_and(|m| m.has_below());
            if let Some(m) = &map_model {
                // (A larger world: the map's model, made at the game's size, through a camera as much
                // smaller.)
                let big = game::world::scale();
                let through = |by: f32| wide_view::shrunk(&cam, by, view_rt.as_ref().filter(|_| scaled).map(|r| r.0.clone()), world_viewport);
                if big != 1.0 { set_camera(&through(big)); }
                m.queue_over(big == 1.0);
                m.draw_map(world_viewport, map_split.then_some(true));
                if big != 1.0 { set_camera(&through(1.0)); }
            }
            if let Some(p) = custom_props.as_mut() {
                p.draw(&shaders, outline_scale);
            }
            // SECTION: towers' sizes, hidden towers; the ones just sold
            frame_parts::tag("towers");
            // Big / Small Monkeys (Extras) and our Monkey Size: Tower.SetGlobalScale (VERIFIED-DECOMP
            // @0x180d13be0) scales each tower's display by GameModel.globalTowerScale. Display only.
            anim::set_display_scale(adv.tower_scale * game::world::monkey_size());
            if dress(&mut game, &root, coop_config.as_ref()) { hero_skins::add_player_looks(&game, &root, &mut tier_index, &mut attack_index); }
            let mod_visuals = mod_visual::active(&game);
            // ParagonTower.SetTowerActive (Steam build @0xd53930): a Paragon not yet active (its
            // purchase playing) has its display scaled to zero, shadow and attack displays with it
            // (recording dart_paragon_fx: scale 0 from the purchase until Finish).
            // LeapingSword.HideTower (@0x180e38a00): the tower's DisplayBehaviors scaled to zero
            // from the jump until Finish (Sauda's Leaping Sword).
            // A new tower's reveal delay from its placement item (counted down on the clock its
            // placement effect plays by, as Scene.PresentModels counts it by Time.deltaTime).
            {
                let dt = if menu.is_none() || live_menu { get_frame_time().min(0.1) * speed as f32 } else { 0.0 };
                reveal_left.retain(|k, _| game.towers.iter().any(|t| (t.id, t.def) == *k));
                for left in reveal_left.values_mut() {
                    *left -= dt;
                }
                for t in &game.towers {
                    reveal_left.entry((t.id, t.def)).or_insert_with(|| {
                        game.looks(game.look_of(t.id)).map_or(0.0, |l| l.reveal_delay(&game.tower_defs[t.def].0, game.look_set(t.def)))
                    });
                }
            }
            // (Darkshift.HideTower @0x181159ce0: while DanD's Leaping Smash is in the air and lands, the hero's own display has scale 0 and
            // the leap's effects show their own; real va_DanDMonke_l20 1201 to 1260.)
            let hidden = |t: &game::Tower| game.tower_tiers[t.def].as_ref().is_some_and(|tt| tt.squad.is_some()) || (t.paragon.is_some() && game.sim_elapsed < t.paragon_active_at) || t.leap_paused || t.shift_hide.is_some();
            // (Only the tower and attack displays wait: the shadow is its own display.)
            let revealing = |t: &game::Tower| reveal_left.get(&(t.id, t.def)).is_some_and(|&left| left > 0.0);
            // Tower ground shadows, under the range circles.
            frame_parts::tag("projectiles");
            // TurboMutator.Mutate (VERIFIED-DECOMP @0x180e7ac90): while Turbo Charge / Perma Charge
            // runs, the tower's weapons' projectiles are made with its projectileDisplay; ones
            // already flying keep theirs.
            if !proj_look.is_empty() {
                let live: HashSet<u64> = game.projectiles.iter().map(|p| p.uid).collect();
                proj_look.retain(|uid, _| live.contains(uid));
                shot_loads.free(&live);
            }
            let fresh_shots = shot_loads.begin(game.sim_elapsed);
            for p in &game.projectiles {
                let new_shot = !proj_look.contains_key(&p.uid);
                proj_look.entry(p.uid).or_insert_with(|| {
                    if let Some(d) = p.typed.and_then(|k| p.spec.typed_displays.get(k)) {
                        return Some(d.clone());
                    }
                    let t = game.towers.iter().find(|o| o.id == p.owner)?;
                    // LongArmOfLightMutator.Mutate (VERIFIED-DECOMP 58.2 @0x1815e17d0): every projectile of hers has its projectileDisplay.
                    if let Some(d) = t.boosts.iter().filter(|b| b.1 > 0.0 && b.0.display_id.as_ref().is_none_or(|i| *i == p.spec.pid)).find_map(|b| b.0.display.clone()) {
                        return Some(d);
                    }
                    // (58.2 @0x1811a0bf0: each ProjectileModel under the tower's model, not the weapons' own alone. Real
                    // skin_Quincy_*_abilities 270: his every third, explosive arrow too.)
                    t.turbo.as_ref()?;
                    game.tier_of(t)?.abilities.iter().find_map(|a| a.turbo.as_ref().and_then(|tb| tb.display.clone()))
                });
                if new_shot {
                    let first = p.spec.pierce_sprites.get((p.pierce.ceil() as usize).max(1) - 1).or(p.spec.pierce_sprites.last());
                    if let Some(d) = first.or(proj_look.get(&p.uid).and_then(|l| l.as_ref())).or(p.spec.display.as_ref()) {
                        shot_loads.add(p.uid, d, proj_index.get(d).map_or(2, |n| particles.shot_wait(n)), fresh_shots);
                    }
                }
            }
            // Projectile displays seen for the first time this frame (projectiles and orbits).
            let wanted: Vec<String> = game
                .projectiles
                .iter()
                .flat_map(|p| p.spec.pierce_sprites.iter().chain(p.spec.display.iter()).chain(proj_look.get(&p.uid).into_iter().flatten()))
                .chain((0..game.towers.len()).filter_map(|t| game.tier(t).and_then(|tr| tr.orbit.as_ref()).and_then(|o| o.display.as_ref())))
                .filter_map(|g| proj_index.get(g))
                .filter(|n| !proj_tried.contains(*n))
                .cloned()
                .collect();
            for n in wanted {
                if proj_tried.insert(n.clone()) {
                    let display=if projectile_upload.as_ref().is_some_and(|(name,_)|name==&n){load_work::complete_asset(projectile_upload.take().unwrap().1)}
                        else{load_work::complete_asset(load_proj(mod_assets::projectile(&root,&n)))};
                    if let Some(d) = display {
                        proj_displays.insert(n, d);
                    }
                }
            }
            // SECTION: projectiles drawn (draw_shots!): which display each has
            // The shots' own displays, in two goes. Unity draws everything solid (render queue up to 2500) in one pass by sorting layer and
            // order, the rest after it: a shot's order is -32767 + 20 x its id, a tower's and its shadow's 0, so a solid mesh shot of the
            // same layer comes first. The shadows (no depth test) lie over it, and a tower over its outline, which leaves no depth (real
            // vb_EngineerMonkey_005: the shadow on the falling XXL trap, the cap over the trap's edge).
            if particles::real_places(game.sim_elapsed, game.projectiles.iter().filter_map(|p| {
                let pile = p.spec.pierce_sprites.get((p.pierce.ceil() as usize).clamp(1, p.spec.pierce_sprites.len().max(1)) - 1);
                let look = pile.or(proj_look.get(&p.uid).and_then(|l| l.as_ref())).or(p.spec.display.as_ref());
                Some((p.uid, proj_index.get(look?)?.as_str(), p.pos))
            })) {
                for p in &game.projectiles {
                    particles.set_display_order(PROJ_FX_TAG | p.uid, p.uid);
                }
            }
            // The risen blimps have the blimps' shaders and are drawn their way, at their own height (instanced.rs `flush_blimps`): the one
            // drawn first keeps its pixels, the lowest order, so the oldest lies whole on the others, outlined against them, and all of them
            // on the living blimps; the Dark Phoenix (250 up) flies over them, their own sparks show on them (real va_WizardMonkey_paragon
            // 255 to 1140). A mod camera sees them from the side: by depth alone.
            let risen: std::collections::HashSet<u64> = if mod_pose.is_some() || instancer.is_none() || mod_shaders::model_override(0).is_some() { Default::default() } else {
                game.projectiles.iter().filter(|p| {
                    p.spec.display.as_ref().and_then(|g| proj_index.get(g)).is_some_and(|n| (n.starts_with("UnpoppedArmy") || n.starts_with("UnpoppedPhoenix"))
                        && ["Moab", "Bfb", "Zomg"].iter().any(|b| n.contains(b)))
                }).map(|p| p.uid).collect()
            };
            // The effects' camera basis and px per unit.
            macro_rules! fx_view { () => {{
                let a = render3d::PITCH_DEG.to_radians();
                // (A mod camera: its basis; px per unit as at 100 units from the eye.)
                match mod_pose {
                    Some(p) => { let b = p.basis(); (b.0, b.1, vh / (2.0 * (p.fov.to_radians() * 0.5).tan() * 100.0)) }
                    None => (vec3(1.0, 0.0, 0.0), render3d::gl(0.0, a.cos(), a.sin()), vh / cam.fovy.max(1.0)),
                }
            }}; }
            // CreateLightningEffect.CreateEffect (@0x180fc7a70): a small bolt up to 20 units, a medium one up to 50, else a large one,
            // the one the game drew (`Bolt::pick`), halfway between the two ends at the shot's height, stretched along the jump by
            // distance / displayLengths, for lifeSpan.
            for b in std::mem::take(&mut game.bolts) {
                let dist = (b.to[0] - b.from[0]).hypot(b.to[1] - b.from[1]);
                let size = if dist > 50.0 { 6 } else if dist > 20.0 { 3 } else { 0 };
                let k = size + b.pick as usize;
                let Some(name) = b.look.displays.get(k).and_then(|g| proj_index.get(g)).cloned() else { continue };
                if proj_tried.insert(name.clone()) {
                    if let Some(d) = load_work::complete_asset(load_proj(mod_assets::projectile(&root, &name))) {
                        proj_displays.insert(name.clone(), d);
                    }
                }
                let stretch = b.look.lengths.get(k).filter(|l| **l > 0.0).map_or(1.0, |l| dist / l);
                let from = b.at + particles.display_late(&name, b.look.life) as u64;
                bolts.push((b, name, stretch, from));
            }
            bolts.retain(|b| (game.sim_elapsed.saturating_sub(b.0.at) as f32) < b.0.look.life * 60.0 - 0.01);
            let bolt_k = particles::display_scale(adv.effects_scale, particles::CAT_EFFECT, false);
            macro_rules! draw_bolts { () => {{
                if bolt_k > 0.0 && bolts.iter().any(|b| b.3 <= game.sim_elapsed) {
                    sprite_batch.flush();
                    if particles.any_under(particles::plain_key(5)) {
                        particles.draw_under(particles::plain_key(5), fx_view!(), vh);
                    }
                    for (b, name, stretch, _) in bolts.iter().filter(|b| b.3 <= game.sim_elapsed) {
                        let (dx, dy) = (b.to[0] - b.from[0], b.to[1] - b.from[1]);
                        let d = dx.hypot(dy).max(1e-4);
                        let (x, z) = ((b.from[0] + b.to[0]) * 0.5, (b.from[1] + b.to[1]) * 0.5 - b.z / tan60);
                        match proj_displays.get(name) {
                            Some(ProjDisplay::Sprite { tex, w, h, pivot }) => render3d::flat_sprite(tex, x, b.z, z, w * bolt_k, h * bolt_k * stretch, *pivot, [dx / d, dy / d]),
                            Some(ProjDisplay::Layers(ls)) => for l in ls {
                                render3d::flat_sprite_tinted(&l.tex, x, b.z, z, l.w * bolt_k, l.h * bolt_k * stretch, l.pivot, [dx / d, dy / d], l.color);
                            },
                            _ => {}
                        }
                    }
                }
            }}; }
            // Effects' world-space TextMeshPro nodes (the Paragon degree, 'Immune'): projected like the crit text, fontSize / 10 world units
            // an em, scaled by their nodes (animators applied). Unity sorts them among the shots and effects like any renderer (real
            // vq_Dreadbloon_elite: True Sun God's blast covers 'Immune' at 1195, its order above 0, and lies under it at 595, below 0).
            let mut fx_texts: Vec<(i32, String, Rect, f32, [Color; 4], u32, u32, [f32; 4], f32)> = Vec::new();
            let mut fx_text_at = 0;
            macro_rules! draw_texts { ($under:expr) => {{
                while fx_texts.get(fx_text_at).is_some_and(|t| t.0 <= $under) {
                    let (key, text, rect, px, gradient, h_align, v_align, outline, near) = &fx_texts[fx_text_at];
                    fx_text_at += 1;
                    sprite_batch.flush();
                    if *key < i32::MAX && particles.any_under(*key + 1) {
                        particles.draw_under_text(*key, *near, fx_view!(), vh);
                    }
                    // (Laid out in the screen's points, so back from those through the camera.)
                    let f = render3d::map_frame(vw, vh);
                    let to_clip = Mat4::from_cols(
                        vec4(2.0 / f.w, 0.0, 0.0, 0.0),
                        vec4(0.0, -2.0 / f.h, 0.0, 0.0),
                        Vec4::ZERO,
                        vec4(-1.0 - 2.0 * f.x / f.w, 1.0 + 2.0 * f.y / f.h, 0.0, 1.0),
                    );
                    if let Some(h) = hud.as_ref() {
                        unsafe { get_internal_gl() }.quad_gl.push_model_matrix(cam.matrix().inverse() * to_clip);
                        h.effect_text(text, *rect, *px, *gradient, *h_align, *v_align, *outline);
                        unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
                    }
                }
            }}; }
            // The pops lie in their own sorting layer (13), order 0: over the effects and shots of the layers under it, under the
            // missiles and arcane blasts of OverlayEffects (real vq5_Bloonarius 900, 1350, 1380).
            let mut pops_drawn = false;
            macro_rules! draw_pops { () => {{
                pops_drawn = true;
                let tilt = 1.0 / tan60;
                sprite_batch.flush();
                if particles.any_under(particles::plain_key(13)) {
                    particles.draw_under(particles::plain_key(13), fx_view!(), vh);
                }
                // Pops: flipbook at the bloon's display position.
                // (The angle in the display's steps of 1/3 degree, as `shown_yaw`; Euler(60, 0, -angle): clockwise on screen.)
                if !game.pops.is_empty() {
                    // SECTION: pops, sniper shots (tracers)
                    let wait = first_looks.pop_wait() * particles.pop_wait() / 60.0;
                    for (p, size, roll, ..) in &game.pops {
                        particles.note(|| format!("P {} {} {} {size} {roll} {wait}", game.sim_elapsed, p[0], p[1]));
                    }
                    pops.extend(game.pops.drain(..).map(|(p, size, roll, ..)| (p, map_motion_clock + wait, size, -(roll * 3.0).floor() / 3.0)));
                }
                // (On the effects' clock: an Animator runs on game time and stands still in a pause.)
                // (Before its start by no more than the first one's load, `wait`; further off, the clock was set back.)
                pops.retain(|(_, t0, ..)| (-1.0..=pop_life).contains(&(map_motion_clock - t0)));
                // (Bloon.Damage's pop is a SpawnEffect of DisplayCategory Effect: Effects Scale sizes it,
                // 0 shows none; particles::display_scale.)
                let fx_k = particles::display_scale(adv.effects_scale, particles::CAT_EFFECT, false);
                // Batched per flipbook frame (one draw call per frame texture, not per pop).
                for k in (0..pop_frames.len()).filter(|_| fx_k > 0.0) {
                    let (t, w, h) = &pop_frames[k];
                    for (p, t0, size, roll) in &pops {
                        let age = map_motion_clock - t0;
                        if age < -1e-3 || age > pop_life || (((age + particles::FRAME_EPS) * pop_fps) as usize).min(pop_frames.len() - 1) != k {
                            continue;
                        }
                        let k = size * fx_k;
                        sprite_batch.billboard_rolled(t, p[0], p[1] - 20.0 * tilt, 20.0, w * k, h * k, *roll, [255; 4]);
                    }
                }
                sprite_batch.flush();
            }} }
            macro_rules! draw_shots { ($first:expr) => {{
            let tilt = 1.0 / tan60;
            // Mods' projectile tints. The tinted ones are drawn after the rest, so they don't split
            // the others' mesh instances; without any, the order is the list's.
            let proj_tints = if mod_visuals { mod_visual::projectile_tints(&game) } else { Default::default() };
            let tinted = game.projectiles.iter().filter(|p| proj_tints.contains_key(&p.uid)).take(if proj_tints.is_empty() { 0 } else { usize::MAX });
            // Settings > Accessibility > Effects Scale on projectile displays (DisplayCategory
            // Projectile, 16): Scene.PresentModels scales the display node, 0 hides it
            // (particles::display_scale).
            let proj_k = particles::display_scale(adv.effects_scale, particles::CAT_PROJECTILE, false);
            // Unity's order for the transparent sprites: sorting layer, then sortingOrder = the prefab's + 20 x
            // the entity's id (real renderer dumps, visual_look: 45 of 45 pairs in the order they were made).
            // Layers under "Bloons" (3) draw before the bloon sprites, the rest after.
            let sorting = proj_sorting(&root);
            let old_order = sorting.is_empty() || std::env::var_os("RRBTD6_NO_PROJSORT").is_some();
            // (By the look it has: Quincy's explosive arrow in Rapid Shot, real skin_Quincy_*_abilities 250, lies over its trail as the others.)
            // (Drawn before the towers' shadows: solid meshes in the "Default" layer.)
            let first = |p: &game::Projectile| !old_order && {
                let n = p.spec.pierce_sprites.len();
                let g = if n > 0 { p.spec.pierce_sprites.get((p.pierce.ceil() as usize).clamp(1, n) - 1) } else { proj_look.get(&p.uid).and_then(|l| l.as_ref()).or(p.spec.display.as_ref()) };
                g.and_then(|g| proj_index.get(g)).is_some_and(|n| matches!(proj_displays.get(n), Some(ProjDisplay::Mesh(m)) if m.solid()) && sorting.get(n).is_some_and(|s| s.layer == 0))
            };
            // (A mod's larger map: whole squads strew so many caltrops and spikes that the road turns grey, so only one
            // in three is drawn. Display only.)
            let crowd_litter = |p: &game::Projectile| {
                game::world::scale() != 1.0 && p.uid % 3 != 0 && p.spec.display.as_deref().is_some_and(|d| d == "8ab0e3fbb093a554d84a85e18fe2acac" || d == "a586129ee1639984fba17d9f8716afff")
            };
            let mut shots: Vec<(u8, i32, &game::Projectile)> = game.projectiles.iter().filter(|p| proj_tints.is_empty() || !proj_tints.contains_key(&p.uid)).filter(|p| first(p) == $first).filter(|p| !crowd_litter(p)).map(|p| {
                if old_order {
                    return (5, 0, p);
                }
                let n = p.spec.pierce_sprites.len();
                let g = if n > 0 { p.spec.pierce_sprites.get((p.pierce.ceil() as usize).clamp(1, n) - 1) } else { proj_look.get(&p.uid).and_then(|l| l.as_ref()).or(p.spec.display.as_ref()) };
                let n = g.and_then(|g| proj_index.get(g));
                let s = n.and_then(|n| sorting.get(n));
                let layer = s.map_or(0, |s| s.layer);
                // (Solid ones before everything see-through, effects included.)
                if layer >= 3 && n.is_some_and(|n| matches!(proj_displays.get(n), Some(ProjDisplay::Mesh(m)) if m.solid())) {
                    return (3, particles::layer_key(3), p);
                }
                (layer, particles::shot_key(layer as i32, p.uid as u64, s.map_or(0, |s| s.order as i32)), p)
            }).collect();
            // (Not by the shots' key, which starts over every so many of them: the 56 of va_WizardMonkey_paragon 840 lie oldest first.)
            shots.sort_by_key(|s| if risen.contains(&s.2.uid) { (s.0, particles::layer_key(s.0 as i32), s.2.uid) } else { (s.0, s.1, 0) });
            let under = shots.partition_point(|s| s.0 < 3);
            let mut bolts_drawn = $first;
            for over in [false, true] {
            if $first && over {
                break;
            }
            if over {
                if particles.any_low(i32::MAX) {
                    sprite_batch.flush();
                    particles.draw_low(i32::MAX, fx_view!(), vh);
                }
                sprite_batch.release();
            }
            let part = if over || $first { &shots[if $first { 0 } else { under }..] } else { &shots[..under] };
            for (key, p) in part.iter().map(|s| (s.1, s.2)).chain(tinted.clone().filter(|_| over && !$first).map(|p| (i32::MIN, p))) {
                if over && !bolts_drawn && key > particles::plain_key(5) {
                    bolts_drawn = true;
                    draw_bolts!();
                }
                if over && !$first && !pops_drawn && key > particles::plain_key(13) {
                    draw_pops!();
                }
                if over && !$first && key > i32::MIN {
                    draw_texts!(key - 1);
                }
                // Unity sorts shots and effects together by layer: first the effects of the layers under this shot's.
                if !over && !$first && !old_order && particles.any_low(key) {
                    sprite_batch.flush();
                    particles.draw_low(key, fx_view!(), vh);
                }
                if over && !old_order && particles.any_under(key) {
                    sprite_batch.flush();
                    particles.draw_under(key, fx_view!(), vh);
                }
                if proj_k <= 0.0 {
                    break;
                }
                if game.first_pass_spent(p) {
                    continue;
                }
                let Some(late) = shot_loads.lateness(p.uid) else { continue };
                let shot_age = (p.age - late).max(0.0);
                // (What moves it by itself, an Animator or a turning script, has had its first update by the first picture of a display that
                // had to load: real vb_Mermonkey_500, TentacleAttack at 5 .. 19 at ages 6 .. 20, there from age 2; vb_TackShooter_050, Blade's
                // turn 18 degrees, a step, further in 25 of 25.)
                let own_age = if late > 0.0 { shot_age + 1.0 } else { shot_age };
                let mod_tint = if proj_tints.is_empty() { None } else { proj_tints.get(&p.uid).copied() };
                // Display height 10 (HYPOTHESIS), tilt-corrected like bloons.
                let (x, z) = (p.pos[0], p.pos[1] - 10.0 * tilt);
                // SetSpriteFromPierceModel (spike piles; entry i shows i + 1 spikes). HYPOTHESIS
                // P-PIERCESPRITE: entry ceil(pierce left) - 1, clamped to the list (loopMode Clamp).
                let n = p.spec.pierce_sprites.len();
                // Avatar of Wrath's bolts look stronger as Wrath grows (weak / medium / epic).
                let wrath_display = p.spec.wrath.as_ref().and_then(|_| {
                    let o = game.towers.iter().position(|o| o.id == p.owner)?;
                    let (lvl, v) = game.wrath_level(o)?;
                    v.displays.get(lvl).cloned().flatten()
                });
                let display = if n > 0 {
                    let k = p.pierce.ceil() as usize;
                    p.spec.pierce_sprites.get(k.clamp(1, n) - 1)
                } else {
                    wrath_display.as_ref().or(proj_look.get(&p.uid).and_then(|l| l.as_ref())).or(p.spec.display.as_ref())
                };
                // Ring and explosion hits have no projectile graphic (drawn as bursts); "#empty" is
                // a display whose prefab is the game's empty placeholder (nothing drawn).
                if p.spec.link_radius || matches!(display.map(String::as_str), Some("" | "#empty")) {
                    continue;
                }
                // Landed spikes and bananas lie on the ground.
                // The display node stands at the projectile's own Position.z (real renderer dumps, visual_look: 45 displays,
                // from Caltrops at 0 to the Heli's shots at 254); a mod's camera keeps them low.
                let (y, z) = if !old_order && mod_pose.is_none() {
                    (p.shown_z(), p.pos[1] - p.shown_z() * tilt)
                } else if (n > 0 || p.spec.cash.is_some()) && p.vel == [0.0, 0.0] {
                    (1.0, p.pos[1] - tilt)
                } else {
                    (10.0, z)
                };
                // (The display node scaled about its position; popped when this projectile is done.)
                let proj_k = proj_k * p.look_scale();
                if proj_k <= 0.0 {
                    continue;
                }
                if proj_k != 1.0 {
                    sprite_batch.flush(); // (Sprites queued before are not this projectile's.)
                }
                let _scaled = render3d::ScaledAbout::new(render3d::gl(x, y, z), proj_k);
                // SECTION: projectiles drawn: heading, height, sprite or model
                // RotateModel spins the display (boomerangs) instead of facing the flight direction.
                let heading = game.spin_heading(p).or_else(|| game.track_heading(p)).or_else(|| game.rest_heading(p)).unwrap_or_else(|| p.vel[1].atan2(p.vel[0]));
                let heading = std::f32::consts::FRAC_PI_2 - game::shown_yaw(std::f32::consts::FRAC_PI_2 - heading);
                // A Paragon's shot at its display level (ParagonAssetSwapModel: Bomb's cluster
                // missiles, Glaive Dominus' glaives, Ascended Shadow's shurikens, the meteors), the
                // art from models/extra.
                let swapped = display
                    .and_then(|g| proj_index.get(g))
                    .and_then(|n| game.towers.iter().find(|o| o.id == p.owner).and_then(|o| game.paragon_display(o, n)))
                    .map(|sw| format!("extra:{sw}"));
                if let Some(key) = swapped.as_ref().filter(|k| !proj_tried.contains(*k)) {
                    proj_tried.insert(key.clone());
                    if let Some(d) = load_work::complete_asset(load_proj(root.join("models").join("extra").join(&key["extra:".len()..]))) {
                        proj_displays.insert(key.clone(), d);
                    }
                }
                // A Trophy Store projectile skin of the owner's (Snowballs, Pumpkins...): its display
                // from models/projectiles (trophy_cosmetics::TowerLooks).
                let skinned = if swapped.is_none() {
                    display.and_then(|g| proj_index.get(g)).and_then(|n| {
                        let o = game.towers.iter().find(|o| o.id == p.owner)?;
                        game.looks(game.look_of(o.id))?.shot(&game.tower_defs[o.def].0, game.look_set(o.def), n)
                    })
                } else {
                    None
                };
                if let Some(name) = skinned.as_ref().filter(|k| !proj_tried.contains(*k)) {
                    proj_tried.insert(name.clone());
                    if let Some(d) = load_work::complete_asset(load_proj(mod_assets::projectile(&root, name))) {
                        proj_displays.insert(name.clone(), d);
                    }
                }
                // P-TRAPFULLLOOK: a full Bloon Trap is another projectile with its own display (EatBloonModel.projectile: BloonTrapTrapFull,
                // XXLBloonTrapFull), an animated model in models/extra that loops its one clip from the fill on; a Trophy skin has its own
                // (the Vampire Hunter's coffins).
                if let Some(plain) = game.full_trap_display(p).and_then(|g| extra_index.get(g)).map(|n| n.trim_start_matches("extra/")) {
                    let skin = game.towers.iter().find(|o| o.id == p.owner).and_then(|o| {
                        game.looks(game.look_of(o.id))?.extra_shot(&game.tower_defs[o.def].0, game.look_set(o.def), plain)
                    });
                    let name = skin.as_deref().unwrap_or(plain);
                    if !extra_models.contains_key(name) {
                        extra_models.insert(name.to_owned(), prefetch.load(&root.join("models").join("extra").join(name)));
                    }
                    if let Some(m) = extra_models.get_mut(name).and_then(|m| m.as_mut()) {
                        let clip = m.idle_clip();
                        let full_for = p.eat_open.map_or(0, |(_, last)| game.sim_elapsed.saturating_sub(last));
                        if autotest.is_some() && std::env::var_os("RRBTD6_PROJ_ANIM_LOG").is_some() {
                            eprintln!("full-trap: {name} uid {} frames full {full_for} clip {}", p.uid, m.clip_name(clip));
                        }
                        sprite_batch.flush();
                        if mod_tint.is_some() {
                            anim::set_tint(mod_tint);
                        }
                        m.draw(&shaders, clip, (full_for as f32 + 1.0) / FPS, [x, y, z], std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                        if mod_tint.is_some() {
                            anim::set_tint(None);
                        }
                        continue;
                    }
                }
                let swapped = swapped.or(skinned);
                let chosen = swapped.as_ref().and_then(|k| proj_displays.get(k));
                // (The display's folder name: models/projectiles/<name>, or "extra:<name>".)
                let shown = if chosen.is_some() { swapped.as_ref() } else { display.and_then(|g| proj_index.get(g)) };
                match chosen.or_else(|| display.and_then(|g| proj_index.get(g)).and_then(|n| proj_displays.get(n))) {
                    // A plain sprite is a stand-in for a particle-only prefab: skipped when its
                    // real particle effect plays (real sprite prefabs load as Layers).
                    Some(ProjDisplay::Sprite { .. }) if display.and_then(|g| proj_index.get(g)).is_some_and(|n| proj_fx.contains_key(n)) => continue,
                    Some(ProjDisplay::Sprite { tex, w, h, pivot }) => {
                        render3d::flat_sprite_tinted(tex, x, y, z, *w, *h, *pivot, [heading.cos(), heading.sin()], mod_visual::multiply([255; 4], mod_tint));
                        continue;
                    }
                    // (Its effect draws the sprite: Ball Lightning had a second glass ball beside its own, real vt_Druid_500.)
                    Some(ProjDisplay::Layers(_)) if chosen.is_none() && shown.and_then(|n| proj_fx.get(n)).is_some_and(|fx| particles.draws_sprites(fx)) => continue,
                    Some(ProjDisplay::Layers(ls)) => {
                        draw_layers(ls, x, y, z, proj_k, heading, own_age / FPS, p.uid as u64, shot_loads.used(p.uid), mod_tint);
                        continue;
                    }
                    Some(ProjDisplay::Mesh(m)) => {
                        let heading = m.root_heading(own_age / FPS + shot_loads.before(p.uid)).unwrap_or(heading);
                        // (OffsetTowardsCamera on its mesh: the Banana Crate's 200, over the buildings.)
                        let raise = shown.and_then(|n| sorting.get(n.strip_prefix("extra:").unwrap_or(n))).and_then(|s| s.renderers.iter().find(|r| r.0 == 'm')).map_or(0.0, |r| r.1);
                        let (y, z) = (y + raise * TOWARDS_CAMERA[0], z - raise * TOWARDS_CAMERA[1]);
                        // Its Animator's states from when the display was made (Animator.Play on
                        // instantiation): export_model.state_chain's default state and exit-time
                        // transitions, baked by export_animated.py with RRBTD6_ANIM_TIMELINE.
                        // A random-start clip (PlayableAnimatorSimple randomStartTime: MOAB Mine) starts at a
                        // phase from the projectile's uid: the game's is Unity's own Random, another each run.
                        if let Some(name) = shown.filter(|n| !n.starts_with("extra:")) {
                            if !proj_anims.contains_key(name) {
                                let dir = mod_assets::projectile(&root, name).join("anim");
                                let mut m = dir.join("meta.json").is_file().then(|| load_work::complete_asset(anim::AnimModel::load(&dir))).flatten();
                                // (Parts with offsets of their own: the Ocean Guardian's tentacles stand before him, their base doesn't, real
                                // skin_ObynGreenfoot_ObynOceanGuardian_abilities 742; the Wall of Trees' top.)
                                if let (Some(m), Some(s)) = (m.as_mut(), sorting.get(name)) {
                                    let own: Vec<f32> = s.renderers.iter().filter(|r| r.0 == 'm').map(|r| r.1).collect();
                                    if own.iter().any(|r| *r != own[0]) && own.len() == m.part_count() {
                                        m.part_raise = own.iter().map(|r| r - own[0]).collect();
                                    }
                                }
                                proj_anims.insert(name.clone(), m);
                            }
                            if let Some(am) = proj_anims.get_mut(name).and_then(|a| a.as_mut()) {
                                let phase = (p.uid.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as f32 / (1u64 << 24) as f32;
                                // (An Animator has had its first update by the first picture of any display, one that is there already too: real
                                // va_Sauda_l20, SwordDash at 19 / 79 / 37 steps at ages 18 / 78 / 36, 4 of 4 later copies; va_Silas_l20's ice walls.)
                                if let Some((c, t)) = game.trap_state(p).and_then(|(s, n)| am.timeline_state(s, (n as f32 + 1.0) / FPS)).or_else(|| am.timeline_pose((shot_age + 1.0) / FPS, phase)) {
                                    // RRBTD6_PROJ_ANIM_LOG (autotest check): the pose's height range,
                                    // to compare with the baked clip frames.
                                    if autotest.is_some() && std::env::var_os("RRBTD6_PROJ_ANIM_LOG").is_some() {
                                        let (meshes, _) = am.meshes(c, t, [0.0; 3], 0.0, 0.0, false, None);
                                        let ys = meshes.iter().flat_map(|m| m.vertices.iter().map(|v| v.position.y));
                                        let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
                                        eprintln!("proj-anim: {name} uid {} age {:.4} clip {} t {:.4} y {:.4} {:.4}", p.uid, shot_age / FPS, am.clip_name(c), t, lo, hi);
                                    }
                                    sprite_batch.flush();
                                    if mod_tint.is_some() {
                                        anim::set_tint(mod_tint);
                                    }
                                    // (Its RadialShadow: Sauda's charge, Dan D's Berserk macaque.)
                                    render3d::set_shadows_over(map_split);
                                    am.draw_shadow([x, y, z], std::f32::consts::FRAC_PI_2 - heading);
                                    render3d::set_shadows_over(false);
                                    am.draw(&shaders, c, t, [x, y, z], std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                                    if mod_tint.is_some() {
                                        anim::set_tint(None);
                                    }
                                    continue;
                                }
                            }
                        }
                        // (Scaled here, not by `_scaled`: the instancer has a matrix of its own.)
                        if mod_tint.is_none() && risen.contains(&p.uid) {
                            let posed = m.posed_meshes([x, y, z], std::f32::consts::FRAC_PI_2 - heading, own_age / FPS, shot_loads.before(p.uid), look_chance(p.uid as u64, 0), shot_loads.used(p.uid), proj_k);
                            if let (Some((body, lines)), Some(inst)) = (posed, instancer.as_mut()) {
                                sprite_batch.flush();
                                inst.model = Mat4::IDENTITY;
                                inst.push_posed(body, lines);
                                inst.flush_blimps(&mut HashMap::default(), &shaders, 0.0, outline_scale, world_viewport);
                                continue;
                            }
                        }
                        // (Its prefab's tweens play from when it was made: the pineapple's fall.)
                        match mod_tint {
                            Some(_) => m.draw_posed([x, y, z], std::f32::consts::FRAC_PI_2 - heading, own_age / FPS, shot_loads.before(p.uid), look_chance(p.uid as u64, 0), shot_loads.used(p.uid), &mut scratch, mod_tint),
                            None => m.draw_at_aged([x, y, z], std::f32::consts::FRAC_PI_2 - heading, own_age / FPS, shot_loads.before(p.uid), look_chance(p.uid as u64, 0), shot_loads.used(p.uid), &mut scratch),
                        }
                        continue;
                    }
                    // A particle-only prefab (Wall of Fire): its own particle effect is all the game
                    // draws.
                    None if display.is_some_and(|g| proj_index.get(g).is_some_and(|n| proj_fx.contains_key(n)) || mod_assets::effect(g).is_some()) => continue,
                    // (A particle-only area projectile without an exported effect draws nothing, as in the game;
                    // a scan of 24 towers x 3 paths found none, so the old fiery-disc stand-in is gone.)
                    None => {}
                }
                let at = render3d::gl(x, y, z);
                let dir = render3d::gl(p.vel[0], 0.0, p.vel[1]);
                match &dart {
                    Some((m, axis)) => render3d::draw_oriented(m, *axis, at, dir, 1.0, mod_tint),
                    None => {
                        let v = vec2(p.vel[0], p.vel[1]).normalize_or_zero() * 5.0;
                        draw_line_3d(render3d::gl(p.pos[0] - v.x, 10.0, p.pos[1] - v.y), render3d::gl(p.pos[0] + v.x, 10.0, p.pos[1] + v.y), BLACK);
                    }
                }
            }
            }
            if !bolts_drawn {
                draw_bolts!();
            }
            }}; }
            draw_shots!(true);
            frame_parts::tag("towers");
            render3d::set_shadows_over(map_split);
            anim::clear_shadows();
            for t in &game.towers {
                if hidden(t) {
                    continue;
                }
                let (key,_)=model_keys(&game,t,&tier_index[t.def]);
                if let Some(a) = &t.air {
                    let m = air_display(&game, t, a.rm_emit_both);
                    if let Some(m) = m.and_then(|m| air_models.get(m)).and_then(|m| m.as_ref()) {
                        m.draw_shadow([a.pos[0], 0.0, a.pos[1]], heli_yaw(a));
                    }
                }
                if let Some(m) = game.tier_of(t).and_then(|tr| tr.hover.as_ref()).and_then(|s| s.display.as_ref()) {
                    let (pos, _, heading) = hover_pose(t);
                    if let Some(m) = air_models.get(m).and_then(|m| m.as_ref()) {
                        m.draw_shadow([pos[0], 0.0, pos[1]], std::f32::consts::PI - heading.to_radians());
                    }
                }
                if let Some(s) = t.sub.as_ref().filter(|s| !s.spec.squad) {
                    // (Tower.Suspend: at scale 0 until it is back.)
                    let base = game.sub_base(t).filter(|b| !t.suspended && sub_models.get(b).is_some_and(|m| m.is_some())).or(s.spec.base.clone().filter(|_| !t.suspended));
                    if let Some(m) = base.and_then(|b| sub_models.get(&b)).and_then(|m| m.as_ref()) {
                        m.draw_shadow([t.pos[0], 0.0, t.pos[1]], t.sub_base.map_or(std::f32::consts::PI, |r| game::shown_yaw((180.0 - r).to_radians())));
                    }
                    continue;
                }
                let look = t.morph.as_ref().and_then(|m| m.1.as_ref()).or(t.look.as_ref().map(|l| &l.0)).or(game.fan_display(t));
                let fan_model = look.and_then(|m| fan_models.get(m)).and_then(|m| m.as_ref());
                let model = tier_index[t.def].get(&key).and_then(|dir| tier_anims.get(&(t.def, dir.clone()))).and_then(|m| m.as_ref());
                // Same body-rotation rules as the draw loop: a tower that stays facing front keeps its front shadow.
                // So does a tower none of whose attacks turns it any more (Prince of Darkness after
                // a 0-0-4 that aimed: owner, the real one faces front once bought).
                let fixed_base = (attack_index[t.def].contains_key(&key)
                    && game.tier_of(t).is_some_and(|tr| !tr.attacks.is_empty() && tr.attacks.iter().all(|a| !a.turn_body && !a.face_middle)))
                    || game.tier_of(t).is_some_and(|tr| !tr.attacks.is_empty() && !tr.attacks.iter().any(|a| (a.rotate && a.turn_body) || a.face_middle || a.rotate_always));
                let has_hover = t.hover.is_some() || game.tier_of(t).is_some_and(|tr| tr.hover.is_some());
                let yaw = if let Some(hull) = hull_yaw(&game, t) { hull } else if t.air.is_some() || has_hover || fixed_base { std::f32::consts::PI } else { game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, t)) };
                if let Some(m) = fan_model.or(model).or(tower_anims[t.def].as_ref()) {
                    m.draw_shadow([t.pos[0], 0.0, t.pos[1]], yaw);
                }
                // An attack's display is a prefab of its own with its own RadialShadow (Dartling's gunner on its swivel base, Super Monkey's
                // Tech Terror arms, Psi): it lies under the display, turned with it. RRBTD6_NO_ATTACKSHADOW: the body's alone.
                static NO_ATTACK_SHADOW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                if !*NO_ATTACK_SHADOW.get_or_init(|| std::env::var_os("RRBTD6_NO_ATTACKSHADOW").is_some()) {
                    for (dir, off, ai) in attack_displays(&attack_index[t.def], &key) {
                        let attack = game.tier_of(t).and_then(|tr| tr.attacks.get(*ai));
                        // (A spell's display stands at scale 0 until the spell runs.)
                        if attack.is_some_and(|a| a.spell && !game.corvus_attack_on(game.towers.iter().position(|x| x.id == t.id).unwrap_or(0), &a.model_name)) { continue; }
                        let Some(m) = tier_anims.get(&(t.def, dir.clone())).and_then(|m| m.as_ref()) else { continue };
                        let aim = attack_display_yaw(&game, t, *ai, yaw);
                        let (s, c) = aim.sin_cos();
                        let mut p = [t.pos[0] + off[0] * c + off[2] * s, t.pos[1] - off[0] * s + off[2] * c];
                        if let Some((tr, [ox, oy, _, _])) = game.tier_of(t).and_then(|tr| attack.and_then(|a| Some((tr, a.offset_rot?)))) {
                            let (s, c) = if tr.base_rotation { yaw } else { std::f32::consts::PI }.sin_cos();
                            p = [p[0] - ox * c + oy * s, p[1] + ox * s + oy * c];
                        }
                        m.draw_display_shadow([p[0], 0.0, p[1]], aim);
                    }
                }
            }
            // SECTION: placement ghost, shadows, range circles
            // Tower Placement Snapping's ghost (InputManager.towerSnappingGraphics, a second copy of
            // the tower in hand: UpdateSnappingGraphicPosition @0x180dbf170) at lastValidPosition
            // while the tower is on an invalid spot.
            let snap_ghost = placing
                .filter(|&def| hand.entered && adv.tower_snapping && snapping_on() && !spot_free(&game, coop_runtime.as_ref(), def, placing_insta, hand.at))
                .and(hand.last_valid);
            if let Some(runtime) = &coop_runtime {
                for p in &runtime.pending_places {
                    let model = in_hand(&game, &tier_index[p.def], p.def, p.insta).and_then(|dir| tier_anims.get(&(p.def, dir.clone()))).and_then(|m| m.as_ref());
                    if let Some(m) = model.or(tower_anims[p.def].as_ref()) {
                        m.draw_shadow([p.at[0], 0.0, p.at[1]], std::f32::consts::PI);
                    }
                }
            }
            let in_hand_now = placing.filter(|_| hand.entered).map(|def| game.in_hand(def, hand.at)).unwrap_or_default();
            // The buffs a tower in hand would have at its spot, and the towers lit up for it (InputManager.inPlacementMode: a tower, hero,
            // Insta or power tower, Redeploy's and Darkshift's moved one).
            let to_place = placing.filter(|_| hand.entered).map(|def| game::InHand { def, tiers: placing_insta.unwrap_or_default(), moved: None, at: hand.at })
                .or_else(|| {
                    let moved = redeploy_pick.or_else(|| ability_tower.filter(|_| ability_pick.as_deref() == Some("Darkshift"))).and_then(|id| game.towers.iter().position(|t| t.id == id));
                    let (def, moved) = match moved.filter(|&t| ability_pick.is_some() && t < game.towers.len()) {
                        Some(t) => (game.towers[t].def, Some(t)),
                        None => (game.power_tower_def(power_pick.as_ref()?)?, None),
                    };
                    in_map.then_some(game::InHand { def, tiers: [0; 3], moved, at: mouse_world })
                });
            let buffs_in_hand = to_place.map(|h| game.buffs_in_hand(h));
            let snap_one = snap_ghost.filter(|_| in_hand_now.len() == 1);
            for (def, tiers, place_at) in in_hand_now.iter().cloned() {
                let in_hand=if in_hand_now.len()==1 { in_hand(&game,&tier_index[def],def,placing_insta) } else { tier_index[def].get(&tiers).or(tier_index[def].get("100")) };
                let model=in_hand.and_then(|dir|tier_anims.get(&(def,dir.clone()))).and_then(|m|m.as_ref());
                if let Some(m) = model.or(tower_anims[def].as_ref()) {
                    m.draw_shadow([place_at[0], 0.0, place_at[1]], std::f32::consts::PI);
                    if let Some(g) = snap_one {
                        m.draw_shadow([g[0], 0.0, g[1]], std::f32::consts::PI);
                    }
                }
            }
            // Co-op: while a tower is being placed, the division's placement areas lie on the
            // ground (Scene's CoopAreaProjectYours: the CoopYourArea texture's green at 153/255;
            // the others' CoopAreaProject: the range's own material, RangeTexture, at uv 0, its invalid
            // red; CoopWhiteLine edges, LineRenderer width 2.468, texture alpha 128 times
            // _Color 0.6745), fading in over MPB_LerpFloatOnEnable's 0.25 s (_Alpha).
            if placing.is_some() && coop_area_hint_until.take().is_some() {
                if let Some(h) = hud.as_mut() { h.helper.set("", -1.0); }
            }
            coop_area_fade = if placing.is_some() || coop_area_hint_until.is_some_and(|u| get_time() < u) {
                Some(coop_area_fade.unwrap_or_else(get_time))
            } else {
                coop_area_hint_until = None;
                None
            };
            if let (Some(since), Some(areas)) = (coop_area_fade, game.coop_areas.as_ref().filter(|_| coop_runtime.is_some())) {
                let k = ((get_time() - since) / 0.25).clamp(0.0, 1.0) as f32;
                let me = front.coop_slot();
                for a in &areas.areas {
                    let Some(poly) = a.polygons.first() else { continue };
                    let fill = if a.owner.is_none_or(|o| o == me) { Color::from_rgba(49, 255, 101, 153) } else { Color::from_rgba(255, 9, 8, 89) };
                    render3d::ground_polygon(poly, 0.55, Color::new(fill.r, fill.g, fill.b, fill.a * k));
                    let line = Color::new(1.0, 1.0, 1.0, 128.0 / 255.0 * 0.6745 * k);
                    for i in 0..poly.len() {
                        render3d::flat_segment(poly[i], poly[(i + 1) % poly.len()], 0.58, 2.468, line, line);
                    }
                }
            }
            // Range circles lie on the ground, under props, towers and bloons (in the Accessibility style); their rims come over the towers (`range_rims`).
            render3d::RANGE_STYLE.store(adv.range_circle.min(3), std::sync::atomic::Ordering::Relaxed);
            if let Some(runtime) = &coop_runtime {
                for p in &runtime.pending_places {
                    placement_range(&game, p.def, p.insta, p.at, true);
                }
            }
            if let (Some(def), true) = (placing, hand.entered) {
                let ok = spot_free(&game, coop_runtime.as_ref(), def, placing_insta, hand.at);
                placement_range(&game, def, placing_insta, hand.at, ok);
            }
            // (InputManager.UpdateRangeMeshes: the selected tower's, and the one the button is held on.)
            let pressed_on = match selecting.hovered { Some(game::Pick::Tower(t)) if t < game.towers.len() => Some(t), _ => None };
            // (SelectPointInput.Update @0x180e10b10 and SelectMultiPointInput.Update @0x180e0f0e0 hover the tower whose spot must be in range.)
            let aimed_from = picking.filter(|&t| game.point_in_range_only(t)).or(pet_pick.and_then(|(id, _)| game.towers.iter().position(|t| t.id == id)));
            let mut circle_children: Vec<usize> = Vec::new();
            for t in selected.into_iter().chain(pressed_on.or(aimed_from).filter(|&t| Some(t) != selected)) {
                let p = game.attack_pos(t);
                let r = game.range(t);
                render3d::range_display(p, r, true, &range_mesh::shape(game.areas(), p, game.stand_z_of(t, p), r, game.range_through(t), game.is_global(t)));
                // (A Mermonkey's Trance Totem shows its own too.)
                for c in game.circle_children(t) {
                    let (p, r) = (game.attack_pos(c), game.range(c));
                    render3d::range_display(p, r, true, &range_mesh::shape(game.areas(), p, game.stand_z_of(c, p), r, game.range_through(c), game.is_global(c)));
                    circle_children.push(c);
                }
            }
            render3d::set_shadows_over(false);
            if let (Some(m), true) = (&map_model, map_split) {
                frame_parts::tag("map");
                let big = game::world::scale();
                let through = |by: f32| wide_view::shrunk(&cam, by, view_rt.as_ref().filter(|_| scaled).map(|r| r.0.clone()), world_viewport);
                if big != 1.0 { set_camera(&through(big)); }
                m.draw_map(world_viewport, Some(false));
                if big != 1.0 { set_camera(&through(1.0)); }
                frame_parts::tag("towers");
            }
            // The texts on the map's signs and clocks, over the map and under the towers.
            if let (Some(h), false) = (hud.as_ref(), map_texts.is_empty()) {
                let big = game::world::scale();
                let through = |by: f32| wide_view::shrunk(&cam, by, view_rt.as_ref().filter(|_| scaled).map(|r| r.0.clone()), world_viewport);
                let seen = through(big);
                if big != 1.0 { set_camera(&seen); }
                map_texts::draw(&map_texts, &h.fonts, if big != 1.0 { seen.matrix() } else { cam.matrix() }, vec2(vw, vh), map_motion_clock, |id| game.gizmo_seconds(id));
                if big != 1.0 { set_camera(&through(1.0)); }
            }
            model_poses.clear();
            spell_hidden.clear();
            // Co-op: another player's towers wear their props and pets
            // (CosmeticHelper.ApplyCoopPlayerCosmeticsToTowerModel; coop PlayerProfile.trophies).
            let other_looks: Vec<(u8, std::sync::Arc<std::collections::HashMap<String, Vec<trophy_cosmetics::TowerProp>>>, std::sync::Arc<std::collections::HashMap<String, pets::PetDef>>)> =
                match (&coop_runtime, &coop_config) {
                    (Some(_), Some(cfg)) => cfg.room.players.iter().filter(|p| p.slot != front.coop_slot())
                        .map(|p| { let (a, b) = trophy_cosmetics::player_tower_cosmetics(&root, &p.profile.trophies); (p.slot, a, b) }).collect(),
                    _ => Vec::new(),
                };
            let tower_owner: HashMap<u64, u8> = coop_runtime.as_ref().map(|r| r.replica.owners.iter().map(|(k, v)| (*k, *v)).collect()).unwrap_or_default();
            let local_props = trophy_cosmetics::tower_props(&root);
            let props_for = |id: u64| tower_owner.get(&id).and_then(|s| other_looks.iter().find(|l| l.0 == *s)).map_or(local_props.clone(), |l| l.1.clone());
            anim::gather_models();
            // SECTION: each tower drawn: size, owner's outline, mod looks
            for (ti, t) in game.towers.iter().enumerate() {
                if hidden(t) || revealing(t) {
                    continue;
                }
                // (The display's elapsed starts when the display is made. A tower placed at the match's start (a recording's pre-placed
                // ones) has it from the first frame the game shows, 19: the pads' lights in the recorded pictures come on at frames 319, 177
                // (period 60) after that, base_05 / t3_15 / base_06.)
                anim::set_toggle_clock(Some(game.sim_elapsed.saturating_sub(t.placed_elapsed.max(visual_start.map_or(19, |s| s as _))) as f32 / 60.0));
                if mod_visuals {
                    anim::set_tint(mod_visual::tint(&game, mod_refs::TOWER, t.id, &t.mod_data));
                }
                let own_size = game.tier_of(t).and_then(|x| x.display_scale).unwrap_or(1.0);
                anim::set_display_scale(adv.tower_scale * game::world::monkey_size() * own_size);
                let (key,top_key)=model_keys(&game,t,&tier_index[t.def]);
                // A Heli's pad keeps its placement facing; the Heli itself turns.
                // A base under turning attack models (Sun Temple, True Sun God, Dartling pads)
                // whose attacks never turn the tower keeps the placement facing, whatever an
                // earlier tier (Sun Avatar) left it at.
                // So does a tower none of whose attacks turns it any more (Prince of Darkness after
                // a 0-0-4 that aimed: owner, the real one faces front once bought).
                let fixed_base = (attack_index[t.def].contains_key(&key)
                    && game.tier_of(t).is_some_and(|tr| !tr.attacks.is_empty() && tr.attacks.iter().all(|a| !a.turn_body && !a.face_middle)))
                    || game.tier_of(t).is_some_and(|tr| !tr.attacks.is_empty() && !tr.attacks.iter().any(|a| (a.rotate && a.turn_body) || a.face_middle || a.rotate_always));
                let has_hover = t.hover.is_some() || game.tier_of(t).is_some_and(|tr| tr.hover.is_some());
                let yaw = if let Some(hull) = hull_yaw(&game, t) { hull } else if t.air.is_some() || has_hover || fixed_base { std::f32::consts::PI } else { game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, t)) };
                // Blink ~every 4 s for 0.12 s, phase-shifted per tower.
                // EyesBlink (VERIFIED-DISASM 58.2 @0x18186e540, @0x18186e440): shut for 6 frames, Random.Range(300, 700) frames from one blink
                // to the next (its frames are drawn ones, taken as 60 a second here).
                let blink = particles::visual_seed().is_none() && {
                    let now = get_time();
                    let wait = || rand::gen_range(300, 700) as f64 / 60.0;
                    let next = blinks.entry(t.id).or_insert_with(|| now + wait());
                    if now >= *next + 0.1 {
                        *next = now.max(*next + wait());
                    }
                    now >= *next
                };
                // A submerged Sub sinks by SubmergeModel.submergeDepth.
                let sink = match game.tier_of(t).and_then(|tr| tr.submerge.as_ref()) {
                    Some(sm) => {
                        // (currZ: from the surface to the depth and back, submergeSpeed units a second.)
                        let e = sub_sink.entry(t.id).or_insert((t.submerged, 0.0, game.sim_elapsed));
                        let step = game.sim_elapsed.saturating_sub(e.2) as f32 / FPS * if sm.speed > 0.0 { sm.speed } else { 1e6 };
                        e.1 = if t.submerged { (e.1 + step).min(sm.depth) } else { (e.1 - step).max(0.0) };
                        e.2 = game.sim_elapsed;
                        if e.0 != t.submerged {
                            e.0 = t.submerged;
                            if let Some((fx, k)) = if t.submerged { &sm.down_fx } else { &sm.up_fx } {
                                particles.spawn_sim(fx, [t.pos[0], 0.0, t.pos[1]], *k, 0.0, None);
                            }
                        }
                        e.1
                    }
                    None => game.water_drop(ti),
                };
                // Towers on a ship's deck stand at the deck's height, a hero on a temple a little up: on the same spot of the screen, as
                // everything the game shows at a height.
                let up = game.drawn_z(t);
                let pos = [t.pos[0], up - sink, t.pos[1] - up / tan60];
                let sel_outline = (selected == Some(ti) || pressed_on == Some(ti) || circle_children.contains(&ti)
                    || buffs_in_hand.as_ref().is_some_and(|b| b.1.contains(&ti))).then_some([255u8; 4]);
                // The displays' own animation clock: the game's time since the tower was made.
                // (At its first frame the step after the placement, as the placement clip: real vb_* idles of 5 towers before their first throw.)
                // (Its Animator has made one step in the display's first picture: the real vb_ scenes of 14 towers whose idle nothing has
                // interrupted since they were placed.)
                let anim_now = (game.sim_elapsed.saturating_sub(t.placed_elapsed) + 1) as f32 / FPS;
                // SECTION: each tower drawn: planes and helicopters (AirUnit)
                let mut flown = false;
                if let Some(a) = &t.air {
                    // P-HELIHEIGHT: the Heli's display hovers at 250 (HeliMovement z, recording vis_heli_pos; the sim keeps 40 + its
                    // own changes, so only the drawn height is raised by the 210 between), moved back along the camera tilt like
                    // the MOABs so it shows over its sim position. The tilt shift cancels the height; it decides depth against
                    // the blimps (120) and bloons (20).
                    // (A temple's planes fly at 250 whatever it stands on: real vq5_ scenes of four bosses, a Sun God at 100, all planes
                    // at 250 from picture 270 to 5370.)
                    let h = a.height + HELI_DISPLAY_RAISE;
                    let ap = [a.pos[0], h, a.pos[1] - h / tan60];
                    let m = air_display(&game, t, a.rm_emit_both);
                    let air_disp = m;
                    // (A summoned flyer's model comes from the display factory too, as a hover's below: real skin_Etienne_BookWyrmEtienne_abilities
                    // and ..._ETnEtienne_abilities, the Drone Swarm's drones not there in the step after the cast, there 2 steps later.)
                    if let (Some(s), Some(name)) = (&t.sub, m.as_ref()) {
                        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                        if !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_AIRLOAD").is_some()) && particles.display_age(t.id | 1 << 61, name, s.age).is_none() {
                            continue;
                        }
                    }
                    let mut carries = None;
                    // (Its own states, where the data has them.)
                    let own = game.tier_of(t).is_some_and(|tr| tr.attacks.iter().flat_map(|a| &a.weapons).any(|w| w.air_anim.is_some_and(|n| n >= 1)));
                    let (air_log, air_state) = if own { (&t.air_log, t.air_state) } else { (&t.anim_log, t.anim_state) };
                    match m.and_then(|m| air_models.get_mut(m)).and_then(|m| m.as_mut()) {
                        Some(m) => {
                            // (A comparison with a recording, RRBTD6_VISUAL_START: a beast that stood before its first picture is made then.)
                            let made = if t.sub.is_some() { t.placed_elapsed.max(visual_start.map_or(0, |v| v as _)) } else { t.placed_elapsed };
                            let anim_now = (game.sim_elapsed.saturating_sub(made) + 1) as f32 / FPS;
                            // Its MonkeyAnimationController is a tower's: the placement clip plays over the first shots, and a shot that
                            // comes while the attack clip runs starts it again from its end, or at once where the state lets itself in
                            // (real vb_HeliPilot_000: Placement to step 25 though it fires from 12 on).
                            let shown = t.show.as_ref().and_then(|(name, at)| m.clip_named(name).filter(|&c| *at < m.clip_end(c)).map(|c| (c, at.max(0.0))))
                                // (A Beast Handler's bird: placement state 4, a step behind its handler's own clip, until its first snatch, real vt_BeastHandler_005.)
                                .or_else(|| {
                                    let at = (game.sim_elapsed.saturating_sub(made + 1)) as f32 / FPS;
                                    m.bird_placement().or_else(|| m.drone_start()).filter(|&c| t.sub.is_some() && t.show.is_none() && at < m.clip_duration(c) && t.attack_t >= at).map(|c| (c, at))
                                });
                            let attack = m.attack_clip().or_else(|| m.pet_attack_clip()).filter(|_| t.attack_t < f32::MAX && shown.is_none() && !(own && air_log.is_empty()));
                            let pk = t.id | 1 << 63;
                            let phase = attack.map(|c| {
                                let dur = m.clip_duration(c);
                                let (p, pending) = match attack_phase.get(&pk).copied() {
                                    Some((ph, last, pending)) if t.attack_t >= last => (ph + (t.attack_t - last), pending),
                                    Some(_) if air_state >= 1 && m.state_interrupts(air_state, air_state) => (t.attack_t, false),
                                    Some((ph, _, _)) if ph < dur => (ph + t.attack_t, true),
                                    _ => (t.attack_t, false),
                                };
                                if p >= dur && pending { (p - dur, t.attack_t, false) } else { (p, t.attack_t, pending) }
                            });
                            match phase {
                                // (A throw during the placement is lost, as a tower's.)
                                _ if shown.is_some() => { attack_phase.insert(pk, (f32::MAX, t.attack_t, false)); }
                                Some(p) => { attack_phase.insert(pk, p); }
                                None => { attack_phase.remove(&pk); }
                            }
                            let states = m.has_states() && !air_log.is_empty();
                            let ever = t.show.as_ref().and_then(|(name, at)| Some((m.clip_named(name)?, *at)));
                            let playing = states.then(|| m.playing(air_log, game.sim_elapsed, ever)).flatten();
                            let mut pick = anim::IdlePick::of(idle_picks.get(&(t.id, 5)), t.tiers);
                            let one_off = match (shown, attack, phase) {
                                _ if states => playing,
                                (Some(s), ..) => Some(s),
                                (None, Some(c), Some(p)) if p.0 < m.clip_duration(c) => Some((c, p.0)),
                                _ => None,
                            };
                            let clip = match one_off {
                                Some(c) => {
                                    pick.busy = true;
                                    c
                                }
                                // (A tower's idle: from the end of what played before.)
                                None if m.has_states() => {
                                    let since = air_log.last().map_or(f32::MAX, |e| game.sim_elapsed.saturating_sub(e.0) as f32 / FPS);
                                    m.idle_pose(!air_log.is_empty(), since, anim_now, &mut pick)
                                }
                                // (Its Animator plays from when the display was made, on the game's clock; after a one-off its entry
                                // state starts anew: a Pouakai's Hover at 0 as its Snatch ends, real vt_BeastHandler_005.)
                                None => {
                                    if pick.busy {
                                        (pick.busy, pick.start) = (false, anim_now);
                                    }
                                    (m.idle_clip(), anim_now - pick.start)
                                }
                            };
                            idle_picks.insert((t.id, 5), pick);
                            let clip = m.spirit_pose(air_log, game.sim_elapsed, t.placed_elapsed, ever, t.id).unwrap_or(clip);
                            if let Some(dn) = air_disp {
                                let made = match air_made.get(&t.id) {
                                    Some((n, at)) if n == dn => *at,
                                    old => {
                                        let age = if old.is_none() { game.sim_elapsed.saturating_sub(t.placed_elapsed) as f32 / FPS } else { 0.0 };
                                        air_made.insert(t.id, (dn.clone(), map_motion_clock - age));
                                        map_motion_clock - age
                                    }
                                };
                                anim::set_spin_age(Some(map_motion_clock - made));
                                if m.has_triggered() {
                                    let moves = air_moves.entry(t.id).or_insert_with(|| (made, Default::default()));
                                    if moves.0 != made {
                                        *moves = (made, Default::default());
                                    }
                                    m.run_triggers(&mut moves.1, &t.air_triggers, game.sim_elapsed);
                                }
                            }
                            // PathMovement's bank and take-off pitch / scale (planes; a Heli has none).
                            m.tilt = Some((a.pitch.to_radians(), a.bank.to_radians(), a.scale));
                            let mut yaw = heli_yaw(a);
                            if let Some((v, deg)) = game.flyer_lean(ti) {
                                let (tilt, turned) = lean_tilt(v, deg, std::f32::consts::FRAC_PI_2 - a.angle);
                                (m.tilt, yaw) = (Some(tilt), turned);
                            }
                            particles.note(|| format!("A {} {} {} {} {} {:?} {}", game.sim_elapsed, t.id, ap[0], ap[1], ap[2], m.tilt.map(|t| (t.0.to_degrees(), t.1.to_degrees())), yaw.to_degrees()).replace(", ", ","));
                            m.draw(&shaders, clip.0, clip.1, ap, yaw, outline_scale, false, sel_outline);
                            anim::set_spin_age(None);
                            m.triggered.clear();
                            carries = Some((m.tilt, yaw));
                            flown = true;
                            // Its display's particle systems (the SkyShredder's smoke trails...), as a hover's, banked and scaled with
                            // it (real vb_SuperMonkey_500: the taking off golden plane's smoke at 0.7 x its 0.573).
                            if let Some(dn) = air_disp {
                                let mut has = |name: &str| *hover_fx_ok.entry(name.to_string()).or_insert_with(|| crate::packed::exists(&root.join("effects").join(name).join("effect.json")));
                                // (The Goliath Doomship's level 4 and 5 are exported with the tower's looks: tier_MonkeyAce_GoliathDoomshipLvl5.)
                                let (air, tier) = (format!("air_{dn}"), format!("tier_{}_{dn}", game.tower_defs[t.def].0));
                                let name = if !has(&air) && has(&tier) { tier } else { air };
                                let ok = has(&name);
                                // (The plane it was before took its smoke with it: real vi_ParagonAce, no SkyShredder's from 130 on.)
                                if let Some((old, _)) = hover_fx.get(&t.id).filter(|x| !ok && x.1 != name) {
                                    particles.kill(*old);
                                    hover_fx.remove(&t.id);
                                }
                                if ok {
                                    if hover_fx.get(&t.id).map(|x| &x.1) != Some(&name) {
                                        if let Some((old, _)) = hover_fx.remove(&t.id) {
                                            particles.kill(old);
                                        }
                                        fx_tag += 1;
                                        if particles.spawn_tagged(&name, ap, fx_tag) {
                                            particles.set_category(fx_tag, particles::CAT_TOWER);
                                            hover_fx.insert(t.id, (fx_tag, name));
                                        }
                                    }
                                    if let Some(&(tag, _)) = hover_fx.get(&t.id) {
                                        if m.has_attach() {
                                            particles.set_attach(tag, ap, yaw, &m.attach_mats(clip.0, clip.1));
                                        } else {
                                            particles.set_pos(tag, ap);
                                            particles.set_scale(tag, a.scale);
                                        }
                                    }
                                }
                            }
                            m.tilt = None;
                        }
                        None => draw_cube(render3d::gl(ap[0], ap[1], ap[2]), vec3(8.0, 4.0, 8.0), None, GRAY),
                    }
                    // (An Etienne drone's light: a display of its own on the same transform; its Animator waits, nothing sets its state.)
                    if let (Some((tilt, yaw)), Some(l)) = (carries, game.drone_light(ti).and_then(|n| air_models.get_mut(n)).and_then(|l| l.as_mut())) {
                        l.tilt = tilt;
                        let c = l.idle_clip();
                        l.draw(&shaders, c, 0.0, ap, yaw, outline_scale, false, None);
                    }
                }
                if let Some(m) = game.tier_of(t).and_then(|tr| tr.hover.as_ref()).and_then(|s| s.display.as_ref()) {
                    let (pos, h, heading) = hover_pose(t);
                    let ap = [pos[0], h, pos[1] - h / tan60];
                    // (Its bank comes with a whole rotation, not the table's: real vb_Bloonscrapper_005, 161.75 and 156.5 degrees.)
                    let hv_yaw = std::f32::consts::PI - heading.to_radians();
                    let hv_yaw = if t.hover.as_ref().is_some_and(|hv| hv.tilt != 0.0) { hv_yaw } else { game::shown_yaw(hv_yaw) };
                    match air_models.get_mut(m).and_then(|am| am.as_mut()) {
                        Some(am) => {
                            // (Its Animator from its last throw: real vb_Bloonscrapper_005, VehicleAttack 0.25 s in at step 16, 0.017 at 40.)
                            let ever = t.show.as_ref().and_then(|(name, at)| Some((am.clip_named(name)?, *at)));
                            let playing = (am.has_states() && !t.anim_log.is_empty()).then(|| am.playing(&t.anim_log, game.sim_elapsed, ever)).flatten();
                            // (Its idle begins at the end of what played before, as a tower's, and anew on another display: real va_Etienne_l20's
                            // drones, DroneIdle at 4 of 270 and 8 of 480; Rosalia's flight boost gun.)
                            let mut pick = anim::IdlePick::of(idle_picks.get(&(t.id, 6)), t.tiers);
                            match hover_shown.get(&t.id) {
                                Some(n) if n == m => {}
                                old => {
                                    if old.is_some() { pick = am.idle_since(anim_now, t.tiers); }
                                    hover_shown.insert(t.id, m.clone());
                                }
                            }
                            let (c, at) = match playing {
                                Some(p) => {
                                    pick.busy = true;
                                    p
                                }
                                None if am.has_states() && !t.anim_log.is_empty() => {
                                    let since = t.anim_log.last().map_or(f32::MAX, |e| game.sim_elapsed.saturating_sub(e.0) as f32 / FPS);
                                    am.idle_pose(true, since, anim_now, &mut pick)
                                }
                                None => (am.state_clip(t.anim_state).unwrap_or_else(|| am.idle_clip()), anim_now - pick.start),
                            };
                            idle_picks.insert((t.id, 6), pick);
                            model_poses.insert((t.id, m.clone()), (c, at, ap, hv_yaw));
                            // (Its bank about its forward axis: real vb_Bloonscrapper_005, 4.71 degrees at step 55, 16.9 at 159.)
                            am.tilt = t.hover.as_ref().map(|hv| (0.0, hv.tilt.to_radians(), 1.0));
                            am.draw(&shaders, c, at, ap, hv_yaw, outline_scale, false, sel_outline);
                            // Its display's particle systems on the joints they hang from, as a pet's.
                            let name = format!("air_{m}");
                            let ok = *hover_fx_ok.entry(name.clone()).or_insert_with(|| am.has_attach() && crate::packed::exists(&root.join("effects").join(&name).join("effect.json")));
                            if ok {
                                if hover_fx.get(&t.id).map(|x| &x.1) != Some(&name) {
                                    if let Some((old, _)) = hover_fx.remove(&t.id) {
                                        particles.kill(old);
                                    }
                                    fx_tag += 1;
                                    if particles.spawn_tagged(&name, ap, fx_tag) {
                                        particles.set_category(fx_tag, particles::CAT_TOWER);
                                        hover_fx.insert(t.id, (fx_tag, name));
                                    }
                                }
                                if let Some(&(tag, _)) = hover_fx.get(&t.id) {
                                    particles.set_attach(tag, ap, hv_yaw, &am.attach_mats(c, at));
                                }
                            }
                            am.tilt = None;
                        }
                        None => draw_cube(render3d::gl(ap[0], ap[1], ap[2]), vec3(8.0, 4.0, 8.0), None, GRAY),
                    }
                }
                // SECTION: each tower drawn: sentries and other sub-towers
                if let Some(s) = t.sub.as_ref().filter(|s| !s.spec.squad) {
                    // The stand keeps its placement facing; the turret turns to aim.
                    // (A circling sub-tower, the Wizard Lord Phoenix: its rotation is its flight
                    // direction, game.rs circle_subs; the display follows the tower's rotation.)
                    // (With no turret the "stand" is its whole display: it turns with the tower, as any tower's does. A Phoenix
                    // along its flight, a Marine or a Sun Avatar mini to its target, a pet as it walks.)
                    let whole = s.spec.model.is_none();
                    let bird = t.air.as_ref().filter(|a| a.gy.init);
                    // (It flies at 250, on the same spot of the screen: a Phoenix's wings stand before the smoke of its own blast, real
                    // vb_WizardMonkey_050; a Pouakai at the same height, and the Paragon's Dark Phoenix over its risen blimps, va_WizardMonkey_paragon 900.)
                    // (So does Adora's Ball of Light, any skin's, and it stands at 180 whatever it shoots at: real skin_Adora_*_abilities. The skins'
                    // are no sprite displays, their lower half was in the ground.)
                    let ball = [&s.spec.base, &s.spec.model].into_iter().flatten().any(|n| n.to_ascii_lowercase().contains("balloflight"));
                    let fly = if s.spec.circle.is_some() || s.spec.orbit_tower.is_some() || bird.is_some() || ball { 250.0 } else { 0.0 };
                    let pos = [pos[0], pos[1] + fly, pos[2] - fly / tan60];
                    let aim_yaw = game::shown_yaw(std::f32::consts::FRAC_PI_2 - bird.map_or_else(|| if whole { facing(&game, t) } else { t.aim }, |a| a.angle));
                    let aim_yaw = if ball { std::f32::consts::PI } else { aim_yaw };
                    // (A sentry stands as it was thrown, CreateTowerModel.useProjectileRotation, and so does its gun until it first aims: real
                    // vt_EngineerMonkey_500 30-400, legs 346 and 47.667.)
                    let thrown = t.sub_base.map(|r| game::shown_yaw((180.0 - r).to_radians()));
                    let stand_yaw = if whole { aim_yaw } else { thrown.unwrap_or(std::f32::consts::PI) };
                    let aim_yaw = thrown.filter(|_| !whole && t.shots == 0 && t.aim == -std::f32::consts::FRAC_PI_2).unwrap_or(aim_yaw);
                    // ContributionMutator.Mutate (VERIFIED-DECOMP @0x181208b50): a merged pet's
                    // look, the display step with the highest percent at or under
                    // (power - basePower) / (maxPower - basePower) once that is above 0.
                    let step_look = s.pet.then(|| {
                        let parent = game.towers.iter().position(|o| o.id == s.parent)?;
                        let pp = game.tier(parent)?.leash_power.get(&s.spec.id)?;
                        if pp.max == pp.base {
                            return None;
                        }
                        let frac = (s.power - pp.base) as f32 / (pp.max - pp.base) as f32;
                        if frac <= 0.0 {
                            return None;
                        }
                        pp.steps.iter().filter(|(d, p, _)| d.is_some() && *p <= frac).max_by(|a, b| a.1.total_cmp(&b.1)).and_then(|(d, _, _)| d.clone())
                    }).flatten();
                    if let Some(name) = &step_look {
                        if !extra_models.contains_key(name) {
                            extra_models.insert(name.clone(), prefetch.load(&root.join("models").join("extra").join(name)));
                        }
                    }
                    let step_model = step_look.as_ref().and_then(|n| extra_models.get_mut(n)).and_then(|m| m.as_mut());
                    if let Some(m) = step_model {
                        let mut pick = anim::IdlePick::of(idle_picks.get(&(t.id, 4)), t.tiers);
                        let clip = match m.thrown_clip(t.anim_state) {
                            Some(a) if t.attack_t < m.clip_duration(a) => {
                                pick.busy = true;
                                (a, t.attack_t)
                            }
                            _ => m.idle_pose(t.attack_t < f32::MAX, t.attack_t, anim_now, &mut pick),
                        };
                        idle_picks.insert((t.id, 4), pick);
                        m.draw(&shaders, clip.0, clip.1, pos, aim_yaw, outline_scale, false, None);
                        continue;
                    }
                    // (Tower.Suspend: at scale 0 until it is back. Its display and clip run on meanwhile, a new look's too: real
                    // va_WizardMonkey_paragon 243 to 1140, the Dark Phoenix.)
                    let away = t.suspended;
                    let base = game.sub_base(t).filter(|b| sub_models.get(b).is_some_and(|m| m.is_some())).or(s.spec.base.clone());
                    for (turret, (mn, yaw)) in [(false, (&base, stand_yaw)), (true, (&s.spec.model, aim_yaw))] {
                        // (Corvus's Spirit, in its Aggression look too, has been drawn with its AirUnit: one of it, real
                        // skin_Corvus_CorvusDecryptor_abilities 270. RRBTD6_NO_ONESPIRIT: twice, its glow doubled.)
                        static TWICE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                        if flown && s.spec.id == "Spirit-Tower" && !*TWICE.get_or_init(|| std::env::var_os("RRBTD6_NO_ONESPIRIT").is_some()) {
                            continue;
                        }
                        if let Some(m) = mn.as_ref().and_then(|m| sub_models.get_mut(m)).and_then(|m| m.as_mut()) {
                            // A sub-tower is a tower: its MonkeyAnimationController's placement clip
                            // (placementConfigs, priority 5, over the attack's 1) plays as it is
                            // made (the ShootyTurret unfolding), as a placed tower's does (`show`).
                            // Its model comes from the display factory, some steps after it.
                            let dk = t.id | ((!turret as u64) << 62);
                            let Some(born) = particles.display_age(dk, mn.as_deref().unwrap_or_default(), s.age) else { continue };
                            // (A picture test: one that is there at the recorder's restart starts with it, or once it has loaded.)
                            let restart = visual_start.filter(|&v| t.placed_elapsed <= v + 1).map(|v| v + mn.as_ref().map_or(0, |n| particles.start_wait(n)));
                            if restart.is_some_and(|v| game.sim_elapsed < v && v > visual_start.unwrap_or(0)) { continue; }
                            let entry = m.clip_named(anim::PLACE_CLIP).or_else(|| m.beast_placement().filter(|_| t.attack_t >= born));
                            let first_look = entry.is_some() && particles.placed_for(dk, born).is_none();
                            let born = if entry.is_some() { particles.placed_for(dk, born).unwrap_or(0.0) } else { born };
                            let leave = entry.and_then(|c| m.entry_leave(c));
                            let place = entry.filter(|&c| !first_look && born < leave.map_or(m.clip_duration(c), |l| l.0));
                            let mut pick = anim::IdlePick::of(idle_picks.get(&(t.id, 2 + turret as usize)), t.tiers);
                            // (Its idle begins as it appears, not with the tower: real va_WizardMonkey_050, the Lava Phoenix 2 steps after its cast.)
                            if !idle_picks.contains_key(&(t.id, 2 + turret as usize)) && anim_now - born > 1.5 / FPS {
                                let since = restart.map_or(born, |v| game.sim_elapsed.saturating_sub(v) as f32 / FPS);
                                pick = m.idle_since(anim_now - since, t.tiers);
                            }
                            if let Some((exit, _)) = leave.filter(|_| place.is_none() && pick.busy) {
                                pick = m.idle_since(anim_now - born + exit, t.tiers);
                            }
                            let clip = match (place, m.thrown_clip(t.anim_state)) {
                                _ if first_look => (m.idle_clip(), 0.0),
                                (Some(p), _) => {
                                    pick.busy = true;
                                    (p, born)
                                }
                                (None, Some(a)) if t.attack_t < m.clip_duration(a) => {
                                    pick.busy = true;
                                    (a, t.attack_t)
                                }
                                _ => m.idle_pose(t.attack_t < f32::MAX, t.attack_t, anim_now, &mut pick),
                            };
                            idle_picks.insert((t.id, 2 + turret as usize), pick);
                            // Its display's particle systems on their joints (the Sentry Paragon turret's lightning).
                            let fxk = t.id | ((!turret as u64) << 62);
                            // (A display made at scale 0 shows none of them after it is back either: their clocks stand still from the first second
                            // on, 0.2667 in each picture there from 330 to 1140.)
                            let bare = match sub_made.get(&fxk) {
                                Some((name, bare)) if Some(name) == mn.as_ref() => *bare,
                                _ => {
                                    sub_made.insert(fxk, (mn.clone().unwrap_or_default(), away));
                                    away
                                }
                            };
                            if away {
                                if let Some((old, _)) = hover_fx.remove(&fxk) {
                                    particles.kill(old);
                                }
                                continue;
                            }
                            if let Some(c) = entry.filter(|_| place.is_none()) {
                                m.entry_fade(c, born);
                            }
                            if let Some(dn) = mn.as_ref().filter(|_| m.has_attach() && !bare) {
                                let name = format!("sub_{dn}");
                                let ok = *hover_fx_ok.entry(name.clone()).or_insert_with(|| crate::packed::exists(&root.join("effects").join(&name).join("effect.json")));
                                if ok {
                                    if hover_fx.get(&fxk).map(|x| &x.1) != Some(&name) {
                                        if let Some((old, _)) = hover_fx.remove(&fxk) {
                                            particles.kill(old);
                                        }
                                        fx_tag += 1;
                                        if particles.spawn_tagged(&name, pos, fx_tag) {
                                            particles.set_category(fx_tag, particles::CAT_TOWER);
                                            particles.starts_with_clip(fx_tag);
                                            particles.display_made(dk, fx_tag);
                                            hover_fx.insert(fxk, (fx_tag, name));
                                        }
                                    }
                                    if let Some(&(tag, _)) = hover_fx.get(&fxk) {
                                        particles.set_attach(tag, pos, yaw, &m.attach_mats(clip.0, clip.1));
                                        // (A sprite display faces the camera, whatever it aims at: Adora's three Balls of Light, the only sub-towers that
                                        // are one. Real shot_adoras_temple_dark2: SunParticles at (0, 0.5, -0.866, 0) = Euler(60, 0, 180) at every step.)
                                        if particles.faces_camera(tag) { particles.set_display_pose(tag, pos, std::f32::consts::PI); }
                                    }
                                }
                            }
                            // (Joan of Arc's Ball of Light: a mesh its display's script grows, drawn by the effect.)
                            if !hover_fx.get(&fxk).is_some_and(|x| particles.has_meshes(x.0)) {
                                m.draw(&shaders, clip.0, clip.1, pos, yaw, outline_scale, false, None);
                            }
                        }
                    }
                    if t.air.is_none() && s.spec.base.as_ref().and_then(|b| sub_models.get(b)).is_none_or(|m| m.is_none()) {
                        draw_cube(render3d::gl(t.pos[0], 3.0, t.pos[1]), vec3(6.0, 6.0, 6.0), None, GRAY);
                    }
                    continue;
                }
                // Total Transformation's monster, else a display swap, else a fan.
                let wrath = wrath_look(&game, t);
                let look = wrath.as_ref().or(t.morph.as_ref().and_then(|m| m.1.as_ref())).or(t.look.as_ref().map(|l| &l.0)).or(game.fan_display(t));
                let fan_model = look.and_then(|m| fan_models.get_mut(m)).and_then(|m| m.as_mut());
                let tier_model = tier_index[t.def]
                    .get(&key)
                    .and_then(|dir| tier_anims.get_mut(&(t.def, dir.clone())))
                    .and_then(|m| m.as_mut());
                // Attack plays once after each throw, otherwise the idle loop.
                // A one-off the game triggered (the temple opening) plays over everything else.
                let shown = |m: &anim::AnimModel| {
                    let (name, at) = t.show.as_ref()?;
                    m.clip_named(name)
                        .filter(|&c| *at < m.clip_end(c))
                        .map(|c| (c, at.max(0.0)))
                };
                // For `playing`: also one that has ended, since the throws it swallowed stay lost (real vb_BombShooter_000: fires at 12, falls to
                // 25, then idles; TackShooter, Wizard, Dartling and Bloonscrapper 000 likewise).
                let shown_ever = |m: &anim::AnimModel| t.show.as_ref().and_then(|(name, at)| Some((m.clip_named(name)?, *at)));
                // SECTION: each tower drawn: animation clip and time (idle pick, attack)
                // The body keeps its idle pick (variants) between frames; other parts just idle.
                let mut pick = anim::IdlePick::of(idle_picks.get(&(t.id, 0)), t.tiers);
                let mut top_pick = anim::IdlePick::of(idle_picks.get(&(t.id, 1)), t.tiers);
                let attacked = t.attack_t < f32::MAX;
                let prev_phase = attack_phase.get(&t.id).copied();
                // Throws so far (a new one restarts attack_t): which attack clip plays when there
                // are several (Artillery Battery's three, MAD's left and right).
                let throws = {
                    let e = throw_count.entry(t.id).or_insert((0u32, f32::MAX));
                    if attacked && t.attack_t < e.1 {
                        e.0 = e.0.wrapping_add(1);
                    }
                    e.1 = if attacked { t.attack_t } else { f32::MAX };
                    e.0
                };
                let mut body_phase: Option<(f32, f32, bool)> = None;
                // (seconds into the attack clip of length `dur`, throw pending): it runs on from
                // the last frame; a throw restarts it only once it has finished, one that came
                // while it played starts it again from its end.
                // `restart`: the state may interrupt itself (its interruptibleBehaviour lets an
                // equal priority in, PlayableAnimator.Play @0x1815296e0): a throw then starts the
                // clip again at once (Druid's attack) instead of after its end.
                let phase = |dur: f32, restart: bool| -> (f32, bool) {
                    if !attacked {
                        return (f32::MAX, false);
                    }
                    let (p, pending) = match prev_phase {
                        Some((ph, last, pending)) if t.attack_t >= last => (ph + (t.attack_t - last), pending),
                        Some(_) if restart => (t.attack_t, false),
                        Some((ph, _, _)) if ph < dur => (ph + t.attack_t, true),
                        _ => (t.attack_t, false),
                    };
                    if p >= dur && pending { (p - dur, false) } else { (p, pending) }
                };
                let last_pose = std::cell::Cell::new((0usize, 0.0f32));
                // The animation state the last throw set (Weapon.SetAnimation: the model's
                // animationStates[n], Artillery Battery's Attack3, Attack1, Attack2), else by name.
                let mut pose = |m: &mut anim::AnimModel, body: bool, yaw: f32| match if t.anim_state >= 1 && !m.state_in_range(t.anim_state) { None } else { (t.anim_state >= 1).then(|| m.state_clip(t.anim_state)).flatten().or_else(|| m.attack_clip_n(throws)) } {
                    _ if m.has_states() => {
                        // (No throw of the body's own: it idles, whatever its attacks' own displays do.)
                        // (Real Bloonscrapper 000 fires at 58, its Placement runs to 67, then AttackIdle; no Attack before the shot at 83.)
                        // (A Paragon's body on its legs is its first attack's own display: that attack's throws animate it, Weapon.SetAnimation
                        // @0x180f42b40. Real va_EngineerMonkey_paragon: Attack every 2 s, AttackIdle between; by the tower's own log it idled.)
                        let of_attack = if body { None } else { game.tier_of(t).and_then(|tr| tr.attacks.iter().position(|a| a.own_display)) };
                        let log = of_attack.map_or(&t.anim_log[..], |ai| t.display_animations.log(t.tiers, ai));
                        let (c, at) = match m.playing(log, game.sim_elapsed, shown_ever(m)) {
                            Some(p) => {
                                if body { pick.busy = true } else { top_pick.busy = true }
                                p
                            }
                            None => { let since = m.since_state(log, game.sim_elapsed, shown_ever(m)); m.idle_pose(since < f32::MAX, since, anim_now, if body { &mut pick } else { &mut top_pick }) }
                        };
                        // (Real va_SpikeFactory_paragon 721 to 735: the shutters stay open through Ability2.)
                        let (c, at) = m.held_pose((c, at), held_poses.entry((t.id, body)).or_default());
                        last_pose.set((c, at));
                        m.meshes_later(c, at, pos, yaw, outline_scale, blink, sel_outline)
                    }
                    _ if shown(m).is_some() => {
                        let (c, at) = shown(m).unwrap();
                        if body {
                            body_phase = Some((f32::MAX, t.attack_t, false));
                        }
                        if body { pick.busy = true } else { top_pick.busy = true }
                        last_pose.set((c, at));
                        m.meshes_later(c, at, pos, yaw, outline_scale, blink, sel_outline)
                    }
                    Some(a) if phase(m.clip_end(a), t.anim_state >= 1 && m.state_interrupts(t.anim_state, t.anim_state)).0 < m.clip_end(a) => {
                        let (ph, pending) = phase(m.clip_end(a), t.anim_state >= 1 && m.state_interrupts(t.anim_state, t.anim_state));
                        if body {
                            body_phase = Some((ph, t.attack_t, pending));
                        }
                        if body { pick.busy = true } else { top_pick.busy = true }
                        last_pose.set((a, ph));
                        m.meshes_later(a, ph, pos, yaw, outline_scale, blink, sel_outline)
                    }
                    _ => {
                        let (c, at) = m.idle_pose(attacked, t.attack_t, anim_now, if body { &mut pick } else { &mut top_pick });
                        last_pose.set((c, at));
                        m.meshes_later(c, at, pos, yaw, outline_scale, blink, sel_outline)
                    }
                };
                // SECTION: each tower drawn: Tech Bot's top, extra displays of the tier
                // The Tech Bot's top: TechBotLink.Process ends with LookAtLinkedTower (turns it toward the linked
                // tower), LinkTower / UnlinkTower play Connect / Disconnect (the Animator's int 1 / 4, anim_states.json of
                // the display) then rest in ConnectIdle / DisconnectIdle. The activate pulse (int 2) needs a sim event: not drawn.
                if let Some(top) = techbot_top(game.tower_defs[t.def].0.as_str(), &t.tier_key()) {
                    if let Some(m) = extra_models.get_mut(&top).and_then(|m| m.as_mut()) {
                        // (The Prime's top, TechBotPro*: clips Connect / Disconnected, ConnectIdle (001+: FloatingConnectedIdle) / DisconnectedIdle.)
                        let prime = top.starts_with("TechBotPro");
                        let pick = |m: &anim::AnimModel, names: &[&str]| names.iter().find_map(|n| m.clip_with_len(n));
                        let link = game.tech_links.iter().find(|l| l.0 == t.id).and_then(|l| l.1.first().copied()).and_then(|id| game.towers.iter().find(|x| x.id == id));
                        // (The tower's own animation clock, as its other clips: it stops with the pause and runs with the speed.)
                        let now = anim_now;
                        let e = techbot_state.entry(t.id).or_insert((link.is_some(), -100.0, -100.0));
                        if e.0 != link.is_some() {
                            e.0 = link.is_some();
                            e.1 = now;
                        }
                        if techbot_pulse.remove(&t.id) {
                            e.2 = now;
                        }
                        let (linked, since, acted) = *e;
                        let activate = if prime { None } else { m.clip_with_len("TechBotActivate") }.filter(|&(_, d)| now - acted < d && now >= acted);
                        let transition = pick(m, if linked { &["TechBotConnect", "Connect"] } else { &["TechBotDisconnect", "Disconnected"] }).filter(|&(_, d)| now - since < d && now >= since);
                        let (c, at) = match (activate, transition) {
                            (Some((c, _)), _) => (c, now - acted),
                            (None, Some((c, _))) => (c, now - since),
                            _ => (pick(m, if linked { &["TechBotConnectIdle", "ConnectIdle", "FloatingConnectedIdle"] } else { &["TechBotDisconnectIdle", "DisconnectedIdle"] }).map_or(0, |x| x.0), now),
                        };
                        let face = link.map_or(yaw, |l| std::f32::consts::FRAC_PI_2 - (l.pos[1] - t.pos[1]).atan2(l.pos[0] - t.pos[0]));
                        m.draw(&shaders, c, at, pos, face, outline_scale, false, None);
                    }
                }
                // The tier's extra displays with a mesh (TowerModel DisplayModels besides its body):
                // on the tower, idling, scaled to range / displayRadius where linked.
                if let Some(tr) = game.tier_of(t) {
                    anim::set_under(true);
                    for ex in &tr.extras {
                        let name = game.paragon_display(t, &ex.name).unwrap_or_else(|| ex.name.clone());
                        let Some(m) = extra_models.get_mut(&name).and_then(|m| m.as_mut()) else { continue };
                        let link = tr.range_links.iter().find(|(n, _)| *n == ex.name).map(|(_, r)| *r).filter(|r| *r > 0.0);
                        let k = ex.scale * link.map_or(1.0, |r| game.range(ti) / r);
                        m.tilt = (k != 1.0).then_some((0.0, 0.0, k));
                        let c = m.idle_clip();
                        m.draw(&shaders, c, anim_now, [pos[0] + ex.offset[0], pos[1], pos[2] - ex.offset[1]], if ex.still { std::f32::consts::PI } else { yaw }, outline_scale, false, None);
                        m.tilt = None;
                    }
                    anim::set_under(false);
                }
                // Enabled Trophy Store props for this tower (a Village's flag): beside it at the
                // offset its tiers pick (PropAssetChange.FindOffset; DisplayBehavior position
                // offset, Unity space, not turned with the tower), idling. INFERRED: facing as
                // placed.
                if let Some(props) = props_for(t.id).get(&game.tower_defs[t.def].0) {
                    for prop in props {
                        if !prop_models.contains_key(&prop.display) {
                            prop_models.insert(prop.display.clone(), prefetch.load(&root.join("models").join("props").join(&prop.display)));
                        }
                        if let Some(m) = prop_models.get_mut(&prop.display).and_then(|m| m.as_mut()) {
                            // (In the tower's own space, turned as it stands: recording trophy_1_looks_01, the flag right of the hut.)
                            let o = trophy_cosmetics::prop_offset(&prop.offsets, t.tiers);
                            let c = m.idle_clip();
                            m.draw(&shaders, c, anim_now, [pos[0] - o[0], pos[1] + o[1], pos[2] - o[2]], std::f32::consts::PI, outline_scale, false, None);
                        }
                    }
                }
                // SECTION: each tower drawn: body and its attack displays
                let look_dir = look.filter(|_| fan_model.is_some()).map(|n| format!("{LOOK}{n}"));
                let body_dir = (fan_model.is_none() && tier_model.is_some()).then(|| tier_index[t.def].get(&key).cloned()).flatten();
                if let Some(m) = fan_model.or(tier_model).or(tower_anims[t.def].as_mut()) {
                    // FlipFollowPath.Flip (VERIFIED-DECOMP @0x180c81de0): thrown with the other hand,
                    // flipTowerDisplayX negates the tower display's x scale (Boomerang).
                    m.mirror_x = t.flip && game.tier_of(t).is_some_and(|tr| tr.attacks.iter().flat_map(|a| a.weapons.iter()).any(|w| w.flip_eject.is_some_and(|f| f[0])));
                    let born = body_born.entry(t.id).or_insert_with(|| (body_dir.clone(), map_motion_clock));
                    if born.0 != body_dir { *born = (body_dir.clone(), map_motion_clock); }
                    m.inner_age = Some(map_motion_clock - born.1);
                    let (body, outline) = pose(m, true, yaw);
                    m.mirror_x = false;
                    if let Some(dir) = body_dir.clone().or(look_dir) {
                        let (c, at) = last_pose.get();
                        model_poses.insert((t.id, dir), (c, at, pos, yaw));
                    }
                    // The Paragon's attack display, on top; both outlines go under both bodies.
                    // Its attacks' RotateToTargetModel with rotateTower false (Apex Plasma
                    // Master) turns only this display to the target: the legs keep their facing.
                    let top = top_key.as_ref().and_then(|k| tier_index[t.def].get(k)).cloned();
                    let top_yaw = if game.tier_of(t).is_some_and(|tr| !tr.attacks.is_empty() && tr.attacks.iter().all(|a| !a.turn_body)) {
                        let turned = t.pab.body_turn.filter(|b| b.0 == t.aim).map_or(0.0, |b| b.1);
                        game::shown_yaw(std::f32::consts::FRAC_PI_2 - t.aim - turned)
                    } else {
                        yaw
                    };
                    let (tb, to) = match top.clone().and_then(|dir| tier_anims.get_mut(&(t.def, dir))).and_then(|m| m.as_mut()) {
                        Some(m) => pose(m, false, top_yaw),
                        None => (Vec::new(), Vec::new()),
                    };
                    if let (Some(dir), false) = (top, tb.is_empty() && to.is_empty()) {
                        let (c, at) = last_pose.get();
                        model_poses.insert((t.id, dir), (c, at, pos, top_yaw));
                    }
                    // Attack displays (Dartling gun, Super Monkey arm...): on the tower, turned to
                    // the attack's aim, animating with its throws.
                    let (mut ab, mut ao) = (Vec::new(), Vec::new());
                    for (dir, off, ai) in attack_displays(&attack_index[t.def], &key) {
                        // (Index usize::MAX: an ability's attack display, Glue Storm's hose. It is always there, turned as the
                        // tower, whether or not the ability runs: real vb_GlueGunner_050, all four pictures.)
                        // Each attack display turns with its own attack (Robo Monkey's arms).
                        // A RotateToPointer attack (Dartling) turns smoothly at its rate: its gun
                        // follows the tower's turning angle, not the aim of its last shot.
                        // (Ancestral Might's hand while Echo runs: another model, never both.)
                        let dir = game.might_hand(t).filter(|h| h.2 && game.tier_of(t).and_then(|tr| tr.attacks.get(*ai)).is_some_and(|a| a.model_name == h.0))
                            .map(|h| h.1).filter(|d| tier_anims.get(&(t.def, (*d).clone())).is_some_and(|m| m.is_some())).unwrap_or(dir);
                        let aim_yaw = attack_display_yaw(&game, t, *ai, yaw);
                        if let Some(m) = tier_anims.get_mut(&(t.def, dir.clone())).and_then(|m| m.as_mut()) {
                            let (s, c) = aim_yaw.sin_cos();
                            let mut p = [pos[0] + off[0] * c + off[2] * s, pos[1] + off[1], pos[2] - off[0] * s + off[2] * c];
                            // Attack.Initialise (VERIFIED-DECOMP 58.2 @0x1810d8430): the attack's own transform stands at its offsetX / Y / Z
                            // from the tower's, turned with it (UpdatePositionFromParent @0x181378d80), its height on top. Captured:
                            // vis_look_t3_18's eight tentacles, 0.1 exact; va_AdmiralBrickell_l20 4 below her ship and 18.2 up; the Navarch's
                            // six guns 10 up (they were drawn 10 / tan 60 too low).
                            if let Some((tr, [ox, oy, _, _], oz)) = game.tier_of(t).and_then(|tr| tr.attacks.get(*ai).and_then(|a| Some((tr, a.offset_rot?, a.offset_z)))) {
                                let (s, c) = if tr.base_rotation { yaw } else { std::f32::consts::PI }.sin_cos();
                                p = [p[0] - ox * c + oy * s, p[1] + oz, p[2] + ox * s + oy * c];
                            }
                            // The weapon's animation state picks the clip here as on the body
                            // (Weapon.SetAnimation sets it on the attack's display: Rocket Storm's
                            // gun cycles RocketSwivelAttack01-04; by name it only ever played 01).
                            // (An ability's follows its attack's throws alone, whose number is after the tower's own: Glue Storm's hose stays
                            // folded through the normal shots, real vb_GlueGunner_050.)
                            let of_ability = *ai == usize::MAX;
                            let slot = if of_ability { game.tier_of(t).map_or(0, |tr| tr.attacks.len()) + t.temp.iter().position(|x| x.attack.own_display).unwrap_or(0) } else { *ai };
                            let independent = of_ability || game.tier_of(t).and_then(|tr| tr.attacks.get(*ai))
                                .is_some_and(|attack| attack.independent_display || attack.own_display);
                            let (state, elapsed) = if independent {
                                t.display_animations.playback(t.tiers, slot, game.sim_elapsed)
                            } else {
                                (t.anim_state, t.attack_t)
                            };
                            let clip = if state >= 1 && !m.state_in_range(state) {
                                None
                            } else {
                                (state >= 1).then(|| m.state_clip(state)).flatten().or_else(|| m.attack_clip_n(throws))
                            };
                            let part = (t.id, ai.saturating_add(8));
                            let mut pick = anim::IdlePick::of(idle_picks.get(&part), t.tiers);
                            let thrown = independent.then(|| t.display_animations.log(t.tiers, slot).last()).flatten()
                                .map(|e| game.sim_elapsed.saturating_sub(e.0) as f32 / FPS);
                            let tentacle = m.tentacle_pose(anim_now, thrown, &mut pick);
                            let (c, at) = match clip {
                                _ if tentacle.is_some() => tentacle.unwrap(),
                                _ if m.has_states() => {
                                    let log = if independent { t.display_animations.log(t.tiers, slot) } else { &t.anim_log[..] };
                                    match m.playing(log, game.sim_elapsed, shown_ever(m)) {
                                        Some(p) => {
                                            pick.busy = true;
                                            p
                                        }
                                        None => { let since = m.since_state(log, game.sim_elapsed, shown_ever(m)); m.idle_pose(since < f32::MAX, since, anim_now, &mut pick) }
                                    }
                                }
                                _ if shown(m).is_some() => {
                                    pick.busy = true;
                                    shown(m).unwrap()
                                }
                                Some(a) if elapsed < m.clip_end(a) => {
                                    pick.busy = true;
                                    (a, elapsed)
                                }
                                _ => m.idle_pose(elapsed < f32::MAX, elapsed, anim_now, &mut pick),
                            };
                            let (c, at) = m.held_pose((c, at), held_parts.entry(part).or_default());
                            idle_picks.insert(part, pick);
                            // (Its joint particle systems, as the body's: a Mermonkey tentacle's puddle.)
                            if m.has_attach() || tier_fx[t.def].contains_key(dir) {
                                model_poses.insert((t.id, dir.clone()), (c, at, p, aim_yaw));
                            }
                            // The display of a spell's attack (Corvus' Ancestral Might hand, Malevolence's ring) is there from the start, its
                            // animation and particles running, at scale 0 until the spell runs: real va_Corvus_l20, 45 of 45 pictures.
                            if game.tier_of(t).and_then(|tr| tr.attacks.get(*ai)).is_some_and(|a| a.spell && !game.corvus_attack_on(ti, &a.model_name)) {
                                spell_hidden.insert((t.id, dir.clone()));
                                continue;
                            }
                            let (b, o) = m.meshes_later(c, at, p, aim_yaw, outline_scale, blink, sel_outline);
                            ab.extend(b);
                            ao.extend(o);
                        }
                    }
                    // SECTION: each tower drawn: outline and body passes
                    for (o, b, under) in [(outline, body, false), (to, tb, false), (ao, ab, true)] {
                        anim::set_under(under);
                        anim::submit_meshes(&shaders, o, b);
                    }
                    anim::set_under(false);
                    idle_picks.insert((t.id, 0), pick);
                    idle_picks.insert((t.id, 1), top_pick);
                    match body_phase {
                        Some(p) => { attack_phase.insert(t.id, p); }
                        None => { attack_phase.remove(&t.id); }
                    }
                    continue;
                }
                match &tower_models[t.def] {
                    Some(m) => m.draw_at(pos, yaw, &mut scratch),
                    None => draw_sphere(render3d::gl(t.pos[0], 6.0, t.pos[1]), 6.0, None, BROWN),
                }
            }
            anim::set_display_scale(adv.tower_scale * game::world::monkey_size());
            if mod_visuals {
                anim::set_tint(None);
            }
            // Effects start, follow and move on before their back pass, so what lies under the bloons is of this step too (drawn
            // after it, the Inferno Ring's flames were a step late and a new burst missed its first picture: vz_battle_a).
            // Particle effects: upgrades. Played at game speed (Unity's timeScale), paused with
            // the game behind a menu.
            // Trophy Store placement / upgrade effects (Bats, Ghosts, a hero's own...): the tower
            // at the effect's spot swaps it (trophy_cosmetics::TowerLooks::placement_fx).
            let swapped = |game: &Game, p: [f32; 2], fx: &str| -> String {
                // SECTION: effects: trophy and skin swaps, pops, upgrade and placement effects
                let Some(t) = game.towers.iter().find(|t| t.pos == p) else { return fx.to_owned() };
                game.looks(game.look_of(t.id)).and_then(|l| l.placement_fx(&game.tower_defs[t.def].0, game.look_set(t.def), fx)).unwrap_or_else(|| fx.to_owned())
            };
            for (p, fx) in std::mem::take(&mut game.upgrade_fx) {
                particles.spawn_sim(&swapped(&game, p, fx), [p[0], 0.0, p[1]], 1.0, 0.0, None);
            }
            for s in std::mem::take(&mut game.spell_fx) {
                if s.fx.is_empty() {
                    spell_live.retain(|(tag, l, _)| {
                        let gone = l.during && l.corvus == s.corvus && l.spell == s.spell;
                        if gone {
                            particles.kill(*tag);
                        }
                        !gone
                    });
                    continue;
                }
                let Some(at) = game.towers.iter().find(|t| t.id == s.tower).map(|t| t.air.as_ref().map_or([t.pos[0], 0.0, t.pos[1]], |a| in_air(t.pos, a))) else { continue };
                fx_tag += 1;
                if particles.spawn_sim(&s.fx, at, 1.0, 0.0, Some(fx_tag)) {
                    let until = game.sim_elapsed + (s.life * 60.0).round() as u64;
                    spell_live.push((fx_tag, s, until));
                }
            }
            spell_live.retain(|(tag, s, until)| {
                let at = game.towers.iter().find(|t| t.id == s.tower).map(|t| t.air.as_ref().map_or([t.pos[0], 0.0, t.pos[1]], |a| in_air(t.pos, a)));
                match at.filter(|_| game.sim_elapsed < *until) {
                    Some(at) => {
                        particles.set_pos(*tag, at);
                        true
                    }
                    None => {
                        particles.kill(*tag);
                        false
                    }
                }
            });
            // (The snakes in the Diamondback's entrance and death effects: from the step the effect starts, as long as it lasts.)
            snake_fx.retain(|s| s.start <= game.sim_elapsed + 12 && game.sim_elapsed.saturating_sub(s.start) as f32 / FPS < s.life);
            for (fx, at, turn) in game.place_fx.iter().map(|f| (&f.1, [0.0; 3], 0.0))
                .chain(game.shot_fx.iter().map(|s| (&s.fx, [s.at[0], s.z, s.at[1] - s.z / tan60], s.turn))).filter(|f| is_snake_fx(f.0)) {
                if !bloon_models.contains_key(fx) {
                    bloon_models.insert(fx.clone(), prefetch.load(&bloon_model_dir(&root, fx)));
                }
                fx_tag += 1;
                let life = particles.effect_life(fx).unwrap_or(5.0);
                snake_fx.push(SnakeFx { id: SNAKE_FX | fx_tag, name: fx.clone(), at, yaw: game::shown_yaw((180.0 - turn).to_radians()), start: game.sim_elapsed + particles.snake_wait(fx), life });
            }
            for (p, fx, k) in std::mem::take(&mut game.place_fx) {
                if effect_places.1.contains(&fx) {
                    particles.spawn_sim(&swapped(&game, p, &fx), [0.0; 3], k, 0.0, None);
                    continue;
                }
                match power_fullscreen.get(&fx) {
                    Some(&life) if effect_places.0.contains(&fx) => particles.spawn_fullscreen(&fx, [0.0; 3], k, life),
                    Some(&life) => particles.spawn_fullscreen(&fx, [p[0], 0.0, p[1]], k, life),
                    None => particles.spawn_sim(&swapped(&game, p, &fx), [p[0], 0.0, p[1]], k, 0.0, None),
                };
            }
            // (DestroyOnAbilityEnd.Process @0x181365ec0: once the ability isn't active, a step after its end; a transformation's own effect with
            // the wait. Real va_DanDMonke_l20: 'During' gone at picture 420, 'Start' still there, both gone at 480.)
            ability_fx.retain_mut(|(tag, tower, name, wait, seen, over)| {
                if game.ability_lasts(*tower, name) {
                    *seen = true;
                } else if *seen {
                    // (Turbo.IsActive @0x1811a16b0 is its mutator's, off before: real skin_Quincy_*_abilities, 12 s from 240 on, gone at 960.)
                    let turbo = game.towers.iter().find(|t| t.id == *tower).and_then(|t| game.tier_of(t))
                        .is_some_and(|tr| tr.abilities.iter().any(|a| a.name == *name && a.turbo.is_some()));
                    if *wait || *over || turbo {
                        particles.kill(*tag);
                        return false;
                    }
                    *over = true;
                }
                particles.has(*tag)
            });
            // (Tech Bots' travel effects, from the bot to the tower whose ability it set off.)
            tech_trails.retain(|key, tag| {
                let on = game.tech_trails.iter().any(|x| (x.0, x.1) == *key);
                if !on {
                    particles.kill(*tag);
                }
                on
            });
            for (id, made, p, _) in &game.tech_trails {
                let at = [p[0], 0.0, p[1]];
                if let Some(tag) = tech_trails.get(&(*id, *made)) {
                    particles.set_pos(*tag, at);
                } else if let Some(Some(fx)) = game.tech_trail_fx(*id) {
                    fx_tag += 1;
                    particles.spawn_sim(&fx, at, 1.0, 0.0, Some(fx_tag));
                    tech_trails.insert((*id, *made), fx_tag);
                }
            }
            for (tower, name, p, fx, k, wait) in std::mem::take(&mut game.ability_fx) {
                // (As place_fx: a fullscreen effect, and Ground Zero's kind, stand at the map's middle.)
                let p = if effect_places.0.contains(&fx) || effect_places.1.contains(&fx) { [0.0; 2] } else { p };
                match power_fullscreen.get(&fx) {
                    Some(&life) => {
                        particles.spawn_fullscreen(&fx, [p[0], 0.0, p[1]], k, life);
                    }
                    None => {
                        fx_tag += 1;
                        if particles.spawn_sim(&swapped(&game, p, &fx), [p[0], 0.0, p[1]], k, 0.0, Some(fx_tag)) {
                            ability_fx.push((fx_tag, tower, name, wait, false, false));
                        }
                    }
                }
            }
            let hit_lives = std::mem::take(&mut game.hit_lives);
            for (n, (p, z, fx, k)) in std::mem::take(&mut game.hit_fx).into_iter().enumerate() {
                let p = if effect_places.0.contains(&fx) { [0.0; 2] } else { p };
                match power_fullscreen.get(&fx) {
                    Some(&life) => particles.spawn_fullscreen(&fx, [p[0], 0.0, p[1]], k, life),
                    None => {
                        let made = particles.spawn_sim(&swapped(&game, p, &fx), [p[0], z, p[1] - z / tan60], k, 0.0, None);
                        if let Some(life) = hit_lives.iter().find(|l| l.0 == n && made) {
                            particles.set_last_life(Some(life.1));
                        }
                        made
                    }
                };
            }
            // Pop marks are throwaway effects too (PopEffect.CreateEffect @0x18135d600): Scene's EffectAreaLimiter leaves most of a crowd's out
            // (real vz_battle_a 450: 90 made, 13 shown).
            if std::env::var_os("RRBTD6_NO_POPLIMIT").is_none() {
                game.pops.retain(|(p, ..)| area_free(&mut effect_cells, "Pop", [p[0], p[1] - 20.0 / tan60], map_motion_clock));
            }
            // A Trophy Store pop effect (BonePop, ConfettiPop...) replaces the Pop flipbook.
            if !game.pops.is_empty() && game.bloon_looks.any() {
                let looks = game.bloon_looks.clone();
                for (p, size, roll, kind, look) in std::mem::take(&mut game.pops) {
                    let base = &game.defs[kind].base_id;
                    match looks.of(look, base).and_then(|l| l.pops.of(base)) {
                        Some(fx) => { particles.spawn_display(fx, [p[0], 20.0, p[1] - 20.0 / tan60], size, roll, true, None); }
                        None => game.pops.push((p, size, roll, kind, look)),
                    }
                }
            }
            // Projectiles' effects as they fire or end (Game::end_effects, fraction_effects); one that moves with its projectile, or ends with it.
            for s in std::mem::take(&mut game.shot_fx) {
                let at = [s.at[0], s.z, s.at[1] - s.z / tan60];
                let tag = FRACTION_FX_TAG | s.uid;
                if let (Some(&life), true) = (power_fullscreen.get(&s.fx), s.uid == 0) {
                    particles.spawn_fullscreen(&s.fx, at, s.scale, life);
                } else if particles.spawn_sim(&swapped(&game, s.at, &s.fx), at, s.scale, s.turn, (s.moves || s.ends).then_some(tag)) {
                    if s.moves || s.ends {
                        particles.set_last_life((s.life > 0.0 && !s.ends).then_some(s.life));
                        fraction_fired.insert(s.uid, (s.moves, s.ends));
                    } else if let Some(l) = Some(s.life).filter(|l| *l > 0.0).or_else(|| particles.effect_life(&s.fx)) {
                        particles.set_last_life(Some(l));
                    }
                }
            }
            if !fraction_fired.is_empty() {
                let live: HashMap<u64, [f32; 3]> = game.projectiles.iter().filter(|p| fraction_fired.contains_key(&p.uid))
                    .map(|p| (p.uid, [p.pos[0], p.shown_z(), p.pos[1] - p.shown_z() / tan60]))
                    .chain(game.barrage_missiles().filter(|u| fraction_fired.contains_key(u)).map(|u| (u, [0.0; 3]))).collect();
                fraction_fired.retain(|&uid, &mut (moves, ends)| {
                    match live.get(&uid) {
                        Some(at) if moves => particles.set_pos(FRACTION_FX_TAG | uid, *at),
                        None if ends => particles.kill(FRACTION_FX_TAG | uid),
                        // (Kept its tag, and with it played on for the rest of the match: a late round drew thousands.)
                        None if std::env::var_os("RRBTD6_NO_FXLETGO").is_none() => particles.let_go(FRACTION_FX_TAG | uid),
                        _ => {}
                    }
                    live.contains_key(&uid)
                });
            }
            // Muzzle flashes (EjectEffectModel of aimed shots): at the eject point and height, turned to the shot.
            // The lines that follow the pointer: LineEffect.UpdateEffect moves the length, then sets where it goes; one effect at each end.
            let pointer_lines = game.pointer_lines();
            for (tower, w, on) in std::mem::take(&mut game.line_ends_shown) {
                if let Some(e) = pointer_lengths.get_mut(&(tower, w)) {
                    e.2 = on;
                }
            }
            let line_steps = game.sim_elapsed.saturating_sub(pointer_lengths_at).min(60);
            pointer_lengths_at = game.sim_elapsed;
            let gone: Vec<(u64, usize)> = pointer_lengths.keys().filter(|k| !pointer_lines.iter().any(|l| (l.tower, l.weapon) == **k)).copied().collect();
            for k in gone {
                pointer_lengths.remove(&k);
                for e in 0..2 {
                    particles.kill(LINE_FX_TAG | k.0 << 4 | (k.1 as u64) << 1 | e);
                }
            }
            for l in &pointer_lines {
                let new = !pointer_lengths.contains_key(&(l.tower, l.weapon));
                let e = pointer_lengths.entry((l.tower, l.weapon)).or_insert((-1.0, -1.0, l.fx.endless));
                for _ in 0..line_steps {
                    if e.1 >= 0.0 {
                        e.0 = if e.0 < e.1 { (e.0 + l.step).min(e.1) } else { (e.0 - l.step).max(e.1) };
                    }
                    e.1 = l.target;
                }
                let (from, end) = pointer_line_ends(&game, l, e.0);
                for (n, (fx, at, h, on)) in [(&l.fx.start, from, l.h, true), (&l.fx.end, end, l.h + 1.0, e.2 || l.fx.endless || l.at.is_some())].into_iter().enumerate() {
                    let Some(fx) = fx else { continue };
                    let tag = LINE_FX_TAG | l.tower << 4 | (l.weapon as u64) << 1 | n as u64;
                    let at = [at[0], h, at[1] - h / tan60];
                    // (The reticle on the Single Out's target turns against the tower: real va_SniperMonkey_paragon 723 to 900.)
                    let rot = if n == 1 && l.at.is_some() { 180.0 - l.rot } else { l.rot };
                    let have = particles.has(tag);
                    if !on {
                        if have {
                            particles.kill(tag);
                        }
                    } else if new || (n == 1 && !have) {
                        particles.spawn_sim(fx, at, 1.0, rot, Some(tag));
                    } else {
                        particles.set_sim_pose(tag, at, rot);
                    }
                }
            }
            // (LineProjectileEmission.Process @0x180f37590: gone effectAtEndRateFrames + 1 steps after the last shot.)
            line_tips.retain(|_, (tag, _, end)| {
                let on = game.sim_elapsed < *end;
                if !on {
                    particles.kill_all(&[*tag].into_iter().collect());
                }
                on
            });
            for (key, p, h, fx, k, rot, stay) in std::mem::take(&mut game.line_tips) {
                let (at, end) = ([p[0], h, p[1] - h / tan60], game.sim_elapsed + stay as u64 + 1);
                // (With no frames to stay, a burst still plays out in the real game: both of the Desperado rifle's rings, 0.1 s apart, and its
                // dust are on the picture 12 steps after the shot (recording gap_2_tier_Desperado_b, 120 and 240). RRBTD6_NO_LINETIPLIFE.)
                if stay == 0 && !particles.loops(&fx) && std::env::var_os("RRBTD6_NO_LINETIPLIFE").is_none() {
                    particles.spawn_display(&fx, at, k, rot, false, None);
                    continue;
                }
                if let Some(tip) = line_tips.get_mut(&key).filter(|t| t.1 == fx) {
                    particles.set_display_pose(tip.0, at, rot.to_radians());
                    tip.2 = end;
                    continue;
                }
                fx_tag += 1;
                if particles.spawn_display(&fx, at, k, rot, false, Some(fx_tag)) {
                    line_tips.insert(key, (fx_tag, fx, end));
                }
            }
            for (p, h, fx, stretch, rot, life) in std::mem::take(&mut game.line_shows) {
                // SECTION: effects the simulation asked for this frame (Game::place_fx), mods' effects
                fx_tag += 1;
                if particles.spawn_display(&fx, [p[0], h, p[1] - h / tan60], 1.0, rot, false, Some(fx_tag)) {
                    particles.set_stretch(fx_tag, stretch);
                    degree_texts.push((fx_tag, game.sim_elapsed + (life * 60.0).round() as u64));
                }
            }
            particles.shots = visual_start.is_none() || visual_restarted.1;
            for (p, h, fx, k, rot) in std::mem::take(&mut game.muzzle_fx) {
                // (Their EffectModels have useCenterPosition: the middle of the map, not the eject point and not turned. The
                // Sniper Paragon's supply plane shadow; the Super Monkey Beacon's storms are fullscreen ones too, 5 s.)
                match fx.as_str() {
                    "SniperPlaneParagonCashFullScreenFX" => {
                        // (Real vq5_Phayze: its root at 0,0,0, facing as any effect of rotation 0: in from the right.)
                        particles.spawn_display(&fx, [0.0; 3], k, 0.0, false, None)
                    }
                    "SuperMonkeyStormPro200" | "SuperMonkeyStormPro300A" | "SuperMonkeyStormPro300B" => particles.spawn_fullscreen(&fx, [0.0; 3], k, 5.0),
                    _ => particles.spawn_display(&swapped(&game, p, &fx), [p[0], h, p[1] - h / tan60], k, rot, false, None),
                };
            }
            // The same with their model's flags (Game::eject_effects): where and how long the game plays them.
            eject_follow.retain(|(tag, tower)| {
                let at = game.towers.iter().find(|t| t.id == *tower).map(|t| t.pos);
                if let Some(p) = at {
                    particles.set_pos(*tag, [p[0], 0.0, p[1]]);
                }
                at.is_some() && particles.has(*tag)
            });
            for s in std::mem::take(&mut game.eject_shots) {
                let fx = match game.towers.iter().find(|t| t.id == s.tower).map(|t| t.pos) {
                    Some(p) => swapped(&game, p, &s.fx),
                    None => s.fx.clone(),
                };
                let at = [s.pos[0], s.h, s.pos[1] - s.h / tan60];
                particles.note(|| format!("E {} {fx} {at:?}", game.sim_elapsed));
                if s.throwaway && !area_free(&mut effect_cells, &fx, [at[0], at[2]], map_motion_clock) {
                    continue;
                }
                if s.full {
                    particles.spawn_fullscreen(&fx, at, s.scale, s.life.unwrap_or(12.0));
                    continue;
                }
                fx_tag += 1;
                if particles.spawn_display(&fx, at, s.scale, s.rot, false, s.follow.then_some(fx_tag)) {
                    particles.set_last_life(s.life.or(s.follow.then_some(12.0)));
                    if s.follow {
                        eject_follow.push((fx_tag, s.tower));
                    }
                }
            }
            particles.shots = false;
            // A presentation module's `spawn_effect`: this machine only, never in `game.place_fx`.
            for (p, fx, k) in std::mem::take(&mut present_effects) {
                match power_fullscreen.get(&fx) {
                    Some(&life) => particles.spawn_fullscreen(&fx, [p[0], 0.0, p[1]], k, life),
                    None => particles.spawn(&fx, [p[0], 0.0, p[1]], k),
                };
            }
            // FreezeNearbyWater (ZoneEnter / ZoneExit): a land tower on water in an Ice Monkey's
            // zone shows its freezeAsset (FrozenPlatform) under it, kept while it stays in the zone.
            for t in 0..game.towers.len() {
                let id = game.towers[t].id;
                let want = game.frozen_platform(t).and_then(|o| game.tier(o).and_then(|tr| tr.freeze_fx.clone()));
                let tag = ICE_FX_TAG | id;
                match (want, ice_seen.get(&id)) {
                    (Some(fx), Some(cur)) if *cur == fx => particles.set_pos(tag, [game.towers[t].pos[0], 0.0, game.towers[t].pos[1]]),
                    (Some(fx), _) => {
                        particles.kill(tag);
                        let p = game.towers[t].pos;
                        particles.spawn_sim(&fx, [p[0], 0.0, p[1]], 1.0, 0.0, Some(tag));
                        // (On the water, under the bloons.)
                        particles.set_back(tag);
                        ice_seen.insert(id, fx);
                    }
                    (None, Some(_)) => {
                        particles.kill(tag);
                        ice_seen.remove(&id);
                    }
                    (None, None) => {}
                }
            }
            // MoabTakedown's displayAtEject (the Navarch's HookPortal) where each hook's rope starts, while the hook is out.
            hook_portals.retain(|k, tag| {
                let live = game.hooks.iter().any(|h| (h.owner, h.target) == *k);
                if !live {
                    particles.kill(*tag);
                }
                live
            });
            for h in &game.hooks {
                let Some(name) = h.portal.as_ref().filter(|_| !hook_portals.contains_key(&(h.owner, h.target))) else { continue };
                fx_tag += 1;
                particles.spawn_display(&format!("sub_{name}"), [h.start[0], 50.0, h.start[1] - 50.0 / tan60], 1.0, 0.0, false, Some(fx_tag));
                hook_portals.insert((h.owner, h.target), fx_tag);
            }
            // CreateNearbyWater (ZoneEnter / ZoneExit): the freezeAsset (WaterPlatform's whirlpool) of each water tower in
            // whose zone another one stands on land, under it. Twice, 0 and 1 high: MermonkeyWaterTowerMutator.Mutate
            // (VERIFIED-DECOMP 58.2 @0x181569fb0) adds a DisplayModel and a ShowDisplayForTerrainModel (both captured in
            // vis_look_t5_18).
            let pool_sources = game.pool_sources();
            let pools: Vec<(u64, u64, String, [f32; 2])> = (0..game.towers.len())
                .flat_map(|t| game.pools_under(t, &pool_sources).into_iter().map(move |(o, fx)| (t, o, fx.to_string())))
                .map(|(t, o, fx)| (game.towers[t].id, o, fx, game.towers[t].pos))
                .collect();
            // SECTION: effects that stay while something is there: pools, Vigilante, zones
            pool_seen.retain(|k, tags| {
                let live = pools.iter().any(|p| (p.0, p.1) == *k);
                if !live {
                    tags.iter().for_each(|&tag| particles.kill(tag));
                }
                live
            });
            for (id, o, fx, p) in pools {
                let at = [[p[0], 0.0, p[1]], [p[0], 1.0, p[1] - 1.0 / 60f32.to_radians().tan()]];
                if let Some(tags) = pool_seen.get(&(id, o)) {
                    (0..2).for_each(|i| particles.set_pos(tags[i], at[i]));
                } else {
                    let tags = [fx_tag + 1, fx_tag + 2];
                    fx_tag += 2;
                    for i in 0..2 {
                        particles.spawn_sim(&fx, at[i], 1.0, 0.0, Some(tags[i]));
                        particles.set_back(tags[i]);
                    }
                    pool_seen.insert((id, o), tags);
                }
            }
            // VigilanteTowerBehavior: the mutator's buffDisplay (VigilanteBuff) on the tower while
            // the buff runs.
            for t in 0..game.towers.len() {
                let id = game.towers[t].id;
                let tag = VIG_FX_TAG | id;
                let fx = game.tier(t).and_then(|tr| tr.vigilante_fx.clone()).filter(|_| game.vigilante_active(t));
                match (fx, vig_seen.contains(&id)) {
                    (Some(fx), false) => {
                        let p = game.towers[t].pos;
                        particles.spawn_sim(&fx, [p[0], 0.0, p[1]], 1.0, 0.0, Some(tag));
                        vig_seen.insert(id);
                    }
                    (None, true) => {
                        particles.kill(tag);
                        vig_seen.remove(&id);
                    }
                    _ => {}
                }
            }
            // An ability support zone's displayModel on each tower it buffs (Thunder's Decree), kept
            // while the zone reaches it.
            {
                let mut live: Vec<(u64, String)> = Vec::new();
                for t in 0..game.towers.len() {
                    if game.towers[t].sub.is_some() {
                        continue;
                    }
                    let id = game.towers[t].id;
                    let p = game.towers[t].pos;
                    for fx in game.zone_displays(t) {
                        let key = (id, fx.clone());
                        if !zone_seen.contains_key(&key) {
                            fx_tag += 1;
                            let tag = ZONE_FX_TAG | (fx_tag & 0xFFFF_FFFF);
                            particles.spawn_sim(&fx, [p[0], 0.0, p[1]], 1.0, 0.0, Some(tag));
                            zone_seen.insert(key.clone(), tag);
                        }
                        // (On the tower, turning with it: real va_Skywarden_050.)
                        if let Some(&tag) = zone_seen.get(&key) {
                            let yaw = game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, &game.towers[t]));
                            particles.set_display_pose(tag, [p[0], 0.0, p[1]], yaw);
                        }
                        live.push(key);
                    }
                }
                zone_seen.retain(|k, tag| {
                    let keep = live.contains(k);
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
            }
            // SpiritOfTheForest.AddObjectAtPosition (VERIFIED-DECOMP @0x180d92f10): each vine the
            // spreading ring reaches, its effect at its rotation, kept with the tower. Update (@0x180d95240) then sets its
            // scale from minScaleVector (0) to maxScaleVector (1) over scaleTime (0.5 s), a step at a time: the random scale
            // it was made with is gone (real vb_Druid_050: 0.1333 at step 44, 0.5333 at 56, all the same). A Spike Paragon's pieces
            // (SpikeParagonDamageZone.Update @0x1810c4260) grow each at a speed of its own, an unseeded random 9 to 14 tenths of
            // scaleTime's seconds a second, to the first step at or past full size (real va_SpikeFactory_paragon: .03 to .0467 a step, to 1.0 - 1.04).
            for t in 0..game.towers.len() {
                // SECTION: Spirit of the Forest's vines, Spike pieces, Vigilante marks
                let id = game.towers[t].id;
                let objs = &game.towers[t].spirit_objs;
                let high = &game.towers[t].spirit_high;
                // (Those Initialise made grew in the same step already.)
                let first = !spirit_shown.contains_key(&id);
                let own = game.tier(t).and_then(|tr| tr.spirit.as_ref()).is_some_and(|s| s.pos_rot);
                let done = spirit_shown.entry(id).or_insert(0);
                if *done > objs.len() {
                    *done = 0;
                    particles.kill(SPIRIT_FX_TAG | id);
                }
                for (k, (p, name, rot, scale)) in objs.iter().enumerate().skip(*done) {
                    // (Their height moves them down the map, so that they lie where the camera sees the path: real va_Druid_050, 2 high and
                    // 1.1547 lower; va_SpikeFactory_paragon the same.)
                    let h = high.get(k).copied().unwrap_or(2.0);
                    if particles.spawn_sim(name, [p[0], h, p[1] - h / 3f32.sqrt()], *scale, *rot, Some(SPIRIT_FX_TAG | id)) {
                        let v = if own { 9 + particles.random_below(6) } else { 10 };
                        particles.grow_last(game.sim_elapsed.saturating_sub(first as u64), 300u32.div_ceil(v), v as f32 / 300.0);
                    }
                }
                // (At the very back of their sorting layer, which for the vines, Ground, is over every effect on Default: real
                // va_Druid_paragon 246, the vines over the Druid's cloud. The spikes, solid on Default, lie under everything.)
                if *done < objs.len() {
                    particles.set_lowest(SPIRIT_FX_TAG | id);
                }
                *done = objs.len();
            }
            spirit_shown.retain(|id, _| {
                let live = game.towers.iter().any(|t| t.id == *id);
                if !live {
                    particles.kill(SPIRIT_FX_TAG | *id);
                }
                live
            });
            // Immunity.SpawnEffects / RemoveImmunity (VERIFIED-DECOMP @0x180e36a20 / @0x180e36740):
            // the ability's effect at every track end point (Map.GetTrackEndPoints) while leaks are
            // forgiven.
            {
                let on = game.leak_immune > 0.0;
                if on && !immune_fx_on {
                    let fx = (0..game.towers.len()).find_map(|t| game.tier(t).and_then(|tr| tr.abilities.iter().find_map(|a| a.immunity_fx.clone())));
                    if let Some((fx, k)) = fx {
                        for tr in &game.tracks {
                            if let Some(e) = tr.segments().last() {
                                particles.spawn_sim(&fx, [e[0], 0.0, e[1]], k, 0.0, Some(IMMUNE_FX_TAG));
                            }
                        }
                    }
                } else if !on && immune_fx_on {
                    particles.kill(IMMUNE_FX_TAG);
                }
                immune_fx_on = on;
            }
            vig_seen.retain(|id| {
                let live = game.towers.iter().any(|t| t.id == *id);
                if !live {
                    particles.kill(VIG_FX_TAG | *id);
                }
                live
            });
            ice_seen.retain(|id, _| {
                let live = game.towers.iter().any(|t| t.id == *id);
                if !live {
                    particles.kill(ICE_FX_TAG | *id);
                }
                live
            });
            // JungleVineEffect.Collide (VERIFIED-DECOMP @0x180cc23b0): the back display, a stand-in
            // bloon (bloonEffectDisplay) and the front display at the grabbed bloon. The stand-in
            // is the static list's entry for its baseId (White / Purple as Black, Lead as Zebra),
            // made with its camo / regrow (BloonType.Construct); effectFrames = duration x 60,
            // degradeStep = effectFrames / (index + 1).
            for (p, kind, frames, front, back) in std::mem::take(&mut game.vine_fx) {
                const LIST: [&str; 9] = ["Red", "Blue", "Green", "Yellow", "Pink", "Black", "Zebra", "Rainbow", "Ceramic"];
                let d = &game.defs[kind];
                let base = match d.base_id.as_str() {
                    "White" | "Purple" => "Black",
                    "Lead" => "Zebra",
                    b => b,
                };
                let Some(idx) = LIST.iter().position(|n| *n == base) else { continue };
                let name = game.bloon_name(kind).unwrap_or("");
                let (camo, regrow) = (d.is_camo || name.contains("Camo"), name.contains("Regrow"));
                let step = frames / (idx as i32 + 1);
                vine_tag += 1;
                let tag = VINE_FX_TAG | vine_tag;
                // (At the bloon's display height, 20, moved back along the camera tilt as the
                // bloons are drawn.)
                let at = [p[0], 20.0, p[1] - 20.0 / tan60];
                // (The back display draws under the bloons, the stand-in among them, the front over.)
                particles.spawn_display(&back, at, 1.0, 0.0, false, Some(tag | VINE_BACK));
                particles.set_back(tag | VINE_BACK);
                particles.spawn_display(&front, at, 1.0, 0.0, false, Some(tag));
                vines.push((tag, p, idx, camo, regrow, frames, step, step, None));
            }
            // JungleVineEffect.Process (VERIFIED-DECOMP @0x180cc3140), each sim frame: stepCount - 1;
            // below 0 it restarts at degradeStep and the stand-in steps one entry down the list;
            // when effectFrames runs out the stand-in hides and both displays take animation state
            // 2 (their End clips; gone after them).
            let vnow = game.sim_elapsed;
            let steps = vnow.saturating_sub(vine_clock).min(600) as i32;
            vine_clock = vnow;
            for _ in 0..steps {
                for v in vines.iter_mut() {
                    if let Some(e) = &mut v.8 {
                        *e -= 1;
                        continue;
                    }
                    if v.5 < 1 {
                        continue;
                    }
                    v.5 -= 1;
                    v.7 -= 1;
                    if v.7 < 0 {
                        v.7 = v.6;
                        v.2 = v.2.saturating_sub(1);
                    }
                    if v.5 <= 0 {
                        particles.set_anim_state(v.0, 2);
                        particles.set_anim_state(v.0 | VINE_BACK, 2);
                        v.8 = Some(VINE_END_FRAMES);
                    }
                }
            }
            vines.retain(|v| {
                // SECTION: vines end; rotating extras; effects at the ability's position
                let done = v.8.is_some_and(|e| e <= 0);
                if done {
                    particles.kill(v.0);
                    particles.kill(v.0 | VINE_BACK);
                }
                !done
            });
            // CreateEffectProjectileAfterTime (Process @0x180ca04c0): its effect once timeFrames
            // have passed since it was made (again every timeFrames with repeat), at the projectile
            // or, useTargetPosition, its target (the Sub's missile-pod FXDown, Tack Paragon meteors).
            // FlipFollowPath.Flip (VERIFIED-DECOMP @0x180c81de0) with its effect flag (the hand button,
    // OnTsmThemeAction): effectOnFlip at the tower when its hand changes.
    for t in &game.towers {
        let was = flip_seen.insert(t.id, t.flip);
        if was.is_some_and(|w| w != t.flip) {
            if let Some((fx, k)) = game.tier_of(t).and_then(|tr| tr.attacks.iter().flat_map(|a| a.weapons.iter()).find_map(|w| w.flip_fx.clone())) {
                particles.spawn_sim(&fx, [t.pos[0], 0.0, t.pos[1]], k, 0.0, None);
            }
        }
    }
    flip_seen.retain(|id, _| game.towers.iter().any(|t| t.id == *id));
    // SniperAmmoSwapBehavior.DoAbility (VERIFIED-DECOMP @0x180e56250): when the ammo arrives
    // (initialDelay after the ability), mainMonkeyAbilityEffect plays on the tower.
    for t in &game.towers {
        let on = t.ammo.as_ref().is_some_and(|(d, _, _)| *d <= 0.0) || t.ammo_given.is_some();
        if on && ammo_seen.insert(t.id) {
            if let Some((fx, k)) = t.ammo_given.as_ref().map(|(_, am)| am).or(t.ammo.as_ref().map(|(_, _, am)| am)).and_then(|am| am.fx.clone()) {
                particles.spawn_sim(&fx, [t.pos[0], 0.0, t.pos[1]], k, 0.0, None);
            }
        } else if !on {
            ammo_seen.remove(&t.id);
        }
    }
    if !after_fx_seen.is_empty() {
        let live: HashSet<u64> = game.projectiles.iter().map(|p| p.uid).collect();
        after_fx_seen.retain(|(uid, _), _| live.contains(uid));
    }
            for p in &game.projectiles {
                for (i, a) in p.spec.after_fx.iter().enumerate() {
                    if a.frames < 1 {
                        continue;
                    }
                    let frames = game.after_fx_frames(p, a);
                    let next = after_fx_seen.entry((p.uid, i)).or_insert(frames);
                    if *next < 0.0 || p.age < *next {
                        continue;
                    }
                    *next = if a.repeat { p.age + frames } else { -1.0 };
                    // (SpawnEffect @0x180fc6540: at its Position, height too.)
                    let (at, z) = if a.target { p.target.and_then(|id| game.bloons.iter().find(|b| b.id == id)).map_or((p.pos, p.z), |b| (b.pos, 20.0)) } else { (p.pos, p.z) };
                    particles.spawn_sim(&a.fx, [at[0], z, at[1] - z / tan60], a.scale, 0.0, None);
                }
            }
            // CreateEffectOnParentOnAttackModel: as a sub-tower attacks (a new throw restarts its
            // attack_t), its effect on the parent tower (the Trance Totem's spiral on its Mermonkey).
            for t in 0..game.towers.len() {
                let tw = &game.towers[t];
                let Some((Some(fx), k)) = game.tier(t).and_then(|tr| tr.parent_attack_fx.clone()) else { continue };
                let Some(parent) = tw.sub.as_ref().and_then(|s| game.towers.iter().find(|o| o.id == s.parent)) else { continue };
                let last = parent_fx_seen.insert(tw.id, tw.attack_t).unwrap_or(f32::MAX);
                if tw.attack_t < f32::MAX && tw.attack_t < last {
                    particles.spawn_sim(&fx, [parent.pos[0], 0.0, parent.pos[1]], k, 0.0, None);
                }
            }
            // Simulation.CreateTextEffect (Lead to Gold's "$50"): the prefab with its text set,
            // removed after its lifespan.
            for (p, fx, text, life, h) in game.text_fx.drain(..) {
                fx_tag += 1;
                // (At a height, moved back along the camera tilt as the air units are drawn. Text displays face the camera:
                // vis_look_t5_09.fx, CashUp's text 10 to 40 up its own axis moves 0.5 up and 0.866 back per unit.)
                if particles.spawn_display(&fx, [p[0], h, p[1] - h / tan60], 1.0, 0.0, true, Some(fx_tag)) {
                    particles.set_text(fx_tag, &text);
                    // (Their CreateTextEffect callers pass DisplayCategory Default (1): not scaled.)
                    particles.set_category(fx_tag, particles::CAT_DEFAULT);
                    degree_texts.push((fx_tag, game.sim_elapsed + (life * 60.0).round() as u64));
                }
            }
            // (Damage.Collide's crit text and ShowTextOnHitModel's: CritText.prefab for 1 s, its own clip, DisplayCategory Effect: below an
            // Effects Scale of 1 Scene.PresentText @0x18187a220 hides it.)
            for p in game.hit_texts.drain(..) {
                fx_tag += 1;
                if particles.spawn_display("CritText", [p[0], 0.0, p[1]], 1.0, 0.0, true, Some(fx_tag)) {
                    particles.set_category(fx_tag, particles::CAT_EFFECT);
                    degree_texts.push((fx_tag, game.sim_elapsed + 60));
                }
            }
            // SECTION: effects while attacking (CreateEffectWhileAttacking), extra displays without a mesh
            // CreateEffectWhileAttacking (VERIFIED-DECOMP 58.2 Process @0x1810f0990): its loop while the attack has a target. Without one it
            // plays on for delayUntilExitEffect (1 s on each with an exit effect, 0 on the others) and only then gives way to the exit effect;
            // a target in the meantime calls that off.
            {
                let mut on = HashSet::default();
                for t in 0..game.towers.len() {
                    let tw = &game.towers[t];
                    // (Also an attack an ability switches on: Rogue Wave's.)
                    let Some([fx, exit]) = game.tier(t).and_then(|tr| tr.attacks.iter().find_map(|a| a.while_fx.as_ref())).or_else(|| tw.temp.iter().find_map(|x| x.attack.while_fx.as_ref())) else { continue };
                    // The real Inferno Ring never shows its loop or exit effect: capture vis_tack500_long (1800 frames
                    // of continuous attacking, 240 meteor frames) has no InfernoRingLoop / InfernoRingLoopExit systems,
                    // although CreateEffectWhileAttacking.Process (@1810f0990) spawns the effect while the attack has a
                    // target. HYPOTHESIS: the Tack attack's HasValidTarget (@1810d80f0) is false (no frameTarget).
                    if fx == "InfernoRingLoop" {
                        continue;
                    }
                    let live = while_fx_live.get(&tw.id).copied();
                    let until = if tw.attacking_fx { None } else {
                        let Some((_, until)) = live else { continue };
                        let until = until.unwrap_or(game.sim_elapsed + if exit.is_empty() { 0 } else { 60 });
                        if game.sim_elapsed >= until {
                            continue;
                        }
                        Some(until)
                    };
                    on.insert(tw.id);
                    while_fx_live.insert(tw.id, (tw.pos, until));
                    if live.is_none() {
                        particles.spawn_tagged(fx, [tw.pos[0], 0.0, tw.pos[1]], WHILE_FX_TAG | tw.id);
                    }
                    // (It hangs on the tower and turns with it: real vb_Bloonscrapper_000 and 500.)
                    if tw.hover.is_none() {
                        particles.set_pose(WHILE_FX_TAG | tw.id, [tw.pos[0], 0.0, tw.pos[1]], game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, tw)));
                    }
                    // LinkDisplayScaleToTowerRangeModel: the loop at range / displayRadius (Inferno
                    // Ring with more range).
                    if let Some(r) = game.tier(t).and_then(|tr| tr.range_links.iter().find(|(n, _)| n == fx).map(|(_, r)| *r)).filter(|r| *r > 0.0) {
                        particles.set_scale(WHILE_FX_TAG | tw.id, game.range(t) / r);
                    }
                }
                // A tier's meshless extra displays (Mermonkey's bases, Hot Spot's glow): looping
                // effects on the tower, scaled to range / displayRadius where linked.
                {
                    const EXTRA_FX_TAG: u64 = 1 << 60;
                    const AIR_STUN_BIT: u64 = 1 << 52;
                    const BARRIER_BIT: u64 = 1 << 51;
                    let mut barriers: Vec<(u64, i32)> = Vec::new();
                    // (In tag order: the effects started together share one random stream, so a hash map's
                    // order would make two players' pictures, and two runs', differ.)
                    let mut want: std::collections::BTreeMap<u64, (u64, String, [f32; 2], f32)> = Default::default();
                    // (Where an air unit's effect sits, and its yaw.)
                    let mut on_air: HashMap<u64, ([f32; 3], Option<f32>)> = HashMap::default();
                    // (A tower's extra display's yaw, its systems' and sprites' as its mesh's: 180, or the tower's.)
                    let mut extra_yaw: HashMap<u64, f32> = HashMap::default();
                    for t in 0..game.towers.len() {
                        let tw = &game.towers[t];
                        let Some(tr) = game.tier(t) else { continue };
                        for (k, ex) in tr.extras.iter().enumerate() {
                            let name = game.paragon_display(tw, &ex.name).unwrap_or_else(|| ex.name.clone());
                            // (Or the particle systems and sprites of one with a mesh: a Mermonkey 5xx base's ink whirlpool, Arctic Wind's rings.)
                            let sub = format!("sub_{}", ex.name);
                            let name = if extra_kind.get(&name).is_some_and(|k| !k.0 && k.1) {
                                name
                            } else if *hover_fx_ok.entry(sub.clone()).or_insert_with(|| crate::packed::exists(&root.join("effects").join(&sub).join("effect.json"))) {
                                sub
                            } else {
                                continue;
                            };
                            let link = tr.range_links.iter().find(|(n, _)| *n == ex.name).map(|(_, r)| *r).filter(|r| *r > 0.0);
                            // (Corvus' Malevolence shows only while that spell runs.)
                            let paused = tr.range_hide.iter().any(|(n, a)| *n == ex.name && !game.corvus_attack_on(t, a));
                            let scale = if paused { 0.0 } else { ex.scale * link.map_or(1.0, |r| game.range(t) / r) };
                            let turned = if ex.still || tw.air.is_some() || tw.hover.is_some() { std::f32::consts::PI } else { game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, tw)) };
                            extra_yaw.insert(EXTRA_FX_TAG | (tw.id << 4) | k as u64, turned);
                            want.insert(EXTRA_FX_TAG | (tw.id << 4) | k as u64, (tw.id, name, [tw.pos[0] + ex.offset[0], tw.pos[1] - ex.offset[1]], scale));
                        }
                        // A Monkey Fan Club fan's effect (MonkeyFanClubModel.effectId) while it's a fan.
                        // (The tower that used it: its leader effect, MonkeyFanClubModel.effectLeaderId.)
                        let leader = game.fan_leaders.contains(&tw.id);
                        if let Some(name) = tw.fan.as_ref().and_then(|(fc, _)| if leader { fc.leader_fx.clone().or(fc.fan_fx.clone()) } else { fc.fan_fx.clone() }) {
                            if *extra_kind.entry(name.clone()).or_insert_with(|| (false, crate::packed::exists(&root.join("effects").join(&name).join("effect.json")))) == (false, true) {
                                want.insert(EXTRA_FX_TAG | (tw.id << 4) | 6, (tw.id, name, tw.pos, 1.0));
                            }
                        }
                        // CreateEffectOnAirUnitModel: kept on the air unit (Heli Downdraft's gust), at its
                        // height and turned with it (VERIFIED-DECOMP 58.2 CreateEffect @0x18103de00: the unit's
                        // transform is SpawnEffect's; vis_helipilot_050.fx: height 250, yaw = the Heli's).
                        if let (Some(name), Some(a)) = (tr.air_fx.clone(), tw.air.as_ref()) {
                            if *extra_kind.entry(name.clone()).or_insert_with(|| (false, crate::packed::exists(&root.join("effects").join(&name).join("effect.json")))) == (false, true) {
                                on_air.insert(EXTRA_FX_TAG | (tw.id << 4) | 7, (in_air(a.pos, a), Some(heli_yaw(a))));
                                want.insert(EXTRA_FX_TAG | (tw.id << 4) | 7, (tw.id, name, a.pos, 1.0));
                            }
                        }
                        // A boss' stun is on the tower (below) and on its air unit too, not turned with it (real vqd_Vortex 885: eight towers,
                        // two planes' own towers, three planes).
                        if let Some(a) = tw.air.as_ref().filter(|_| tw.boss_stun > 0.0 && !tw.boss_stun_fx.is_empty()) {
                            let tag = EXTRA_FX_TAG | AIR_STUN_BIT | (tw.id << 4);
                            on_air.insert(tag, (in_air(a.pos, a), None));
                            want.insert(tag, (tw.id, tw.boss_stun_fx.clone(), a.pos, 1.0));
                        }
                        if let Some(a) = tw.air.as_ref() {
                            // Flight Boost's effects while it lasts, on the workshop and on her (FlightBoostAbility.Activate, VERIFIED-DECOMP 58.2 @0x181167350),
                            // and her gun's glow while its next shot is the special one (ChangeProjectilePerEmit.Process @0x180f927d0,
                            // DuplicateProjectilePerEmit.UpdateEffect @0x180f98c20): both while each is the gun in use, or both guns fire.
                            let mut on: Vec<(u64, &(String, f32), bool)> = Vec::new();
                            if a.rm_boost.is_some() {
                                if let Some([shop, her]) = tr.abilities.iter().find_map(|x| x.flight_fx.as_ref()) {
                                    on.extend(shop.iter().map(|f| (0, f, false)));
                                    on.extend(her.iter().map(|f| (1, f, true)));
                                }
                            }
                            for (w, st) in tr.attacks.iter().flat_map(|x| x.weapons.iter()).zip(&tw.weapons) {
                                let first = |m: i32, every: i32| every > 0 && (m + 1) % every == 0;
                                if let Some(f) = w.change_emit.as_ref().filter(|c| first(st.change_n, c.every) && (a.rm_emit_both || !tw.weapon_b)).and_then(|c| c.fx.as_ref()) {
                                    on.push((2, f, true));
                                }
                                if let Some(f) = w.dup_emit.as_ref().filter(|d| first(st.dup_n, d.every) && (a.rm_emit_both || tw.weapon_b)).and_then(|d| d.fx.as_ref()) {
                                    on.push((3, f, true));
                                }
                            }
                            for (k, (name, scale), up) in on {
                                if extra_kind.entry(name.clone()).or_insert_with(|| (false, crate::packed::exists(&root.join("effects").join(name).join("effect.json")))).1 {
                                    let tag = EXTRA_FX_TAG | AIR_STUN_BIT << (k + 1) | (tw.id << 4);
                                    if up {
                                        on_air.insert(tag, (in_air(a.pos, a), None));
                                    }
                                    want.insert(tag, (tw.id, name.clone(), if up { a.pos } else { tw.pos }, *scale));
                                }
                            }
                        }
                        // Magic Barrier's own, one before every track's end, by its state.
                        if let Some((name, state, places)) = game.magic_barrier(t) {
                            for (k, p) in places.into_iter().enumerate().take(16) {
                                let tag = EXTRA_FX_TAG | BARRIER_BIT | (tw.id << 4) | k as u64;
                                extra_yaw.insert(tag, std::f32::consts::PI);
                                barriers.push((tag, state));
                                want.insert(tag, (tw.id, name.clone(), p, 1.0));
                            }
                        }
                        // ToggleEffectWhileAbilityActiveModel: the effect of the ability's state (the
                        // Druid Paragon's cyclone, by degree; Primordial Wrath's while it is on).
                        for (ai, ab) in tr.abilities.iter().enumerate() {
                            let Some(base) = ab.toggle_fx.as_ref().and_then(|(on, off)| if ab.primordial.is_some() && tw.pab.primordial.is_some() { on.clone() } else { off.clone() }) else { continue };
                            let name = game.paragon_display(tw, &base).unwrap_or(base);
                            if !extra_kind.entry(name.clone()).or_insert_with(|| (false, crate::packed::exists(&root.join("effects").join(&name).join("effect.json")))).1 {
                                continue;
                            }
                            // (Its flames rise behind the Druid: at 180, real va_Druid_paragon.)
                            let tag = EXTRA_FX_TAG | (tw.id << 4) | (8 + ai as u64).min(15);
                            extra_yaw.insert(tag, std::f32::consts::PI);
                            want.insert(tag, (tw.id, name, tw.pos, 1.0));
                        }
                    }
                    let stale: Vec<u64> = extra_fx_live.iter().filter(|(tag, (_, n))| want.get(*tag).is_none_or(|w| w.1 != *n)).map(|(tag, _)| *tag).collect();
                    for tag in stale {
                        extra_fx_live.remove(&tag);
                        particles.kill(tag);
                    }
                    for (tag, (id, name, p, scale)) in want {
                        if !extra_fx_live.contains_key(&tag) {
                            if !particles.spawn_sim(&name, [p[0], 0.0, p[1]], 1.0, 0.0, Some(tag)) {
                                continue;
                            }
                            extra_fx_live.insert(tag, (id, name));
                        }
                        match on_air.get(&tag) {
                            Some(&(at, Some(yaw))) => particles.set_pose(tag, at, yaw),
                            Some(&(at, None)) => particles.set_pos(tag, at),
                            None => match extra_yaw.get(&tag) {
                                // (Adora's Ball of Light stands at 180 whatever it shoots at: real shot_adora_sungod, shot_adoras_temple_dark2.)
                                Some(&yaw) => { let yaw = if particles.faces_camera(tag) { std::f32::consts::PI } else { yaw }; particles.set_display_pose(tag, [p[0], 0.0, p[1]], yaw) }
                                None => particles.set_pos(tag, [p[0], 0.0, p[1]]),
                            },
                        }
                        particles.set_scale(tag, scale);
                    }
                    barrier_states.retain(|tag, _| extra_fx_live.contains_key(tag));
                    for (tag, state) in barriers {
                        if extra_fx_live.contains_key(&tag) {
                            match barrier_states.insert(tag, state) {
                                None => particles.set_anim_state(tag, state),
                                Some(old) if old != state => particles.set_anim_state_next(tag, state),
                                _ => {}
                            }
                        }
                    }
                }
                let mut gone: Vec<(u64, [f32; 2])> = while_fx_live.iter().filter(|(id, _)| !on.contains(id)).map(|(id, p)| (*id, p.0)).collect();
                gone.sort_by_key(|g| g.0);
                for (id, p) in gone {
                    while_fx_live.remove(&id);
                    particles.kill(WHILE_FX_TAG | id);
                    let exit = game.towers.iter().position(|o| o.id == id).and_then(|t| game.tier(t).and_then(|tr| tr.attacks.iter().find_map(|a| a.while_fx.as_ref())).map(|f| f[1].clone()));
                    if let Some(exit) = exit {
                        particles.spawn_sim(&exit, [p[0], 0.0, p[1]], 1.0, 0.0, None);
                    }
                }
            }
            // A Paragon purchase (ParagonTower.StartSacrifice / MakeNewInvestmentEffect / Process
            // / Finish): an investment orb at each sacrificed tower at investmentEffectHeight
            // (display height: drawn back along the camera tilt like MOABs, over its tower), sized
            // effectMinScale..effectMaxScale over investStartScale..investEndScale cash (the Tier5
            // orb, unscaled, for a tier-5 tower). The orbs fly to the Paragon (+ its
            // investmentEffectDestYOffset in y) until 1.5 s (serialized as effectsStartMovingAtFrame)
            // along start + dir * dist * 2^((t - 1) * investmentEffectExponent) (powf, Process 58.2 @0x1810833a0; real vi_ParagonAce), then shrink to
            // nothing over effectScaleDownTime. effectDuring plays on the Paragon until Finish,
            // which plays endEffect, then the degree text (ParagonDegree.prefab, below).
            let disp = |p: [f32; 2], h: f32| [p[0], h, p[1] - h / tan60];
            for s in game.sacrifices.drain(..) {
                let Some(fx) = game.towers.iter().find(|t| t.id == s.tower)
                    .and_then(|t| game.tower_tiers[t.def].as_ref()).and_then(|x| x.paragon.as_ref()).and_then(|p| p.sacrifice.clone()) else { continue };
                fx_tag += 1;
                let during = fx_tag;
                // SECTION: temple sacrifices, paragon degree texts
                // (StartSacrifice / MakeNewInvestmentEffect / Finish: Simulation.SpawnEffect at
                // rotation 0, a persistent effect entity whose display shows at angle 180 (recording
                // dart_paragon_fx); sprite or 3D by its prefab (particles::Particles::spawn_display).)
                if let Some((name, k)) = &fx.during {
                    particles.spawn_display(name, [s.at[0], 0.0, s.at[1]], *k, 180.0, false, Some(during));
                }
                let h = fx.get("investmentEffectHeight");
                let dest = [s.at[0], s.at[1] + fx.get("investmentEffectDestYOffset")];
                let mut orbs = Vec::new();
                for &(p, cash, t5) in &s.orbs {
                    let (lo, hi) = (fx.get("investStartScale"), fx.get("investEndScale"));
                    let (mn, mx) = (fx.get("effectMinScale"), fx.get("effectMaxScale"));
                    let c = cash as f32;
                    let k = if c <= lo { mn } else if c >= hi { mx } else { (c - lo) / (hi - lo) * (mx - mn) + mn };
                    let (eff, scale) = match (&fx.invest_t5, &fx.invest) {
                        (Some((n, _)), _) if t5 => (n.clone(), 1.0),
                        (_, Some((n, m))) => (n.clone(), k * m),
                        _ => continue,
                    };
                    fx_tag += 1;
                    if particles.spawn_display(&eff, disp(p, h), scale, 180.0, false, Some(fx_tag)) {
                        let d = [dest[0] - p[0], dest[1] - p[1]];
                        let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
                        let dir = if dist > 0.0 { [d[0] / dist, d[1] / dist] } else { [0.0, 0.0] };
                        orbs.push((fx_tag, p, dir, dist, scale));
                    }
                }
                sacrifices.push((s, fx, during, orbs, false));
            }
            let frame = game.sim_elapsed;
            for (s, fx, during, orbs, ended) in sacrifices.iter_mut() {
                let el = frame.saturating_sub(s.start) as f32;
                let move_f = (fx.get("effectsStartMovingAtFrame") * 60.0).round().max(1.0);
                let shrink_f = (fx.get("effectScaleDownTime") * 60.0).round().max(1.0);
                let h = fx.get("investmentEffectHeight");
                let kx = fx.get("investmentEffectExponent");
                orbs.retain(|&(tag, p, dir, dist, scale)| {
                    if el < move_f {
                        let f = ((el / move_f - 1.0) * kx).exp2() * dist;
                        particles.set_pos(tag, disp([p[0] + dir[0] * f, p[1] + dir[1] * f], h));
                        true
                    } else if el < move_f + shrink_f {
                        particles.set_pos(tag, disp([p[0] + dir[0] * dist, p[1] + dir[1] * dist], h));
                        particles.set_scale(tag, scale * (move_f + shrink_f - el) / shrink_f);
                        true
                    } else {
                        particles.kill(tag);
                        false
                    }
                });
                if !*ended && frame >= s.active_at {
                    *ended = true;
                    particles.kill(*during);
                    if let Some((name, k)) = &fx.end {
                        particles.spawn_display(name, [s.at[0], 0.0, s.at[1]], *k, 180.0, false, None);
                    }
                    // ParagonTower.Finish -> CreateDegreeText (VERIFIED-DISASM @0xd50630, Steam
                    // build): the degree (its mutator's, LocalizationManager.FormatInt) as the
                    // text of degreeTextEffectId (Simulation.CreateTextEffect, its lifespan), at
                    // the tower kept 20 inside worldXMin / worldXMax and 50 above worldZMin
                    // (game y; the clone's y is flipped).
                    if let Some((name, life)) = &fx.degree_text {
                        fx_tag += 1;
                        let at = [s.at[0].clamp(20.0 - game::world::x(), game::world::x() - 20.0), s.at[1].min(game::world::z() - 50.0)];
                        // (Scene.PresentText: a sprite display too.)
                        if particles.spawn_display(name, [at[0], 0.0, at[1]], 1.0, 0.0, true, Some(fx_tag)) {
                            particles.set_text(fx_tag, &s.degree.to_string());
                            particles.set_category(fx_tag, particles::CAT_DEFAULT);
                            degree_texts.push((fx_tag, frame + (life * 60.0).round() as u64));
                        }
                    }
                }
            }
            if degree_texts.iter().any(|&(_, end)| frame >= end) {
                particles.kill_all(&degree_texts.iter().filter(|&&(_, end)| frame >= end).map(|&(tag, _)| tag).collect());
                degree_texts.retain(|&(_, end)| frame < end);
            }
            sacrifices.retain(|(_, _, _, orbs, ended)| !*ended || !orbs.is_empty());
            // SECTION: towers' own particle systems (Ring of Fire's flames)
            // Each tower's own particle systems (Ring of Fire's flames...), restarted when its
            // models change (upgrades) and stopped when it's gone.
            {
                let mut alive = HashSet::default();
                for t in &game.towers {
                    alive.insert(t.id);
                    let key = model_keys(&game, t, &tier_index[t.def]).0;
                    let mut want: Vec<String> = Vec::new();
                    // (Of a squad's members only the officers and leaders: a hundred glowing darts is too much.)
                    if t.sub.as_ref().is_none_or(|s| s.spec.squad && t.tiers.iter().any(|&n| n >= 4)) && t.paragon.is_none() {
                        // (An animated model carries its effects below.)
                        let dirs = tier_index[t.def].get(&key).into_iter().chain(attack_displays(&attack_index[t.def], &key).map(|(d, _, _)| d));
                        let attached = |d: &String| tier_anims.get(&(t.def, d.clone())).is_some_and(|m| m.is_some());
                        want.extend(dirs.filter(|d| !attached(d)).filter_map(|d| tier_fx[t.def].get(d).cloned()));
                    }
                    // A submerged Sub's pulse rings (SubmergeModel.attackDisplayPath).
                    if t.submerged {
                        want.extend(game.tier_of(t).and_then(|tr| tr.submerge.as_ref()).and_then(|sm| sm.display_fx.clone()));
                    }
                    // A full bank, a full Bloonscrapper, a Final Strike counting down.
                    if let Some(tr) = game.tier_of(t) {
                        want.extend(tr.abilities.iter().filter(|_| t.eruption.is_some()).find_map(|a| a.eruption_fx.clone()));
                        want.extend(tr.bank.as_ref().filter(|b| b.capacity > 0.0 && t.bank >= b.capacity).and_then(|b| b.full_fx.clone()));
                        if t.fstrike.is_some() {
                            want.extend(tr.abilities.iter().find_map(|a| a.final_strike.as_ref()).and_then(|f| f.during_fx.clone()).map(|f| f.0));
                        }
                        if tr.scrapper.as_ref().is_some_and(|s| s.full_fx.is_some()) {
                            want.extend(game.towers.iter().position(|o| o.id == t.id).and_then(|i| game.scrapper_full(i)).map(|f| f.0.clone()));
                        }
                    }
                    want.extend(game.magus_fill_fx(t).map(str::to_owned));
                    // Avatar of Wrath's glow for how strong Wrath is now.
                    if let Some((lvl, v)) = game.towers.iter().position(|o| o.id == t.id).and_then(|i| game.wrath_level(i)) {
                        if let Some(Some(fx)) = lvl.checked_sub(1).and_then(|k| v.fx.get(k)) {
                            want.push(fx.clone());
                        }
                    }
                    // A boss's stun (StunTowersInRadiusAction.towerStunEffect) while the freeze lasts.
                    if t.boss_stun > 0.0 && !t.boss_stun_fx.is_empty() {
                        want.push(t.boss_stun_fx.clone());
                    }
                    // Overclock / Take Aim: the buffDisplayPath while the boost lasts.
                    if let (Some(_), Some(fx)) = (t.overclock, &t.overclock_fx) {
                        want.push(fx.clone());
                    }
                    // Emergency Unlock: its mutator puts buffDisplayModel on the tower (VERIFIED-DECOMP 58.2 EmergencyUnlockMutator.Mutate @0x1815dccc0).
                    if t.timed_muts.iter().any(|m| m.0 == "EmergencyUnlock") {
                        want.push("EmergencyUnlockBuff".to_string());
                    }
                    // Blood Sacrifice: BloodSacrificeModel.buffDisplayPath while its mutator lasts (real buff_icons_adora 690, 830: on Adora).
                    if t.blood.is_some() {
                        want.push("BloodSacrificeBuff".to_string());
                    }
                    // Alchemist brews on it: their buff effect plays while they last.
                    for kind in ["berserk", "acid"] {
                        if t.brews.iter().any(|b| b.brew.kind == kind) {
                            want.push(if kind == "berserk" { "BeserkerBrewBuff" } else { "AcidicMixtureBubbleBuff" }.to_string());
                        }
                    }
                    // Geraldo's items on it (Jar of Pickles, See Invisibility Potion, Sharpening Stone,
                    // Fertilizer, Hot Sauce): the item's buffDisplayPath effect while the buff lasts.
                    // INFERRED from the Overclock pattern (JarOfPicklesMutator.Mutate builds an
                    // EffectModel from buffDisplayPath); params.buff_fx is set by build_game_data.py.
                    if t.sub.is_none() {
                        let buff = |i: usize| game.geraldo_items().get(i).and_then(|it| it.params.get("buff_fx")).and_then(|v| v.as_str()).filter(|n| !n.is_empty()).map(str::to_owned);
                        for &(i, _) in &t.items {
                            want.extend(buff(i).filter(|n| !want.contains(n)));
                        }
                        if game.geraldo().is_some() {
                            for (i, it) in game.geraldo_items().iter().enumerate().filter(|(_, it)| it.kind == "sauce") {
                                let has = game.towers.iter().any(|o| o.sub.as_ref().is_some_and(|s| s.parent == t.id && it.towers.iter().any(|(_, sp)| sp.name == s.spec.name)));
                                if has {
                                    want.extend(buff(i).filter(|n| !want.contains(n)));
                                }
                            }
                        }
                    }
                    if tower_fx.get(&t.id) != Some(&want) {
                        // (Each is a display of its own: the others play on. Real vq5_Vortex: a brew's bubbles go on through the next brew.)
                        let old = tower_fx.remove(&t.id).unwrap_or_default();
                        old.iter().filter(|fx| !want.contains(fx)).for_each(|fx| particles.kill_named(t.id, fx));
                        for fx in want.iter().filter(|fx| !old.contains(fx)) {
                            // (A plane that is a tower of its own stands at its flying height.)
                            let at = t.air.as_ref().filter(|_| t.sub.is_some()).map_or([t.pos[0], 0.0, t.pos[1]], |a| in_air(t.pos, a));
                            // (A buff is an effect of rotation 0, turned by 180 whichever way the tower looks: real vi_GeraldoItems, va_*, 11 buffs.)
                            if fx.starts_with("tier_") { particles.spawn_tagged(fx, at, t.id); } else { particles.spawn_sim(fx, at, 1.0, 0.0, Some(t.id)); }
                        }
                        tower_fx.insert(t.id, want);
                    }
                }
                tower_fx.retain(|id, _| {
                    let keep = alive.contains(id);
                    if !keep {
                        particles.kill(*id);
                    }
                    keep
                });
                // OverclockInput.EnterInputMode (@0x180aad4e0): the selectionObjectPath marker on
                // every tower in the valid list; Update (@0x180aadba0) puts each at its tower every
                // frame; ExitInputMode removes them.
                // BeastHandlerMergeInput.EnterInputMode (@0x180a3e9c0) the same with the leash's
                // validMergeTargetObjectPath on each tower of its list.
                let merge_mark = merge_pick.as_ref().and_then(|(id, slot, list)| {
                    // (Banana Farmer Pro: BananaFarmerRegrowBananasModel.selectionObjectPath.)
                    if *slot == usize::MAX { return Some((game::LINK_MARKER.to_string(), list.clone())); }
                    let src = game.towers.iter().position(|t| t.id == *id)?;
                    Some((game.merge_marker(src)?, list.clone()))
                });
                let marker = match &merge_mark {
                    Some((fx, _)) => Some(fx.clone()),
                    None => ability_pick.as_deref().filter(|n| if game.ability_is_redeploy(n) { redeploy_pick.is_none() } else { game.ability_targets_tower(n) && !game.ability_targets_point(n) }).and_then(|n| game.ability_marker(n)),
                };
                let mut want_marks = HashSet::default();
                if let Some(fx) = &marker {
                    for (i, t) in game.towers.iter().enumerate() {
                        let ok = match &merge_mark {
                            Some((_, list)) => list.contains(&t.id),
                            None => ability_pick.as_deref().map_or_else(|| game.tap_target_valid(i), |n| game.ability_target_valid(n, i)),
                        };
                        if !ok {
                            continue;
                        }
                        want_marks.insert(t.id);
                        let at = [t.pos[0], 0.0, t.pos[1]];
                        if let Some(&tag) = pick_markers.get(&t.id) {
                            particles.set_pos(tag, at);
                        } else {
                            fx_tag += 1;
                            if particles.spawn_display(fx, at, 1.0, 0.0, true, Some(fx_tag)) {
                                pick_markers.insert(t.id, fx_tag);
                            }
                        }
                    }
                }
                // SECTION: markers over towers that can be picked
                pick_markers.retain(|id, tag| {
                    let keep = want_marks.contains(id);
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
                // Particle systems on a model's joints (Apex Plasma Master's SunBeamCore orb on its
                // weapon): the tier prefab's effect, the display turned by the model's yaw (a 3D
                // display: RotationCache's AngleAxis about up), each joint where the model's clip
                // puts it this frame (export_animated.py attach.bin).
                let mut poses: Vec<_> = model_poses.iter().collect();
                poses.sort_unstable_by(|a, b| a.0.cmp(b.0));
                for ((id, dir), &(c, at, p, yaw)) in poses {
                    let Some(def) = game.towers.iter().find(|t| t.id == *id).map(|t| t.def) else { continue };
                    // (A look the tower wears for a while has its own: the Druid Paragon's in Primordial Wrath, the Wizard Paragon's wings.)
                    let (m, fx) = match dir.strip_prefix(LOOK) {
                        Some(name) => {
                            let fx = format!("sub_{name}");
                            if !*hover_fx_ok.entry(fx.clone()).or_insert_with(|| crate::packed::exists(&root.join("effects").join(&fx).join("effect.json"))) { continue }
                            (fan_models.get(name).and_then(|m| m.as_ref()), fx)
                        }
                        None => {
                            let Some(fx) = tier_fx[def].get(dir).cloned() else { continue };
                            (tier_anims.get(&(def, dir.clone())).and_then(|m| m.as_ref()), fx)
                        }
                    };
                    // (One without joints of its own is a child of the model too and turns with it: BenJammin's keyboards lie before him. Of a
                    // squad's members only the officers' and leaders'. The Magus Perfectus of display level 1 has a sprite only, its ground cloud: real va_WizardMonkey_paragon.)
                    let plain = |t: &game::Tower| t.sub.as_ref().is_some_and(|s| s.spec.squad) && t.tiers.iter().all(|&n| n < 4);
                    let Some(m) = m.filter(|m| m.has_attach() || !game.towers.iter().any(|t| t.id == *id && plain(t))) else { continue };
                    let key = (*id, dir.clone());
                    if attached_fx.get(&key).map(|x| &x.1) != Some(&fx) {
                        if let Some((old, _)) = attached_fx.remove(&key) {
                            particles.kill(old);
                        }
                        fx_tag += 1;
                        if particles.spawn_tagged(&fx, p, fx_tag) {
                            particles.set_category(fx_tag, particles::CAT_TOWER);
                            attached_fx.insert(key.clone(), (fx_tag, fx.clone()));
                        }
                    }
                    if let Some(&(tag, _)) = attached_fx.get(&key) {
                        particles.set_attach(tag, p, yaw, &m.attach_mats(c, at));
                        if spells_shown.contains(&key) || spell_hidden.contains(&key) {
                            particles.set_scale(tag, if spell_hidden.contains(&key) { 0.0 } else { 1.0 });
                            spells_shown.insert(key);
                        }
                    }
                }
                attached_fx.retain(|key, (tag, _)| {
                    let keep = model_poses.contains_key(key);
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
            }
            // The Carpet Bomb planes' poses, their smoke and purple trail (effects/sub_AceParagonBomber) on them.
            let mut bombers = Vec::new();
            if let Some(m) = extra_models.get("AceParagonBomber").and_then(|m| m.as_ref()) {
                let mut flown: HashMap<(u64, usize), u64> = HashMap::default();
                for b in game.carpet_bombers() {
                    let ap = [b.pos[0], b.z, b.pos[1] - b.z / tan60];
                    let yaw = std::f32::consts::PI - b.rot.to_radians();
                    // (Real va_MonkeyAce_paragon: the first drop, which had to load, at 2 of 243, the next at 4 of 250, two steps ahead of
                    // it; the run's three at 9 of 360, a step ahead.)
                    let made = game.sim_elapsed.saturating_sub(b.age);
                    if bomber_first.is_none_or(|f| made < f) { bomber_first = Some(made); }
                    let ahead = if b.flying { 1.0 } else if bomber_first == Some(made) { 0.0 } else { 2.0 };
                    let (name, at) = (if b.flying { "CarpetBomberFly" } else { "CarpetBomberDeploy" }, (b.age as f32 + ahead) / 60.0);
                    let c = m.clip_with_len(name).map_or(0, |x| x.0);
                    bombers.push((c, at, ap, yaw));
                    let key = (0..).map(|n| (made, n)).find(|k| !flown.contains_key(k)).unwrap();
                    let tag = bomber_fx.remove(&key).or_else(|| {
                        fx_tag += 1;
                        particles.spawn_tagged("sub_AceParagonBomber", ap, fx_tag).then(|| {
                            particles.set_category(fx_tag, particles::CAT_TOWER);
                            fx_tag
                        })
                    });
                    if let Some(tag) = tag {
                        particles.set_attach(tag, ap, yaw, &m.attach_mats(c, at));
                        flown.insert(key, tag);
                    }
                }
                for tag in std::mem::replace(&mut bomber_fx, flown).into_values() {
                    particles.kill(tag);
                }
            }
            // SECTION: projectiles' own particle systems (glows, trails)
            // Each projectile's own particle systems (bolt glows, trails) follow it; when it's
            // gone they stop emitting and what they left fades out.
            {
                let tilt = 1.0 / tan60;
                let mut seen = HashSet::default();
                let mut moves: HashMap<u64, [f32; 3]> = HashMap::default();
                particles.shots = true;
                for p in &game.projectiles {
                    // (A Turbo Charge / Perma Charge shot: its swapped display's trail.)
                    let disp = proj_look.get(&p.uid).and_then(|l| l.as_ref()).or(p.spec.display.as_ref());
                    // (By display GUID first: prefabs that share a name, the Village's Shuriken.)
                    let Some(fx) = disp.and_then(|g| proj_fx.get(g).map(String::as_str).or_else(|| proj_index.get(g).and_then(|n| proj_fx.get(n)).map(String::as_str)).or_else(|| mod_assets::effect(g))) else { continue };
                    let tag = PROJ_FX_TAG | p.uid;
                    let y = if mod_pose.is_none() { p.shown_z() } else { 10.0 };
                    let at = [p.pos[0], y, p.pos[1] - y * tilt];
                    seen.insert(p.uid);
                    if proj_fx_live.insert(p.uid) {
                        // A moving one turns with its flight (set_heading below); one at rest has the rotation it was made with (real
                        // Lightning Rod, acid puddle: its tower's then), 180 where that is 0 (Wall of Fire, RingOfFireBurstEmpty).
                        particles.spawn_display(fx, at, 1.0, 180.0, false, Some(tag));
                        particles.shot_made(fx, tag);
                        particles.set_display_order(tag, p.uid);
                    } else {
                        moves.insert(tag, at);
                    }
                    // A Bloon Trap's light goes on and off with its doors (real vt_EngineerMonkey_005: LightBeam).
                    if let Some((state, _)) = game.trap_state(p) {
                        match trap_lights.insert(p.uid, state) {
                            None => particles.set_anim_state(tag, state),
                            Some(old) if old != state => particles.set_anim_state_next(tag, state),
                            _ => {}
                        }
                    }
                    // (The body's own heading. Along the track the velocity swings from step to step: real va_Sauda_l20, her charge's ribbon.)
                    let resting = game.track_heading(p).or_else(|| game.rest_heading(p));
                    // (A display whose root turns by itself turns its particles too: real vb_MonkeyVillage_500, Shuriken/Trail.)
                    let turning = disp.and_then(|g| proj_index.get(g)).and_then(|n| proj_displays.get(n))
                        .and_then(|d| if let ProjDisplay::Mesh(m) = d { m.root_heading(shot_loads.lateness(p.uid).map_or(p.age, |late| if late > 0.0 { p.age - late + 1.0 } else { p.age }).max(0.0) / FPS + shot_loads.before(p.uid)) } else { None });
                    if let Some(h) = turning {
                        particles.set_heading(tag, h);
                    } else if p.vel != [0.0, 0.0] || resting.is_some() {
                        let h = game.spin_heading(p).or(resting).unwrap_or_else(|| p.vel[1].atan2(p.vel[0]));
                        particles.set_heading(tag, std::f32::consts::FRAC_PI_2 - game::shown_yaw(std::f32::consts::FRAC_PI_2 - h));
                    }
                }
                trap_lights.retain(|uid, _| seen.contains(uid));
                particles.set_pos_all(&moves);
                particles.shots = false;
                // The orbiting glaives' own effects (Glaive Lord's purple Glow trail).
                for (t, tw) in game.towers.iter().enumerate() {
                    let Some(st) = tw.orbit.as_ref() else { continue };
                    let Some(fx) = game.tier(t).and_then(|tr| tr.orbit.as_ref()).and_then(|o| o.display.as_ref()).and_then(|g| proj_index.get(g)).and_then(|n| proj_fx.get(n)) else { continue };
                    let orbit_spin = game.tier(t).and_then(|tr| tr.orbit.as_ref()).map_or(0.0, |o| o.spin);
                    for (k, g) in st.glaives.iter().enumerate() {
                        let uid = ORBIT_FX_TAG | tw.id << 8 | k as u64;
                        let at = [g[0], 10.0, g[1] - 10.0 * tilt];
                        seen.insert(uid);
                        if proj_fx_live.insert(uid) {
                            particles.spawn_tagged(fx, at, PROJ_FX_TAG | uid);
                            particles.shot_made(fx, PROJ_FX_TAG | uid);
                        } else {
                            particles.set_pos(PROJ_FX_TAG | uid, at);
                        }
                        // (180 degrees and its Rotate's turning since: real vb_BoomerangMonkey_500, 264 at step 7, 12 more each step.)
                        let r = std::f32::consts::PI - (orbit_spin * game.orbit_turns(tw, st) as f32 / 60.0).to_radians();
                        particles.set_heading(PROJ_FX_TAG | uid, std::f32::consts::FRAC_PI_2 - game::shown_yaw(r));
                    }
                }
                // ScaleProjectileOverTime's effect (Riptide's aura): ahead of the projectile by
                // effectOffset, growing with its age up to maxScale.
                for p in &game.projectiles {
                    let Some(sf) = p.spec.scale_fx.as_ref() else { continue };
                    let uid = SCALE_FX_TAG | p.uid;
                    let l = p.vel[0].hypot(p.vel[1]);
                    let d = if l > 1e-6 { [p.vel[0] / l, p.vel[1] / l] } else { [0.0, 0.0] };
                    let (x, y) = (p.pos[0] + d[0] * sf.offset, p.pos[1] + d[1] * sf.offset);
                    let h = if mod_pose.is_none() { p.shown_z() } else { 10.0 };
                    let at = [x, h, y - h * tilt];
                    seen.insert(uid);
                    if proj_fx_live.insert(uid) {
                        particles.spawn_tagged(&sf.fx, at, PROJ_FX_TAG | uid);
                        particles.shot_made(&sf.fx, PROJ_FX_TAG | uid);
                    } else {
                        particles.set_pos(PROJ_FX_TAG | uid, at);
                    }
                    // (It faces as the shot does: real vb_Mermonkey_050's auras.)
                    if l > 1e-6 {
                        particles.set_heading(PROJ_FX_TAG | uid, std::f32::consts::FRAC_PI_2 - game::shown_yaw(std::f32::consts::FRAC_PI_2 - d[1].atan2(d[0])));
                    }
                    // (A split wave starts at its parent's size: CreateBonusProjectile sets its baseScale, as the simulation does.)
                    let base = p.spec.scale_over_time.map_or(sf.base, |k| k[0]);
                    particles.set_scale(PROJ_FX_TAG | uid, (base + sf.per_sec * p.age / FPS).min(sf.max).max(0.0));
                }
                // A BTD6 mod's tower or bloon that looks like one of the game's effects (its body is empty: mod_assets::body).
                if mod_assets::any_effect_body() {
                    let keys: Vec<Option<String>> = game.towers.iter().map(|t| {
                        let dir = tier_index[t.def].get(&model_keys(&game, t, &tier_index[t.def]).0).filter(|_| !t.suspended)?;
                        mod_assets::effect(dir).map(str::to_owned)
                    }).collect();
                    for (t, fx) in game.towers.iter().zip(&keys) {
                        let Some(fx) = fx else { continue };
                        let uid = LOOK_FX_TAG | t.id;
                        seen.insert(uid);
                        let at = [t.pos[0], 0.0, t.pos[1]];
                        if proj_fx_live.insert(uid) {
                            particles.spawn_display(fx, at, 1.0, 180.0, false, Some(PROJ_FX_TAG | uid));
                        }
                        particles.set_sim_pose(PROJ_FX_TAG | uid, at, 180.0 - game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, t)).to_degrees());
                    }
                    // (An attack's DisplayModel that is only an effect, ParagonFXOrb on a mod's attack: at the attack's own transform,
                    // as the attack models above. 58.2 Attack.Initialise @0x1810d8430, UpdatePositionFromParent @0x181378d80.)
                    for t in game.towers.iter().filter(|t| !t.suspended) {
                        let key = model_keys(&game, t, &tier_index[t.def]).0;
                        for (dir, _, ai) in attack_displays(&attack_index[t.def], &key) {
                            let Some(fx) = mod_assets::effect(dir).filter(|_| *ai < 255) else { continue };
                            let uid = LOOK_FX_TAG | (*ai as u64 + 1) << ARM_LOOK | t.id;
                            let body = game::shown_yaw(std::f32::consts::FRAC_PI_2 - facing(&game, t));
                            let yaw = attack_display_yaw(&game, t, *ai, body);
                            let mut at = [t.pos[0], 0.0, t.pos[1]];
                            if let Some((tr, [ox, oy, _, _], oz)) = game.tier_of(t).and_then(|tr| tr.attacks.get(*ai).and_then(|a| Some((tr, a.offset_rot?, a.offset_z)))) {
                                let (s, c) = if tr.base_rotation { body } else { std::f32::consts::PI }.sin_cos();
                                at = [at[0] - ox * c + oy * s, oz, at[2] + ox * s + oy * c];
                            }
                            seen.insert(uid);
                            if proj_fx_live.insert(uid) {
                                particles.spawn_display(fx, at, 1.0, 180.0, false, Some(PROJ_FX_TAG | uid));
                            }
                            particles.set_sim_pose(PROJ_FX_TAG | uid, at, 180.0 - yaw.to_degrees());
                        }
                    }
                    for b in &game.bloons {
                        let Some(fx) = game.defs[b.kind].model.as_deref().and_then(mod_assets::effect) else { continue };
                        let uid = LOOK_FX_TAG | BLOON_LOOK | b.id as u64;
                        let (p, h) = (game.bloon_pos(b), game.bloon_height(b));
                        let at = [p[0], h, p[1] - h * tilt];
                        seen.insert(uid);
                        if proj_fx_live.insert(uid) {
                            particles.spawn_display(fx, at, 1.0, 180.0, false, Some(PROJ_FX_TAG | uid));
                        } else {
                            particles.set_pos(PROJ_FX_TAG | uid, at);
                        }
                    }
                }
                // (Its display node goes with it: the real captures hold no dying trails.)
                let gone: HashSet<u64> = proj_fx_live.iter().filter(|uid| !seen.contains(*uid)).map(|uid| PROJ_FX_TAG | uid).collect();
                particles.kill_all(&gone);
                proj_fx_live.retain(|uid| seen.contains(uid));
            }
            // SECTION: Necromancer's marker, target points, Darkshift ring, Beast Handler's lines
            {
                let want = selected.filter(|&t| t < game.towers.len() && game.is_necro(t)).and_then(|t| game.necro_marker(t));
                if want != necro_fx {
                    particles.kill(NECRO_FX_TAG);
                    if let Some(q) = want {
                        particles.spawn_display("TargetGreen", [q[0], 0.0, q[1]], 1.0, 0.0, true, Some(NECRO_FX_TAG));
                    }
                    necro_fx = want;
                }
                // TargetSelectedPoint.StartDraw (58.2 @0x18111d2e0): the selected tower's set point wears its model's display at
                // the model's scale, made anew when the point is set (it pops in); while one is picked it follows the cursor.
                let at = marker_at(&game, picking, selected, in_map, mouse_world);
                let want = at.zip(picking.or(selected)).filter(|&(_, t)| t < game.towers.len());
                let same = matches!((&want, &point_fx), (Some((q, t)), Some((o, id))) if *id == game.towers[*t].id && (q == o || picking.is_some()));
                // (SelectPointInput.Update: the invalid mark in its place while the cursor is on a spot it can't take.)
                let bad = picking.is_some() && want.is_some_and(|(q, t)| !game.point_allowed(t, q));
                let same = same && bad == point_bad;
                point_bad = bad;
                if !same {
                    particles.kill(POINT_FX_TAG);
                    if let Some((q, t)) = want {
                        if let Some((name, scale, _)) = game.point_mark(t) {
                            let red = game.tier(t).and_then(|tr| tr.attacks.iter().find_map(|a| a.point_invalid.as_ref())).filter(|_| bad);
                            if !red.is_some_and(|r| particles.spawn_display(r, [q[0], 0.0, q[1]], *scale, 0.0, true, Some(POINT_FX_TAG))) {
                                particles.spawn_display(name, [q[0], 0.0, q[1]], *scale, 0.0, true, Some(POINT_FX_TAG));
                            }
                        } else if picking.is_some() && game.towers[t].target == game::TargetMode::Patrol {
                            // (SelectMultiPointInput.Update: the patrol's own mark at the cursor.)
                            particles.spawn_display("PatrolPointMarker", [q[0], 0.0, q[1]], 1.0, 0.0, true, Some(POINT_FX_TAG));
                        }
                    }
                } else if let Some((q, _)) = want {
                    particles.set_pos(POINT_FX_TAG, [q[0], 0.0, q[1]]);
                }
                point_fx = want.map(|(q, t)| (q, game.towers[t].id));
                // (SelectPointInput.EnterInputMode @0x180e0f360, previousTargetImage: the old spot stays marked meanwhile.)
                let want = picking.filter(|&t| t < game.towers.len() && !game.is_necro(t)).and_then(|t| if game.towers[t].target == game::TargetMode::Patrol { patrol_from.or(game.towers[t].patrol_stage) } else { marker_at(&game, None, Some(t), true, mouse_world) }.map(|q| (q, t)));
                if want.map(|w| w.0) != old_point_fx {
                    particles.kill(OLD_POINT_FX_TAG);
                    if let Some((q, t)) = want {
                        let mark = game.point_mark(t).map_or(("PatrolPointMarker", 1.0), |m| (m.0.as_str(), m.1));
                        particles.spawn_display(mark.0, [q[0], 0.0, q[1]], mark.1, 0.0, true, Some(OLD_POINT_FX_TAG));
                    }
                    old_point_fx = want.map(|w| w.0);
                }
                let want = selected.filter(|&t| t < game.towers.len()).map(|t| (game.towers[t].id, game.path_marks(t))).filter(|(_, m)| !m.0.is_empty() || !m.1.is_empty());
                if want.as_ref().map(|(id, m)| (id, m)) != path_fx.as_ref().map(|(id, m, ..)| (id, m)) {
                    if path_fx.take().is_some() {
                        particles.kill(PATH_FX_TAG);
                    }
                    if let Some((id, m)) = want {
                        for q in &m.1 {
                            particles.spawn_display("PatrolPointMarker", [q[0], 0.0, q[1]], 1.0, 0.0, true, Some(PATH_FX_TAG));
                        }
                        path_fx = Some((id, m, 0, game.steps() as u64));
                    }
                }
                if let Some((_, m, shown, since)) = path_fx.as_mut() {
                    // (PatrolPointsSetting.Process: one more dot every 0.05 s.)
                    let upto = if m.2 { ((game.steps() as u64).saturating_sub(*since) / 3) as usize } else { m.0.len() }.min(m.0.len());
                    for q in &m.0[(*shown).min(upto)..upto] {
                        particles.spawn_display("PatrolPointLineMarker", [q[0], 0.0, q[1]], 1.0, 0.0, true, Some(PATH_FX_TAG));
                    }
                    *shown = upto.max(*shown);
                }
                let want = selected.filter(|&t| t < game.towers.len()).and_then(|t| game.bird_mark(t));
                if want != bird_fx {
                    particles.kill(BIRD_FX_TAG);
                    if let Some(q) = want {
                        // (GyrfalconPatternModel.selectPointDisplay: this one in all 37 tiers; StartDraw's TransformModel turns it 180.)
                        particles.spawn_display("TargetBirdGreen", [q[0], 0.0, q[1]], 1.0, 180.0, true, Some(BIRD_FX_TAG));
                    }
                    bird_fx = want;
                }
                let want = selected.map(|t| game.link_marks(t)).unwrap_or_default();
                if want != link_fx {
                    // (A dot that only moved is moved, as PlotPointsToLinkedTower does; a new one pops in.)
                    let same = want.0.len() == link_fx.0.len() && want.1.len() == link_fx.1.len();
                    let at = |q: [f32; 2], up: f32| [q[0], 0.0, q[1] + up];
                    for (k, (name, q, up)) in want.0.iter().map(|q| (game::LINK_MARKER, *q, 0.0)).chain(want.1.iter().map(|q| ("TechBotLineMarker", *q, 2.0))).enumerate() {
                        let tag = LINK_FX_TAG + k as u64;
                        if same { particles.set_pos(tag, at(q, up)); continue; }
                        particles.kill(tag);
                        particles.spawn_display(name, at(q, up), 1.0, 0.0, true, Some(tag));
                    }
                    for k in want.0.len() + want.1.len()..link_fx.0.len() + link_fx.1.len() { particles.kill(LINK_FX_TAG + k as u64); }
                    link_fx = want;
                }
                let want = ability_pick.as_deref().and_then(|n| game.darkshift_ring(n));
                if want != ring_fx {
                    particles.kill(RING_FX_TAG);
                    if let Some((fx, at, scale)) = &want {
                        particles.spawn_sim(fx, [at[0], 0.0, at[1]], *scale, 0.0, Some(RING_FX_TAG));
                    }
                    ring_fx = want;
                }
                // (BeastHandlerLeash.PlotPointsBetweenTowers, VERIFIED-DECOMP 58.2 @0x181025ba0, and WrappedMovement.Process
                // @0x18137a2b0: dots 6 apart from 10 inside each end, moving 15 a second and starting over at the end, 10
                // above the ground line. BeastHandlerLeashModel's contributionDotOffset / Spacing / Speed: one value in all.)
                let want = selected.filter(|&t| t < game.towers.len()).map(|t| (game.towers[t].id, game.beast_lines(t))).filter(|(_, l)| !l.is_empty());
                if want.as_ref().map(|(id, l)| (id, l)) != beast_fx.as_ref().map(|(id, l, ..)| (id, l)) {
                    for (tag, ..) in beast_fx.take().map(|b| b.2).unwrap_or_default() {
                        particles.kill(tag);
                    }
                    if let Some((id, lines)) = want {
                        let mut dots = Vec::new();
                        for &(incoming, a, b) in &lines {
                            let d = [b[0] - a[0], b[1] - a[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                            let run = (l - 20.0).max(0.0);
                            let gaps = (run / 6.0).floor();
                            let (from, to, step) = if run > 0.0 {
                                let e = [d[0] / l * 10.0, d[1] / l * 10.0];
                                ([a[0] + e[0], a[1] + e[1]], [b[0] - e[0], b[1] - e[1]], 15.0 / 60.0 / run)
                            } else {
                                (a, b, 0.0)
                            };
                            // (Vector2.get_Rotation: atan2(x, y), the game's y pointing down.)
                            let angle = d[0].atan2(-d[1]).to_degrees();
                            for k in 0..=gaps as usize {
                                let start = if run <= 0.0 { 0.5 } else if gaps < 1.0 { 0.0 } else { k as f32 / gaps };
                                let tag = BEAST_DOT_TAG + dots.len() as u64;
                                particles.spawn_display(if incoming { "BeastLineMarkerIn" } else { "BeastLineMarkerOut" }, [from[0], 0.0, from[1]], 1.0, angle, true, Some(tag));
                                dots.push((tag, from, to, step, start));
                            }
                        }
                        beast_fx = Some((id, lines, dots, game.steps() as u64));
                    }
                }
                if let Some((_, _, dots, since)) = &beast_fx {
                    let n = (game.steps() as u64).saturating_sub(*since) as f32;
                    for &(tag, from, to, step, start) in dots {
                        let t = (start + step * n) % 1.0;
                        let t = if start >= 1.0 && n == 0.0 { 1.0 } else { t };
                        particles.set_pos(tag, [from[0] + (to[0] - from[0]) * t, 0.0, from[1] + (to[1] - from[1]) * t + 10.0]);
                    }
                }
            }
            emote_fx_until.retain(|&(tag, end)| get_time() < end || { particles.kill(tag); false });
            if menu.is_none() || live_menu {
                particles.effects_scale = adv.effects_scale;
                // (An autotest advances a fixed 1/60 s a frame, so its shots line up with 60 fps recordings.)
                let clock_dt = if autotest.is_some() && !bench_play && !coop_play::on() && std::env::var_os("RRBTD6_REAL_FX").is_none() { 1.0 / 60.0 } else { get_frame_time().min(0.1) };
                particles.sim_step = game.sim_elapsed;
                for p in &game.projectiles {
                    particles.note(|| {
                        let h = game.spin_heading(p).or_else(|| game.track_heading(p)).or_else(|| game.rest_heading(p)).unwrap_or_else(|| p.vel[1].atan2(p.vel[0]));
                        let name = p.spec.display.as_ref().and_then(|g| proj_index.get(g)).map_or("-", |n| n.as_str());
                        format!("J {} {} {} {} {} {} {} {}", game.sim_elapsed, p.uid, p.pos[0], p.pos[1], p.shown_z(), p.age, game::shown_yaw(std::f32::consts::FRAC_PI_2 - h).to_degrees(), name.replace(' ', "_"))
                    });
                }
                particles.note(|| format!("K {} {}", game.sim_elapsed, game.ability_menu().iter().map(|g| g.name.replace(' ', "_")).collect::<Vec<_>>().join(" ")));
                for (clip, at) in anim::clip_log() {
                    particles.note(|| format!("C {} {clip} {at}", game.sim_elapsed));
                }
                // SECTION: particles move on and are drawn; the bloons' drawing order
                // Each tower's models (clip, time, where, yaw) and a Glaive Lord's glaives, as SimRecorder's VL / VN lines.
                for ((id, dir), (c, at, pos, yaw)) in &model_poses {
                    particles.note(|| format!("B {} {} {} {} {} {} {} {} {}", game.sim_elapsed, id, dir.replace(' ', "_"), c, at, pos[0], pos[1], pos[2], yaw.to_degrees()));
                }
                for (t, hv) in game.towers.iter().filter_map(|t| Some((t, t.hover.as_ref()?))) {
                    particles.note(|| format!("H {} {} {} {} {} {} {}", game.sim_elapsed, t.id, hv.pos[0], hv.pos[1], hv.z, hv.heading, hv.tilt));
                }
                for (id, st) in game.towers.iter().filter_map(|t| Some((t.id, t.orbit.as_ref()?))) {
                    for g in &st.glaives {
                        particles.note(|| format!("O {} {} {} {} {} {}", game.sim_elapsed, id, g[0], g[1], st.age, st.angle));
                    }
                }
                // (Each tower's body: unrounded and shown turn, degrees.)
                for (i, w) in game.towers.iter().enumerate() {
                    let yaw = std::f32::consts::FRAC_PI_2 - facing(&game, w);
                    particles.note(|| format!("T {} {} {} {} {} {}", game.sim_elapsed, i, w.pos[0], w.pos[1], yaw.to_degrees(), game::shown_yaw(yaw).to_degrees()));
                }
                for b in game.bloons.iter().take(3) {
                    particles.note(|| format!("K {} {} {} {} {}", game.sim_elapsed, b.id, b.pos[0], b.pos[1], b.dist));
                }
                particles.update(clock_dt * speed as f32, speed as f32);
            }
            // (Bosses have the towers' shader, SimpleUnlitOutline, so its one stencil too: a boss' outline covers no tower. With one out
            // the towers wait for it, in the bloons' loop below.)
            let mut boss_joins = game.bloons.iter().any(|b| game.defs[b.kind].is_boss);
            if !boss_joins {
                frame_parts::timed(|p| &mut p.gathered, || anim::draw_gathered(&shaders));
            }
            // Tower parts with the game's translated effect shaders (Apex Plasma Master's lightning, Desperado's phantom fire): transparent
            // ones, so after every opaque body and outline.
            if !boss_joins {
                anim::draw_fx(&shaders, fx::now());
            }
            // (Sorting layer Default, queue 4000: over the towers, under everything of a higher layer: bloons, shots, the map's mist.)
            render3d::range_rims();
            anim::set_display_scale(1.0);
            frame_parts::tag("bloons");
            let bloon_t0 = get_time();
            // One pose time for every MOAB-class model this frame: a run's flush (one per regular
            // bloon between MOABs) reading the clock itself re-posed and re-uploaded every model
            // each time (500 BADs at their peak: ~400 runs a frame, 8 ms of driver stalls).
            let bloon_pose_t = fx::now(); // (The match's clock: faster at fast speed, still while paused.)
            // Bloons: far (larger z) first.
            // Positions computed once (not inside the sort comparator), then far-to-near.
            bloon_order.clear();
            bloon_order.extend(game.bloons.iter().enumerate().map(|(i, b)| (game.bloon_pos(b), i)));
            first_looks.update(game.sim_elapsed, game.bloons.iter().map(|b| (b.id, b.kind, b.pos)));
            // The game's order (renderer dumps of real recordings, visual_moab): the MOAB-class meshes are opaque and depth-tested, but
            // blimp against blimp the sorting layer decides (blimp_lift below); the sprite bloons (Sprites/Default, layer "Bloons",
            // transparent queue) draw after them, depth-tested, so every blimp covers the bloons it overlaps; among sprite bloons
            // sortingOrder = (layer -40 + 20 * entity id) % 65534 (real vz_battle_a 463, every bloon; Scene.PresentModels, VERIFIED-DECOMP 58.2 @0x181879930): the newer
            // bloon is in front, but the count starts over every 3277 entities, so an older one can stand before newer ones
            // (real picture press_battle 600: the yellow 2771 over the pinks 4858..5287). The game numbers every entity and
            // behavior, about 9 per bloon (recordings); a replayed recording gives the real ids.
            let rec_ids: HashMap<usize, u64> = rec_bloon_ids.get(&game.sim_elapsed).map(|list| {
                let mut ours: Vec<usize> = (0..game.bloons.len()).collect();
                ours.sort_unstable_by_key(|&i| game.bloons[i].id);
                let (mut left, mut found) = (list.clone(), HashMap::default());
                left.sort_unstable_by_key(|x| x.0);
                for i in ours {
                    let b = &game.bloons[i];
                    let name = game.bloon_name(b.kind).unwrap_or("");
                    if let Some(k) = left.iter().position(|(_, n, d)| (d - b.dist).abs() < 0.01 && (name.starts_with(n.as_str()) || n.starts_with(name))) {
                        found.insert(i, left.remove(k).0);
                    }
                }
                found
            }).unwrap_or_default();
            let sorting = |i: usize| rec_ids.get(&i).copied().unwrap_or(game.bloons[i].id as u64 * 9).max(2).wrapping_mul(20).wrapping_sub(40) % 65534;
            // (The class of a blimp: the sorting layers below. BAD 4 .. MOAB 0.)
            let class = |game: &Game, i: usize| -> Option<u64> {
                let (b, d) = (&game.bloons[i], &game.defs[game.bloons[i].kind]);
                let mn = d.model_at(b.hp as f32 / game.look_health(b.kind))?;
                ["Moab", "Bfb", "Zomg", "Ddt", "Bad"].iter().position(|c| mn.starts_with(c)).map(|c| c as u64)
            };
            // The game's own way: the blimp on top first, its pixels marked in the stencil (instanced.rs `flush_blimps`), and each at its own depth,
            // so a bloon flying higher lies over it (real vis_boss_diamondback 540, 810). They come before the towers' and bosses' outlines, which
            // show on none. A mod camera sees them from the side: by depth alone.
            let blimp_order = mod_pose.is_none() && instancer.is_some() && mod_shaders::model_override(0).is_none() && std::env::var_os("RRBTD6_NO_BLIMPSTENCIL").is_none();
            let is_blimp = |game: &Game, i: usize| blimp_order && !game.defs[game.bloons[i].kind].is_boss && class(game, i).is_some();
            bloon_order.sort_by_cached_key(|a| {
                let d = &game.defs[game.bloons[a.1].kind];
                let blimp = is_blimp(&game, a.1);
                let first = if blimp { class(&game, a.1).map_or(u64::MAX, |c| (8 - c) << 32) - sorting(a.1) } else { sorting(a.1) };
                (!blimp, !d.is_boss, d.model.is_none(), first, a.1)
            });
            // Blimp against blimp (3DMoab* shaders: queue Geometry-1, ZWrite on, Stencil Ref 3 Comp NotEqual, the body/outline passes
            // Replace): the first blimp drawn keeps its pixels, so layer order decides whatever the depth: sorting layers in
            // Unity's order BadMoab, DdtMoab, ZomgMoab, BfbMoab, Moabs (globalgamemanagers TagManager), then sortingOrder. The class drawn first is the one on top: here it is lifted towards the camera, class by class; inside a class the
            // newer blimp is on top (real vis_moab_pile: the trailing MOAB whole, the leading ones' noses peeking out at its front).
            // (`blimp_order` off:)
            let mut blimp_lift: HashMap<usize, f32> = HashMap::default();
            if !blimp_order {
                let mut ranked: Vec<(usize, u64, usize)> = Vec::new();
                for &(_, i) in &bloon_order {
                    let Some(c) = class(&game, i) else { continue };
                    ranked.push((c as usize, sorting(i), i)); // (same class: the newer blimp on top, real vis_moab_pile pictures)
                }
                // One rank over all blimps, 80 apart (a blimp is ~25 deep plus its outline's inflation); the outline is pushed back 40.
                ranked.sort_unstable();
                for (k, &(_, _, i)) in ranked.iter().enumerate() {
                    blimp_lift.insert(i, k.min(60) as f32 * 80.0);
                }
            }
            // A boss stands at 180, 60 above the blimps, and covers them (its shader tests depth, sorting layer Default before theirs: real
            // vq5_Vortex 1239, a BFB and a MOAB wholly under it), and so do an explosion's parts at 250. The ranks above would lift them over
            // those: the whole pile is pressed flat along the view, which moves nothing on the screen, to within 30 of the blimps' height.
            let blimp_press: Option<Mat4> = (blimp_lift.len() > 1 && mod_pose.is_none()
                && blimp_lift.keys().all(|&i| game.bloon_height(&game.bloons[i]) == 120.0))
                .then(|| {
                    let top = (blimp_lift.len() - 1).min(60) as f32 * 80.0 * render3d::PITCH_DEG.to_radians().sin();
                    let c = (30.0 / top).min(0.1);
                    // (12: about half a blimp's depth, so its shots still go into it.)
                    let k = 132.0 - c * 120.0;
                    Mat4::from_cols(vec4(1.0, 0.0, 0.0, 0.0), vec4(0.0, c, (c - 1.0) / tan60, 0.0), vec4(0.0, 0.0, 1.0, 0.0), vec4(0.0, k, k / tan60, 1.0))
                });
            if let Some(inst) = instancer.as_mut() {
                inst.model = blimp_press.unwrap_or(Mat4::IDENTITY);
            }
            /// A MOAB's height under a mod camera (presentation: low over the track).
            const MOD_MOAB_H: f32 = 20.0;
            // SECTION: Trophy Store pets
            // Trophy Store pets: stepped by simulation frames (Wander runs in the simulation, 60 a
            // second: paused with the game, faster on fast forward), placed with their tower and
            // gone with it (the place / sell effects where the pet is), then drawn.
            {
                let local_defs = trophy_cosmetics::tower_pets(&root);
                let defs_for = |id: u64| tower_owner.get(&id).and_then(|s| other_looks.iter().find(|l| l.0 == *s)).map_or(local_defs.clone(), |l| l.2.clone());
                let any_pets = !local_defs.is_empty() || other_looks.iter().any(|l| !l.2.is_empty());
                if game.sim_elapsed < pet_frame {
                    pet_states.clear();
                }
                let mut pet_sounds: Vec<String> = Vec::new();
                let mut pet_events = Vec::new();
                if any_pets || !pet_states.is_empty() {
                    if pet_areas.as_ref().is_none_or(|(m, _)| *m != map_key) {
                        let path = simulation_path(&root, PathBuf::from("maps").join(&map_key).join("map.json"));
                        pet_areas = Some((map_key.clone(), pets::MapAreas::load(&path)));
                    }
                    let areas = &pet_areas.as_ref().unwrap().1;
                    let live: HashSet<u64> = game.towers.iter().filter(|t| t.sub.is_none() && defs_for(t.id).contains_key(&game.tower_defs[t.def].0)).map(|t| t.id).collect();
                    let mut sold: Vec<_> = pet_states.iter().filter(|(id, _)| !live.contains(id)).collect();
                    sold.sort_by_key(|p| *p.0);
                    for pet in sold.into_iter().map(|(_, p)| p) {
                        if let Some(fx) = &pet.sell_fx {
                            particles.spawn(fx, [pet.pos[0], 0.0, pet.pos[1]], 1.0);
                        }
                    }
                    pet_states.retain(|id, _| live.contains(id));
                    let frames = game.sim_elapsed.saturating_sub(pet_frame).min(600);
                    for t in game.towers.iter().filter(|t| live.contains(&t.id)) {
                        let defs = defs_for(t.id);
                        let def = &defs[&game.tower_defs[t.def].0];
                        let pet = pet_states.entry(t.id).or_insert_with(|| {
                            let mut p = pets::Pet::place(&def.wander, t.pos, areas, &mut pet_rng);
                            p.sell_fx = def.sell_fx.clone();
                            p.start_sounds(def, &mut pet_rng);
                            if let Some(fx) = &def.place_fx {
                                particles.spawn(fx, [p.pos[0], 0.0, p.pos[1]], 1.0);
                            }
                            p
                        });
                        if !pet_models.contains_key(&def.display) {
                            let dir = root.join("models").join("pets").join(&def.display);
                            pet_models.insert(def.display.clone(), prefetch.load(&dir));
                            pet_animator_defs.insert(def.display.clone(), pets::AnimatorDef::load(&dir.join("animator.json")));
                        }
                        let model = pet_models.get_mut(&def.display).and_then(|m| m.as_mut());
                        let adef = pet_animator_defs.get(&def.display).and_then(|d| d.as_ref());
                        // The display's Animator (pets::PetAnimator): placed in its entry state,
                        // stepped with the game's frames, Wander setting "State" / "PetIdle".
                        let anim = match adef {
                            Some(d) => Some(pet_anims.entry(t.id).or_insert_with(|| pets::PetAnimator::new(d, &mut pet_rng))),
                            None => None,
                        };
                        let mut anim = anim;
                        for _ in 0..frames {
                            pet.step(&def.wander, t.pos, areas.area_index_at(t.pos), areas, &mut pet_rng);
                            pet.step_sounds(def, &mut pet_rng, &mut pet_sounds);
                            if let (Some(a), Some(d), Some(m)) = (anim.as_deref_mut(), adef, model.as_deref()) {
                                a.set_moving(d, pet.state == pets::State::Movement);
                                let was = a.state;
                                let before = a.pose(d).1;
                                a.step(d, 1.0 / 60.0, |clip| m.clip_named(clip).map_or(1.0, |c| m.clip_duration(c)), &mut pet_rng);
                                let (clip, at) = a.pose(d);
                                pets::clip_sounds(&def.display, clip, if a.state == was { before } else { -1.0 }, at, &mut pet_rng, &mut pet_events);
                                // RRBTD6_PET_LOG (debug): each pet's state changes.
                                if a.state != was && std::env::var_os("RRBTD6_PET_LOG").is_some() {
                                    eprintln!("pet {} frame {} -> {:?}", def.display, game.sim_elapsed, a.pose(d).0);
                                }
                            }
                        }
                        if let Some(m) = model {
                            let pose = anim.as_deref().zip(adef).and_then(|(a, d)| {
                                let (clip, at) = a.pose(d);
                                m.clip_named(clip).map(|c| (c, at))
                            });
                            let (c, at) = match pose {
                                Some(p) => p,
                                // No controller exported: its idle clip.
                                None => (m.idle_clip(), pet.age as f32 / 60.0),
                            };
                            // A crossfade under way: the source state's pose under the new one.
                            m.blend = anim.as_deref().zip(adef).and_then(|(a, d)| a.fading_from(d)).and_then(|(clip, t, w)| m.clip_named(clip).map(|c| (c, t, w)));
                            let (at_pos, yaw) = ([pet.pos[0], 0.0, pet.pos[1]], std::f32::consts::FRAC_PI_2 - pet.rotation.to_radians());
                            m.draw(&shaders, c, at, at_pos, yaw, outline_scale, false, None);
                            // Its display's particle systems, each on the joint it hangs from
                            // (export_animated.py attach.bin), as a tower tier's.
                            let fx = pet_fx_names.entry(def.display.clone()).or_insert_with(|| {
                                let name = format!("pet_{}", def.display);
                                (m.has_attach() && crate::packed::exists(&root.join("effects").join(&name).join("effect.json"))).then_some(name)
                            });
                            if let Some(fx) = fx {
                                if !pet_fx.contains_key(&t.id) {
                                    fx_tag += 1;
                                    if particles.spawn_tagged(fx, at_pos, fx_tag) {
                                        particles.set_category(fx_tag, particles::CAT_PET);
                                        pet_fx.insert(t.id, fx_tag);
                                    }
                                }
                                if let Some(&tag) = pet_fx.get(&t.id) {
                                    particles.set_attach(tag, at_pos, yaw, &m.attach_mats(c, at));
                                }
                            }
                        }
                    }
                }
                pet_anims.retain(|id, _| pet_states.contains_key(id));
                hover_fx.retain(|id, (tag, _)| {
                    let keep = game.towers.iter().any(|t| t.id == (*id & !(1 << 62)) && (game.tier_of(t).is_some_and(|tr| tr.hover.is_some() || tr.air.is_some()) || t.sub.is_some()));
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
                pet_fx.retain(|id, tag| {
                    let keep = pet_states.contains_key(id);
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
                pet_frame = game.sim_elapsed;
                if hud.as_ref().is_some_and(|h| !h.menus.pet_sounds) { pet_sounds.clear(); pet_events.clear(); }
                for (name, volume) in pet_events { game.start_sound(name, game::Room::PET.at(volume), 0.0); }
                for name in pet_sounds { game.start_sound(&name, game::Room::PET, 0.0); }
            }
            let bloon_viewport = world_viewport;
            // Overlay prefabs (glue, ice, bleed... and Trophy Store decals) seen for the first time
            // (models/projectiles/<name>).
            let has_overlay = |b: &game::Bloon| !b.effects.is_empty() || b.stage_overlays(game.sim_elapsed).iter().any(Option::is_some) || game.bloon_decal(b).is_some();
            // SECTION: bloons drawn: batches, mod looks, boss parts
            // (Mod shaders: the `sprites` hook's owner, whose looks' `slot`s ride on bloon vertices.)
            let slot_owner = mod_shaders::sprites_owner();
            // (By place in `game.bloons`; the drawing below uses them too.)
            if overlay_since.len() > 512 {
                let alive: HashSet<u64> = game.bloons.iter().map(|b| b.id as u64).collect();
                overlay_since.retain(|id, _| alive.contains(id));
            }
            let rig_of = |b: &game::Bloon| {
                let d = game.defs.get(b.kind).filter(|d| d.is_boss)?;
                bloon_models.get(game.bloon_model(b).filter(|_| d.is_boss)?)?.as_ref()?.rig.as_deref()
            };
            let overlay_names: Vec<Vec<String>> = game.bloons.iter().map(|b| if has_overlay(b) { bloon_overlays(&game, &game.defs[b.kind], b, game.sim_elapsed, rig_of(b)) } else { Vec::new() }).collect();
            for n in overlay_names.iter().flatten() {
                if !proj_tried.contains(n) {
                    proj_tried.insert(n.clone());
                    if let Some(d) = load_work::complete_asset(load_proj(mod_assets::projectile(&root, n))) {
                        proj_displays.insert(n.clone(), d);
                    }
                }
            }
            let shows = game.boss_shows();
            boss_shown.retain(|k, tag| {
                let keep = shows.iter().any(|s| s.0 == k.0 && s.1 == k.1);
                if !keep {
                    particles.kill(*tag);
                }
                keep
            });
            for (key, fx, p, k) in shows {
                let at = [p[0], p[1], p[2] - p[1] / tan60];
                let tag = *boss_shown.entry((key, fx.clone())).or_insert_with(|| {
                    fx_tag += 1;
                    particles.spawn_tagged(&fx, at, fx_tag);
                    fx_tag
                });
                particles.set_pos(tag, at);
                particles.set_scale(tag, k);
            }
            // The Blastapopoulos's rocks (CreatePropsOnBloonAction): each falls (BlastRockDown), then stands.
            if !rock_fx.is_empty() {
                let rocks = game.boss_game.as_ref().map_or(&[][..], |g| &g.rock_props);
                rock_fx.retain(|k, tag| {
                    let keep = rocks.iter().any(|r| (r.0, r.1[0].to_bits(), r.1[1].to_bits()) == *k);
                    if !keep {
                        particles.kill(*tag);
                    }
                    keep
                });
            }
            if let Some(rocks) = game.boss_game.as_ref().map(|g| &g.rock_props).filter(|r| !r.is_empty()) {
                let model = boss_rock.get_or_insert_with(|| prefetch.load(&root.join("models").join("map_editor").join("PropBlastRock"))
                    // VERIFIED-PICTURE: the game shows them in "BlastapopoulosRocks" (SimpleUnlitOutline, outline 35, 34, 53), not the prefab's own
                    // BlastRocks2, which has none (every rock of real vq5_Blastapopoulos; what swaps it isn't known).
                    .map(|m| m.with_outline([35, 34, 53])));
                if let Some(m) = model {
                    sprite_batch.flush();
                    let idle = m.clip_with_len("BlastRockDownIdle").map_or(m.idle_clip(), |c| c.0);
                    let fall = m.clip_with_len("BlastRockDown");
                    for &(made, p, _, turn, k) in rocks {
                        let age = (game.sim_elapsed as u64).saturating_sub(made) as f32 / 60.0;
                        let (c, t) = fall.filter(|c| age < c.1).map_or((idle, 0.0), |c| (c.0, age));
                        // (On the ground whatever the land's height, on an older circle's rocks too: VERIFIED-PICTURE, the game's nodes at y 0.)
                        let (at, yaw) = ([p[0], 0.0, -p[1]], turn.to_radians());
                        m.tilt = Some((0.0, 0.0, k));
                        m.draw(&shaders, c, t, at, yaw, outline_scale, false, None);
                        let key = (made, p[0].to_bits(), p[1].to_bits());
                        if age < 2.0 && !rock_fx.contains_key(&key) {
                            fx_tag += 1;
                            if particles.spawn_tagged("sub_BlastapopoulosRock", at, fx_tag) {
                                rock_fx.insert(key, fx_tag);
                            }
                        }
                        if let Some(&tag) = rock_fx.get(&key) {
                            particles.set_attach(tag, at, yaw, &m.attach_mats(c, t));
                        }
                    }
                    m.tilt = None;
                }
            }
            particles.set_boss_map(game.boss_event().map(|b| b.family.as_str()), &map_key, || game.boss_spawn_point().map(|p| [p[0], 0.0, p[1]]));
            boss_looks.keep(|id| game.bloons.iter().any(|b| b.id == id) || snake_fx.iter().any(|s| s.id == id));
            boss_groups.retain(|id, _| game.bloons.iter().any(|b| b.id == *id));
            boss_fx.retain(|id, (tag, _)| {
                let keep = game.bloons.iter().any(|b| b.id == *id);
                if !keep {
                    particles.kill(*tag);
                }
                keep
            });
            if !overlay_fx.is_empty() {
                let shown: HashSet<(u64, &str)> = game.bloons.iter().zip(&overlay_names).flat_map(|(b, ns)| ns.iter().map(move |n| (b.id as u64, n.as_str()))).collect();
                let gone: HashSet<u64> = overlay_fx.iter().filter(|((id, n), _)| !shown.contains(&(*id, n.as_str()))).map(|(_, tag)| *tag).collect();
                particles.kill_all(&gone);
                overlay_fx.retain(|_, tag| !gone.contains(tag));
            }
            sprite_batch.hold();
            // SECTION: each bloon drawn: display and damage state, blimp model
            for &(p, i) in &bloon_order {
                let b = &game.bloons[i];
                if boss_joins && !game.defs[b.kind].is_boss && !is_blimp(&game, i) {
                    boss_joins = false;
                    frame_parts::timed(|p| &mut p.gathered, || anim::draw_gathered(&shaders));
                }
                let old_look;
                let (b, p) = match first_looks.late.get(&b.id) {
                    Some(None) => continue,
                    Some(Some((kind, at))) => {
                        old_look = game::Bloon { kind: *kind, hp: game.defs[*kind].max_health, ..b.clone() };
                        (&old_look, *at)
                    }
                    None => (b, p),
                };
                let d = &game.defs[b.kind];
                // (The Diamondback's core: EmptyPrefab.)
                if game.diamond_core(b.id) {
                    continue;
                }
                // (A prefab with particle systems plays those: its still stand-in stays away.)
                // (Each with how long it has shown: fire, stun, marks that turn.)
                let overlays: Vec<(&ProjDisplay, f32)> = if overlay_names[i].is_empty() { Vec::new() } else {
                    let since = overlay_since.entry(b.id as u64).or_default();
                    since.retain(|(n, _)| overlay_names[i].contains(n));
                    overlay_names[i].iter().filter_map(|n| {
                        let o = proj_displays.get(n).filter(|o| !(matches!(o, ProjDisplay::Sprite { .. }) && proj_fx.contains_key(n)))?;
                        let at = match since.iter().find(|x| x.0 == *n) {
                            Some(x) => x.1,
                            None => { since.push((n.clone(), game.sim_elapsed)); game.sim_elapsed }
                        };
                        Some((o, game.sim_elapsed.saturating_sub(at) as f32 / FPS))
                    }).collect()
                };
                for (n, fx) in overlay_names[i].iter().filter_map(|n| Some((n, proj_fx.get(n)?))) {
                    let h = game.bloon_height(b);
                    let at = [p[0], h, p[1] - h / tan60];
                    let key = (b.id as u64, n.clone());
                    let tag = match overlay_fx.get(&key) {
                        Some(&tag) => { particles.set_pos(tag, at); tag }
                        None => {
                            fx_tag += 1;
                            if !particles.spawn_tagged(fx, at, fx_tag) { continue }
                            particles.shot_made(fx, fx_tag);
                            overlay_fx.insert(key, fx_tag);
                            fx_tag
                        }
                    };
                    if d.rotate_to_follow_path {
                        particles.set_heading(tag, bloon_heading(b));
                    }
                }
                let model_name = game.bloon_model(b);
                let model = model_name.and_then(|m| bloon_models.get_mut(m)).and_then(|m| m.as_mut());
                if { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var_os("RRBTD6_BOSS_LOG").is_some()) } && d.tags.iter().any(|t| t == "Boss") && !d.is_boss && { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 0 } {
                    eprintln!("bosslog draw {} model {:?} loaded {} at {:?} flags fx {:?} attach {:?}", d.base_id, model_name, model.is_some(), p,
                        model.as_ref().map(|m| m.has_fx()), model.as_ref().map(|m| m.has_attach()));
                }
                // Big / Small Bloons, Small Bosses (Extras) and our size sliders: Bloon.Initialise
                // (VERIFIED-DECOMP @0x1812f2300) takes GameModel.globalBossBloonScale for an isBoss or
                // Miniboss-tagged bloon, else globalBloonScale (MOAB-class included). Display only.
                let size = if d.is_boss || d.tags.iter().any(|t| t == "Miniboss") { adv.boss_scale } else { adv.bloon_scale };
                let size = if b.boss_off { size * game.flight_scale(b.id) } else { size } * d.drawn.unwrap_or(1.0);
                anim::set_display_scale(size);
                // Consecutive MOAB-class bloons draw as GPU instances (instanced.rs); anything
                // else drawn here ends the run first, keeping the painter's order. One with an
                // overlay draws on its own, the overlay right over it.
                // (A mod's tint: that one draws on its own too.)
                let mod_tint = if mod_visuals { mod_visual::tint(&game, mod_refs::BLOON, b.id, &b.mod_data) } else { None };
                let bloon_slot = slot_owner.as_deref().and_then(|o| mod_visual::slot(&game, mod_refs::BLOON, b.id, o));
                // (A mod's `models` override draws through its materials: CPU-posed, mod_shaders.)
                // Its own particle systems: a boss's (boss_<model>), a minion's (sub_<model>: the tombstones' SpawnFx, the rocks' sprite and dust).
                let own_fx = model_name.filter(|_| model.is_some()).and_then(|mn| {
                    boss_fx_names.entry(mn.to_string()).or_insert_with(|| {
                        // (The Diamondback's segments: isBoss, their models with the minions'.)
                        let name = format!("{}_{mn}", if d.is_boss && !mn.starts_with("Diamondback") { "boss" } else { "sub" });
                        crate::packed::exists(&root.join("effects").join(&name).join("effect.json")).then_some(name)
                    }).clone()
                });
                let instance = own_fx.is_none() && size == 1.0 && model.as_ref().is_some_and(|m| !m.has_fx() && !(d.is_boss && m.has_attach()) && m.rig.is_none()) && instancer.is_some() && overlays.is_empty() && mod_tint.is_none() && mod_shaders::raw_generation("models").is_none();
                if !instance {
                    if let Some(inst) = instancer.as_mut().filter(|x| x.pending()) {
                        inst.flush(&mut bloon_models, &shaders, bloon_pose_t, outline_scale, bloon_viewport);
                    }
                }
                let blimp = is_blimp(&game, i);
                if !blimp || !instance {
                    if let Some(inst) = instancer.as_mut() {
                        inst.flush_blimps(&mut bloon_models, &shaders, bloon_pose_t, outline_scale, bloon_viewport);
                    }
                }
                let model = model_name.and_then(|m| bloon_models.get_mut(m)).and_then(|m| m.as_mut());
                if let Some(m) = model {
                    sprite_batch.flush(); // keep painter's order around 3D models
                    // Path.DistanceToPointInfoBloon: MOAB-class displays sit at height 120, moved
                    // back along the camera tilt like the 2D bloons; BloonModel.rotateToFollowPath
                    // turns them along the track.
                    // (A boss 180, its rocks and other minions 20: Bloon's own point, so effects and shots cover it as in the game.)
                    let h = game.bloon_height(b);
                    // b.pos already has the bloon's 4 off the path line (Track::bloon_pos).
                    // (A tombstone or a rock keeps the prefab's own way: rotateToFollowPath off.)
                    let turns = d.is_boss || d.rotate_to_follow_path;
                    let heading = if turns { bloon_heading(b) } else { std::f32::consts::FRAC_PI_2 };
                    // (A mod camera: on the track, low, no draw-order lift.)
                    let (h, lift) = if mod_pose.is_some() { (MOD_MOAB_H, 0.0) } else { (h, blimp_lift.get(&i).copied().unwrap_or(0.0)) };
                    let a = render3d::PITCH_DEG.to_radians();
                    let pos = [p[0], h + lift * a.sin(), p[1] - h / tan60 - lift * a.cos()];
                    if instance {
                        if let Some(inst) = instancer.as_mut() {
                            let yaw = std::f32::consts::FRAC_PI_2 - heading;
                            if blimp { inst.push_blimp(model_name.unwrap_or_default(), pos, yaw) } else { inst.push(model_name.unwrap_or_default(), pos, yaw) }
                        }
                        continue;
                    }
                    let idle = m.idle_clip();
                    // (A picture test's measured load: not there yet.)
                    let load = if d.is_boss { model_name.map_or(0, |n| particles.boss_wait(n)) } else { 0 };
                    if load > 0 && game.boss_game.as_ref().and_then(|g| g.cues.first()).is_some_and(|c| game.sim_elapsed as u64 <= c.0 + load) {
                        continue;
                    }
                    // A boss's own Animator: entrance, damage stages, attacks, death (boss_look.rs).
                    let rigged = m.rig.clone().map(|r| {
                        boss_looks.wait = load;
                        boss_looks.yaw = std::f32::consts::FRAC_PI_2 - heading;
                        let bg = game.boss_game.as_ref().filter(|g| g.current.is_some_and(|c| c.0 == b.id));
                        // (A Diamondback segment has triggers of its own and the core's damage stage.)
                        let segment = game.diamond_look(b.id);
                        let cues = segment.map_or(bg.map_or(&[][..], |g| &g.cues), |s| s.0);
                        let state = segment.map_or_else(|| boss_look::damage_state(b.hp as f32, d.max_health as f32, 5), |s| s.1);
                        let now: Vec<usize> = overlay_types(&game, b, game.sim_elapsed).filter_map(|o| r.overlay(o)).collect();
                        let since = boss_groups.entry(b.id).or_default();
                        since.retain(|g| now.contains(&g.0));
                        for g in now {
                            if !since.iter().any(|s| s.0 == g) {
                                since.push((g, game.sim_elapsed));
                            }
                        }
                        let groups: Vec<(usize, f32)> = since.iter().map(|g| (g.0, game.sim_elapsed.saturating_sub(g.1) as f32 / FPS)).collect();
                        boss_looks.show(&r, b.id, game.sim_elapsed as u64, cues, state, bg.map_or(1, |_| game.boss_armour_state()), bg.is_some() && game.boss_shield_on(), &groups)
                    });
                    let nodes = rigged.as_ref().map(|p| (p.world.clone(), p.active.clone()));
                    m.rig_pose = rigged;
                    if let Some(r) = m.rig.clone() {
                        particles.note(|| boss_looks.playing(&r, b.id).iter().map(|(c, at)| format!("C {} {c} {at}", game.sim_elapsed)).collect::<Vec<_>>().join("\n"));
                    }
                    if mod_tint.is_some() {
                        anim::set_tint(mod_tint);
                    }
                    let press = blimp_press.filter(|_| blimp_lift.contains_key(&i));
                    if let Some(press) = press {
                        unsafe { get_internal_gl() }.quad_gl.push_model_matrix(press);
                    }
                    for &(o, shown_for) in &overlays {
                        if let ProjDisplay::Mesh(om) = o {
                            om.draw_outline_aged(pos, std::f32::consts::FRAC_PI_2 - heading, shown_for, 0.0, look_chance(b.id as u64, 0), Some(0.0), &mut scratch);
                        }
                    }
                    if blimp {
                        let (body, lines) = m.meshes(idle, bloon_pose_t, pos, std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                        if let Some(inst) = instancer.as_mut() {
                            // (At once: its overlays lie right over it.)
                            inst.push_posed(body, lines);
                            inst.flush_blimps(&mut HashMap::default(), &shaders, bloon_pose_t, outline_scale, bloon_viewport);
                        }
                    } else {
                        m.draw(&shaders, idle, bloon_pose_t, pos, std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                    }
                    if mod_tint.is_some() {
                        anim::set_tint(None);
                    }
                    // A boss's particle systems, each on the joint it hangs from (export_animated.py
                    // attach.bin; export_particles.py boss:<prefab> = effects/boss_<model>). Display only.
                    {
                        if let Some(mn) = model_name {
                            if let Some(fx) = &own_fx {
                                // (A damage stage is another prefab, with its own.)
                                if boss_fx.get(&b.id).is_some_and(|f| f.1 != mn) {
                                    if let Some((tag, _)) = boss_fx.remove(&b.id) {
                                        particles.kill(tag);
                                    }
                                }
                                if !boss_fx.contains_key(&b.id) {
                                    fx_tag += 1;
                                    if particles.spawn_tagged(fx, pos, fx_tag) {
                                        particles.set_category(fx_tag, particles::CAT_DEFAULT);
                                        boss_fx.insert(b.id, (fx_tag, mn.to_string()));
                                    }
                                }
                                if let Some(&(tag, _)) = boss_fx.get(&b.id) {
                                    let yaw = std::f32::consts::FRAC_PI_2 - heading;
                                    if !nodes.as_ref().is_some_and(|(w, on)| particles.set_rig(tag, pos, yaw, w, on)) {
                                        if d.is_boss {
                                            particles.set_attach(tag, pos, yaw, &m.attach_mats(idle, bloon_pose_t));
                                        } else {
                                            particles.set_pos(tag, pos);
                                            particles.set_heading(tag, heading);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // The overlay mesh (MoabGlueBasic...): a child of the display, same space.
                    render3d::set_outlines_done(true);
                    for &(o, shown_for) in &overlays {
                        if let ProjDisplay::Mesh(om) = o {
                            om.draw_at_aged(pos, std::f32::consts::FRAC_PI_2 - heading, shown_for, 0.0, look_chance(b.id as u64, 0), Some(0.0), &mut scratch);
                        }
                    }
                    render3d::set_outlines_done(false);
                    if press.is_some() {
                        unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
                    }
                    continue;
                }
                // SECTION: each bloon drawn: sprite, height, overlays
                // Its damage state's sprite, once its health is that low (a mod's kinds have none).
                let look = d.damage_look(b.hp as f32 / d.max_health.max(1) as f32)
                    .and_then(|n| look_tex.get(b.kind)?.get(n).filter(|l| l.0.is_some() || l.1.is_some()).map(|l| (l, &d.damage_displays[n].display)));
                let (bloon_sprite, bloon_place) = match look {
                    Some(((t, uv), _)) => (t.as_ref().or(atlas.as_ref().map(|a| &a.tex)), *uv),
                    None if d.rotate_to_follow_path || d.display.is_empty() => (bloon_pic(b.kind), None),
                    None => bloon_from(b.kind).map_or((None, None), |(t, uv)| (Some(t), uv)),
                };
                match bloon_sprite {
                    // Display height: Path.DistanceToPointInfoBloon gives y -= 4, height +20.
                    Some(t) => match look.map(|l| l.1).or(d.display.first()) {
                        // Sim position: y -= 4, height 20 (Path.DistanceToPointInfoBloon); Unity from
                        // sim via inverse ToSimulationSpace(tilt 60): u.z = -s.y - s.z / tan(60).
                        // (Frozen or glued: only the overlay displays show it, as in the game; no tint.)
                        Some(l) => {
                            let tint = [255u8; 4];
                            let tint = mod_tint.map_or(tint, |m| std::array::from_fn(|k| if k < 3 { (tint[k] as u16 * m[k] as u16 / 255) as u8 } else { tint[k] }));
                            // (A bloon a boss throws flies over it: its own height. Real vq_Bloonarius 225.)
                            let up = if mod_pose.is_some() { 20.0 } else { game.bloon_height(b) };
                            let y = p[1] - up / tan60;
                            // A sprite MOAB-class bloon (Test MOAB): lies at the MOAB height and
                            // turns along the track like the 3D ones (rotateToFollowPath).
                            if d.rotate_to_follow_path {
                                sprite_batch.flush();
                                let h = game.bloon_height(b);
                                let heading = bloon_heading(b);
                                let (h, lift) = if mod_pose.is_some() { (MOD_MOAB_H, 0.0) } else { (h, blimp_lift.get(&i).copied().unwrap_or(0.0)) };
                                let a = render3d::PITCH_DEG.to_radians();
                                let (fx, fz) = (heading.cos(), heading.sin());
                                let x = p[0] + (fz * l.trim[0] + fx * l.trim[1]) * size;
                                let z = p[1] - h / tan60 - lift * a.cos() + (-fx * l.trim[0] + fz * l.trim[1]) * size;
                                render3d::flat_sprite_tinted(t, x, h + lift * a.sin(), z, l.w * size, l.h * size, [0.5, 0.5], [fx, fz], tint);
                                continue;
                            }
                            sprite_batch.shift_next([l.trim[0] * size, l.trim[1] * size]);
                            if let Some(n) = bloon_slot { sprite_batch.normal_next(vec4(n as f32 + 1.0, 1.0, 0.0, 0.0)); }
                            match (&atlas, bloon_place) {
                                (Some(a), Some(uv)) => sprite_batch.billboard_uv(&a.tex, uv, p[0], y, up, l.w * size, l.h * size, tint),
                                _ => sprite_batch.billboard(t, p[0], y, up, l.w * size, l.h * size, tint),
                            }
                            // Its overlay sprites (BlueGlueBasic...), untrimmed, centred on the
                            // bloon like the display they're parented to.
                            for &(o, overlay_age) in &overlays {
                                match o {
                                    ProjDisplay::Layers(ls) => {
                                        for ol in ls {
                                            let k = ol.scale_at(overlay_age, size, None) * size;
                                            // (By its sprite's pivot: SmudgeCatt's hexes, real skin_Ezili_SmudgeCatt_abilities 900.)
                                            let from = [(0.5 - ol.pivot[0]) * ol.w * k, (0.5 - ol.pivot[1]) * ol.h * k];
                                            sprite_batch.shift_next([ol.offset[0] * size + from[0], ol.offset[1] * size + from[1]]);
                                            // (The marks turn: Galvanised, Chilled, Windlash 1.8 degrees a step, real vb_Skywarden_050.)
                                            sprite_batch.billboard_rolled(ol.tex_at(overlay_age, b.id as u64), p[0], y, up, ol.w * k, ol.h * k, ol.turned_at(overlay_age, b.id as u64), ol.color_at(overlay_age));
                                        }
                                    }
                                    ProjDisplay::Sprite { tex, w, h, .. } => sprite_batch.billboard(tex, p[0], y, up, *w * size, *h * size, [255; 4]),
                                    ProjDisplay::Mesh(_) => {}
                                }
                            }
                        }
                        None => {
                            sprite_batch.flush();
                            render3d::billboard(t, p[0], p[1], 2.0, d.radius * 1.9 * size)
                        }
                    },
                    None => draw_sphere(render3d::gl(p[0], d.radius, p[1]), d.radius * size, None, RED),
                }
            }
            if let Some(inst) = instancer.as_mut() {
                inst.flush_blimps(&mut bloon_models, &shaders, bloon_pose_t, outline_scale, bloon_viewport);
            }
            if boss_joins {
                frame_parts::timed(|p| &mut p.gathered, || anim::draw_gathered(&shaders));
            }
            // SECTION: bloons pulled in by hooks; the sprite batch goes out
            anim::set_display_scale(1.0);
            // The blimps the Buccaneers' hooks pull in (MoabTakedown's bloonEffect).
            if game.hooks.iter().any(|h| h.held.is_some()) {
                if let Some(inst) = instancer.as_mut() {
                    inst.flush(&mut bloon_models, &shaders, bloon_pose_t, outline_scale, bloon_viewport);
                }
                sprite_batch.flush();
                for h in &game.hooks {
                    let Some((name, heading)) = &h.held else { continue };
                    let Some(m) = bloon_models.get_mut(name.as_str()).and_then(|m| m.as_mut()) else { continue };
                    let y = if mod_pose.is_some() { MOD_MOAB_H } else { 120.0 };
                    let clip = m.idle_clip();
                    m.draw(&shaders, clip, bloon_pose_t, [h.pos[0], y, h.pos[1] - y / tan60], std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                }
            }
            // The Jungle Vines' stand-in bloons (bloonEffectDisplay: GameModel.GetBloon(
            // BloonType.Construct(list entry, camo, regrow))'s display), drawn as a bloon is until
            // the grab ends, over the vines' back display (Particles::draw_back) and under the front one.
            // The Great White's held bloon (its display stays with the effect until it pops).
            for gw in game.gw_effects.iter().filter(|g| !g.exited) {
                let k = gw.kind;
                let (Some((t, place)), Some(l)) = (bloon_from(k), game.defs.get(k).and_then(|d| d.display.first())) else { continue };
                let p = gw.pos;
                let y = p[1] - 20.0 / tan60;
                sprite_batch.shift_next(l.trim);
                match place {
                    Some(uv) => sprite_batch.billboard_uv(t, uv, p[0], y, 20.0, l.w, l.h, [255; 4]),
                    _ => sprite_batch.billboard(t, p[0], y, 20.0, l.w, l.h, [255; 4]),
                }
            }
            for v in vines.iter().filter(|v| v.8.is_none()) {
                const LIST: [&str; 9] = ["Red", "Blue", "Green", "Yellow", "Pink", "Black", "Zebra", "Rainbow", "Ceramic"];
                let name = format!("{}{}{}", LIST[v.2], if v.4 { "Regrow" } else { "" }, if v.3 { "Camo" } else { "" });
                let Some(k) = game.bloon_kind(&name).or_else(|| game.bloon_kind(LIST[v.2])) else { continue };
                let (Some((t, place)), Some(l)) = (bloon_from(k), game.defs[k].display.first()) else { continue };
                let p = v.1;
                let y = p[1] - 20.0 / tan60;
                sprite_batch.shift_next(l.trim);
                match place {
                    Some(uv) => sprite_batch.billboard_uv(t, uv, p[0], y, 20.0, l.w, l.h, [255; 4]),
                    _ => sprite_batch.billboard(t, p[0], y, 20.0, l.w, l.h, [255; 4]),
                }
            }
            // (The bloon sprites wait for the shots of the sorting layers under theirs, below.)
            sprite_batch.park();
            if let Some(inst) = instancer.as_mut() {
                inst.flush(&mut bloon_models, &shaders, bloon_pose_t, outline_scale, bloon_viewport);
            }
            // An effect's skinned model, posed by the effect's age (DanD's and Sauda's leaps: the hero in the air).
            for (name, at, yaw, age, scale, off) in particles.models() {
                // (The Diamondback's own are `snake_fx` below.)
                if is_snake_fx(&name) {
                    continue;
                }
                if !fx_models.contains_key(&name) {
                    let m = load_work::complete_asset(anim::AnimModel::load(&root.join("effects").join(&name).join("anim")));
                    fx_models.insert(name.clone(), m);
                }
                if let Some(m) = fx_models.get_mut(&name).and_then(|m| m.as_mut()) {
                    if let Some((c, t)) = m.timeline_pose(age, 0.0) {
                        let usual = anim::display_scale();
                        anim::set_display_scale(scale);
                        m.switch_off(&off);
                        m.draw(&shaders, c, t, at, yaw, outline_scale, false, None);
                        anim::set_display_scale(usual);
                    }
                }
            }
            for s in snake_fx.iter().filter(|s| s.start <= game.sim_elapsed) {
                let Some((m, r)) = bloon_models.get_mut(&s.name).and_then(|m| m.as_mut()).and_then(|m| m.rig.clone().map(|r| (m, r))) else { continue };
                // (Its Animator is 1/60 s in at the effect's first step, as the particles': real vis_boss_diamondback_t1, AnimLayer 0.0167 at step 41, the head's
                // place that clip's sample by sample. `show` gives a boss's own its first step after the step it came in, and no time in that one.)
                (boss_looks.wait, boss_looks.yaw) = (0, s.yaw);
                m.rig_pose = Some(boss_looks.show(&r, s.id, game.sim_elapsed, &[(s.start.saturating_sub(2), String::new())], 0, 1, false, &[]));
                anim::set_display_scale(particles::display_scale(adv.effects_scale, particles::CAT_EFFECT, false));
                m.draw(&shaders, m.idle_clip(), 0.0, s.at, s.yaw, outline_scale, false, None);
                anim::set_display_scale(1.0);
            }
            particles.update_posed();
            // The bosses' parts with the game's own shaders (Phayze's body, Vortex' wind shield, Lych's soul glow), posed just now: without
            // this they waited for the next frame's towers and stood one frame behind.
            anim::draw_fx(&shaders, fx::now());
            // Back-pass effects (a held bloon's vines behind it), under the bloon sprites but over every solid body, as far as those don't
            // hide them: the transparent queue comes after all of them (real vq_Blastapopoulos 705, 1425: a maimed boss' crosses, on the
            // layer Default, stand on its hull).
            {
                let (right, up, px_per_unit) = fx_view!();
                particles.draw_back(right, up, px_per_unit, vh);
            }
            // SECTION: great white sharks, hats of mods, ropes and hooks
            bloon_time += get_time() - bloon_t0;
            let tilt = 1.0 / tan60;
            frame_parts::tag("projectiles");
            // GreatWhiteEffect (CreateGreatWhiteEffect.Collide): the shark holding its bloon, its
            // display (exported animated to models/extra) playing its thrash clip until it exits.
            // INFERRED: the prefab lies along +y like the projectile prefabs (a Rotation node), so it
            // is pitched -90 about x to stand up (screenshot check: the shark breaches beside its
            // bloon).
            // GreatWhiteEffect.Initialise (VERIFIED-DECOMP @0x18102c170) sets bitingAnimationState (4:
            // the display's Thrash clip, its Animator's AnyState jump) at once; exitAnimationState (5:
            // Fall) when it lets go (anim_states.json, read from the display's controller).
            gw_exit.retain(|k, _| game.gw_effects.iter().any(|g| (g.tower, g.created) == *k));
            for gw in &game.gw_effects {
                let exit_at = if gw.exited { Some(*gw_exit.entry((gw.tower, gw.created)).or_insert(game.sim_elapsed)) } else { None };
                // (A merged pet's shark: its display step's projectileDisplay, ContributionMutator.)
                let step_disp = game.towers.iter().find(|o| o.id == gw.tower).and_then(|pet| {
                    let s = pet.sub.as_ref().filter(|s| s.pet)?;
                    let parent = game.towers.iter().position(|o| o.id == s.parent)?;
                    let pp = game.tier(parent)?.leash_power.get(&s.spec.id)?;
                    if pp.max == pp.base {
                        return None;
                    }
                    let frac = (s.power - pp.base) as f32 / (pp.max - pp.base) as f32;
                    if frac <= 0.0 {
                        return None;
                    }
                    pp.steps.iter().filter(|(_, p, pd)| pd.is_some() && *p <= frac).max_by(|a, b| a.1.total_cmp(&b.1)).and_then(|(_, _, pd)| pd.clone())
                });
                let Some(name) = step_disp.or_else(|| gw.spec.display.clone()) else { continue };
                if !extra_models.contains_key(&name) {
                    extra_models.insert(name.clone(), prefetch.load(&root.join("models").join("extra").join(&name)));
                }
                let Some(m) = extra_models.get_mut(&name).and_then(|m| m.as_mut()) else { continue };
                let (clip, t) = match exit_at {
                    // (Fall plays once; past its end the shark is gone.)
                    Some(at) => {
                        let Some(c) = m.clip_containing("Fall") else { continue };
                        let t = (game.sim_elapsed - at) as f32 / 60.0;
                        if t > m.clip_duration(c) {
                            continue;
                        }
                        (c, t)
                    }
                    // (Thrash loops; its phase from the sim clock.)
                    None => (m.clip_containing("Thrash").unwrap_or_else(|| m.idle_clip()), game.sim_elapsed as f32 / 60.0),
                };
                let heading = (gw.to[1] - gw.from[1]).atan2(gw.to[0] - gw.from[0]);
                m.tilt = Some(((-90f32).to_radians(), 0.0, 1.0));
                m.draw(&shaders, clip, t, [gw.pos[0], 0.0, gw.pos[1]], std::f32::consts::FRAC_PI_2 - heading, outline_scale, false, None);
                m.tilt = None;
            }
            // (The sim's props, then this machine's presentation ones.)
            for prop in game.mod_runtime.props.values().chain(mod_present.props.values()) {
                if !prop.visible || prop.scale <= 0.0 {
                    continue;
                }
                if !mod_prop_models.contains_key(&prop.asset) {
                    mod_prop_models.insert(prop.asset.clone(), prefetch.load(&mod_assets::model(&root, &prop.asset)));
                }
                if let Some(Some(m)) = mod_prop_models.get_mut(&prop.asset) {
                    let clip = (!prop.anim.is_empty()).then(|| m.clip_named(&prop.anim).or_else(|| m.clip_containing(&prop.anim))).flatten().unwrap_or_else(|| m.idle_clip());
                    let t = game.sim_elapsed as f32 / FPS;
                    sprite_batch.flush();
                    m.tilt = Some((0.0, 0.0, prop.scale));
                    m.draw(&shaders, clip, t, [prop.pos[0], prop.pos[1], prop.pos[2] - prop.pos[1] * tilt], std::f32::consts::FRAC_PI_2 - prop.rot.to_radians(), outline_scale, false, None);
                    m.tilt = None;
                }
            }
            if game.mod_runtime.pick_for(game.mod_view_slot()).is_some() && in_map && mouse_world[0] < 1e8 {
                let (x, z) = (mouse_world[0], mouse_world[1]);
                render3d::ground_band(x, z, 8.0, 8.0, Color::new(0.4, 0.85, 1.0, 0.25), Color::new(0.75, 0.45, 1.0, 0.65));
                render3d::ground_band(x, z, 10.0, 2.0, Color::new(0.75, 0.45, 1.0, 0.75), Color::new(1.0, 1.0, 1.0, 0.0));
            }
            for h in &game.hooks {
                let Some((chain, hook, spacing, offset)) = h.rope.clone() else { continue };
                let (dx, dy) = (h.pos[0] - h.start[0], h.pos[1] - h.start[1]);
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-3 {
                    continue;
                }
                let dir = [dx / len, dy / len];
                let ropes = rope_displays.get_or_insert_with(|| load_ropes(&root));
                // CreateRopeEffect.ReBuildLine (VERIFIED-DECOMP 58.2 @0x180fd2db0): one quad, spriteRadius (8 in every
                // model) wide, from spriteOffset behind the hook back to where it was launched, its texture once per
                // spriteSpacing of the whole length; both displays at height 50.
                let y = 50.0;
                if let Some((tx, _)) = chain.as_ref().and_then(|c| ropes.get(c)).filter(|_| spacing > 0.0 && len > offset) {
                    let mid = (offset + len) * 0.5;
                    let at = [h.pos[0] - dir[0] * mid, h.pos[1] - dir[1] * mid];
                    render3d::flat_sprite_repeated(tx, at[0], y, at[1] - y * tilt, 8.0, len - offset, len / spacing, dir);
                }
                if let Some((tx, r)) = hook.as_ref().and_then(|c| ropes.get(c)) {
                    let at = [h.pos[0] + dir[0] * r.along, h.pos[1] + dir[1] * r.along];
                    render3d::flat_sprite(tx, at[0], y + 0.1, at[1] - y * tilt, r.w, r.h, r.pivot, dir);
                }
            }
            {
                let (cam_m, persp, view) = (cam.matrix(), matches!(cam.projection, Projection::Perspective), render3d::map_frame(vw, vh));
                let to_screen = |p: Vec3| render3d::to_screen_m(cam_m, persp, view, [p.x, p.y, p.z]);
                for wt in particles.texts() {
                    let st = &wt.style;
                    let em = st.size / 10.0 * wt.scale.y;
                    let s0 = to_screen(wt.at);
                    let (up, rt) = (wt.rot * Vec3::Y * em, wt.rot * Vec3::X);
                    let s1 = to_screen(wt.at + up);
                    let sx = to_screen(wt.at + rt);
                    let px = (s0.y - s1.y).abs();
                    if px > 0.5 {
                        let (ux, uy) = ((sx.x - s0.x).abs(), px / em.max(1e-6));
                        let (w, hh) = (st.rect[0] * wt.scale.x * ux, st.rect[1] * wt.scale.y * uy);
                        let rect = Rect::new(s0.x - w * st.pivot[0], s0.y - hh * (1.0 - st.pivot[1]), w, hh);
                        let c = wt.color;
                        let g = st.gradient.unwrap_or([[1.0; 4]; 4]).map(|q| Color::new(q[0] * c[0], q[1] * c[1], q[2] * c[2], q[3] * c[3]));
                        fx_texts.push((wt.key, wt.text.to_string(), rect, px, g, st.h_align, st.v_align, st.outline, wt.near));
                    }
                }
                fx_texts.sort_by(|a, b| a.0.cmp(&b.0).then((a.8 * 1e3).round().total_cmp(&(b.8 * 1e3).round())));
            }
            draw_shots!(false);
            if !pops_drawn {
                draw_pops!();
            }
            let now = get_time() as f32;
            // Sniper shots: the muzzle flash is the weapon's EjectEffectModel (played in game.rs); only
            // CreateEffectFromCollisionToCollision's bounce streak is drawn here.
            tracers.extend(game.tracers.drain(..).map(|s| (s, now)));
            tracers.retain(|(_, t0)| (now - t0) * (speed as f32) < TRACER_LIFE);
            // CreateEffectFromCollisionToCollision's BouncingBulletTracer: its Tracer sprite (1.11 x
            // effectLength, pivot centre, lying flat) stretched from one collision to the next, its
            // colour animator fading it out over 0.3 s. (Plain lines without a LineEffectModel keep the
            // stand-in streak.)
            if bounce_tracer_tex.is_none() {
                let p = root.join("effects").join("BouncingBulletTracer").join("tex").join("sprite_Tracer.png");
                bounce_tracer_tex = Some(std::fs::read(&p).ok().map(|b| {
                    let t = Texture2D::from_file_with_format(&b, None);
                    t.set_filter(FilterMode::Linear);
                    t
                }));
            }
            for ((a, b), t0) in &tracers {
                let k = 1.0 - (now - t0) * speed as f32 / TRACER_LIFE;
                let (a, b) = ([a[0], a[1] - 10.0 * tilt], [b[0], b[1] - 10.0 * tilt]);
                match bounce_tracer_tex.as_ref().and_then(|t| t.as_ref()) {
                    Some(tex) => {
                        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                        let len = (dx * dx + dz * dz).sqrt();
                        if len > 1e-3 {
                            let a8 = (k.clamp(0.0, 1.0) * 255.0) as u8;
                            render3d::flat_sprite_tinted(tex, (a[0] + b[0]) * 0.5, 10.0, (a[1] + b[1]) * 0.5, 1.111, len, [0.5, 0.5], [dx / len, dz / len], [255, 255, 255, a8]);
                        }
                    }
                    None => {}
                }
            }
            // SECTION: beams (LineEffect) and pointer lines
            // LineEffectModel beams: the pointer lines (Ray of Doom, Plasma Accelerator) as LineEffect moves them, then the others, tiled every
            // lineDisplayLength from the eject point, out to the line's end when endless (else
            // one length). Shown while the weapon keeps firing (a short hold between shots).
            beams.extend(game.beams.drain(..).map(|b| (b, now)));
            beams.retain(|((_, _, lf), t0)| (now - t0) * (speed as f32) < if lf.secs > 0.0 { lf.secs } else { BEAM_HOLD });
            {
                let shader_time = fx::now() as f64;
                for l in &game.pointer_lines() {
                    let Some(name) = l.fx.beam.as_ref().and_then(|g| proj_index.get(g)) else { continue };
                    let quad = beam_quads.entry(name.clone()).or_insert_with(|| render3d::BeamQuad::load(&mod_assets::projectile(&root, name)));
                    let (Some(quad), Some(len)) = (quad, pointer_lengths.get(&(l.tower, l.weapon)).map(|e| e.0)) else { continue };
                    let (a, b) = pointer_line_ends(&game, l, len);
                    let k = game::LINE_MIDDLE;
                    let h = l.h + 1.0;
                    let at = [a[0] + (b[0] - a[0]) * k, h, a[1] + (b[1] - a[1]) * k - h / tan60];
                    quad.draw(at, l.dir, (b[0] - a[0]).hypot(b[1] - a[1]) * if len < 0.0 && !l.fx.endless && l.at.is_none() { 0.0 } else { 1.0 } / l.fx.len.max(1.0), shader_time);
                }
                // Only the newest beam per start point (a fast weapon queues one a frame).
                let mut seen: Vec<[i32; 2]> = Vec::new();
                for ((a, b, lf), _) in beams.iter().rev() {
                    let key = [a[0].round() as i32, a[1].round() as i32];
                    if seen.contains(&key) {
                        continue;
                    }
                    seen.push(key);
                    let Some(name) = lf.beam.as_ref().and_then(|g| proj_index.get(g)).cloned() else { continue };
                    if !beam_strips.contains_key(&name) {
                        let dir = mod_assets::projectile(&root,&name);
                        let meta: Option<serde_json::Value> = std::fs::read_to_string(dir.join("meta.json")).ok().and_then(|s| serde_json::from_str(&s).ok());
                        let strip = match meta {
                            Some(m) => {
                                let part = &m["parts"][0];
                                let c = |i: usize| (part["tint"][0][i].as_f64().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0) as u8;
                                let w = (m["bbox"][1][0].as_f64().unwrap_or(5.0) - m["bbox"][0][0].as_f64().unwrap_or(-5.0)) as f32;
                                match part["texture"].as_str() {
                                    Some(t) => load_work::complete_asset(tex(dir.join(t))).map(|t| (t, [c(0), c(1), c(2), c(3)], w, false)),
                                    None => None,
                                }
                            }
                            // A sprite display (Skywarden's LightningLarge3): its texture, untinted, its width.
                            None => {
                                let sm: Option<serde_json::Value> = std::fs::read_to_string(dir.join("sprite.json")).ok().and_then(|s| serde_json::from_str(&s).ok());
                                sm.and_then(|m| {
                                    let w = m["w"].as_f64().unwrap_or(5.0) as f32;
                                    load_work::complete_asset(tex(dir.join("sprite.png"))).map(|t| (t, [255u8; 4], w, false))
                                })
                            }
                        };
                        beam_strips.insert(name.clone(), strip);
                    }
                    if proj_tried.insert(name.clone()) {
                        if let Some(d) = load_work::complete_asset(load_proj(mod_assets::projectile(&root,&name))) {
                            proj_displays.insert(name.clone(), d);
                        }
                    }
                    let Some(disp) = proj_displays.get(&name) else { continue };
                    let strip = beam_strips.get(&name).and_then(|s| s.as_ref());
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let dist = dx.hypot(dy).max(1e-3);
                    let (ux, uy) = (dx / dist, dy / dist);
                    let heading = uy.atan2(ux);
                    let seg = lf.len.max(1.0);
                    let reach = if lf.endless { dist } else { seg.min(dist) };
                    // (LineEffectModel with an effectDuration, Skywarden's lightning: one display stretched along it, as EmitLine puts it.)
                    let (tiles, seg, first) = if lf.secs > 0.0 { (1, dist, game::LINE_MIDDLE) } else { ((reach / seg).ceil().max(1.0) as usize, seg, 0.5) };
                    for i in 0..tiles {
                        let d = seg * (i as f32 + first);
                        let (x, z) = (a[0] + ux * d, a[1] + uy * d - 10.0 * tilt);
                        match disp {
                            ProjDisplay::Mesh(m) => match strip {
                                Some((t, c, w, true)) => render3d::flat_sprite_tinted(t, x, 10.0, z, *w, seg, [0.5, 0.5], [ux, uy], *c),
                                Some((t, c, w, false)) => render3d::flat_sprite_additive(t, x, 10.0, z, *w, seg, [0.5, 0.5], [ux, uy], *c, true),
                                None => m.draw_at([x, 10.0, z], std::f32::consts::FRAC_PI_2 - heading, &mut scratch),
                            },
                            ProjDisplay::Sprite { tex, w, .. } => render3d::flat_sprite(tex, x, 10.0, z, *w, seg, [0.5, 0.5], [ux, uy]),
                            ProjDisplay::Layers(ls) => draw_layers(ls, x, 10.0, z, 1.0, heading, 0.0, 0, None, None),
                        }
                    }
                }
            }
            // Carpet Bomb's planes (Game::carpet_bombers, display only): the strafing run's fly over the line (clip
            // CarpetBomberFly, looping); the drop from the Ace as the ability starts stays where it was made and plays
            // CarpetBomberDeploy. Drawn the way a hover is: height 250 + its own, moved back along the camera tilt; heading
            // in the game's degrees (the hover's yaw). Their scale is the display's own.
            if let Some(m) = extra_models.get_mut("AceParagonBomber").and_then(|m| m.as_mut()) {
                for &(c, at, ap, yaw) in &bombers {
                    m.draw(&shaders, c, at, ap, yaw, outline_scale, false, None);
                }
            }
            techbot_pulse.extend(game.take_tech_pulses());
            // RRBTD6_TECHLINK=<tower index> (test only, needs RRBTD6_AUTOTEST): the Tech Bot's Link on that tower, tried each frame until it takes.
            if let Some(i) = std::env::var_os("RRBTD6_AUTOTEST").and_then(|_| std::env::var("RRBTD6_TECHLINK").ok()).and_then(|v| v.parse::<usize>().ok()) {
                if !techlink_done && i < game.towers.len() && game.test_tech_link(0, i) {
                    techlink_done = true;
                    eprintln!("autotest: tech link on tower {i}");
                }
            }
            let squad_in_hand = in_hand_now.len() > 1;
            for (def, tiers, place_at) in in_hand_now {
                let dir = if squad_in_hand { tier_index[def].get(&tiers).or(tier_index[def].get("100")).cloned() } else { in_hand(&game, &tier_index[def], def, placing_insta).cloned() };
                if let Some(m) = dir.and_then(|dir| tier_anims.get_mut(&(def, dir))).and_then(|m| m.as_mut()).or(tower_anims[def].as_mut()) {
                    let idle = m.idle_clip();
                    // InputManager.CreateTowerGraphicsAsync scales the tower in hand by the same
                    // Big / Small Monkeys factor (ProfileModel reads there too).
                    let own_size = game.tower_tiers[def].as_ref().and_then(|tt| tt.tiers.get("000").or(tt.tiers.get("100"))).and_then(|x| x.display_scale).unwrap_or(1.0);
                    anim::set_display_scale(adv.tower_scale * game::world::monkey_size() * own_size);
                    m.draw(&shaders, idle, get_time() as f32, [place_at[0], 0.0, place_at[1]], std::f32::consts::PI, outline_scale, false, None);
                    if let Some(g) = snap_one {
                        m.draw(&shaders, idle, get_time() as f32, [g[0], 0.0, g[1]], std::f32::consts::PI, outline_scale, false, None);
                    }
                    anim::set_display_scale(1.0);
                } else if let Some(m) = &tower_models[def] {
                    m.draw_at([place_at[0], 0.0, place_at[1]], std::f32::consts::PI, &mut scratch);
                    if let Some(g) = snap_one {
                        m.draw_at([g[0], 0.0, g[1]], std::f32::consts::PI, &mut scratch);
                    }
                }
            }
            // SECTION: clocks move on; Glaive Lord's glaives
            // (The clock the models drawn this frame go by moves on after them.)
            if menu.is_none() || live_menu {
                let clock_dt = if autotest.is_some() && !bench_play && !coop_play::on() && std::env::var_os("RRBTD6_REAL_FX").is_none() { 1.0 / 60.0 } else { get_frame_time().min(0.1) };
                map_motion_clock += clock_dt * speed as f32;
                anim::set_spin_clock(map_motion_clock);
                anim::ROUND_RUNS.store(game.round_active, std::sync::atomic::Ordering::Relaxed);
            }
            anim::draw_fx(&shaders, fx::now()); // (the shots' own-shader parts, posed since)
            frame_parts::tag("particles");
            {
                let (right, up, px_per_unit) = fx_view!();
                draw_texts!(i32::MAX - 1);
                particles.draw(right, up, px_per_unit, vh);
            }
            {
            if let (Some(data), Some(tex)) = (&arrow_data, &arrow_tex) {
                track_arrows.update(&game, data, &map_key);
                for a in track_arrows.shown(&game, data) {
                    let (x, z) = (a.pos[0], a.pos[1] - 20.0 / tan60);
                    let color = a.color.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8);
                    render3d::flat_sprite_tinted(tex, x, 20.0, z, data.size[0], data.size[1], [0.5, 0.5], a.dir, color);
                }
            }
            // (Drawn after the particles: the glaives sit over their own Glow trail.)
            // Glaive Lord's orbiting glaives where the simulation's Orbit put them (its eased speed,
            // Vector2.Rotate on the circle), each turned by its RotateModel: rotationFrames = angle x
            // 0.016666668 a frame (RotateModel.ctor @0x1811faeb0), so -12 degrees. Made at rotation 0, a heading of -90 (real capture vb_BoomerangMonkey_500: yaw 180
            // and 12 degrees more every step, the one it is made in included: its pictures 7 to 120 are a step ahead of `age`; `orbit_turns`).
            for t in 0..game.towers.len() {
                let Some(orbit) = game.tier(t).and_then(|tier| tier.orbit.clone()) else { continue };
                let Some(disp) = orbit.display.as_ref().and_then(|g| proj_index.get(g)).and_then(|n| proj_displays.get(n)) else {
                    continue;
                };
                let Some(st) = game.towers[t].orbit.as_ref() else { continue };
                let spin = -std::f32::consts::FRAC_PI_2 + (orbit.spin * (1.0 / 60.0) * game.orbit_turns(&game.towers[t], st) as f32).to_radians();
                for g in &st.glaives {
                    // (Its sprite hangs 4 above its display, GlaiveLordGlaiveOrbit.prefab; drawn at 10, on the same spot of the screen.)
                    let (x, z) = (g[0], g[1] - (10.0 - 4.0) / tan60);
                    match disp {
                        ProjDisplay::Sprite { tex, w, h, pivot } => render3d::flat_sprite(tex, x, 10.0, z, *w, *h, *pivot, [spin.cos(), spin.sin()]),
                        ProjDisplay::Mesh(m) => m.draw_at([x, 10.0, z], std::f32::consts::FRAC_PI_2 - spin, &mut scratch),
                        ProjDisplay::Layers(ls) => draw_layers(ls, x, 10.0, z, 1.0, spin, st.age as f32 / FPS, 0, None, None),
                    }
                }
            }
            }
            draw_texts!(i32::MAX);
            if let Some(m) = map_model.as_ref().filter(|m| m.fx.iter().flatten().any(|f| f.over)) {
                let big = game::world::scale();
                let through = |by: f32| wide_view::shrunk(&cam, by, view_rt.as_ref().filter(|_| scaled).map(|r| r.0.clone()), world_viewport);
                if big != 1.0 { set_camera(&through(big)); }
                m.draw_over();
            }
            set_default_camera();
            // (Sprites drawn later, such as the HUD's previews, face the stock way.)
            if mod_pose.is_some() { render3d::set_mod_view(None); }
            mod_shaders::end_world();
            fx::set_own_alpha(false);
            if let (true, Some((rt, _, _))) = (scaled, view_rt.as_ref()) {
                if !(post && mod_shaders::draw_post(&rt.texture, vw, vh)) {
                    match night {
                        Some(n) => render3d::draw_night(&rt.texture, vw, vh, n),
                        None => render3d::draw_scaled(&rt.texture, vw, vh, adv.sharpen && adv.render_scale < 1.0),
                    }
                }
            }
            // Window shapes the game doesn't offer (much wider or narrower than 16:9) show past
            // the terrain's edge. Mask that off so only the map is visible, and draw the scene's
            // map border there (Map MonoBehaviour: drawMapBorder, mapBorderThickness 8,
            // mapBorderColor black a=0.5, mapBorderOutlineColor black). HYPOTHESIS P-BORDER: the
            // thickness is in world units and the band sits just inside the terrain edge.
            {
                let a = render3d::to_screen(&cam, [lo3[0], 0.0, hi3[1]], vw, vh);
                let b = render3d::to_screen(&cam, [hi3[0], 0.0, lo3[1]], vw, vh);
                // (Within the map camera's rect only: a terrain that ends under the shop put this border's line on the picture's edges.)
                let m = render3d::map_frame(vw, vh);
                let (x0, x1) = (a.x.min(b.x).max(m.x), a.x.max(b.x).min(m.right()));
                let (y0, y1) = (a.y.min(b.y).max(m.y), a.y.max(b.y).min(m.bottom()));
                let bg = Color::from_rgba(12, 14, 12, 255);
                let masked = mod_pose.is_none() && game.has_terrain && (x0 > m.x + 0.5 || y0 > m.y + 0.5 || x1 < m.right() - 0.5 || y1 < m.bottom() - 0.5);
                if masked {
                    draw_rectangle(0.0, 0.0, vw, y0, bg);
                    draw_rectangle(0.0, y1, vw, vh - y1, bg);
                    draw_rectangle(0.0, y0, x0, y1 - y0, bg);
                    draw_rectangle(x1, y0, vw - x1, y1 - y0, bg);
                    let px_per_unit = (b.x - a.x).abs() / (hi3[0] - lo3[0]);
                    let t = 8.0 * px_per_unit;
                    let band = Color::new(0.0, 0.0, 0.0, 0.5);
                    if x0 > m.x + 0.5 { draw_rectangle(x0, y0, t, y1 - y0, band); }
                    if x1 < m.right() - 0.5 { draw_rectangle(x1 - t, y0, t, y1 - y0, band); }
                    if y0 > m.y + 0.5 { draw_rectangle(x0, y0, x1 - x0, t, band); }
                    if y1 < m.bottom() - 0.5 { draw_rectangle(x0, y1 - t, x1 - x0, t, band); }
                    draw_rectangle_lines(x0, y0, x1 - x0, y1 - y0, 2.0, BLACK);
                }
            }
            // SECTION: area around the map; mods' icons and bars
            // Outside the UIRect: the shop's tiled pattern (render3d::layout, Hud::draw_padding).
            let lay=render3d::layout(vw,vh);
            match hud.as_mut(){
                Some(h)=>h.draw_padding(&lay),
                None=>{
                    let ui=lay.ui;let padding=Color::from_rgba(12,14,12,255);
                    draw_rectangle(0.0,0.0,vw,ui.y,padding);draw_rectangle(0.0,ui.bottom(),vw,vh-ui.bottom(),padding);
                    draw_rectangle(0.0,0.0,ui.x,vh,padding);draw_rectangle(ui.right(),0.0,vw-ui.right(),vh,padding);
                }
            }
            // Gallery autotest: each tower's tiers under it.
            if gallery {
                for t in &game.towers {
                    let q = render3d::to_screen(&cam, [t.pos[0], 0.0, t.pos[1]], vw, vh);
                    let label = format!("{}{}{}", t.tiers[0], t.tiers[1], t.tiers[2]);
                    draw_rectangle(q.x - 22.0, q.y + 14.0, 44.0, 20.0, Color::new(0.0, 0.0, 0.0, 0.7));
                    draw_text(&label, q.x - 18.0, q.y + 30.0, 22.0, WHITE);
                }
            }
            // Buff icons over the tower in hand, else the selected one (BuffIndicatorUi, one for both).
            if let (Some(held), Some((shown, _)), Some(h)) = (to_place, &buffs_in_hand, hud.as_mut()) {
                let p = game::icons_at(held.at);
                h.draw_buffs(render3d::to_screen(&cam, [p[0], 0.0, p[1]], vw, vh), shown);
            } else if let (Some(t), Some(h)) = (selected.filter(|&t| t < game.towers.len()), hud.as_mut()) {
                let p = game::icons_at(game.towers[t].pos);
                let at = render3d::to_screen(&cam, [p[0], 0.0, p[1]], vw, vh);
                let shown = game.buff_icons_shown(t);
                if !play_select.is_empty() {
                    eprintln!("buffs {} {} {:?} at {:.0} {:.0} of {vw:.0} {vh:.0}: {shown:?}", game.sim_elapsed, game.tower_defs[game.towers[t].def].0, game.towers[t].tiers, at.x, at.y);
                }
                h.draw_buffs(at, &shown.into_iter().map(game::Shown::from).collect::<Vec<_>>());
            }
            // Mods' icons, bars, effects and floating texts (mod_visual).
            if mod_visual::active(&game) {
                mod_visual::draw_overlay(&game, &cam, vw, vh, hud.as_ref(), &mut mod_icon_cache, &root);
            }
            // SPIKE: presentation modules' screen texts this frame (`mod_present`).
            for t in &present_texts {
                draw_text(&t.text, t.at[0], t.at[1], t.size, Color::from_rgba(t.rgb[0], t.rgb[1], t.rgb[2], 255));
            }
            // Collected cash: CashUp.prefab, "+${0}" in the title font, yellow (1, 0.85, 0) with
            // a black outline, popping in then rising and fading over its 1 s lifespan.
            // (The CashUp effect itself, as the game's Cash.Pickup CreateTextEffect: its text, burst and star burst; the
            // number in N0 format, thousands separated.)
            let stepped = std::mem::take(&mut game.cash_stepped);
            for (n, (p, v)) in game.cash_pops.drain(..).enumerate() {
                fx_tag += 1;
                if particles.spawn_display("CashUp", [p[0], 0.0, p[1]], 1.0, 0.0, true, Some(fx_tag)) {
                    let digits = format!("{}", v.floor() as i64);
                    let mut s = String::new();
                    for (i, c) in digits.chars().enumerate() {
                        if i > 0 && (digits.len() - i) % 3 == 0 && c != '-' && digits.as_bytes()[i - 1] != b'-' { s.push(','); }
                        s.push(c);
                    }
                    particles.set_text(fx_tag, &format!("+${s}"));
                    particles.set_category(fx_tag, particles::CAT_DEFAULT);
                    if n < stepped.0 || n >= stepped.1 {
                        particles.step_older(fx_tag);
                    }
                    degree_texts.push((fx_tag, frame + 60));
                }
            }
        } else {
            game.cash_pops.clear();
            game.hit_texts.clear();
            game.upgrade_fx.clear();
            game.spell_fx.clear();
            game.place_fx.clear();
            game.hit_fx.clear();
            game.hit_lives.clear();
            game.muzzle_fx.clear();
            game.shot_fx.clear();
            game.line_shows.clear();
            game.line_tips.clear();
            game.ability_fx.clear();
            game.eject_shots.clear();
            game.text_fx.clear();
            // Map.
            let (lo, hi) = game.bounds;
            if !terrain_loaded {
                terrain_loaded = true;
                terrain = load_work::complete_asset(tex(mod_maps::terrain_file(&root,&map_key)));
            }
            if let Some(t) = &terrain {
                let a = view.to_screen([lo[0], hi[1]]);
                draw_texture_ex(t, a.x, a.y, WHITE, DrawTextureParams {
                    dest_size: Some(vec2((hi[0] - lo[0]) * view.s, (hi[1] - lo[1]) * view.s)),
                    ..Default::default()
                });
            }

            if show_placement {
                let (lo, hi) = game.bounds;
                let mut x = lo[0];
                while x < hi[0] {
                    let mut z = lo[1];
                    while z < hi[1] {
                        let c = view.to_screen([x, z]);
                        let col = if game.can_place(0, [x, z]) { Color::new(0.2, 1.0, 0.2, 0.6) } else { Color::new(1.0, 0.1, 0.1, 0.45) };
                        draw_rectangle(c.x - 1.5, c.y - 1.5, 3.0, 3.0, col);
                        z += 3.0;
                    }
                    x += 3.0;
                }
            }

            frame_parts::tag("2d");
            // Towers.
            for t in &game.towers {
                let c = view.to_screen(t.pos);
                // STAND-IN (2D debug view only, toggled with V): sentries as small grey copies of their Engineer; the
                // 3D view draws each sentry with its own display.
                let (size, tint) = if t.sub.is_some() { (10.0 * view.s, GRAY) } else { (20.0 * view.s, WHITE) };
                if let Some(tx) = tower_tex.get(t.def).and_then(Option::as_ref) {
                    draw_texture_ex(tx, c.x - size / 2.0, c.y - size / 2.0, tint, DrawTextureParams {
                        dest_size: Some(vec2(size, size)),
                        rotation: -facing(&game, t) - std::f32::consts::FRAC_PI_2,
                        ..Default::default()
                    });
                } else {
                    draw_circle(c.x, c.y, 8.0 * view.s, BROWN);
                }
            }

            // Bloons (furthest along drawn last, i.e. on top).
            let mut order: Vec<usize> = (0..game.bloons.len()).collect();
            order.sort_by(|&a, &b| game.bloons[a].dist.total_cmp(&game.bloons[b].dist));
            for i in order {
                let b = &game.bloons[i];
                let d = &game.defs[b.kind];
                let c = view.to_screen(game.bloon_pos(b));
                let size = d.radius * 1.9 * view.s;
                match bloon_pic(b.kind) {
                    Some(t) => {
                        let aspect = t.height() / t.width();
                        draw_texture_ex(t, c.x - size / 2.0, c.y - size * aspect / 2.0, WHITE, DrawTextureParams {
                            dest_size: Some(vec2(size, size * aspect)),
                            ..Default::default()
                        });
                    }
                    None => draw_circle(c.x, c.y, size / 2.0, RED),
                }
            }

            // Darts.
            let proj_tints = if mod_visual::active(&game) { mod_visual::projectile_tints(&game) } else { Default::default() };
            for p in &game.projectiles {
                let c = view.to_screen(p.pos);
                let v = vec2(p.vel[0], -p.vel[1]).normalize_or_zero() * 6.0 * view.s;
                draw_line(c.x - v.x, c.y - v.y, c.x + v.x, c.y + v.y, 3.0, Color::from(mod_visual::multiply([60, 40, 20, 255], proj_tints.get(&p.uid).copied())));
            }

            if let (Some(q), Some(tx)) = (marker_at(&game, picking, selected, in_map, mouse_world), &mortar_target) {
                let (c, size) = (view.to_screen(q), MARKER_SIZE * view.s);
                draw_texture_ex(tx, c.x - size / 2.0, c.y - size / 2.0, WHITE, DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                });
            }
            if let Some(runtime) = &coop_runtime {
                for p in &runtime.pending_places {
                    let c = view.to_screen(p.at);
                    let (rgb, fill_a, _) = render3d::range_colours(true);
                    draw_circle(c.x, c.y, placement_radius(&game, p.def, p.insta) * view.s, Color::from_rgba(rgb[0], rgb[1], rgb[2], fill_a));
                    if let Some(tx) = tower_tex.get(p.def).and_then(Option::as_ref) {
                        let size = 20.0 * view.s;
                        draw_texture_ex(tx, c.x - size / 2.0, c.y - size / 2.0, Color::new(1.0, 1.0, 1.0, 0.7), DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() });
                    }
                }
            }
            // Placement preview.
            if let Some(def) = placing {
                if hand.entered {
                    let ok = spot_free(&game, coop_runtime.as_ref(), def, placing_insta, hand.at);
                    let c = view.to_screen(hand.at);
                    // The range lookup's fill colour (see render3d::range_colours).
                    let (rgb, fill_a, _) = render3d::range_colours(ok);
                    let col = Color::from_rgba(rgb[0], rgb[1], rgb[2], fill_a);
                    draw_circle(c.x, c.y, placement_radius(&game, def, placing_insta) * view.s, col);
                    if let Some(tx) = tower_tex.get(def).and_then(Option::as_ref) {
                        let size = 20.0 * view.s;
                        draw_texture_ex(tx, c.x - size / 2.0, c.y - size / 2.0, WHITE, DrawTextureParams {
                            dest_size: Some(vec2(size, size)),
                            ..Default::default()
                        });
                    }
                }
            }
        }

        review.swap_picture(&mut game);
        // SECTION: HUD (hud.rs): state it needs, saved picks
        // HUD: the game's own in-game UI prefabs (see hud.rs).
        // The HUD's actions change the game: the real one, back from the sim thread.
        glide.restore(&mut game);
        join_sim!();
        if let Some(h) = hud.as_mut() {
            let t0 = get_time();
            h.geraldo.armed = item_pick;
            h.geraldo.armed_ok = item_pick.is_some_and(|i| in_map && game.item_spot_ok(i, mouse_world));
            h.powers.armed = power_pick.clone();
            h.powers.armed_insta = placing.zip(placing_insta);
            h.powers.armed_ok = power_pick.as_ref().is_some_and(|id| in_map && h.powers.behaviors(id).is_some_and(|b| game.power_ok(id, b, mouse_world)));
            let coop_blocked=live_menu||h.coop_blocks(mouse_position().into());
            // In game no front-end popup owns the input: a block a menu left set (the saved-game
            // warning's Start New used to) must not leave every HUD button dead.
            uitree::block_input(coop_blocked);
            if autotest.is_some() && !coop_blocked && game.sandbox
                && std::env::var("RRBTD6_SANDBOX_TOGGLE_FRAME").ok().and_then(|v| v.parse::<u32>().ok()) == Some(frames)
            {
                h.toggle_sandbox(&mut selected);
                eprintln!("autotest: sandbox toggle selected={selected:?} open={}", h.sandbox.open);
            }
            // RRBTD6_SET_VALUE=cash|health: opens Set Cash / Set Health at frame 30.
            if autotest.is_some() && frames == 30 {
                match std::env::var("RRBTD6_SET_VALUE").as_deref() {
                    Ok("cash") => h.sandbox.edit_resource(sandbox::Resource::Cash, &game),
                    Ok("health") => h.sandbox.edit_resource(sandbox::Resource::Lives, &game),
                    _ => {}
                }
            }
            if autotest.is_some()&&frames==30 {
                if let Ok(spec)=std::env::var("RRBTD6_MOD_EVENT"){
                    if let Some((owner,event))=spec.split_once('/') {game.mod_event(event,Some(owner));}
                }
            }
            // An end screen opening this frame: its background is the map alone, blurred
            // (Backdrop::capture_map_blur), so it's taken before the HUD draws.
            let end_opening = !live_menu && (open_menu.is_some_and(|m| matches!(m, menus::Menu::Victory | menus::Menu::Defeat | menus::Menu::CoopVictory | menus::Menu::CoopDefeat))
                || ((game.won || game.game_over || game.match_result.is_some()) && (!end_shown || review.return_pending)));
            let mut end_map = end_opening.then(menus::Backdrop::capture_map_blur);
            // EnterCustomMode (VERIFIED-DECOMP @0x180a60e70): the selected tower is kept and
            // deselected, CancelPurchaseButton.Show, the helper message GetHelperMessage() (no
            // timeout); ExitCustomMode (@0x180a62650): the message cleared, the kept tower
            // selected again (if it's still there), CancelPurchaseButton.Hide.
            if ability_pick.is_none() {
                ability_from = None;
            }
            if ability_pick != pick_was {
                match (&pick_was, &ability_pick) {
                    (None, Some(name)) => {
                        game.link_button_sound(name);
                        // OverclockInput.GetHelperMessage: "Select a Monkey" (TapTowerAbilityBehavior.
                        // GetCustomInputData). The point inputs: RepositionTowerInput / RedeployInput /
                        // DeployInput.GetHelperMessage (@0x180a3ee30 / @0x180a59b20) return their
                        // CIData's helperMsg (Game::ability_point_helper), localized.
                        let tap = game.ability_targets_tower(name) && !game.ability_targets_point(name);
                        let key = if tap { Some(game.ability_tower_helper(name).unwrap_or_else(|| "Select a Monkey".to_string())) } else { game.ability_point_helper(name).filter(|k| !k.is_empty()) };
                        let msg = key.map(|k| h.menus.loc.get(&k).cloned().unwrap_or(k)).unwrap_or_default();
                        h.helper.set(&msg, -1.0);
                    }
                    (Some(_), None) => {
                        h.helper.set("", -1.0);
                    }
                    _ => {}
                }
                pick_was = ability_pick.clone();
            }
            // BeastHandlerMergeInput through Enter / ExitCustomMode, as above; its helper message
            // is the MergeCIData's SelectBeastHandlerToMergeInto (GetHelperMessage @0x180a3ee30).
            if merge_pick.is_some() != merge_was {
                merge_was = merge_pick.is_some();
                if merge_was {
                    // (Banana Farmer Pro's link: an OverclockCIData, GetTowerBehaviorCustomInputData 58.2 @0x181010730.)
                    let msg = if merge_pick.as_ref().is_some_and(|m| m.1 == usize::MAX) {
                        h.menus.loc.get("Select a Monkey").cloned().unwrap_or_else(|| "Select a Monkey".into())
                    } else {
                        h.menus.loc.get("SelectBeastHandlerToMergeInto").cloned().unwrap_or_else(|| "Select a Beast Handler to merge into".into())
                    };
                    h.helper.set(&msg, -1.0);
                } else {
                    h.helper.set("", -1.0);
                }
            }
            if std::mem::take(&mut merge_invalid) {
                let msg = h.menus.loc.get("CannotMergeToTower").cloned().unwrap_or_else(|| "Cannot merge to this tower".into());
                h.helper.set(&msg, -1.0);
            }
            // Co-op: this player's dropped connection coming back, or the rejoined match catching
            // up: CoopReconnectingPopup until it's over (coop_lost.rs; drawn with the popups).
            let wait = match &coop_runtime { None => None, Some(_) if front.coop_reconnecting() => Some(()),
                Some(r) if r.catching_up => Some(()), _ => None };
            h.coop_rejoining.show(wait.is_some() && !coop_lost);
            // Another player dropped (the match goes on; their towers still theirs) or rejoined: the message
            // board with their icon and the bare text (CoopPlayerSliderPanel.OnPeerDisconnected @0x180d7f530 ->
            // UiCoopManager.PlayerLeftGame, OnPeerRejoined @0x180d7f650 -> PlayerRejoinedGame @0x180daaa00).
            // Only those with a row in the players panel: never oneself.
            if coop_runtime.is_some() && wait.is_none() && front.coop_away() != coop_away_seen.as_slice() {
                let now: Vec<u8> = front.coop_away().to_vec();
                let me = front.coop_slot();
                let gone = now.iter().find(|s| **s != me && !coop_away_seen.contains(s)).map(|&s| (s, "CoopPlayerLeftMessage", "has left the game"));
                let back = coop_away_seen.iter().find(|s| **s != me && !now.contains(s)).map(|&s| (s, "PlayerRejoinedGame", "has rejoined the game"));
                if gone.is_some() {
                    ui_sound::play("UiCoopManager.disconnectedSound", 1.0, "UiCoopManager.Disconnected");
                }
                if let Some((slot, key, fallback)) = gone.or(back) {
                    let text = h.menus.loc.get(key).cloned().unwrap_or_else(|| fallback.to_owned());
                    h.coop_message(slot, &text);
                }
                coop_away_seen = now;
                // (The wait below counts from here: the match also stands still until a drop is noticed.)
                coop_moved.1 = get_time();
            }
            // Two of them went on with the match while apart, and it is the other's that goes on (coop transport.rs `Together`).
            if coop_runtime.is_some() && wait.is_none() && let Some(slot) = front.coop_take_followed() {
                let name = front.coop_player_name(slot).unwrap_or_else(|| format!("Player {}", slot + 1));
                coop_followed = Some((crate::lang::ours_fmt("Connection was lost: you now follow {0}'s game", &[&name]), get_time() + 6.0));
            }
            // A match standing still for a player who is back but still has frames to play (Flow::catching_up).
            if let Some(r) = &coop_runtime {
                if r.replica.frame != coop_moved.0 { coop_moved = (r.replica.frame, get_time()); }
                if wait.is_none() && !game.won && !game.game_over && get_time() - coop_moved.1 > 1.0 && let Some(&slot) = front.coop_away().first() {
                    let name = front.coop_player_name(slot).unwrap_or_else(|| format!("Player {}", slot + 1));
                    h.helper.set(&crate::lang::ours_fmt("Waiting for {0} to catch up...", &[&name]), 0.5);
                } else if wait.is_none() && !game.won && !game.game_over && get_time() - coop_moved.1 > 3.0 {
                    // (Someone's game stands still though it is still connected: whose isn't known here. The match goes on
                    // without it after a while: coop transport.rs GAME_STILL.)
                    h.helper.set(&crate::lang::ours("Waiting for the other players..."), 0.5);
                }
            }
            // Another player out of the match for good: left on purpose or removed by the others
            // (UiCoopManager.PlayerLeftGame @0x180daa900: CoopPlayerLeftMessage; PlayerRemovedFromGame
            // @0x180daaa70: PlayerKickedFromGame; both RecievedDisplayMessage and disconnectedSound).
            if coop_runtime.is_some() {
                let me = front.coop_slot();
                for (slot, removed) in front.coop_departures().into_iter().filter(|(s, _)| *s != me) {
                    // (Said already when they dropped.)
                    if !removed && coop_away_seen.contains(&slot) { continue; }
                    ui_sound::play("UiCoopManager.disconnectedSound", 1.0, "UiCoopManager.Disconnected");
                    let (key, fallback) = if removed { ("PlayerKickedFromGame", "has been removed from the game") } else { ("CoopPlayerLeftMessage", "has left the game") };
                    let text = h.menus.loc.get(key).cloned().unwrap_or_else(|| fallback.to_owned());
                    h.coop_message(slot, &text);
                }
            }
            if let Some(runtime) = coop_runtime.as_mut() {
                if let Some((_kind, _at)) = runtime.rejected_places.drain(..).last() && wait.is_none() {
                    let msg = h.menus.loc.get("InvalidLocation").cloned().unwrap_or_else(|| "Couldn't place tower there".into());
                    h.helper.set(&msg, 2.0);
                }
            }
            if coop_followed.as_ref().is_some_and(|f| f.1 <= get_time() || coop_runtime.is_none()) { coop_followed = None; }
            if let Some((msg, until)) = coop_followed.as_ref().filter(|_| picking.is_none() && pet_pick.is_none()) { h.helper.set(msg, (until - get_time()) as f32); }
            h.coop_pending_cash = coop_runtime.as_ref().map_or(0.0, |r| r.pending_cash());
            h.coop_pending_hero = coop_runtime.as_ref().is_some_and(|r| r.pending_hero());
            // A pet move's DeployCIData.helperMsg ("Select Point In Range"), localized, while it lasts.
            if pet_pick.is_some() != pet_pick_was {
                pet_pick_was = pet_pick.is_some();
                let msg = if pet_pick_was { h.menus.loc.get("Select Point In Range").cloned().unwrap_or_else(|| "Select Point In Range".into()) } else { String::new() };
                h.helper.set(&msg, -1.0);
            }
            // A set point's message (GetTargetTypeCustomInputData), put up when its mode starts.
            if picking.is_some() != point_msg {
                point_msg = picking.is_some();
                let msg = picking.map(|t| aiming::point_message(game.towers[t].target == game::TargetMode::Patrol, game.towers[t].target == game::TargetMode::Centered, game.ambush_tech(t)))
                    .map(|k| h.menus.loc.get(k).cloned().unwrap_or_else(|| k.into())).unwrap_or_default();
                h.helper.set(&msg, -1.0);
            }
            // OverclockInput.CursorUp on a tower not in the list: SetHelperMessage(InvalidTarget, -1).
            // (The other inputs' own messages: Game::ability_refused.)
            if let Some(key) = ability_invalid.take() {
                let msg = h.menus.loc.get(key).cloned().unwrap_or_else(|| if key == "InvalidTarget" { "Invalid Target" } else { key }.into());
                // SECTION: HUD: helper texts, map gizmos (statues), names of co-op players
                h.helper.set(&msg, -1.0);
            }
            let mod_pick_cur = game.mod_runtime.pick_for(game.mod_view_slot()).map(|p| (p.tag.clone(), p.prompt.clone()));
            if mod_pick_cur != mod_pick_was {
                mod_pick_was = mod_pick_cur.clone();
                if let Some((_, prompt)) = mod_pick_cur {
                    let msg = if prompt.is_empty() { "Select Location".to_owned() } else { prompt };
                    h.helper.set(&msg, -1.0);
                } else {
                    h.helper.set("", -1.0);
                }
            }
            h.show_placement_buttons(placing.is_some() && hand.entered || aim.mode().is_some(), placing.is_some() && hand.entered && !h.menus.drag_and_drop);
            if selected.is_some() || placing.is_some() { selected_removeable = None; selected_gizmo = None; }
            // The statue's fires, timed on real time as the game does.
            for (k, (n, _)) in game.statue_fires().iter().enumerate() {
                if *n != statue_fire_seen[k].0 {
                    statue_fire_seen[k] = (*n, get_time());
                }
            }
            let fires = game.statue_fires();
            statue_lit = (0..2).all(|k| fires[k].0 > 0 && statue_fire_seen[k].1 > 0.0 && get_time() - statue_fire_seen[k].1 <= fires[k].1 as f64);
            if statue_lit { game.statue_wakes(); }
            let gizmo = selected_gizmo.map(|i| {
                let loc = &h.menus.loc;
                let text = game.gizmo_button_text(i, &|k| loc.get(k).cloned());
                // MapGizmoToSimulation.IsConfirmable (@0x1807eeb10): the cash covers the cost and every
                // behaviour is interactable; the statue's also needs both fires lit within their
                // durations (AreAllFiresActive @0x1812a4110).
                let ok = game.cash >= game.gizmo_cost(i) as f64 && game.gizmo_interactable(i) && (!game.gizmo_needs_fires(i) || statue_lit);
                (text, ok)
            });
            // RRBTD6_OBSTACLE_TEST="x,y,tap frame,press frame,confirm|cancel" (x "first": the map's
            // first active removeable, tools/obstacle_shots.sh): the removeable at (x, y)
            // tapped, then RemovablePanel's button pressed (the obstacle_ui_* recordings' script).
            if autotest.is_some() {
                if let Some(v) = std::env::var("RRBTD6_OBSTACLE_TEST").ok().map(|s| s.split(',').map(str::to_owned).collect::<Vec<_>>()).filter(|v| v.len() == 5) {
                    let n = |i: usize| v[i].trim().parse::<f32>().unwrap_or(0.0);
                    if frames == n(2) as u32 {
                        // "first,_": the first active removeable (any map).
                        removeable_tap = if v[0].trim() == "first" { game.first_removeable_point().unwrap_or_default() } else { [n(0), n(1)] };
                        selected_removeable = game.removeable_at(removeable_tap);
                        eprintln!("autotest: obstacle tap {:?}", selected_removeable);
                    }
                    // (The HUD draws before this: a press set here lands next frame, so one early.)
                    if frames + 1 == n(3) as u32 {
                        h.removable_panel.forced = match v[4].trim() { "confirm" => Some(removable_panel::Press::Confirm), "cancel" => Some(removable_panel::Press::Cancel), _ => None };
                    }
                }
            }
            let tap_at = if view3d { render3d::to_screen(&cam, [removeable_tap[0], 0.0, removeable_tap[1]], vw, vh) } else { view.to_screen(removeable_tap) };
            if autotest.is_some() && std::env::var("RRBTD6_OBSTACLE_TEST").is_ok_and(|v| v.split(',').nth(2).and_then(|f| f.trim().parse::<u32>().ok()) == Some(frames)) {
                eprintln!("autotest: obstacle screen {:.3} {:.3}", tap_at.x / screen_width(), tap_at.y / screen_height());
            }
            selected_removeable = selected_removeable.filter(|&i| game.removeable_there(i));
            h.removeable_rounds = selected_removeable.and_then(|i| {
                let d = game.removeable(i).filter(|d| d.rounds > 0)?;
                Some((game.removeable_rounds(i).unwrap_or(d.rounds), d.reward, game.removeable_rounds(i).is_some()))
            });
            h.removeable = selected_removeable.and_then(|i| {
                let c = game.removeable_price(i)?;
                Some((c, game.cash >= c as f64, game.removeable_place(i).unwrap_or(removeable_tap)))
            });
            if let Some(i) = selected_removeable {
                h.removeable_text = game.removeable_text_key(i).unwrap_or("Removable Cost").to_owned();
                h.gizmo_text = None;
            }
            // A map machine: MapGizmoToSimulation is a MapInteractable too, so the same panel.
            if let (Some(i), Some((text, ok))) = (selected_gizmo, gizmo) {
                h.removeable = Some((game.gizmo_cost(i) as i32, ok, game.gizmo_place(i).unwrap_or(removeable_tap)));
                h.gizmo_text = Some(text);
            }
            // Named Monkeys: each tower's key as it's made (named_monkeys), and whose the selected
            // tower is in co-op (another player's shows their name and no pencil).
            {
                let owners = coop_runtime.as_ref().map(|r| &r.replica.owners);
                let me = front.coop_slot();
                let towers: Vec<named_monkeys::Seen> = game.towers.iter().filter(|t| t.sub.is_none()).map(|t| {
                    let base = game.tower_defs[t.def].0.as_str();
                    named_monkeys::Seen {
                        id: t.id,
                        base,
                        owner: owners.and_then(|o| o.get(&t.id).copied()).unwrap_or(me),
                        // A hero's key: its skin's English name (the default skin here).
                        hero: game.hero_def(t.def).map(|_| h.menus.loc.get(base).map(String::as_str).unwrap_or(base)),
                        pops: t.pops,
                        cash: t.cash_earned,
                        tiers: t.tiers.iter().map(|&x| x as u32).sum(),
                    }
                }).collect();
                h.named.track(&towers, me);
                let gifted = coop_runtime.as_ref().map(|r| r.replica.gifted[me as usize % 4]);
                let behind = coop_runtime.as_ref().is_some_and(|r| r.catching_up || r.replica.frame == 0 || !front.coop_running());
                if std::mem::take(&mut stats_run.loaded) || stats_run.rejoining {
                    stats_run.skip_all(&game, &h.named, me, gifted);
                    stats_run.rejoining &= behind;
                } else if !behind && let Some(round) = stats_run.seen(&game) {
                    lifetime::see_round(&root, round);
                }
                h.named.coop = coop_runtime.is_some();
                h.named.other_owner = selected.and_then(|i| game.towers.get(i)).and_then(|t| owners.and_then(|o| o.get(&t.id).copied())).filter(|&slot| slot != me);
            }
            frame_parts::tag("hud");
            h.coop_selected_owner = coop_runtime.as_ref().zip(selected.and_then(|t| game.towers.get(t)))
                .and_then(|(r, tw)| r.replica.owners.get(&tw.id).copied()).map(|o| (o, o == front.coop_slot()));
            h.review = review.active;
            // Advanced > Show Hotkeys On Shop: copy the bindings only when they change.
            if adv.shop_hotkeys || std::env::var_os("RRBTD6_SHOP_HOTKEYS").is_some() {
                if h.shop_keys.as_ref() != Some(&binds.keys) { h.shop_keys = Some(binds.keys.clone()); }
            } else { h.shop_keys = None; }
            // (Held on: OnCloseSelectionMenu, its panel comes back when it is let go.)
            let mut actions = h.draw(&game, selected.filter(|_| !selecting.held_open), placing, speed, auto_start);
            // Review Map (isReviewMapMode): look only. Selecting towers, the info panel, pops and the
            // pause button work; nothing that changes the game does.
            review.filter(&mut actions);
            // A teammate's tower: its menu's buttons act only for the owner (TSMButton without
            // ignoreOwnerCheck; the simulation refuses them anyway).
            if h.coop_selected_owner.is_some_and(|(_, mine)| !mine) {
                actions.retain(|a| !matches!(a, hud::Action::Upgrade(_) | hud::Action::Sell | hud::Action::Target(_) | hud::Action::SetPoint
                    | hud::Action::MovePet(_) | hud::Action::MergeBeast(_) | hud::Action::DefaultPoint | hud::Action::TempleUpgrade(..)
                    | hud::Action::CamoPrio | hud::Action::MarkedPrio | hud::Action::Hand(_) | hud::Action::SwapWeapon(_) | hud::Action::Pursuit(_) | hud::Action::Jump | hud::Action::ToggleAbility | hud::Action::Recharge | hud::Action::Submerge | hud::Action::Reverse | hud::Action::Stance
                    | hud::Action::LeftTarget(_) | hud::Action::BankCollect(_) | hud::Action::BankDeposit | hud::Action::CorvusSpell(_)
                    | hud::Action::ThemeUpgrade | hud::Action::TechManual(_) | hud::Action::RegrowPick | hud::Action::TowerAbility(..)));
            }
            // SECTION: HUD: draws, then its actions
            if coop_blocked{uitree::block_input(false);actions.clear();}
            let coop_preview = (autotest.is_some() && coop_config.is_none() && std::env::var_os("RRBTD6_COOP_PANEL").is_some()).then(|| rrbtd6_coop::MatchStart {
                room: rrbtd6_coop::Room {
                    revision: 1,
                    settings: Default::default(),
                    players: (0..4).map(|slot| rrbtd6_coop::Player {
                        slot,
                        name: format!("Player {}", slot + 1),
                        ready: true,
                        connected: true,
                        profile: rrbtd6_coop::PlayerProfile { hero: ["Quincy", "Psi", "Quincy", "ObynGreenfoot"][slot as usize].into(), skin: if slot == 1 { "Psimbals".into() } else { String::new() }, ..Default::default() },
                        endpoint: Default::default(),
                        key_hash: Default::default(),
                    }).collect(),
                    mods: Vec::new(),
                },
                steps_per_frame: 3,
                seed: 0,
            });
            h.coop_connection(coop_runtime.as_ref().and_then(|_| front.coop_slow_for()));
            // RRBTD6_COOP_EMOTES="slot|emote,..." (the preview of RRBTD6_COOP_PANEL): these arrive in the first frame.
            if coop_preview.is_some() {
                if frames == 1 {
                    for (slot, id) in std::env::var("RRBTD6_COOP_EMOTES").unwrap_or_default().split(',').filter_map(|e| e.split_once('|')) {
                        h.coop_emote(slot.parse().unwrap_or(0), id);
                    }
                }
                let _ = h.coop_emotes_step(&[]);
            }
            if !h.mode_popup.is_open() {
                h.draw_coop(&game,coop_config.as_ref().or(coop_preview.as_ref()),front.coop_slot(),coop_runtime.as_ref().map(|r|&r.replica.requests),coop_runtime.as_ref().map_or(0,|r|r.replica.frame),front.coop_away(),front.coop_host_slot(),placing.is_some(),&mut actions);
            }
            hud_time += get_time() - t0;
            // SECTION: HUD actions: start round, upgrade, sell, target
            for a in actions {
                follow_towers!();
                // The handlers' own UI sounds (ui_sound.rs; the Tower Selection Menu's buttons and
                // popups play theirs as they're clicked): the play / fast forward button
                // (InGame.PlayFastForwardClicked), menus opened (MenuManager.OpenMenu: the pause
                // menu, the upgrade screen), the sandbox's bloon menu.
                match &a {
                    hud::Action::Go => ui_sound::play("InGame.clickSound", 1.0, "InGame.PlayFastForwardClicked"),
                    hud::Action::Pause | hud::Action::Upgrades(_) | hud::Action::HeroLevels(_) => ui_sound::play("MenuManager.buttonClick2Sound", 1.0, "MenuManager.OpenMenu"),
                    hud::Action::Sandbox(_) => ui_sound::play("BloonMenu.clickSound", 1.0, "BloonMenu"),
                    _ => {}
                }
                match a {
                    hud::Action::ModEvent(owner,event)=>{if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::ModEvent{owner,event});}else{game.mod_event(&event,Some(&owner));}},
                    hud::Action::ModTowerEvent(owner,event,tower)=>{if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::ModTowerEvent{owner,event,tower});}else{game.mod_event_player(&event,Some(&owner),0.0,||serde_json::json!({"tower":tower,"player":0}));}},
                    hud::Action::ModDismiss=>{let slot=game.mod_view_slot();game.mod_runtime.dismiss_popup(slot);},
                    // A Named Monkey renamed (saved by the HUD): the co-op room hears of it.
                    hud::Action::MonkeyName(key,name)=>{if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::MonkeyName{key,name});}},
                    hud::Action::Coop(action)=>{if coop_runtime.is_some(){front.coop_input(action);}},
                    hud::Action::Prime(i) => {
                        (placing, placing_insta) = (Some(i), None);
                        hand.prime();
                    }
                    hud::Action::ShopScrolled => hand.scrolled(),
                    hud::Action::StartRounds => {
                        // <StartMatchApop>b__281_0: UnityToSimulation.StartRound.
                        if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::StartRound);}
                        else if !game.round_active {game.start_round();}
                    }
                    hud::Action::CoopAreaHint => {
                        if game.coop_areas.as_ref().is_some_and(|a| !a.areas.is_empty()) {
                            coop_area_hint_until = Some(get_time() + 5.0);
                            let msg = h.menus.loc.get("CoopBuildZoneMessage").cloned().unwrap_or_else(|| "Build your monkey towers in the green area".into());
                            h.helper.set(&msg, 5.0);
                        }
                    }
                    hud::Action::Go => {
                        if coop_runtime.is_some(){front.coop_input(if game.round_active{rrbtd6_coop::Action::Speed{value:if speed==1{3}else{1}}}else{rrbtd6_coop::Action::StartRound});}
                        else if game.round_active || game.sandbox {
                            // Sandbox: fast forward only; rounds are sent from its menu.
                            speed = if speed == 1 { 3 } else { 1 };
                        } else {
                            game.start_round();
                        }
                    }
                    hud::Action::ReviewReturn => {},
                    hud::Action::Pause => open_menu = Some(menus::Menu::Pause),
                    hud::Action::Upgrades(i) => {
                        h.menus.open_upgrades(i);
                        open_menu = Some(menus::Menu::Upgrades);
                    }
                    hud::Action::HeroLevels(id) => {
                        h.menus.hero_in_game.open(id, game.towers.iter().any(|t| t.id == id && t.morph.is_some()));
                        open_menu = Some(menus::Menu::HeroLevels);
                    }
                    hud::Action::Upgrade(path) => {
                        if let Some(t) = selected {
                            // A tier-5 path's next upgrade is the Paragon: confirm it first.
                            if game.next_is_paragon(t, path) && game.paragon_quote(t).is_some() {
                                h.menus.paragon_tower = t;
                                open_menu = Some(menus::Menu::Paragon);
                            } else if !game.temple_prompt(t, path).is_some_and(|two| h.open_temple(game.towers[t].id, path, two, game.temple_amounts(t))) {
                                if coop_runtime.is_some(){if sent_upgrade.fresh(game.towers[t].id,path as u8,game.towers[t].tiers,get_time()){front.coop_input(rrbtd6_coop::Action::Upgrade{tower:game.towers[t].id,path:path as u8});}}
                                else{game.upgrade(t, path);}
                            }
                        }
                    }
                    // The temple popup's OK.
                    hud::Action::TempleUpgrade(id, path) => if let Some(t) = game.towers.iter().position(|t| t.id == id) {
                        if coop_runtime.is_some() {
                            if sent_upgrade.fresh(game.towers[t].id,path as u8,game.towers[t].tiers,get_time()){front.coop_input(rrbtd6_coop::Action::Upgrade{tower:game.towers[t].id,path:path as u8});}
                        } else {
                            game.upgrade(t, path);
                        }
                    },
                    hud::Action::CancelRemoveable => { selected_removeable = None; selected_gizmo = None; }
                    hud::Action::SellRemoveable => {
                        if let Some(i) = selected_gizmo.take() {
                            if coop_runtime.is_some() { front.coop_input(rrbtd6_coop::Action::Gizmo { index: i as u16 }); } else { game.queued_gizmos.push((i, None)); }
                        }
                        if let Some(i) = selected_removeable.take() {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Removeable{index:i as u16});}else{game.sell_removeable(i);}
                        }
                    }
                    hud::Action::Sell => {
                        // (InGame.SellTower: a blockSelling tower stays, and stays selected.)
                        if let Some(t) = selected.filter(|&t| !game.sell_blocked(t)) {
                            selected = None;
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Sell{tower:game.towers[t].id});}else{game.sell_ui(t);}
                        }
                    }
                    hud::Action::Target(m) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Target{tower:game.towers[t].id,mode:coop_game::target_code(m)});}else{game.set_target(t, m);}
                        }
                    }
                    hud::Action::SetPoint => {
                        picking = selected;
                        patrol_from = None;
                        // (A fresh SelectMultiPointInput starts at its first point.)
                        if let Some(t) = selected.filter(|_| coop_runtime.is_none()) {
                            game.towers[t].patrol_stage = None;
                        }
                    }
                    // SECTION: HUD actions: pets, merges, banks, spells, sandbox
                    hud::Action::MovePet(slot) => {
                        pet_pick = selected.and_then(|t| game.towers.get(t)).map(|t| (t.id, slot));
                    }
                    hud::Action::Jump => {
                        pet_pick = selected.and_then(|t| game.towers.get(t)).map(|t| (t.id, JUMP));
                    }
                    hud::Action::SwapWeapon(b) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::SwapWeapon(b)});}else{game.swap_weapon(t, b);}
                        }
                    }
                    hud::Action::Pursuit(on) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Pursuit(on)});}else{game.rosalia_pursuit(t, on);}
                        }
                    }
                    hud::Action::ToggleAbility => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::ToggleAbility});}else{game.toggle_ability(t);}
                        }
                    }
                    hud::Action::Recharge => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Recharge});}else{game.recharge(t);}
                        }
                    }
                    hud::Action::ThemeUpgrade => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some() {
                                front.coop_input(rrbtd6_coop::Action::ThemeUpgrade { tower: game.towers[t].id });
                            } else {
                                let id = game.towers[t].id;
                                game.queued_themes.push((id, None));
                            }
                        }
                    }
                    hud::Action::TechManual(on) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some() {
                                front.coop_input(rrbtd6_coop::Action::Tower{tower: game.towers[t].id, change: rrbtd6_coop::TowerChange::TechManual(on)});
                            } else {
                                game.tech_set_manual(t, on);
                            }
                        }
                    }
                    hud::Action::RegrowPick => {
                        // (The pick as the Beast Handler's merge, slot usize::MAX: the Banana Farms
                        // GetTowerBehaviorCustomInputData offers, in tower order; OverclockInput looks within 20 too.)
                        if let Some(t) = selected {
                            let list = (0..game.towers.len()).filter(|&f| game.tower_defs[game.towers[f].def].0 == "BananaFarm").map(|f| game.towers[f].id).collect::<Vec<_>>();
                            if list.is_empty() {
                                // (GetCantActivateMessage: no mode, the message for 3 s; TSMThemeDefault.CheckCustomInput @0x180ee64a0.)
                                h.helper.set(&h.menus.loc.get("Needs Banana Farm").cloned().unwrap_or_else(|| "Needs Banana Farm".into()), 3.0);
                            } else {
                                merge_pick = Some((game.towers[t].id, usize::MAX, list));
                            }
                        }
                    }
                    hud::Action::MergeBeast(path) => {
                        if let Some(t) = selected {
                            // BeastHandlerLeash.GetTowerBehaviorCustomInputData, MergeButton /
                            // MergeButtonSecond (VERIFIED-DECOMP @0x180cfc930): the towers
                            // IsTowerValidForMerge accepts, in the tower list's order.
                            if let Some(slot) = game.merge_slot(t, path).filter(|_| game.can_merge_button(t, path)) {
                                let list = game.merge_targets(t, slot).into_iter().map(|d| game.towers[d].id).collect();
                                merge_pick = Some((game.towers[t].id, slot, list));
                            }
                        }
                    }
                    hud::Action::DefaultPoint => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::DefaultPoint});}else{game.default_point(t);}
                        }
                    }
                    hud::Action::BankDeposit => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some() {
                                front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::BankDeposit});
                            } else {
                                game.bank_deposit(t);
                            }
                        }
                    }
                    hud::Action::BankCollect(all) => {
                        if coop_runtime.is_some() {
                            if all {front.coop_input(rrbtd6_coop::Action::CollectBanks);}
                            else if let Some(t)=selected {front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::CollectBank});}
                        } else {
                            let banks: Vec<usize> = if all { (0..game.towers.len()).filter(|&o| game.towers[o].bank > 0.0).collect() } else { selected.into_iter().collect() };
                            for o in banks {
                                game.collect_bank(o);
                            }
                        }
                    }
                    hud::Action::LeftTarget(m) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::LeftTarget(coop_game::target_code(m))});}else{game.towers[t].left_target = m;}
                        }
                    }
                    hud::Action::Reverse => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Reverse});}else{game.reverse_air(t);}
                        }
                    }
                    hud::Action::Stance => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Stance});}else{game.toggle_stance(t);}
                        }
                    }
                    hud::Action::Submerge => {
                        if let Some(t) = selected.filter(|&t| coop_runtime.is_some() && game.can_submerge(t)) {
                            front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Submerged(!game.towers[t].submerged)});
                        } else if let Some(t) = selected.filter(|&t| game.can_submerge(t)) {
                            game.towers[t].submerged = !game.towers[t].submerged;
                            if !game.towers[t].submerged && game.towers[t].target == game::TargetMode::Submerge { game.towers[t].target = game::TargetMode::First; }
                        }
                    }
                    hud::Action::ShowPops(on) => save_setting(&root, "show_pops", serde_json::json!(on)),
                    hud::Action::Hand(left) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::Hand{left}});}else{game.towers[t].flip = left;}
                        }
                    }
                    hud::Action::CamoPrio => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::CamoPriority(!game.towers[t].camo_prio)});}else{game.towers[t].camo_prio = !game.towers[t].camo_prio;}
                        }
                    }
                    hud::Action::MarkedPrio => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some(){front.coop_input(rrbtd6_coop::Action::Tower{tower:game.towers[t].id,change:rrbtd6_coop::TowerChange::MarkedPriority(!game.towers[t].marked_prio)});}else{let on = !game.towers[t].marked_prio; game.set_marked_prio(t, on);}
                        }
                    }
                    hud::Action::Power(id) => {
                        power_pick = Some(id);
                    }
                    hud::Action::Insta(def, tiers) => {
                        (placing, placing_insta) = (Some(def), Some(tiers));
                        hand.prime();
                        selected = None;
                        power_pick = None;
                    }
                    hud::Action::GeraldoItem(i) => {
                        if game.item_needs_target(i) {
                            item_pick = Some(i);
                        } else if coop_runtime.is_some() {
                            front.coop_input(rrbtd6_coop::Action::Item { index: i as u16, at: None });
                        } else {
                            game.use_item(i, [0.0, 0.0]);
                        }
                    }
                    // The spellbook's Cast / Dismiss (Game::corvus_cast; co-op: the room's
                    // Action::Spell, applied on every peer's step).
                    hud::Action::CorvusSpell(spell) => {
                        if let Some(t) = selected {
                            if coop_runtime.is_some() {
                                front.coop_input(rrbtd6_coop::Action::Spell { tower: game.towers[t].id, spell });
                            } else {
                                game.corvus_cast(t, spell);
                            }
                        }
                    }
                    hud::Action::Close => selected = None,
                    hud::Action::Ability(name) => {
                        ability_tower = None;
                        if let Some(runtime)=&coop_runtime{if let Some(action)=runtime.replica.ability(&game,front.coop_slot(),&name){
                            if game.ability_targets_tower(&name)||game.ability_targets_point(&name){ability_pick=Some(name);}else{front.coop_input(action);}
                        }continue;}
                        if game.ability_targets_tower(&name) || game.ability_targets_point(&name) {
                            ability_pick = Some(name);
                        } else if game.player_ability(&name) {
                            game.stats.abilities += 1;
                        }
                    }
                    hud::Action::TowerAbility(id, name) => {
                        let Some(t) = game.towers.iter().position(|x| x.id == id) else { continue };
                        if game.ability_targets_tower(&name) || game.ability_targets_point(&name) {
                            (ability_pick, ability_tower) = (Some(name), Some(id));
                        } else if let Some(runtime) = &coop_runtime {
                            if let Some(action) = runtime.replica.tower_ability(&game, front.coop_slot(), t, &name) { front.coop_input(action); }
                        } else if game.own_ability(t, &name) {
                            game.stats.abilities += 1;
                        }
                    }
                    hud::Action::Sandbox(a) => {
                        if matches!(a, sandbox::SandboxAction::ClearTowers) {
                            selected = None;
                        }
                        a.apply(&mut game);
                    }
                }
            }
            follow_towers!();
            // A boss event game's beaten tiers go to the player's save as they fall (the event
            // screen's completed tiers, Btd6Player.HasDefeatedBossTier).
            let boss_tiers_new = game.boss_game.as_ref().map_or(0, |b| boss_tracker.new_tiers(b.defeated));
            if boss_tiers_new != 0 {
                // (InGame.BossDefeated @0x180dc4d50.)
                stats_run.report(&game,&h.named,front.coop_slot(),coop_runtime.as_ref().map(|r|r.replica.gifted[front.coop_slot() as usize%4]),coop_runtime.as_ref().is_some_and(|r|r.catching_up),None).send(&root);
                if let (Some(b), None) = (solo_boss.as_ref(), coop_config.as_ref()) {
                    let key = local_profile::boss_key(&b.family, b.elite);
                    let _ = local_profile::update(&root, |p| { *p.boss_tiers.entry(key).or_default() |= boss_tiers_new; });
                }
                // A Boss Challenge's record (InGame.BossDefeated, and BossVictoryScreen.InitChallengeScores
                // for the last tier): only as the boss screen made the game, without mods.
                let boss = match &coop_config {
                    Some(c) => {
                        let s = &c.room.settings;
                        s.challenge.as_ref().and_then(|c| c.boss.clone()).filter(|_| c.room.mods.is_empty() && (s.difficulty, s.mode) == (1, 0) && s.custom_mode.is_none())
                    }
                    None => solo_boss.clone().filter(|_| save_meta.as_ref().map_or_else(|| saved_games::ModSetup::of(&read_settings(&root)).mods.is_empty(), |m| m.mods.mods.is_empty() && m.mod_history.is_empty())),
                }.filter(|b| b.challenge && !game.sandbox);
                let tier = 8 - boss_tiers_new.leading_zeros();
                if let Some(b) = boss.filter(|b| b.ranked || tier == 5) && let Some(run) = boss_records::score(&game, tier) {
                    let key = boss_records::key(&b.family, b.elite, &local_profile::map_id(&root, &map_key));
                    let players = coop_config.as_ref().map_or(1, |c| c.room.players.len());
                    let old = local_profile::get(&root).boss_records.get(&key).and_then(|r| r[players.clamp(1, 4) - 1]);
                    if b.ranked && tier == 5 { boss_tracker.shown = Some(boss_records::Shown { scoring: b.scoring, run, old }); }
                    let _ = local_profile::update(&root, |p| { boss_records::set(&mut p.boss_records, &key, players, run, b.ranked); });
                }
                h.menus.boss_shown = boss_tracker.shown;
            }
            // The end screens (VictoryScreen / DefeatScreen) open once the game ends; after
            // Review Map a click brings them back.
            // RRBTD6_FORCE_WIN=<s>: a win that many seconds after launch (to check the end screens by hand).
            if let Some(t) = std::env::var("RRBTD6_FORCE_WIN").ok().and_then(|v| v.parse::<f64>().ok()) {
                if get_time() > t && !game.game_over && !force_won { game.won = true; force_won = true; }
            }
            // SECTION: end of the match: victory, defeat, co-op, challenge
            // (A mod's `end_match`: this player's own win or loss, `Game::mod_won`.)
            let mod_won = game.mod_won(game.mod_view_slot());
            let ended = game.won || game.game_over || mod_won.is_some();
            let won_here = mod_won.unwrap_or(game.won);
            // Continued (a co-op partner's Continue too): the next end shows its screen again.
            if !ended && end_shown {
                // (InGame.StartFreePlay @0x180de0df0 is every player's: its popup also when co-op's Freeplay starts
                // while this one is looking at the map.)
                if coop_runtime.is_some() && game.freeplay && review.active { h.mode_popup.freeplay(); }
                end_shown = false; review = review::Review::default();
            }
            // A co-op match over: nothing left to rejoin.
            if ended && !end_shown && coop_runtime.is_some() && !coop_lost {
                frontend::FrontEnd::coop_forget_rejoin(&root);
                coop_ticket_gone = true;
            }
            // It goes on after all (Freeplay, or a Continue or Restart after a defeat): a closed game can rejoin again.
            if !ended && std::mem::take(&mut coop_ticket_gone) && coop_runtime.is_some() {
                front.coop_keep_rejoin();
            }
            // (With the pause screen up it opens once that closes: MenuManager.QueueMenu @0x181815b10.)
            if ended && !live_menu && (!end_shown || review.return_pending) {
                // (A mod-ended match records no result and pays no Monkey Money: mod-versus.md sec. 8.)
                if !end_shown && !game.sandbox && mod_won.is_none() && (std::env::var_os("RRBTD6_AUTOTEST").is_none() || std::env::var_os("RRBTD6_LEVELUP").is_some()) && frontend::account_preview::is_local() {
                    let profile_root=root.clone();let won=game.won;let completed_round=game.round;
                    let mode=game.mode_name.clone();let coop=coop_runtime.is_some();let clean=!game.loaded_save;
                    let canonical_map=local_profile::map_id(&root,&map_key);
                    // Daily challenges are removed (DEVIATIONS.md "Removed from BTD6"); a community challenge
                    // played solo earns no map medal or Monkey Money for the map.
                    let eligible=solo_challenge.is_none();
                    // Monkey Money for the win (the game's amount), shown on the victory screen.
                    let tier=game.map_difficulty.unwrap_or(0);
                    let reward=if won{local_profile::money_reward(&local_profile::get(&root),&canonical_map,&mode,coop,tier)}else{0};
                    h.menus.trophy_reward=reward;
                    // The Overall Stats and the Named Monkeys' (placed, popped, cash, upgrades, a win, the
                    // round reached): what is new since they were last added (lifetime.rs).
                    let me=front.coop_slot();
                    let report=stats_run.report(&game,&h.named,me,coop_runtime.as_ref().map(|r|r.replica.gifted[me as usize%4]),coop_runtime.as_ref().is_some_and(|r|r.catching_up),Some((won,completed_round)));
                    save_threads::spawn(move||{if local_profile::update(&profile_root,|p|{
                        report.apply(p);
                        if eligible && won {local_profile::add_money(p,reward);}
                        if eligible {local_profile::record_result(p,&canonical_map,&mode,coop,won,clean);}
                    }).is_ok(){frontend::account_preview::refresh_local(&profile_root);}});

                }
                if mod_won.is_some() { h.menus.trophy_reward = 0; }
                h.menus.open_end(won_here, end_shown, game.freeplay);
                // A co-op win: CoopVictoryUI (coop_end.rs).
                let coop_win = won_here && coop_runtime.is_some() && h.menus.available(menus::Menu::CoopVictory);
                if coop_win { h.menus.coop_end.open(end_shown, game.boss_event().is_some()); }
                // A co-op loss: CoopDefeatUI (coop_defeat.rs); a boss game's: BossDefeatUI, the
                // single-player screen (InGame.GetDefeatSceneName @0x180dd26b0 checks gameType 4 / 11
                // before coopGame), its buttons acting for the room.
                let coop_loss = !won_here && coop_runtime.is_some() && h.menus.available(menus::Menu::CoopDefeat)
                    && !(game.boss_event().is_some() && h.menus.boss_defeat_available());
                if coop_loss { h.menus.coop_defeat.open(end_shown, game.freeplay); }
                end_shown = true;
                review.opened();
                open_menu = Some(if coop_win { menus::Menu::CoopVictory } else if coop_loss { menus::Menu::CoopDefeat } else if won_here { menus::Menu::Victory } else { menus::Menu::Defeat });
            }
            // InGame.DrainXpAndCheckLevelUp: a rank owed after a round's XP opens the Level Up
            // screen (one per round end; the game pauses behind it). Not in co-op or once the game
            // has ended: the home screen shows it then (MainMenu.CheckRankUp).
            if open_menu.is_none() && menu.is_none() && coop_runtime.is_none() && !game.game_over && game.match_result.is_none() && h.menus.level_up.check(false) {
                open_menu = Some(menus::Menu::LevelUp);
            }
            // Snapshot the finished game frame (before the cursor) as the menu backdrop.
            if let Some(m) = open_menu.take().filter(|&m| h.menus.available(m)) {
                // (Opening a menu cancels a placement, not the tower's panel: InputManager.CancelAllPlacementActions 58.2
                // @0x180db4500 leaves the selection, and MenuManager.OpenPauseMenu @0x181814c60 asks for nothing more. The
                // panel is there again once the menu closes. The end screens close it: the match is over.)
                if matches!(m, menus::Menu::Victory | menus::Menu::Defeat | menus::Menu::CoopVictory | menus::Menu::CoopDefeat) { selected = None; }
                placing = None;
                let back = match m {
                    // The end screens: the blurred map, the HUD drawn over it each frame.
                    menus::Menu::Victory | menus::Menu::Defeat | menus::Menu::CoopVictory | menus::Menu::CoopDefeat => end_map.take().unwrap_or_else(menus::Backdrop::capture_map_blur),
                    // The pause screen: the game as it is under its ClickBG's dim (the real
                    // PauseScreen frames: no blur, the HUD showing).
                    menus::Menu::Paragon | menus::Menu::Pause => menus::Backdrop::capture_sharp(),
                    _ => menus::Backdrop::capture(),
                };
                menu = Some((m, back));
            }
        }
        // SECTION: open menu over the picture; co-op match that stopped
        if live_menu { menu_frame!(); }
        open_menu = None;
        if pending_map.is_some() {
            front.begin_loading();
        }
        if front.loading_closing() {
            if let Some(h) = hud.as_mut() { front.draw_loading(h); }
        }
        if memory_guard.tick(get_time(), get_frame_time() as f64, game.sandbox && !in_front) {
            game.clear_bloons();
        }
        if let Some(message) = memory_guard.message(get_time()) {
            draw_rectangle(0.0, 0.0, screen_width(), 34.0, Color::from_rgba(150, 20, 20, 225));
            draw_text(message, 12.0, 24.0, 22.0, WHITE);
        }
        // A match that stopped by itself (InGame.TriggerCoopDisconnectDefeat): CoopDisconnectedPopup,
        // Rejoin back into it from its ticket (the match loads again from the main menu once the
        // host has let this player back) or Cancel / Quit Game? to the main menu for good.
        // (A match that couldn't start never had a runtime: its popup stays, with the reason.)
        if coop_lost && coop_runtime.is_none() && !coop_unstartable { coop_lost = false; if let Some(h) = hud.as_mut() { h.coop_lost.close(); } }
        if let Some(h) = hud.as_mut() {
            if coop_runtime.is_none() || coop_lost { h.coop_notice.close(); }
            h.draw_coop_popup(false);
        }
        coop_popups!();
        if autotest.is_some()&&std::env::var_os("RRBTD6_RESIZE_CHECK").is_some(){
            match frames{30=>request_new_screen_size(800.0,900.0),60=>request_new_screen_size(1920.0,720.0),90=>request_new_screen_size(1600.0,900.0),_=>{}}
            if matches!(frames,25|55|85|115){if let Some(path)=&autotest{get_screen_data().export_png(&format!("{path}.resize-{frames}.png"));}}
        }
        // Advanced > Show Performance Stats: under the cursor and the autotest screenshot; its own
        // draw counts in the main thread's time; hidden under a full-screen menu.
        let perf_on = (adv.perf_overlay && autotest.is_none()) || perf_env;
        if let Some(h) = hud.as_ref().filter(|_| perf_on && menu.is_none()) {
            perf.ping = coop_runtime.as_ref().and_then(|_| front.coop_ping());
            perf.draw(h.perf_anchor(), Hud::canvas_scale());
        }
        if let Some(h) = hud.as_mut() { h.draw_shader_guard(&root); }
        // RRBTD6_PLACE_PLAY: this frame's line, then the next one's input.
        if let Some(p) = pointer_play.as_mut() {
            let (cursor, in_world) = p.seen();
            let valid = placing.filter(|_| hand.entered).map(|def| spot_free(&game, coop_runtime.as_ref(), def, placing_insta, hand.at));
            if p.log(pointer_play::State { cursor, in_world, entity: hand.at, last: hand.last_valid, placing: hand.entered,
                tower: placing.map(|d| game.tower_defs[d].0.clone()), ignore_up: hand.ignore_up, mode: hand.mode, selected: selected.is_some(),
                valid, towers: game.towers.iter().filter(|t| t.sub.is_none()).count(), cash: game.cash }) { break; }
            if let Some(h) = hud.as_mut() {
                let index = |id: &str| game.shop.iter().position(|s| s.id == id);
                if let Some(i) = p.wants_tile().and_then(index) { h.show_tile(Some(i)); }
                p.push_next(game.sim_elapsed,
                    |g| if view3d { render3d::to_screen(&cam, [g[0], 0.0, g[1]], vw, vh) } else { view.to_screen(g) },
                    |id| index(id).and_then(|i| h.tile_middle(i)), h.cancel_button());
            }
        }
        // SECTION: cursor; autotest: tries placements and screens
        // (A mod's pointer lock hides the hand: the pointer is the map's centre.)
        if !mod_view.locked { draw_cursor(&mut cursors); }

        if let Some(path) = &autotest {
            if presentation_check{presentation_check::arm();}
            if std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()&&std::env::var_os("RRBTD6_COOP_TEST_DONE").is_some_and(|p|std::path::Path::new(&p).exists()){
                get_screen_data().export_png(path);break;
            }
            frames += 1;
            if let Some((tower,select_at,path,buy_at))=upgrade_case{
                if frames==select_at{assert!(tower<game.towers.len());selected=Some(tower);eprintln!("upgrade-case: selected {tower} frame {frames}");}
                if frames==buy_at{assert!(game.upgrade(tower,path),"upgrade fixture must succeed");eprintln!("upgrade-case: upgraded {tower} path {path} frame {frames}");}
            }
            // RRBTD6_MUSIC_SWITCH=<frame>:<track>: a map's PlayMusicUnityAction switching the music then
            // (Skull Peak's eruption needs its click sequence, which isn't modelled).
            if let Some((frame,track))=std::env::var("RRBTD6_MUSIC_SWITCH").ok().and_then(|v|{let (f,t)=v.split_once(':')?;Some((f.parse::<u32>().ok()?,t.to_owned()))}){
                if frame==frames{game.logic.music=Some(track);}
            }
            if late_preview&&late_tower.is_some_and(|(_,frame)|frames+4==frame){get_screen_data().export_png(&format!("{path}.preview.png"));}
            if let Some((def,_))=late_tower.filter(|(_,frame)|*frame==frames){
                placing=None;
                let centre=game.track.pos(450.0);let mut placed=false;
                'place: for radius in [24.0,40.0,60.0,90.0]{for k in 0..48{
                    let angle=k as f32/48.0*std::f32::consts::TAU;
                    if game.place(def,[centre[0]+radius*angle.cos(),centre[1]+radius*angle.sin()]){placed=true;break 'place;}
                }}
                assert!(placed,"late tower must be placed");
                eprintln!("autotest: late tower {} at frame {frames}",game.tower_defs[def].0);
            }
            // RRBTD6_TEMPLE: the first tower (a Super Monkey) goes 3xx, shows the temple popup,
            // becomes a Sun Temple, then the same for True Sun God.
            if std::env::var("RRBTD6_TEMPLE").is_ok() && !game.towers.is_empty() {
                match frames {
                    20 => {
                        for _ in 0..3 {
                            game.upgrade(0, 0);
                        }
                    }
                    30 | 150 => {
                        let two = game.temple_prompt(0, 0);
                        eprintln!("autotest: temple prompt {two:?}");
                        if let (Some(h), Some(two)) = (hud.as_mut(), two) {
                            h.open_temple(game.towers[0].id, 0, two, Some([12_000.0, 3_500.0, 0.0, 51_000.0]));
                        }
                    }
                    90 | 210 => {
                        if let Some(h) = hud.as_mut() {
                            h.temple.open = None;
                        }
                        eprintln!("autotest: temple upgrade {}", game.upgrade(0, 0));
                    }
                    _ => {}
                }
            }
            let last = std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420u32);
            if let Some(m) = autotest_menu.filter(|_| if pause_options_test.is_some(){frames==5}else{frames + std::env::var("RRBTD6_MENU_LEAD").ok().and_then(|v|v.parse::<u32>().ok()).unwrap_or(3) == last}) {
                // RRBTD6_END_T=<s>: the end screen that far into its opening clip;
                // RRBTD6_END_REOPEN: opened as after Review Map (Summary In).
                if matches!(m, menus::Menu::Victory | menus::Menu::Defeat) {
                    // RRBTD6_END_REGROW=<n>: that many regrow pops (a Fumigator callout).
                    if let Some(n) = std::env::var("RRBTD6_END_REGROW").ok().and_then(|v| v.parse().ok()) {
                        game.stats.regrow_pops = n;
                    }
                    // RRBTD6_END_LEAKS=Red:1,Ceramic:104: leaks just before the end (Bloons Leaked).
                    for l in std::env::var("RRBTD6_END_LEAKS").unwrap_or_default().split(',').filter(|l| !l.is_empty()) {
                        if let Some((id, d)) = l.split_once(':') {
                            game.leaks.push((id.to_string(), d.parse().unwrap_or(0.0), game.sim_elapsed));
                        }
                    }
                    if m == menus::Menu::Defeat {
                        game.game_over = true;
                        end_shown = true;
                    }
                    if let Some(h) = hud.as_mut() {
                        h.menus.open_end(m == menus::Menu::Victory, std::env::var_os("RRBTD6_END_REOPEN").is_some(), game.freeplay);
                        h.menus.end_rewind(std::env::var("RRBTD6_END_T").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0));
                    }
                }
                if m == menus::Menu::LevelUp {
                    if let Some(h) = hud.as_mut() { h.menus.level_up.preview(); }
                }
                if matches!(m, menus::Menu::CoopVictory | menus::Menu::CoopDefeat) {
                    let me = std::env::var("RRBTD6_COOP_ME").ok().and_then(|v| v.parse().ok()).unwrap_or(0u8);
                    let other = std::env::var("RRBTD6_COOP_NAME").unwrap_or_else(|_| "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWW".into());
                    let player = |slot: u8, name: String| coop_end::CoopEndPlayer { slot, name, level: 155, medal: 2, medals: 40, ..Default::default() };
                    coop_view_test = Some(coop_end::CoopEndView { me, players: vec![player(0, "Player".into()), player(1, other)], reward: 0 });
                    if m == menus::Menu::CoopDefeat {
                        game.game_over = true;
                        end_shown = true;
                        // (A boss game's co-op loss is BossDefeatUI, as the match's own end picks it.)
                        if let Some(h) = hud.as_mut() { h.menus.coop_defeat.open(std::env::var_os("RRBTD6_END_REOPEN").is_some(), game.freeplay); }
                    } else if let Some(h) = hud.as_mut() {
                        h.menus.coop_end.open(std::env::var_os("RRBTD6_END_REOPEN").is_some(), game.boss_event().is_some());
                        h.menus.coop_end.rewind(std::env::var("RRBTD6_END_T").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0));
                    }
                }
                if m == menus::Menu::HeroLevels {
                    if let (Some(h), Some(t)) = (hud.as_mut(), game.towers.iter().find(|t| game.hero_def(t.def).is_some())) {
                        h.menus.hero_in_game.open(t.id, t.morph.is_some());
                    }
                }
                if m == menus::Menu::Upgrades {
                    if let Some(h) = hud.as_mut() {
                        let id = &game.tower_defs[autotest_towers[0]].0;
                        let i = game.shop.iter().position(|s| !s.hero && &s.id == id)
                            .or_else(|| game.shop.iter().position(|s| !s.hero)).unwrap_or(1);
                        h.menus.open_upgrades(i);
                        if std::env::var("RRBTD6_PICK").is_ok() {
                            h.menus.pick_first();
                        }
                    }
                }
                open_menu = Some(m);
            }
            if bench_round.is_none()&&coop_runtime.is_none()&&!drive::on()&&!game.round_active&&std::env::var_os("RRBTD6_AUTOTEST_PAD").is_none()&&std::env::var_os("RRBTD6_PLAY_REC").is_none() {
                // SECTION: autotest: buys more towers, starts rounds, takes screenshots
                // Spend spare cash on more monkeys near the track, then start the next round.
                for (i, d) in [200.0f32, 350.0, 450.0, 600.0, 800.0, 950.0].into_iter().enumerate() {
                    let def = autotest_towers[i % autotest_towers.len()];
                    if game.cash < game.tower_defs[def].1.cost { break; }
                    let c = game.track.pos(d);
                    for k in 0..24 {
                        let a = k as f32 / 24.0 * std::f32::consts::TAU;
                        if game.place(def, [c[0] + 20.0 * a.cos(), c[1] + 20.0 * a.sin()]) { break; }
                    }
                }
                // Upgrade: camo/range path first, then pierce, then speed (crosspath rules apply).
                let order: Vec<usize> = std::env::var("RRBTD6_PATHS")
                    .map(|s| s.bytes().filter_map(|b| b.checked_sub(b'0').map(usize::from)).filter(|&p| p < 3).collect())
                    .unwrap_or_else(|_| vec![2, 0, 1]);
                for t in 0..game.towers.len() {
                    for &path in &order {
                        // (A Sun Temple sacrifices the towers after it: they're gone from the list.)
                        while t < game.towers.len() && game.upgrade(t, path) {}
                    }
                }
                if std::env::var_os("RRBTD6_NOSTART").is_none() { game.start_round(); }
            }
            // SPIKE debug: RRBTD6_PRESENT_SHOTS=a,b,...: also save those frames (<path>.<frame>.png).
            // (Counted like RRBTD6_PRESENT_KEYS when that is set; from the start without a present.)
            let rel = frames - present_from.unwrap_or(0);
            if present_from.is_none_or(|f| f <= frames) && std::env::var("RRBTD6_PRESENT_SHOTS").is_ok_and(|v| v.split(',').any(|f| f.parse::<u32>().ok() == Some(rel))) {
                get_screen_data().export_png(&format!("{path}.{rel}.png"));
                if std::env::var_os("RRBTD6_AUTOTEST_STOPS").is_some() && let Some(h) = &hud { eprintln!("selected at {rel}: {selected:?}"); h.tell_presses(); }
            }
            // RRBTD6_AUTOTEST_CLICKS=frame:Name,...: the next frame, a button whose path ends in Name
            // is clicked (uitree::set_synth_click); frames counted as RRBTD6_PRESENT_SHOTS.
            drive::state(&mut game, drive::Outside { menu: None, speed: &mut speed, auto_start, selected, placing, picking: picking.is_some() || ability_pick.is_some() || pet_pick.is_some() },
                |g| if view3d { render3d::to_screen(&cam, [g[0], 0.0, g[1]], vw, vh) } else { view.to_screen(g) });
            autotest_click(rel, "game");
            // RRBTD6_BURST=n: also save the n frames before the final one (<path>.<frame>.png).
            let last = std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420u32);
            let burst: u32 = std::env::var("RRBTD6_BURST").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            if frames < last && frames + burst >= last {
                get_screen_data().export_png(&format!("{path}.{frames}.png"));
                eprintln!("burst {frames}: projectiles {:?}", game.projectiles.iter().map(|p| (p.owner, p.pos.map(|v| v.round()))).collect::<Vec<_>>());
            }
            // RRBTD6_SPAWNFX=a,b,...: those effects as displays at the map's middle at frame 10,
            // kept (tagged); RRBTD6_FXSTATE=f:v sets their animation state v at frame f.
            if frames == 10 {
                if let Ok(list) = std::env::var("RRBTD6_SPAWNFX") {
                    let (lo, hi) = game.bounds;
                    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
                    for (i, n) in list.split(',').enumerate() {
                        let ok = particles.spawn_display(n.trim(), [c[0] + i as f32 * 40.0, 20.0, c[1] - 20.0 / 60f32.to_radians().tan()], 1.0, 0.0, false, Some((1 << 57) | 1));
                        eprintln!("autotest: spawnfx {n} {ok}");
                    }
                }
            }
            if let Some((f, v)) = std::env::var("RRBTD6_FXSTATE").ok().and_then(|s| s.split_once(':').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<i32>().ok()?)))) {
                if frames == f {
                    particles.set_anim_state((1 << 57) | 1, v);
                }
            }
            // RRBTD6_FLIP=n: every tower switches hands at frame n (the hand button).
            if std::env::var("RRBTD6_FLIP").ok().and_then(|v| v.parse::<u32>().ok()) == Some(frames) {
                for tw in &mut game.towers {
                    tw.flip = !tw.flip;
                }
            }
            // RRBTD6_CORVUS_CAST=<id>[@<frame>],...: each spell cast by the first Corvus once its
            // frame has come and Game::corvus_cast takes it (the spellbook's Active / Cooldown /
            // Recovery looks).
            if let Ok(v) = std::env::var("RRBTD6_CORVUS_CAST") {
                if let Some(t) = game.towers.iter().position(|tw| tw.sub.is_none() && game.tower_defs[tw.def].0 == "Corvus") {
                    for (k, item) in v.split(',').enumerate() {
                        // (@s<step>: by the simulation's clock, as a recording's.)
                        let (id, at) = item.split_once('@').map_or((item, 0), |(a, b)| (a, b.strip_prefix('s').map_or_else(|| b.parse().unwrap_or(0), |s| if game.sim_elapsed as u32 >= s.parse().unwrap_or(0) { 0 } else { u32::MAX })));
                        let Ok(id) = id.parse::<u8>() else { continue };
                        if frames >= at && corvus_cast_done & (1 << k) == 0 && game.corvus_cast(t, id) {
                            corvus_cast_done |= 1 << k;
                            eprintln!("autotest: corvus cast {id} frame {frames} mana {}", game.corvus_mana(game.towers[t].id));
                        }
                    }
                }
            }
            // SECTION: autotest: random actions (RRBTD6_CHAOS), statistics at the end
            // RRBTD6_CHAOS=<seed>[:<frames>]: every few frames (default 7) one random action, from
            // a fixed seed so a crash replays: place a shop tower near the track, upgrade, sell,
            // change targeting or use an ability (tools/sweep.py's chaos group).
            if let Some((seed, every)) = std::env::var("RRBTD6_CHAOS").ok().map(|v| {
                let (a, b) = v.split_once(':').unwrap_or((&v, "7"));
                (a.parse::<u64>().unwrap_or(1), b.parse::<u32>().unwrap_or(7).max(1))
            }) && frames > 0 && frames % every == 0 {
                // xorshift64* over (seed, frame): the same frame does the same thing on a replay.
                let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(frames).wrapping_mul(0xD1B5_4A32_D192_ED03) | 1;
                let mut rnd = |n: usize| -> usize {
                    x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
                    (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n.max(1)
                };
                let n = game.towers.len();
                let what = rnd(if n == 0 { 1 } else { 5 });
                let done = match what {
                    0 => {
                        let ids: Vec<usize> = game.shop.iter().filter_map(|s| game.tower_defs.iter().position(|(x, _)| *x == s.id)).collect();
                        let def = ids.get(rnd(ids.len())).copied().unwrap_or(0);
                        let c = game.track.pos(rnd(1000) as f32 / 1000.0 * game.track.length());
                        let (r, a) = (24.0 + rnd(60) as f32, rnd(360) as f32 * std::f32::consts::PI / 180.0);
                        let at = [c[0] + r * a.cos(), c[1] + r * a.sin()];
                        let ok = game.place(def, at);
                        format!("place {} at {at:?}: {ok}", game.tower_defs[def].0)
                    }
                    1 => { let (t, p) = (rnd(n), rnd(3)); format!("upgrade {t} path {p}: {}", game.upgrade(t, p)) }
                    2 => { let t = rnd(n); game.sell(t); format!("sell {t}") }
                    3 => { let t = rnd(n); let m = game.cycle_target(t, rnd(2) == 1); game.set_target(t, m); format!("target {t} {m:?}") }
                    _ => {
                        let groups = game.ability_menu();
                        match groups.get(rnd(groups.len())) {
                            Some(g) => format!("ability {}: {}", g.name, game.activate_ability(&g.name)),
                            None => "ability none".into(),
                        }
                    }
                };
                eprintln!("autotest: chaos frame {frames} {done}");
            }
            // RRBTD6_ABILITY=n: uses every ready ability at frame n.
            if std::env::var("RRBTD6_ABILITY").ok().and_then(|v| v.parse::<u32>().ok()) == Some(frames) {
                for g in game.ability_groups() {
                    // Off cooldown first: an autotest has no rounds to wait through.
                    for tw in &mut game.towers {
                        tw.ability_cd.values_mut().for_each(|c| *c = 0.0);
                    }
                    // (A line ability, Carpet Bomb: along the track between two of its points.)
                    if game.ability_line_min(&g.name).is_some() {
                        let (a, b) = (game.track.pos(200.0), game.track.pos(420.0));
                        eprintln!("autotest: line ability {} used {}", g.name, game.player_ability_line(&g.name, a, b));
                        continue;
                    }
                    eprintln!("autotest: ability {} used {}", g.name, game.activate_ability(&g.name));                }
            }
            // RRBTD6_FLOOD=Bloon:n spawns n bloons of that type every frame (stress test).
            if let Some((name, n)) = std::env::var("RRBTD6_FLOOD").ok().and_then(|v| {
                let (a, b) = v.split_once(':')?;
                Some((a.to_string(), b.parse::<usize>().ok()?))
            }) {
                game.debug_spawn(&name, n, 0.0);
            }
            if frames % 100 == 0 {
                eprintln!("autotest: frame {frames} fps {} frame {:.1} ms hud {:.1} ms bloons-draw {:.1} ms cpu {:.1} ms flip {:.1} ms batches {} | sim step avg {:.3} ms max {:.3} ms ({} steps) bloons {} projectiles {} towers {}",
                    get_fps(), get_frame_time() * 1000.0, hud_time * 10.0, bloon_time * 10.0, cpu_time * 10.0, flip_time * 10.0, sprite_batch.flushes / 100,
                    sim_stats.0 * 1000.0 / sim_stats.1.max(1) as f64, sim_stats.2 * 1000.0, sim_stats.1,
                    game.bloons.len(), game.projectiles.len(), game.towers.len());
                let (draws, verts, flushes) = macroquad::take_draw_stats();
                let (gn, gv) = render3d::GEOM_STATS.with(|c| c.replace((0, 0)));
                eprintln!("autotest: frame {frames} draws/frame {} verts/frame {} flushes/frame {} geometry-calls/frame {} geometry-verts/frame {}", draws / 100, verts / 100, flushes / 100, gn / 100, gv / 100);
                let mut tags = macroquad::take_draw_tags();
                tags.sort_by(|a, b| b.1.cmp(&a.1));
                eprintln!("autotest: frame {frames} draw calls by part: {}", tags.iter().map(|(t, n)| format!("{t} {}", n / 100)).collect::<Vec<_>>().join(", "));
                let (tex_mb, buf_mb, tex_n) = macroquad::miniquad::gpu_mem::totals();
                eprintln!("autotest: frame {frames} memory private {} MB, gpu textures {tex_mb} MB ({tex_n}), gpu buffers {buf_mb} MB", private_mb());
                // RRBTD6_GPU_MEM: the textures by size, every 1000 frames.
                if frames % 1000 == 0 && std::env::var_os("RRBTD6_GPU_MEM").is_some() {
                    for ((w, h), n, b) in macroquad::miniquad::gpu_mem::by_size().iter().take(15) {
                        eprintln!("gpu-mem: {w}x{h} x{n}: {} MB", b >> 20);
                    }
                }
                sim_stats = (0.0, 0, 0.0);
                hud_time = 0.0;
                bloon_time = 0.0;
                cpu_time = 0.0;
                sprite_batch.flushes = 0;
                flip_time = 0.0;
            }
            if frames % 600 == 0 {
                eprintln!("autotest: frame {frames} round {} lives {} cash {:.0} towers {:?}", game.round + 1, game.lives, game.cash,
                    game.towers.iter().map(|t| t.tier_key()).collect::<Vec<_>>());
            }
            if let Some((name,n))=bench_spawn.as_ref().filter(|_|bench_round.is_some()&&frames==bench_warmup){
                let ok=game.debug_spawn(name,*n,0.0);
                eprintln!("round-bench: spawned {n} {name} ({ok})");
            }
            let round_complete=bench_round.is_some()&&frames>bench_warmup&&!game.round_active&&game.bloons.is_empty();
            // RRBTD6_SIMFRAMES: the screenshot at that simulation frame instead (rendered frames
            // can carry several sim steps; SimRecorder's shots count sim frames).
            let sim_shot = std::env::var("RRBTD6_SIMFRAMES").ok().and_then(|v| v.parse::<u64>().ok());
            let shot_now = match sim_shot {
                Some(n) => game.sim_elapsed >= n,
                None => pointer_play.is_none() && frames == std::env::var("RRBTD6_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(420),
            };
            // RRBTD6_SIMSHOTS=<n,n,..> (with RRBTD6_SIMFRAMES at or after the last): a picture at each of these sim frames on
            // the way, as <picture>_<n>.png, so one replay gives every step of a comparison.
            if sim_shot.is_some() && sim_shots_done != game.sim_elapsed && std::env::var("RRBTD6_SIMSHOTS").is_ok_and(|v| v.split(',').any(|x| x.trim().parse() == Ok(game.sim_elapsed))) {
                sim_shots_done = game.sim_elapsed;
                get_screen_data().export_png(&format!("{}_{}.png", path.trim_end_matches(".png"), game.sim_elapsed));
            }
            if shot_now || round_complete {
                if round_complete{eprintln!("round-bench: completed round {} at frame {frames}, popped {}",bench_round.unwrap(),game.popped);}
                get_screen_data().export_png(path);
                for tw in &game.towers {
                    eprintln!("autotest: end tower {} {:?} at {:?} sub {:?} fan {} look {:?}", game.tower_defs[tw.def].0, tw.tiers, tw.pos,
                        tw.sub.as_ref().map(|s| s.spec.id.clone()), tw.fan.is_some(), tw.look.as_ref().map(|l| l.0.clone()));
                    let dir = tier_index[tw.def].get(&model_keys(&game, tw, &tier_index[tw.def]).0).cloned();
                    let loaded = dir.as_ref().and_then(|d| tier_anims.get(&(tw.def, d.clone()))).map(|m| m.as_ref().map(|m| m.vertex_count()));
                    eprintln!("autotest:   model {dir:?} loaded {loaded:?}");
                }
                eprintln!("autotest: round {} active {} bloons {} popped {} lives {} cash {}",
                    game.round + 1, game.round_active, game.bloons.len(), game.popped, game.lives, game.cash);
                for (path, label) in &game.logic.anims {
                    eprintln!("autotest: map anim {path} <- {label}: state {:?}", map_motion.as_ref().and_then(|m| m.state_of(path)));
                }
                eprintln!("autotest: audio (loaded, missing, music) {:?}", audio.stats());
                for t in game.towers.iter().filter(|t| t.air.is_some()) {
                    eprintln!("autotest: air unit at {:?} mode {:?} pointer {:?}", t.air.as_ref().map(|a| a.pos), t.target, game.pointer);
                }
                for b in game.bloons.iter().filter(|b| game.defs[b.kind].model.is_some()) {
                    eprintln!("autotest: 3D bloon at {:?} dist {}", game.bloon_pos(b), b.dist);
                }
                eprintln!("autotest: bloon models {:?}", bloon_models.iter().map(|(k, v)| (k, v.is_some())).collect::<Vec<_>>());
                break;
            }
        }
        // SECTION: end of the picture: unused animation frames, frame times, next frame
        {
            // Once a second: animation frames nobody shows any more.
            thread_local!(static SWEPT:std::cell::Cell<f64>=const{std::cell::Cell::new(0.0)});
            if get_time()-SWEPT.with(|s|s.get())>=1.0{SWEPT.with(|s|s.set(get_time()));anim::sweep_frames();}
        }
        if mem_report::on(){mem_report::tick(game.towers.len(),tier_anims.len(),audio.sample_bytes(),||particles.live_report());}
        if let Some(run)=bench_run.as_mut(){if run.frame(&mut game){frame_parts::finish();break;}}
        if perf_on {
            let target = if adv.fps_cap == 0 { 60.0 } else { adv.fps_cap as f32 };
            perf.frame((get_time() - cpu_t0) * 1000.0, (sim_stats.0 - perf_sim0).max(0.0) * 1000.0,
                (game.bloons.len(), game.projectiles.len(), game.towers.len()), target);
        } else {
            perf.reset();
        }
        frame_parts::tag("end");
        let frame_cpu=get_time()-cpu_t0;
        cpu_time += frame_cpu;
        pace(frame_t0, &adv, &mut frame_pacer, legacy_pacing, in_background(autotest.is_some(), coop_runtime.is_some()));
        // Mod shaders (shader_guard, spec 2.4): who drew this frame, for the watchdog and the
        // stall detector (measured once the swap returns).
        let shader_drew = mod_shaders::take_drew();
        if mod_shaders::take_loaded() { shader_stalls.match_loaded(); }
        if !shader_drew.is_empty() || shader_stalls_seen {
            shader_stalls_seen = true;
            let (mut names, mut ids): (Vec<String>, Vec<String>) = shader_drew.iter().map(|d| (d.0.clone(), d.1.clone())).unzip();
            names.dedup();
            ids.dedup();
            shader_guard::heartbeat(&root, !shader_drew.is_empty(), &names, &ids);
        }
        let nf0 = get_time();
        next_frame().await;
        if shader_stalls_seen {
            let (mut total, mut wait) = (frame_t0.elapsed().as_secs_f64(), get_time() - nf0);
            // RRBTD6_SHADER_STALL_TEST=<ms>: frames where a mod shader drew report that long a
            // GPU wait (the dialog without a real stall).
            if let Some(ms) = std::env::var("RRBTD6_SHADER_STALL_TEST").ok().and_then(|v| v.parse::<f64>().ok()).filter(|_| !shader_drew.is_empty()) {
                (total, wait) = (ms / 1000.0, ms / 1000.0);
            }
            // RRBTD6_SHADER_HANG_TEST=<s>: once a mod shader has drawn for 120 frames, the main
            // thread stops for that long and the process ends (a GPU that never returns, for the
            // watchdog and the next launch's Safe Mode).
            if let Some(secs) = std::env::var("RRBTD6_SHADER_HANG_TEST").ok().and_then(|v| v.parse::<f64>().ok()).filter(|_| !shader_drew.is_empty() && frames > 120) {
                eprintln!("shader hang test: main thread stops for {secs} s");
                std::thread::sleep(std::time::Duration::from_secs_f64(secs));
                std::process::exit(3);
            }
            let background = autotest.is_none() && (miniquad::window::is_minimized() || miniquad::window::is_unfocused());
            if let Some((n, secs)) = shader_stalls.frame(shader_guard::Frame { total, wait, drew: !shader_drew.is_empty(), background }) {
                let all: Vec<String> = game.mod_shaders.iter().map(|d| d.owner.clone()).collect();
                shader_guard::stalled(&root, shader_drew.clone(), all, n, secs);
            }
        }
        if let Some(c)=frame_capture.as_mut(){c.record(frames,frame_t0.elapsed().as_secs_f64(),frame_cpu,game.bloons.len(),game.projectiles.len(),game.towers.len(),game.round+1,game.round_active,game.towers.iter().filter(|t|t.paragon.is_some()).count());}
    if bench_run.is_some() { frame_parts::frame(frame_cpu, get_time() - nf0, frame_t0.elapsed().as_secs_f64(), &game); }
    frame_t0 = std::time::Instant::now();
    flip_time += get_time() - nf0;
    }
}

#[cfg(test)]
mod hover_draw_tests {
    use super::*;

    /// A room with Monkey Knowledge never starts on the plain models: this player's game would differ
    /// from the others' (it did after three minutes without the built ones, until 2026-12-23).
    #[test]
    fn a_rooms_knowledge_is_there_or_the_match_doesnt_start() {
        let root = std::env::temp_dir().join(format!("rrbtd6_room_mk_{}", std::process::id())).join("local_extracted");
        std::fs::create_dir_all(root.join("game")).unwrap();
        let set: std::collections::BTreeSet<String> = ["Test Item A".to_owned(), "Test Item B".to_owned()].into();
        let wait = std::time::Duration::from_millis(10);
        assert!(matches!(room_knowledge(&root, &Default::default(), wait), Ok(None)), "a room without it plays the plain models");
        assert!(room_knowledge(&root, &set, wait).is_err(), "none built");
        std::fs::write(root.join("game/game_mk.json"), "{}").unwrap();
        std::fs::write(root.join("game/game_mk.key"), "Test Item A\n").unwrap();
        assert!(room_knowledge(&root, &set, wait).is_err(), "built for another set");
        std::fs::write(root.join("game/game_mk.key"), "Test Item A\nTest Item B\n").unwrap();
        assert_eq!(room_knowledge(&root, &set, wait).unwrap().unwrap().as_str(), "{}");
        std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
    }

    #[test]
    fn hover_pose_falls_back_to_tower_pad_before_first_round_tick() {
        assert_eq!(hover_pose_of([12.0, -34.0], Some(45.0), None), ([12.0, -34.0], 250.0, 45.0));
        assert_eq!(hover_pose_of([12.0, -34.0], None, None), ([12.0, -34.0], 250.0, 0.0));
        let hv = game::HoverState { pos: [3.0, 4.0], z: 0.0, heading: 90.0, ..Default::default() };
        assert_eq!(hover_pose_of([12.0, -34.0], Some(45.0), Some(&hv)), ([3.0, 4.0], 250.0, 90.0));
    }
}

/// TowerSnappingData.towerSnappingDistance (GameData, 58.2 game_data bundle).
const TOWER_SNAPPING_DISTANCE: f32 = 40.0;

/// Placement check shared by the range preview, snapping, and click handler.
fn placement_valid(game: &Game, coop: Option<&coop_game::Runtime>, def: usize, insta: Option<[u8; 3]>, at: [f32; 2]) -> bool {
    match (coop, insta) {
        (Some(r), _) => r.place_ok(game, def, at, insta),
        (None, Some(tiers)) => game.can_place_insta(def, tiers, at),
        (None, None) => game.can_place_now(def, at, 0.0, 0, false),
    }
}

/// The spot alone, as the ring shows it: cash is not looked at (CanPlaceTowerAt).
fn spot_free(game: &Game, coop: Option<&coop_game::Runtime>, def: usize, insta: Option<[u8; 3]>, at: [f32; 2]) -> bool {
    match (coop, insta) {
        (Some(r), _) => r.spot_ok(game, def, at, insta),
        (None, Some(tiers)) => game.can_place_insta(def, tiers, at),
        (None, None) => game.can_place_spot(def, at, false),
    }
}

/// RRBTD6_NO_TOWER_SNAPPING: Tower Placement Snapping as if off.
fn snapping_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_TOWER_SNAPPING").is_none())
}

