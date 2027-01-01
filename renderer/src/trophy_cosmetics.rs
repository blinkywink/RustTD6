//! Trophy Store items in game: what the enabled ones change (game/trophy_changes.json, from
//! tools/assets/export_trophy_changes.py). The game gathers them in CosmeticHelper; so far bloon
//! skins (BloonAssetChange).
use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

/// The enabled items' changes, in profile order (the game gathers the profile's enabled item ids;
/// later ones overwrite earlier ones where they change the same thing).
fn enabled_changes(root: &Path) -> (Vec<Value>, HashMap<String, String>) {
    changes_of(root, &crate::local_profile::enabled_trophy_items(root))
}

/// The changes of items `ids`, in that order (another co-op player's enabled items).
fn changes_of(root: &Path, ids: &[String]) -> (Vec<Value>, HashMap<String, String>) {
    let Some(data) = std::fs::read_to_string(root.join("game/trophy_changes.json")).ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { return (Vec::new(), HashMap::new()) };
    let names = data["names"].as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect())
        .unwrap_or_default();
    let changes = ids.iter().filter_map(|id| data["items"][id.as_str()].as_array().cloned()).flatten().collect();
    (changes, names)
}

/// The kinds of items the other players of a co-op match see.
const SHARED: [&str; 7] = ["Prop", "TowerPet", "TowerAssetChange", "PowerAssetChange", "BloonAssetChange", "BloonDecal", "BloonPopEffect"];

/// The local player's enabled items that change what the others see, for their co-op profile.
pub fn shared_item_ids(root: &Path) -> Vec<String> {
    static CACHE: std::sync::Mutex<Option<(std::sync::Arc<Vec<String>>, Vec<String>)>> = std::sync::Mutex::new(None);
    let enabled = crate::local_profile::enabled_trophy_items(root);
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, ids)) = cache.as_ref().filter(|(e, _)| **e == *enabled) {
        return ids.clone();
    }
    let Some(data) = std::fs::read_to_string(root.join("game/trophy_changes.json")).ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { return Vec::new() };
    let ids: Vec<String> = enabled.iter().filter(|id| data["items"][id.as_str()].as_array().is_some_and(|v| v.iter().any(|c| SHARED.iter().any(|t| c["type"] == *t))))
        .take(256).cloned().collect();
    *cache = Some((enabled, ids.clone()));
    ids
}

/// Another co-op player's tower props and pets, from the items they enabled
/// (CosmeticHelper.ApplyCoopPlayerCosmeticsToTowerModel @0x18105eff0: a tower the local player
/// doesn't own gets its owner's cosmetics). Cached per item list.
pub fn player_tower_cosmetics(root: &Path, ids: &[String]) -> (std::sync::Arc<HashMap<String, Vec<TowerProp>>>, std::sync::Arc<HashMap<String, crate::pets::PetDef>>) {
    type Entry = (std::sync::Arc<HashMap<String, Vec<TowerProp>>>, std::sync::Arc<HashMap<String, crate::pets::PetDef>>);
    static CACHE: std::sync::Mutex<Vec<(Vec<String>, Entry)>> = std::sync::Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, e)) = cache.iter().find(|(k, _)| k.as_slice() == ids) {
        return e.clone();
    }
    let (changes, names) = changes_of(root, ids);
    let props = std::sync::Arc::new(props_of(&changes, &names, |n| root.join("models/props").join(n).join("meta.json").is_file()));
    let pets = std::sync::Arc::new(crate::pets::pets_of(&changes, &names, |n| root.join("models/pets").join(n).join("meta.json").is_file()));
    if cache.len() >= 8 {
        cache.remove(0);
    }
    cache.push((ids.to_vec(), (props.clone(), pets.clone())));
    (props, pets)
}

/// What one player's Trophy Store items do to the bloons (CosmeticHelper.ApplyCosmeticsToBloonModels, VERIFIED-DECOMP 58.2 @0x18139c760).
#[derive(Default)]
pub struct PlayerLooks {
    /// Bloon id -> its plain models' replacements.
    skins: HashMap<String, HashMap<String, String>>,
    /// Overlay class -> (its layer, the decal's prefab).
    pub decals: HashMap<String, (i32, String)>,
    pub pops: PopFx,
    /// The pop effects' sounds: a bloon's own (None: that effect brings none), else the global one's.
    own_sounds: HashMap<String, Option<PopSounds>>,
    global_sound: Option<PopSounds>,
}

impl PlayerLooks {
    fn new(root: &Path, ids: &[String]) -> Self {
        let (changes, names) = changes_of(root, ids);
        let audio = |n: &str| root.join("audio").join(format!("{n}.ogg")).is_file();
        let pops: Vec<&Value> = changes.iter().filter(|c| c["type"] == "BloonPopEffect").map(|c| &c["change"]).collect();
        let own = pops.iter().filter(|c| c["applyGlobal"].as_i64() != Some(1)).flat_map(|c| pop_bloons(c));
        PlayerLooks {
            skins: bloon_skins(&changes, &names, |n| root.join("models/bloons").join(n).join("meta.json").is_file()),
            decals: decals_of(&changes, &names),
            pops: pop_fx_of(&changes, &names, |n| crate::packed::exists(&root.join("effects").join(n).join("effect.json"))),
            own_sounds: own.map(|b| (b.to_owned(), pop_sounds(&pops, b, &names, audio))).collect(),
            global_sound: pop_sounds(&pops, "\0", &names, audio),
        }
    }

    fn is_empty(&self) -> bool {
        self.skins.is_empty() && self.decals.is_empty() && self.pops.is_empty()
    }
}

/// The match's players' bloon looks, in the order of their slots (CosmeticHelper.SetCosmeticsForCoopPlayer, VERIFIED-DECOMP 58.2
/// @0x1813a3970, for each player as the match is made; one with nothing equipped counts, one who leaves keeps theirs). Alone: one player.
/// Only looks: the simulation gives a bloon its number (`game::Bloon::look`) and never reads what it stands for.
#[derive(Default)]
pub struct BloonLooks {
    ids: Vec<Vec<String>>,
    players: Vec<PlayerLooks>,
}

impl BloonLooks {
    pub fn new(root: &Path, ids: Vec<Vec<String>>) -> Self {
        BloonLooks { players: ids.iter().map(|i| PlayerLooks::new(root, i)).collect(), ids }
    }

    /// `now`, or the looks of `ids` (each player's items) if they are others.
    pub fn of_players(now: &std::sync::Arc<Self>, root: &Path, players: &[&[String]]) -> std::sync::Arc<Self> {
        if now.ids.len() == players.len() && now.ids.iter().zip(players).all(|(a, b)| a == b) {
            return now.clone();
        }
        std::sync::Arc::new(Self::new(root, players.iter().map(|p| p.to_vec()).collect()))
    }

    /// Any player wears any.
    pub fn any(&self) -> bool {
        self.players.iter().any(|p| !p.is_empty())
    }

    /// The looks of a bloon numbered `look`: the players take turns (GetBloonModel, VERIFIED-DECOMP 58.2 @0x1813a1d50: number %
    /// players). None: the plain model, also for a bloon that takes no looks.
    pub fn of(&self, look: Option<i32>, base: &str) -> Option<&PlayerLooks> {
        let look = look.filter(|_| !self.players.is_empty() && takes_looks(base))?;
        self.players.get(look.rem_euclid(self.players.len() as i32) as usize)
    }

    /// The model shown for bloon `id`'s plain model `name`.
    pub fn model<'a>(&'a self, look: Option<i32>, id: &str, base: &str, name: &'a str) -> &'a str {
        self.of(look, base).and_then(|p| p.skins.get(id)?.get(name)).map_or(name, String::as_str)
    }

    /// The sound of a pop, `plain` with the look's clips and delays.
    pub fn pop_sound(&self, look: Option<i32>, base: &str, plain: &crate::data::PopSound) -> crate::data::PopSound {
        let mut out = plain.clone();
        if let Some((names, frames, frames_ff)) = self.of(look, base).and_then(|p| p.own_sounds.get(base).unwrap_or(&p.global_sound).as_ref()) {
            out.names = names.clone();
            out.frames = frames.unwrap_or(out.frames);
            out.frames_ff = frames_ff.unwrap_or(out.frames_ff);
        }
        out
    }

    /// Adds what `models` become in any player's looks (to load ahead).
    pub fn add_models(&self, models: &mut Vec<String>) {
        let more: Vec<String> = self.players.iter().flat_map(|p| p.skins.values()).flatten()
            .filter(|(from, _)| models.contains(from)).map(|(_, to)| to.clone()).collect();
        models.extend(more);
    }
}

/// The bloons whose models take looks, by base id (58.2 game model: BloonModel.disallowCosmetics is off for these; every boss, its
/// minions and the other special bloons refuse).
pub fn takes_looks(base: &str) -> bool {
    matches!(base, "Bad" | "Bfb" | "Black" | "Blue" | "Ceramic" | "Ddt" | "Green" | "Lead" | "Moab" | "Pink" | "Purple" | "Rainbow" | "Red"
        | "TestBloon" | "TestBloonMoab" | "UndeadBfb" | "UndeadMoab" | "UndeadZomg" | "White" | "Yellow" | "Zebra" | "Zomg")
}

/// The enabled items' pop effects shown instead of the Pop flipbook: one for every bloon, and the bloons with their own.
#[derive(Debug, Default, PartialEq)]
pub struct PopFx {
    global: Option<String>,
    own: HashMap<String, Option<String>>,
}

impl PopFx {
    pub fn is_empty(&self) -> bool {
        self.global.is_none() && self.own.is_empty()
    }

    /// The effect of a bloon by its base id. CosmeticHelper.ApplyCosmeticsToBloonModels (VERIFIED-DECOMP 58.2 @0x18139c760) looks
    /// its type up in the per-bloon effects, and takes the global one only when it has none there.
    pub fn of(&self, base: &str) -> Option<&str> {
        self.own.get(base).unwrap_or(&self.global).as_deref()
    }
}

/// CosmeticHelper.AddBloonPopFX (VERIFIED-DECOMP 58.2 @0x181397f80): an applyGlobal change is the global one, any other goes to each of
/// its bloonIds (comma separated), the last enabled one winning. The popFX prefab is exported to effects/<name>; an effect that isn't
/// exported yet is left out.
fn pop_fx_of(changes: &[Value], names: &HashMap<String, String>, exported: impl Fn(&str) -> bool) -> PopFx {
    let mut out = PopFx::default();
    for change in changes.iter().filter(|c| c["type"] == "BloonPopEffect").map(|c| &c["change"]) {
        let Some(name) = change["popFX"]["guidRef"].as_str().and_then(|g| names.get(g)).filter(|n| exported(n)) else { continue };
        if change["applyGlobal"].as_i64() == Some(1) {
            out.global = Some(name.clone());
        } else {
            for id in pop_bloons(change) {
                out.own.insert(id.to_owned(), Some(name.clone()));
            }
        }
    }
    out
}

/// The bloons a pop effect that isn't for all of them names.
fn pop_bloons(change: &Value) -> impl Iterator<Item = &str> {
    change["bloonIds"].as_str().unwrap_or_default().split(',').map(str::trim).filter(|s| !s.is_empty())
}

/// Decals: overlay class ("Red", "RedRegrow", "Moab"...) -> (BloonDecal.layer, decal prefab name).
/// CosmeticHelper.AddBloonDecal (VERIFIED-DECOMP @0x18105a9b0) sets bloonDecals[overlay layer] to
/// the decal's id for each of its bloonOverlayLayers, overwriting: per class the last enabled decal
/// wins. Its prefabs are exported to models/projectiles/<name> like the bloon overlays. Cached on the
/// enabled items.
fn decals_of(changes: &[Value], names: &HashMap<String, String>) -> HashMap<String, (i32, String)> {
    let mut out = HashMap::new();
    for c in changes.iter().filter(|c| c["type"] == "BloonDecal") {
        let layer = c["change"]["layer"].as_i64().unwrap_or(0) as i32;
        for l in c["change"]["bloonOverlayLayers"].as_array().into_iter().flatten() {
            if let (Some(class), Some(name)) = (l["bloonOverlayLayer"].as_str(), l["decal"]["guidRef"].as_str().and_then(|g| names.get(g))) {
                out.insert(class.to_owned(), (layer, name.clone()));
            }
        }
    }
    out
}

/// A tower prop (the Monkey Village flags): its display (models/props/<name>) and
/// Prop.displayOffsets, "top/middle/bottom" tier patterns ("x" any) -> Unity offset.
#[derive(Clone, Debug, PartialEq)]
pub struct TowerProp {
    pub display: String,
    pub offsets: Vec<(String, [f32; 3])>,
}

/// Enabled props by tower id, in profile order (the props group is exclusive, so one per tower
/// in practice). Cached on the enabled items.
pub fn tower_props(root: &Path) -> std::sync::Arc<HashMap<String, Vec<TowerProp>>> {
    type Props = std::sync::Arc<HashMap<String, Vec<TowerProp>>>;
    static CACHE: std::sync::Mutex<Option<(std::sync::Arc<Vec<String>>, Props)>> = std::sync::Mutex::new(None);
    let enabled = crate::local_profile::enabled_trophy_items(root);
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, props)) = cache.as_ref().filter(|(ids, _)| std::sync::Arc::ptr_eq(ids, &enabled) || **ids == *enabled) {
        return props.clone();
    }
    let (changes, names) = enabled_changes(root);
    let props = std::sync::Arc::new(props_of(&changes, &names, |n| root.join("models/props").join(n).join("meta.json").is_file()));
    *cache = Some((enabled, props.clone()));
    props
}

fn props_of(changes: &[Value], names: &HashMap<String, String>, exported: impl Fn(&str) -> bool) -> HashMap<String, Vec<TowerProp>> {
    let mut out: HashMap<String, Vec<TowerProp>> = HashMap::new();
    for c in changes.iter().filter(|c| c["type"] == "Prop") {
        let change = &c["change"];
        let (Some(tower), Some(display)) = (change["towerId"].as_str(), change["display"]["guidRef"].as_str().and_then(|g| names.get(g))) else { continue };
        if !exported(display) {
            continue;
        }
        let keys = change["displayOffsets"]["keys"].as_array().cloned().unwrap_or_default();
        let values = change["displayOffsets"]["values"].as_array().cloned().unwrap_or_default();
        let offsets = keys.iter().zip(&values).filter_map(|(k, v)| {
            Some((k.as_str()?.to_owned(), [v["x"].as_f64()? as f32, v["y"].as_f64()? as f32, v["z"].as_f64()? as f32]))
        }).collect();
        out.entry(tower.to_owned()).or_default().push(TowerProp { display: display.clone(), offsets });
    }
    out
}

/// PropAssetChange.FindOffset (VERIFIED-DECOMP @0x180c25550, IsTierMatch @0x180c25a20, ParseTier
/// @0x180c25fe0): each "a/b/c" pattern matches when every given tier is at most the tower's; its
/// distance adds 10 per "x" (or unparsable) and (tower tier - n) per number. The smallest distance
/// wins, a later entry on a tie. None matching: the default offset (INFERRED: zero).
pub fn prop_offset(offsets: &[(String, [f32; 3])], tiers: [u8; 3]) -> [f32; 3] {
    let mut best = (i32::MAX, [0.0; 3]);
    'entries: for (key, offset) in offsets {
        let parts: Vec<&str> = key.split('/').collect();
        let mut distance = 0;
        for i in 0..3 {
            match parts.get(i).filter(|p| **p != "x").and_then(|p| p.parse::<i32>().ok()) {
                None => distance += 10,
                Some(n) => {
                    let d = tiers[i] as i32 - n;
                    if d < 0 {
                        continue 'entries;
                    }
                    distance += d;
                }
            }
        }
        if distance <= best.0 {
            best = (distance, *offset);
        }
    }
    best.1
}

/// The enabled changes and the name table, parsed once per set of enabled items.
fn cached_changes(root: &Path) -> std::sync::Arc<(Vec<Value>, HashMap<String, String>)> {
    type Parsed = std::sync::Arc<(Vec<Value>, HashMap<String, String>)>;
    static CACHE: std::sync::Mutex<Option<(std::sync::Arc<Vec<String>>, Parsed)>> = std::sync::Mutex::new(None);
    let enabled = crate::local_profile::enabled_trophy_items(root);
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, parsed)) = cache.as_ref().filter(|(ids, _)| std::sync::Arc::ptr_eq(ids, &enabled) || **ids == *enabled) {
        return parsed.clone();
    }
    let parsed = std::sync::Arc::new(enabled_changes(root));
    *cache = Some((enabled, parsed.clone()));
    parsed
}

/// The enabled pets by tower id (pets::pets_of), models exported. Cached on the enabled items.
pub fn tower_pets(root: &Path) -> std::sync::Arc<HashMap<String, crate::pets::PetDef>> {
    type Pets = std::sync::Arc<HashMap<String, crate::pets::PetDef>>;
    static CACHE: std::sync::Mutex<Option<(std::sync::Arc<Vec<String>>, Pets)>> = std::sync::Mutex::new(None);
    let enabled = crate::local_profile::enabled_trophy_items(root);
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, pets)) = cache.as_ref().filter(|(ids, _)| std::sync::Arc::ptr_eq(ids, &enabled) || **ids == *enabled) {
        return pets.clone();
    }
    let parsed = cached_changes(root);
    let pets = std::sync::Arc::new(crate::pets::pets_of(&parsed.0, &parsed.1, |n| root.join("models/pets").join(n).join("meta.json").is_file()));
    *cache = Some((enabled, pets.clone()));
    pets
}

/// A Power's skin: names (its effects) and display GUIDs swapped, and the Road Spikes pile list
/// replaced (prefabArraySwaps' swapToos).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerSkin {
    pub swaps: HashMap<String, String>,
    pub piles: Option<Vec<String>>,
    /// Every prefab swap by name: the Power tower's model folders (models/<tower>/tiers/<name>).
    pub models: HashMap<String, String>,
    /// Its Powers menu icon (a spriteSwap of the generic Power icon), in sprites/TrophyPowers.
    pub icon: Option<String>,
}

/// The enabled Power skins by Power id. CosmeticHelper.AddPowerAssetChange (VERIFIED-DECOMP
/// @0x18105b030) sets powerAssetChanges[powerId] to the change's id, overwriting: the last enabled
/// one per Power. Only swaps whose replacement was exported (an effect, or a display the projectile
/// index has). Cached on the enabled items.
pub fn power_skins(root: &Path) -> std::sync::Arc<HashMap<String, PowerSkin>> {
    type Skins = std::sync::Arc<HashMap<String, PowerSkin>>;
    static CACHE: std::sync::Mutex<Option<(std::sync::Arc<Vec<String>>, Skins)>> = std::sync::Mutex::new(None);
    let enabled = crate::local_profile::enabled_trophy_items(root);
    let mut cache = CACHE.lock().unwrap();
    if let Some((_, skins)) = cache.as_ref().filter(|(ids, _)| std::sync::Arc::ptr_eq(ids, &enabled) || **ids == *enabled) {
        return skins.clone();
    }
    let parsed = cached_changes(root);
    let skins = std::sync::Arc::new(exported_power_skins(root, &parsed.0, &parsed.1));
    *cache = Some((enabled, skins.clone()));
    skins
}

fn exported_power_skins(root: &Path, changes: &[Value], names: &HashMap<String, String>) -> HashMap<String, PowerSkin> {
    if !changes.iter().any(|c| c["type"] == "PowerAssetChange") {
        return HashMap::new();
    }
    let index: HashMap<String, Value> = std::fs::read_to_string(root.join("models/projectiles/index.json")).ok()
        .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let effect = |n: &str| crate::packed::exists(&root.join("effects").join(n).join("effect.json"));
    let sprite = |n: &str| root.join("sprites/TrophyPowers").join(format!("{n}.png")).is_file();
    let audio = |n: &str| root.join("audio").join(format!("{n}.ogg")).is_file();
    power_skins_of(changes, names, |g| index.contains_key(g), effect, sprite, audio)
}

fn power_skins_of(changes: &[Value], names: &HashMap<String, String>, display: impl Fn(&str) -> bool, effect: impl Fn(&str) -> bool, sprite: impl Fn(&str) -> bool, audio: impl Fn(&str) -> bool) -> HashMap<String, PowerSkin> {
    let mut out = HashMap::new();
    for c in changes.iter().filter(|c| c["type"] == "PowerAssetChange") {
        let change = &c["change"];
        let Some(power) = change["powerId"].as_str() else { continue };
        let mut skin = PowerSkin::default();
        for s in change["prefabSwaps"].as_array().into_iter().flatten() {
            let (Some(from), Some(to)) = (s["original"]["guidRef"].as_str(), s["swapToo"]["guidRef"].as_str()) else { continue };
            if let (Some(f), Some(t)) = (names.get(from), names.get(to)) {
                skin.models.insert(f.clone(), t.clone());
            }
            if display(from) && display(to) {
                skin.swaps.insert(from.to_owned(), to.to_owned());
            } else if let (Some(f), Some(t)) = (names.get(from), names.get(to)) {
                if effect(f) && effect(t) {
                    skin.swaps.insert(f.clone(), t.clone());
                }
            }
        }
        // Sprite swaps: a portrait (the Power tower's, renamed in its data like the displays), or the
        // Power's own icon (its original, the generic Power icon, isn't a file of its own).
        for s in change["spriteSwaps"].as_array().into_iter().flatten() {
            let Some(to) = s["swapToo"]["guidRef"].as_str().and_then(|g| names.get(g)).filter(|t| sprite(t)) else { continue };
            match s["original"]["guidRef"].as_str().and_then(|g| names.get(g)) {
                Some(from) => {
                    skin.swaps.insert(from.clone(), to.clone());
                }
                None => skin.icon = Some(to.clone()),
            }
        }
        // Its own sounds (GetAllPowerModels' audioSwaps): the clips the Power's behaviours, or the tower it places, name.
        for s in change["audioSwaps"].as_array().into_iter().flatten() {
            let clip = |k: &str| s[k]["guidRef"].as_str().and_then(|g| names.get(g));
            if let (Some(from), Some(to)) = (clip("original"), clip("swapToo").filter(|t| audio(t))) {
                skin.swaps.insert(from.clone(), to.clone());
            }
        }
        for arr in change["prefabArraySwaps"].as_array().into_iter().flatten() {
            let piles: Vec<String> = arr["swapToos"].as_array().into_iter().flatten().filter_map(|g| g["guidRef"].as_str().map(str::to_owned)).collect();
            if !piles.is_empty() && piles.iter().all(|g| display(g)) {
                skin.piles = Some(piles);
            }
        }
        out.insert(power.to_owned(), skin);
    }
    out
}

/// The id of the change hero `name` keeps that swaps its clips (the last kept slot's, as
/// reveal_delay: INFERRED slot order).
fn animation_swap_change(changes: &[Value], name: &str) -> Option<String> {
    kept_slots(changes, name, 16).iter().flatten().filter(|c| c["animationSwaps"].as_array().is_some_and(|a| !a.is_empty()))
        .next_back().and_then(|c| c["id"].as_str().map(str::to_owned))
}

/// TowerSet names (TowerSetHelpers) as the game data's set flags.
fn set_flag(name: &str) -> u32 {
    match name.trim() {
        "Primary" => 1,
        "Military" => 2,
        "Magic" => 4,
        "Support" => 8,
        "Hero" => 16,
        _ => 0,
    }
}

fn reveal_delay(changes: &[Value], id: &str, set: u32) -> f32 {
    kept_slots(changes, id, set).iter().flatten().last().and_then(|c| c["delayedReveal"].as_f64()).unwrap_or(0.0) as f32
}

/// Every player's `TowerLooks` (Game::wear_looks), only of those with any. The slot is None outside co-op.
#[derive(Default)]
pub struct MatchLooks {
    ids: Vec<(Option<u8>, Vec<String>)>,
    pub players: Vec<(Option<u8>, std::sync::Arc<TowerLooks>)>,
}

impl MatchLooks {
    /// `now`, or the looks of `players` (their items) if they are others.
    pub fn of_players(now: &std::sync::Arc<Self>, root: &Path, players: &[(Option<u8>, &[String])]) -> std::sync::Arc<Self> {
        if now.ids.len() == players.len() && now.ids.iter().zip(players).all(|(a, b)| a.0 == b.0 && a.1 == b.1) {
            return now.clone();
        }
        std::sync::Arc::new(MatchLooks {
            ids: players.iter().map(|(s, i)| (*s, i.to_vec())).collect(),
            players: players.iter().filter_map(|(s, i)| Some((*s, std::sync::Arc::new(TowerLooks::new(root, i)?)))).collect(),
        })
    }
}

/// What one player's items change on their towers and Powers (TowerAssetChange, PowerAssetChange).
pub struct TowerLooks {
    root: std::path::PathBuf,
    changes: Vec<Value>,
    names: HashMap<String, String>,
    pub powers: HashMap<String, PowerSkin>,
    /// The swaps of each tower's shots, extra displays and placement effects, worked out on first use.
    tables: std::sync::Mutex<HashMap<(u8, String, u32), std::sync::Arc<HashMap<String, String>>>>,
}

impl TowerLooks {
    /// None: nothing of the kind among `ids`.
    pub fn new(root: &Path, ids: &[String]) -> Option<Self> {
        let (mut changes, names) = changes_of(root, ids);
        changes.retain(|c| c["type"] == "TowerAssetChange" || c["type"] == "PowerAssetChange");
        if changes.is_empty() {
            return None;
        }
        Some(TowerLooks { powers: exported_power_skins(root, &changes, &names), root: root.to_owned(), changes, names, tables: Default::default() })
    }

    fn effect(&self, n: &str) -> bool {
        crate::packed::exists(&self.root.join("effects").join(n).join("effect.json"))
    }
    fn extra(&self, n: &str) -> bool {
        self.root.join("models/extra").join(n).join("meta.json").is_file()
    }

    fn table(&self, kind: u8, id: &str, set: u32) -> std::sync::Arc<HashMap<String, String>> {
        self.tables.lock().unwrap().entry((kind, id.to_owned(), set)).or_insert_with(|| {
            let swaps = |slots: &[usize], exported: &dyn Fn(&str) -> bool| slot_swaps(&self.changes, &self.names, id, set, slots, exported);
            std::sync::Arc::new(match kind {
                0 => swaps(&[1], &|n| self.root.join("models/projectiles").join(n).is_dir()),
                1 => swaps(&[1], &|n| self.extra(n)),
                _ => swaps(&[0, 2], &|n| self.effect(n)),
            })
        }).clone()
    }

    /// The display tower `id` (in set `set`) shows instead of projectile display `name` (Dart -> Snowball...), if any: the projectile
    /// slot (1), the replacements in models/projectiles.
    pub fn shot(&self, id: &str, set: u32, name: &str) -> Option<String> {
        let swaps = self.table(0, id, set);
        // (A same-named prefab's own folder, <name>_<GUID's first 8>: tools/assets/shot_names.py; the skins name the prefab.)
        let base = name.rsplit_once('_').filter(|(_, g)| g.len() == 8 && g.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).map_or(name, |(n, _)| n);
        swaps.get(name).or_else(|| swaps.get(base)).cloned()
    }
    /// The same for a display of models/extra (the full Bloon Traps).
    pub fn extra_shot(&self, id: &str, set: u32, name: &str) -> Option<String> {
        self.table(1, id, set).get(name).cloned()
    }

    /// The effect a placement or upgrade shows instead of `fx` (PlacementEffect -> PlacementEffectBats...) for tower `id` in set
    /// `set` (flags). CosmeticHelper.AddTowerAssetChange (VERIFIED-DECOMP @0x18105b3e0) files each change under its exclusivity slot
    /// (0 placement, 1 projectile, 2 placement + upgrade effects, 3 cosmetic) of every tower it covers (towerId, else each tower in
    /// applyTowerSets), keeping a slot's first change. Here the placement slots (0, 2). A change for one skin (skinId) only while the
    /// tower shows that skin: INFERRED that our heroes and towers show their default skin, whose id is the tower's.
    pub fn placement_fx(&self, id: &str, set: u32, fx: &str) -> Option<String> {
        self.table(2, id, set).get(fx).cloned()
    }

    /// Seconds a newly made tower stays hidden while its placement item's effect plays (Brickell's Aerial Deployment 4.8 s...).
    /// DisplayModel.ApplyTowerAssetChange (VERIFIED-DECOMP @0x18111d2a0) sets the tower and attack displays' delayedReveal
    /// (DisplayModel_TowerDisplay / DisplayModel_AttackDisplay, unless lockDisplayDelayModification) to the change's;
    /// DisplayBehavior.Initialise (@0x181028850) copies it to the node's delayTillReveal when the display is made, Scene.PresentModels
    /// (@0x18150e410) counts it down by Time.deltaTime and DisplayNode.get_Active (@0x180fa0940) hides the node while it's above 0.
    /// INFERRED: the kept changes apply in slot order, so the last slot with a change sets it.
    pub fn reveal_delay(&self, id: &str, set: u32) -> f32 {
        reveal_delay(&self.changes, id, set)
    }

    /// The names swapped in tower `id`'s own data: its shots' effects (ExplosionMedium -> PupmkinExplosionMedium...) and extra displays
    /// (the Buccaneer's hooks, the Bloon Trap...) where both sides are exported, its sounds in any slot (Snowflakes' placing sounds for
    /// every monkey), and a Power tower's skin.
    pub fn names(&self, id: &str, set: u32) -> HashMap<String, String> {
        let extra = |n: &str| self.extra(n) && !self.effect(n);
        let mut out: HashMap<String, String> = slot_swaps(&self.changes, &self.names, id, set, &[1], |n| self.effect(n)).into_iter().filter(|(from, _)| self.effect(from)).collect();
        out.extend(slot_swaps(&self.changes, &self.names, id, set, &[1], |n| self.extra(n)).into_iter().filter(|(from, _)| extra(from)));
        out.extend(slot_audio(&self.changes, &self.names, id, set, |n| self.root.join("audio").join(format!("{n}.ogg")).is_file()));
        out.extend(self.powers.get(id).into_iter().flat_map(|p| p.swaps.clone()));
        out
    }

    /// The model folders (under `tiers`) tower `name` is drawn with instead: a Power tower's skin (Banana Farmer costumes, the Retro Tech
    /// Bot...), a hero's clips (Pat's Super Jump: each level's model exported with them as <level>@<id>), a projectile skin's own model
    /// (Superstorm -> ChristmasSuperStorm).
    pub fn models(&self, name: &str, tiers: &Path) -> HashMap<String, String> {
        let exported = |n: &str| tiers.join(n).join("meta.json").is_file();
        let mut out: HashMap<String, String> = self.powers.get(name).into_iter().flat_map(|s| &s.models).filter(|(_, to)| exported(to)).map(|(f, t)| (f.clone(), t.clone())).collect();
        if let Some(id) = animation_swap_change(&self.changes, name) {
            out.extend(std::fs::read_dir(tiers).into_iter().flatten().flatten().filter_map(|e| {
                let dir = e.file_name().to_string_lossy().into_owned();
                let to = format!("{dir}@{id}");
                (!dir.contains('@') && exported(&to)).then_some((dir, to))
            }));
        }
        out.extend(slot_swaps(&self.changes, &self.names, name, 0, &[1], exported).into_iter().filter(|(from, _)| exported(from)));
        out
    }
}

pub(crate) fn rename(v: &mut Value, swaps: &HashMap<String, String>) {
    match v {
        Value::String(s) => {
            if let Some(to) = swaps.get(s.as_str()) {
                *s = to.clone();
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rename(x, swaps)),
        Value::Object(o) => o.values_mut().for_each(|x| rename(x, swaps)),
        _ => {}
    }
}

/// The audio swaps of every change a tower keeps (any slot), by clip name, where the replacement
/// clip was exported.
fn slot_audio(changes: &[Value], names: &HashMap<String, String>, id: &str, set: u32, exported: impl Fn(&str) -> bool) -> HashMap<String, String> {
    let mut slots: [Option<&Value>; 4] = [None; 4];
    for c in changes.iter().filter(|c| c["type"] == "TowerAssetChange") {
        let change = &c["change"];
        let slot = change["exclusivity"].as_u64().unwrap_or(9) as usize;
        if slot < 4 && slots[slot].is_none() && covers(change, id, set) {
            slots[slot] = Some(change);
        }
    }
    let mut out = HashMap::new();
    for change in slots.iter().flatten() {
        for s in change["audioSwaps"].as_array().into_iter().flatten() {
            let from = s["original"]["guidRef"].as_str().and_then(|g| names.get(g));
            let to = s["swapToo"]["guidRef"].as_str().and_then(|g| names.get(g));
            if let (Some(from), Some(to)) = (from, to) {
                if exported(to) {
                    out.insert(from.clone(), to.clone());
                }
            }
        }
    }
    out
}

/// Whether a TowerAssetChange covers tower `id` in set `set` (AddTowerAssetChange: towerId, for its
/// default skin here, else applyTowerSets).
fn covers(change: &Value, id: &str, set: u32) -> bool {
    let tower = change["towerId"].as_str().unwrap_or("");
    if !tower.is_empty() {
        let skin = change["skinId"].as_str().unwrap_or("");
        tower == id && (skin.is_empty() || skin == id)
    } else if let Some(sets) = change["applyTowerSets"].as_str().filter(|s| !s.is_empty()) {
        sets.split(',').any(|s| set_flag(s) & set != 0)
    } else {
        false
    }
}

/// The change a tower keeps in each exclusivity slot (the first enabled one covering it).
fn kept_slots<'a>(changes: &'a [Value], id: &str, set: u32) -> [Option<&'a Value>; 4] {
    let mut slots: [Option<&Value>; 4] = [None; 4];
    for c in changes.iter().filter(|c| c["type"] == "TowerAssetChange") {
        let change = &c["change"];
        let tower = change["towerId"].as_str().unwrap_or("");
        let covers = if !tower.is_empty() {
            let skin = change["skinId"].as_str().unwrap_or("");
            tower == id && (skin.is_empty() || skin == id)
        } else if let Some(sets) = change["applyTowerSets"].as_str().filter(|s| !s.is_empty()) {
            sets.split(',').any(|s| set_flag(s) & set != 0)
        } else {
            false
        };
        let slot = change["exclusivity"].as_u64().unwrap_or(9) as usize;
        if covers && slot < 4 && slots[slot].is_none() {
            slots[slot] = Some(change);
        }
    }
    slots
}

/// The prefab swaps of the changes a tower keeps in the given exclusivity slots.
fn slot_swaps(changes: &[Value], names: &HashMap<String, String>, id: &str, set: u32, wanted: &[usize], exported: impl Fn(&str) -> bool) -> HashMap<String, String> {
    let slots = kept_slots(changes, id, set);
    let mut out = HashMap::new();
    for change in wanted.iter().filter_map(|&k| slots[k]) {
        for s in change["prefabSwaps"].as_array().into_iter().flatten() {
            let from = s["original"]["guidRef"].as_str().and_then(|g| names.get(g));
            let to = s["swapToo"]["guidRef"].as_str().and_then(|g| names.get(g));
            if let (Some(from), Some(to)) = (from, to) {
                if exported(to) {
                    out.insert(from.clone(), to.clone());
                }
            }
        }
    }
    out
}

/// A pop effect's sounds (BloonPopFX.popSound1..4, soundEffectTimeDelay / FF) on the bloons that show it (`PopFx::of`).
/// CosmeticHelper.ApplyPopFXToBloonModel (VERIFIED-DECOMP 58.2 @0x18139dea0): each sound the item has replaces the bloon's own, and a
/// delay below 0 keeps the bloon's.
type PopSounds = (Vec<String>, Option<u32>, Option<u32>);

fn pop_sounds(changes: &[&Value], base: &str, names: &HashMap<String, String>, exported: impl Fn(&str) -> bool) -> Option<PopSounds> {
    let global = |c: &&&Value| c["applyGlobal"].as_i64() == Some(1);
    let change = changes.iter().rfind(|c| !global(c) && pop_bloons(c).any(|b| b == base)).or_else(|| changes.iter().rfind(global))?;
    let clips: Vec<String> = (1..=4).filter_map(|i| change[format!("popSound{i}")]["guidRef"].as_str().and_then(|g| names.get(g)).filter(|n| exported(n)).cloned()).collect();
    if clips.is_empty() {
        return None;
    }
    let delay = |k: &str| change[k].as_i64().filter(|d| *d >= 0).map(|d| d as u32);
    Some((clips, delay("soundEffectTimeDelay"), delay("soundEffectTimeDelayFF")))
}

/// Bloon skins: CosmeticHelper.AddBloonAssetChange (VERIFIED-DECOMP @0x18105a850) keeps one change
/// per BloonAssetChange.bloonId (dictionary insert, overwriting: the last enabled one wins), and that
/// bloon's displays are swapped by its prefabSwaps (original -> swapToo). Here: the bloon's model and
/// damage-state models by prefab name. A skin whose models weren't exported (an install older than
/// the step that exports them) is left out rather than drawing nothing.
/// bloon id -> {original prefab name: skin prefab name}, the last change per bloon winning.
fn bloon_skins(changes: &[Value], names: &HashMap<String, String>, exported: impl Fn(&str) -> bool) -> HashMap<String, HashMap<String, String>> {
    let mut per_bloon = HashMap::new();
    for c in changes.iter().filter(|c| c["type"] == "BloonAssetChange") {
        let change = &c["change"];
        let Some(bloon) = change["bloonId"].as_str() else { continue };
        let swaps: HashMap<String, String> = change["prefabSwaps"].as_array().into_iter().flatten().filter_map(|s| {
            let from = names.get(s["original"]["guidRef"].as_str()?)?;
            let to = names.get(s["swapToo"]["guidRef"].as_str()?)?;
            exported(to).then(|| (from.clone(), to.clone()))
        }).collect();
        per_bloon.insert(bloon.to_owned(), swaps);
    }
    per_bloon
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn last_enabled_skin_per_bloon_wins_and_unexported_models_are_skipped() {
        let names: HashMap<String, String> = [("a", "Bad3D"), ("b", "BadBones"), ("c", "BadPinata"), ("d", "BadDamageState3D1"), ("e", "BadPinataDS1")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let swap = |o: &str, t: &str| json!({"original": {"guidRef": o}, "swapToo": {"guidRef": t}});
        let changes = vec![
            json!({"type": "BloonAssetChange", "change": {"bloonId": "Bad", "prefabSwaps": [swap("a", "b")]}}),
            json!({"type": "BloonDecal", "change": {}}),
            json!({"type": "BloonAssetChange", "change": {"bloonId": "Bad", "prefabSwaps": [swap("a", "c"), swap("d", "e")]}}),
        ];
        let skins = bloon_skins(&changes, &names, |n| n != "BadPinataDS1");
        assert_eq!(skins.len(), 1);
        assert_eq!(skins["Bad"].get("Bad3D").map(String::as_str), Some("BadPinata"));
        assert!(!skins["Bad"].contains_key("BadDamageState3D1"));
    }
    #[test]
    fn a_bloons_own_pop_effect_goes_before_the_last_global_one() {
        let names: HashMap<String, String> = [("p", "BonePop"), ("q", "PinataPop"), ("r", "HeartsPop")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let pop = |g: &str, global: i64| json!({"type": "BloonPopEffect", "change": {"applyGlobal": global, "bloonIds": "Bad", "popFX": {"guidRef": g}}});
        let of = |c: &[Value], ok: fn(&str) -> bool, b: &str| pop_fx_of(c, &names, ok).of(b).map(str::to_owned);
        assert_eq!(of(&[pop("p", 1), pop("r", 1)], |_| true, "Red").as_deref(), Some("HeartsPop"));
        assert_eq!(of(&[pop("p", 1), pop("r", 1)], |n| n != "HeartsPop", "Red").as_deref(), Some("BonePop"));
        // The BAD's own (the Pinata skin's) goes before the global one, whichever is enabled last; no other bloon shows it.
        for c in [[pop("p", 1), pop("q", 0)], [pop("q", 0), pop("p", 1)]] {
            assert_eq!(of(&c, |_| true, "Bad").as_deref(), Some("PinataPop"));
            assert_eq!(of(&c, |_| true, "Red").as_deref(), Some("BonePop"));
        }
        assert_eq!(of(&[pop("q", 0)], |_| true, "Red"), None);
    }
    #[test]
    fn the_last_enabled_decal_per_overlay_class_wins() {
        let names: HashMap<String, String> = [("h", "HatMed"), ("H", "HatMoab"), ("b", "BeardMed")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let decal = |layers: &[(&str, &str)]| json!({"type": "BloonDecal", "change": {"layer": 0,
            "bloonOverlayLayers": layers.iter().map(|(c, g)| json!({"bloonOverlayLayer": c, "decal": {"guidRef": g}})).collect::<Vec<_>>()}});
        let d = decals_of(&[decal(&[("Red", "h"), ("Moab", "H")]), decal(&[("Red", "b")])], &names);
        assert_eq!(d["Red"].1, "BeardMed");
        assert_eq!(d["Moab"].1, "HatMoab");
        assert_eq!(d.len(), 2);
    }
    #[test]
    fn prop_offsets_pick_the_closest_tier_pattern() {
        // The Village flags' table.
        let o = |k: &str, x: f32| (k.to_owned(), [x, 0.0, 0.0]);
        let table = vec![o("x/x/x", 1.0), o("x/3/x", 2.0), o("3/x/x", 3.0), o("x/x/3", 4.0), o("x/x/5", 5.0), o("x/5/x", 6.0), o("5/x/x", 7.0)];
        assert_eq!(prop_offset(&table, [0, 0, 0])[0], 1.0);
        assert_eq!(prop_offset(&table, [2, 0, 2])[0], 1.0);
        assert_eq!(prop_offset(&table, [3, 0, 2])[0], 3.0);
        assert_eq!(prop_offset(&table, [0, 4, 2])[0], 2.0);
        assert_eq!(prop_offset(&table, [0, 2, 5])[0], 5.0);
        assert_eq!(prop_offset(&table, [5, 2, 0])[0], 7.0);
        // A tie goes to the later entry: x/x/3 (20 + 1) against... nothing else at 2/0/4.
        assert_eq!(prop_offset(&table, [2, 0, 4])[0], 4.0);
        assert_eq!(prop_offset(&[], [5, 0, 0]), [0.0; 3]);
    }
    #[test]
    fn props_keep_their_tower_and_offsets() {
        let names: HashMap<String, String> = [("f".to_owned(), "FlagUK".to_owned())].into_iter().collect();
        let c = json!({"type": "Prop", "change": {"towerId": "MonkeyVillage", "display": {"guidRef": "f"},
            "displayOffsets": {"keys": ["x/x/x"], "values": [{"x": -10.0, "y": 0.0, "z": -3.0}]}}});
        let p = props_of(&[c.clone()], &names, |_| true);
        assert_eq!(p["MonkeyVillage"], vec![TowerProp { display: "FlagUK".into(), offsets: vec![("x/x/x".into(), [-10.0, 0.0, -3.0])] }]);
        assert!(props_of(&[c], &names, |_| false).is_empty());
    }
    #[test]
    fn tower_effects_follow_the_first_change_per_slot_and_the_default_skin() {
        let names: HashMap<String, String> = [("u", "UpgradeEffect"), ("b", "UpgradeEffectBats"), ("g", "UpgradeEffectGhosts"),
            ("h", "HeroPlacementEffect"), ("q", "QuincyFireworks"), ("c", "CyberFireworks")].into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let set_change = |to: &str, sets: &str| json!({"type": "TowerAssetChange", "change": {"towerId": "", "applyTowerSets": sets, "skinId": "", "exclusivity": 2,
            "prefabSwaps": [{"original": {"guidRef": "u"}, "swapToo": {"guidRef": to}}]}});
        let hero = |to: &str, skin: &str| json!({"type": "TowerAssetChange", "change": {"towerId": "Quincy", "applyTowerSets": "", "skinId": skin, "exclusivity": 0,
            "prefabSwaps": [{"original": {"guidRef": "h"}, "swapToo": {"guidRef": to}}]}});
        let changes = [set_change("b", "Primary,Military,Magic,Support"), set_change("g", "Primary"), hero("c", "Cyber Quincy"), hero("q", "Quincy")];
        let dart = slot_swaps(&changes, &names, "DartMonkey", 1, &[0, 2], |_| true);
        assert_eq!(dart["UpgradeEffect"], "UpgradeEffectBats");
        let quincy = slot_swaps(&changes, &names, "Quincy", 16, &[0, 2], |_| true);
        assert_eq!(quincy.get("HeroPlacementEffect").map(String::as_str), Some("QuincyFireworks"));
        assert!(!quincy.contains_key("UpgradeEffect"));
        assert!(slot_swaps(&changes, &names, "DartMonkey", 1, &[0, 2], |_| false).is_empty());
    }
    #[test]
    fn a_heros_placement_item_delays_its_reveal() {
        let change = |tower: &str, sets: &str, slot: u64, delay: f64| json!({"type": "TowerAssetChange", "change": {"towerId": tower,
            "applyTowerSets": sets, "skinId": "", "exclusivity": slot, "delayedReveal": delay, "prefabSwaps": []}});
        let changes = [change("AdmiralBrickell", "", 0, 4.817), change("", "Primary,Military,Magic,Support", 2, 0.0)];
        assert!((reveal_delay(&changes, "AdmiralBrickell", 16) - 4.817).abs() < 1e-6);
        assert_eq!(reveal_delay(&changes, "Quincy", 16), 0.0);
        assert_eq!(reveal_delay(&changes, "DartMonkey", 1), 0.0);
    }
    #[test]
    fn a_heros_clip_swap_names_its_kept_change() {
        let change = |tower: &str, slot: u64, id: &str, swaps: bool| json!({"type": "TowerAssetChange", "change": {"towerId": tower,
            "applyTowerSets": "", "skinId": "", "exclusivity": slot, "id": id, "prefabSwaps": [],
            "animationSwaps": if swaps { json!([{"original": {"guidRef": "a"}, "swapToo": {"guidRef": "b"}}]) } else { json!([]) }}});
        let changes = [change("PatFusty", 0, "PatFustyPlacementSuperjump", true), change("PatFusty", 0, "Other", true), change("Quincy", 0, "QuincyPlain", false)];
        assert_eq!(animation_swap_change(&changes, "PatFusty").as_deref(), Some("PatFustyPlacementSuperjump"));
        assert_eq!(animation_swap_change(&changes, "Quincy"), None);
    }
    #[test]
    fn projectile_skins_use_only_the_projectile_slot() {
        let names: HashMap<String, String> = [("d", "Dart"), ("s", "Snowball"), ("u", "UpgradeEffect"), ("b", "UpgradeEffectBats")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let change = |slot: u64, tower: &str, from: &str, to: &str| json!({"type": "TowerAssetChange", "change": {"towerId": tower, "applyTowerSets": if tower.is_empty() { "Primary" } else { "" },
            "skinId": "", "exclusivity": slot, "prefabSwaps": [{"original": {"guidRef": from}, "swapToo": {"guidRef": to}}]}});
        let changes = [change(1, "DartMonkey", "d", "s"), change(2, "", "u", "b")];
        let proj = slot_swaps(&changes, &names, "DartMonkey", 1, &[1], |_| true);
        assert_eq!(proj.len(), 1);
        assert_eq!(proj["Dart"], "Snowball");
        assert!(slot_swaps(&changes, &names, "TackShooter", 1, &[1], |_| true).is_empty());
        // No placement change with a delay: shown at once.
        assert_eq!(reveal_delay(&changes, "DartMonkey", 1), 0.0);
    }
    #[test]
    fn effect_names_are_renamed_only_inside_the_tower() {
        let swaps: HashMap<String, String> = [("ExplosionMedium".to_owned(), "PupmkinExplosionMedium".to_owned())].into_iter().collect();
        let mut v = json!({"a": ["ExplosionMedium", {"fx": "ExplosionMedium", "n": 3}], "b": "ExplosionMediumX"});
        rename(&mut v, &swaps);
        assert_eq!(v, json!({"a": ["PupmkinExplosionMedium", {"fx": "PupmkinExplosionMedium", "n": 3}], "b": "ExplosionMediumX"}));
    }
    #[test]
    fn power_skins_keep_exported_swaps_and_the_last_skin() {
        let names: HashMap<String, String> = [("e", "MonkeyBoostFullScreen"), ("f", "MonkeyBoostFireworksFullScreen"), ("s", "MonkeyBoostSugarRushFullScreen")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let skin = |to: &str| json!({"type": "PowerAssetChange", "change": {"powerId": "MonkeyBoost", "prefabArraySwaps": [],
            "prefabSwaps": [{"original": {"guidRef": "e"}, "swapToo": {"guidRef": to}}, {"original": {"guidRef": "g1"}, "swapToo": {"guidRef": "g2"}}]}});
        let skins = power_skins_of(&[skin("f"), skin("s")], &names, |g| g.starts_with('g'), |_| true, |_| true, |_| true);
        assert_eq!(skins["MonkeyBoost"].swaps["MonkeyBoostFullScreen"], "MonkeyBoostSugarRushFullScreen");
        assert_eq!(skins["MonkeyBoost"].swaps["g1"], "g2");
    }
    #[test]
    fn power_skins_bring_their_sounds() {
        let names: HashMap<String, String> = [("c", "PlaceCrate"), ("p", "PlaceCashPinata")].into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let skin = json!({"type": "PowerAssetChange", "change": {"powerId": "CashDrop", "audioSwaps": [{"original": {"guidRef": "c"}, "swapToo": {"guidRef": "p"}}]}});
        let skins = |ok: bool| power_skins_of(std::slice::from_ref(&skin), &names, |_| false, |_| false, |_| false, |_| ok);
        assert_eq!(skins(true)["CashDrop"].swaps["PlaceCrate"], "PlaceCashPinata");
        assert!(skins(false)["CashDrop"].swaps.is_empty());
    }
    #[test]
    fn tower_sounds_follow_the_kept_changes_in_any_slot() {
        let names: HashMap<String, String> = [("m", "PlaceTowerMonkey01"), ("s", "PlaceTowerSnowflakes01"), ("b", "PlaceTowerMonkeyBats01")]
            .into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        let set = |to: &str| json!({"type": "TowerAssetChange", "change": {"towerId": "", "applyTowerSets": "Primary,Military", "skinId": "", "exclusivity": 2,
            "audioSwaps": [{"original": {"guidRef": "m"}, "swapToo": {"guidRef": to}}]}});
        let changes = [set("s"), set("b")];
        assert_eq!(slot_audio(&changes, &names, "DartMonkey", 1, |_| true)["PlaceTowerMonkey01"], "PlaceTowerSnowflakes01");
        assert!(slot_audio(&changes, &names, "Alchemist", 4, |_| true).is_empty());
        assert!(slot_audio(&changes, &names, "DartMonkey", 1, |_| false).is_empty());
    }
    #[test]
    fn the_last_global_pop_item_brings_its_sounds() {
        let names: HashMap<String, String> = (1..=4).map(|i| (format!("c{i}"), format!("PopConfetti0{i}"))).collect();
        let item = |sounds: bool, d: i64| json!({"type": "BloonPopEffect", "change": {"applyGlobal": 1, "soundEffectTimeDelay": d, "soundEffectTimeDelayFF": -1,
            "popSound1": {"guidRef": if sounds { "c1" } else { "" }}, "popSound2": {"guidRef": if sounds { "c2" } else { "" }},
            "popSound3": {"guidRef": ""}, "popSound4": {"guidRef": ""}}});
        let (silent, loud) = (item(false, -1)["change"].clone(), item(true, 20)["change"].clone());
        let (clips, f, ff) = pop_sounds(&[&silent, &loud], "Red", &names, |_| true).unwrap();
        assert_eq!(clips, vec!["PopConfetti01", "PopConfetti02"]);
        assert_eq!((f, ff), (Some(20), None));
        assert!(pop_sounds(&[&loud, &silent], "Red", &names, |_| true).is_none());
        let mut own = loud.clone();
        own["applyGlobal"] = json!(0);
        own["bloonIds"] = json!("Bad");
        assert!(pop_sounds(&[&own], "Bad", &names, |_| true).is_some() && pop_sounds(&[&own], "Red", &names, |_| true).is_none());
    }
    #[test]
    fn players_take_turns_and_one_without_items_counts() {
        let sepia = || PlayerLooks { skins: HashMap::from([("Moab".to_owned(), HashMap::from([("Moab3D".to_owned(), "MoabSepia".to_owned())]))]), ..Default::default() };
        let looks = BloonLooks { ids: Vec::new(), players: vec![sepia(), PlayerLooks::default(), PlayerLooks::default()] };
        let shown = |look, base| looks.model(look, "Moab", base, "Moab3D");
        assert_eq!([0, 1, 2, 3, 4].map(|i| shown(Some(i), "Moab")), ["MoabSepia", "Moab3D", "Moab3D", "MoabSepia", "Moab3D"]);
        assert_eq!((shown(None, "Moab"), shown(Some(0), "Bloonarius")), ("Moab3D", "Moab3D"), "a plain model, and a bloon that takes no looks");
        assert_eq!(BloonLooks::default().model(Some(3), "Moab", "Moab", "Moab3D"), "Moab3D");
        let mut models = vec!["Moab3D".to_owned()];
        looks.add_models(&mut models);
        assert_eq!(models, ["Moab3D", "MoabSepia"]);
    }
    #[test]
    fn the_exported_sepia_skin_maps_every_moab_class_model() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/game/trophy_changes.json");
        let Some(data) = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { return };
        let names: HashMap<String, String> = serde_json::from_value(data["names"].clone()).unwrap();
        let changes: Vec<Value> = data["items"]["BloonsAllMOABSepia"].as_array().unwrap().clone();
        let skins = bloon_skins(&changes, &names, |_| true);
        assert_eq!(skins["Bad"]["Bad3D"], "BadSepia");
        assert_eq!(skins["Bad"]["BadDamageState3D1"], "BadSepiaDS1");
        assert!(skins.len() >= 12, "{:?}", skins.keys().collect::<Vec<_>>());
    }
}
