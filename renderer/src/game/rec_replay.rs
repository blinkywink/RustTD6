//! RRBTD6_REC_PROJLOG / RRBTD6_PLAY_REC: a recording replayed on the clone, one body for the regression test
//! (`compare_recording`, no stop frame) and for the drawn game (main.rs takes the `Game` at a sim frame).
// (Most of the body is the regression test's: what only it reads would warn in a normal build.)
#![allow(dead_code)]
use super::*;

/// `<repository>/<rel>` where this program RUNS (the current folder is the repository or renderer/), else where it was
/// built. A program built on another machine has a folder in it that doesn't exist here: rerec/dart_paragon_deg_r40.old
/// lost its scenario's mode that way and was replayed as Hard, not CHIMPS, without a word (2026-12-25). So: None only
/// when neither has it, and the callers don't go on then.
fn repo_dir(rel: &str) -> Option<std::path::PathBuf> {
    ["..", ".", concat!(env!("CARGO_MANIFEST_DIR"), "/..")].iter().map(|b| std::path::Path::new(b).join(rel)).find(|d| d.is_dir())
}

/// The mode of the scenario `name` in the folder `dir`: None without such a scenario.
fn scenario_mode(dir: Option<&std::path::Path>, name: &str) -> Option<String> {
    let dir = dir.unwrap_or_else(|| panic!("no tools/mod/scenarios beside this program: run it from the repository's renderer folder ({name} names no mode)"));
    let text = std::fs::read_to_string(dir.join(format!("{name}.json"))).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["mode"].as_str().map(String::from)
}

/// `text` (58.2's game.json) with what 58.2 changed put back, for a recording of BTD6 58.1 (sets update58's lg_* /
/// rt_* and most of the 2026-12-07 / 08 batch):
/// - FilterWithTags.CantTargetMoab (58.1 @0x180f4bf30, 58.2 @0x180f326b0; build_game_data.py `cant_moab`): an
///   inclusive list with a MOAB type (Bad, Zomg, Bfb, Ddt) counted. The models with one: Psi's, Silas's and the
///   Trance Totem's (decoded 58.2 models: the other lists are FilterOutTags). Left out: Ezili's MOAB Hex, [Bad,
///   Boss], which takes a Zomg in recording rt_0053 rt 1187.
/// - Absolute Zero's GlobalProjectile collided at its linked blast's radius (58-leads.md 6d; recording lg_25 rt 139
///   on: the pulse meets only the two Pinks the blast does).
/// - The Bloonscrapper's MoabCloseAttack saw camo at x-x-4, x-x-5 and 3-x-x up (report-58.1-58.2.txt).
fn data_as_58_1(text: &str) -> String {
    use serde_json::Value;
    fn walk(v: &mut Value, tower: &str) {
        match v {
            Value::Object(o) => {
                if let Some(no) = o.get("cant_moab").and_then(Value::as_bool) {
                    let typed = o.get("exclude_tags").and_then(Value::as_array).is_some_and(|t| t.iter().any(|x| matches!(x.as_str(), Some("Bad" | "Zomg" | "Bfb" | "Ddt" | "Moab"))));
                    // (Psi's attacks don't target MOABs: lives/psi_l20_r80 rt 862, one in range and no throw, 58.2's throws. Her
                    // shots do hit them (hr_psi_l20_team rt 1602), but for her Psionic Scream: psi_l20_r80 rt 401, met by a Zomg,
                    // keeps its 2000 pierce in 58.1, 1999 in 58.2.)
                    let whose = matches!(tower, "Silas" | "Mermonkey") || (tower == "Psi" && o.get("pid").is_none_or(|p| p == "PsionicScreamProjectile"));
                    if !no && typed && whose {
                        o["cant_moab"] = Value::Bool(true);
                    }
                }
                if let Some(sec) = o.get_mut("emission").and_then(|e| e.get_mut("secondary")).filter(|s| s["pid"] == "GlobalProjectile") {
                    sec["range_radius"] = Value::from(0.0);
                }
                o.values_mut().for_each(|x| walk(x, tower));
            }
            Value::Array(a) => a.iter_mut().for_each(|x| walk(x, tower)),
            _ => {}
        }
    }
    let mut v: Value = serde_json::from_str(text).unwrap();
    for (name, t) in v["tower_tiers"].as_object_mut().unwrap() {
        walk(t, name);
        if name == "Bloonscrapper" {
            for (tiers, x) in t["tiers"].as_object_mut().unwrap() {
                if tiers.as_str() >= "300" || tiers.ends_with(['4', '5']) {
                    if let Some(a) = x["attacks"].get_mut(1) {
                        a["camo"] = Value::Bool(true);
                    }
                }
            }
        }
    }
    v.to_string()
}

/// `text` (the data file `path`, `modded` when mods changed it) as GameData. In a list run
/// (RRBTD6_REC_LIST) the last file read stays parsed, and each recording gets its own copy.
fn parsed_game_data(path: &str, modded: bool, text: &str) -> crate::data::GameData {
    static LAST: std::sync::Mutex<Option<(String, crate::data::GameData)>> = std::sync::Mutex::new(None);
    if modded || std::env::var_os("RRBTD6_REC_LIST").is_none() {
        return serde_json::from_str(text).unwrap();
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.as_ref().is_none_or(|(p, _)| p != path) {
        *last = Some((path.to_string(), serde_json::from_str(text).unwrap()));
    }
    last.as_ref().unwrap().1.clone()
}

/// "# <word>" lines SimRecorder writes that can't change a replay: what the UI showed, results the clone works
/// out itself (2026-12-23: refused merges, targeted uses and unready abilities among 26,141 recordings; `sold`'s
/// flag is read before the queued sale, so always False), the owner's profile put back, the saved state, the picture
/// scenes' looks (`no_trophy`: Trophy Store cosmetics left out; `seasonal_props`; `capture_dt`: Unity's frame time, not the simulation's). Any
/// other word no arm of compare_one reads is reported as UNREAD.
const REC_DIAGNOSTICS: &[&str] = &[
    "area", "areapts", "button", "capture_dt", "cg", "checked", "defeat", "defeat_after", "defeat_after_tower", "defeat_tower", "end",
    "mapbuy_missing", "mapbuy_result", "mapbuy_wait", "mapclick", "mapclick_inactive", "mapclick_missing", "mapclick_result", "mapitem", "mappanel", "mappanel_result", "mappress",
    "mappress_result", "mapselect", "mapsell_missing", "mapsell_result", "maptheme_result", "merged", "no_trophy", "place_check", "placedarea", "placeerr", "pressed", "profile_extras",
    "profile_hero", "profile_pro_unlock", "save_boss", "save_clock", "save_exit", "save_exit_ability", "save_exit_blocked", "save_exit_bloon", "save_exit_home", "save_exit_tower",
    "save_found", "save_loaded", "save_loaded_ability", "save_loaded_after", "save_loaded_bloon", "save_loaded_tower", "save_menu", "save_mods", "save_popup", "save_round_ended",
    "seasonal_props", "sold", "start_elapsed", "stuck", "tability_missing", "tabilityat_refused", "tabilityat_result", "tabilityat_ui",
];

/// One recording: see `compare_recording`.
#[path = "rec_coop.rs"]
mod coop_rec;
#[path = "rec_pointer.rs"]
mod pointer_rec;

/// RRBTD6_PLAY_REC (main.rs): the replay goes on in a thread of its own and lends the drawn game its `Game` after every
/// step, with all the recorder did there (abilities, `ability_auto`, degrees, round starts), so a picture shows the very
/// fight the regression test compares. The flag: the recording is over, the game is the drawer's.
pub struct Lent { from: u64, to: std::sync::mpsc::Sender<(Game, bool)>, back: std::sync::mpsc::Receiver<Game> }

impl Lent {
    fn lend(&self, g: Game) -> Option<Game> {
        if g.sim_elapsed < self.from { return Some(g); }
        self.to.send((g, false)).ok()?;
        self.back.recv().ok()
    }
}

/// The drawing side of `Lent`.
pub struct Borrowed { next: std::sync::mpsc::Receiver<(Game, bool)>, back: std::sync::mpsc::Sender<Game>, over: bool }

impl Borrowed {
    /// The recording replayed as far as step `from`, and its game there; None if it ends before.
    pub fn start(path: &str, from: u64) -> Option<(Self, Game)> {
        let ((to, next), (back, returned)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
        let path = path.to_owned();
        std::thread::Builder::new().name("replay".into()).stack_size(64 << 20).spawn(move || {
            crate::platform::lock_math();
            replay_one(&path, false, Some(Lent { from, to, back: returned }));
        }).ok()?;
        let (g, over) = next.recv().ok()?;
        Some((Self { next, back, over }, g))
    }
    /// The recording's next step.
    pub fn step(&mut self, mut g: Game) -> Game {
        if self.over { g.step(); return g; }
        if self.back.send(g).is_ok() {
            if let Ok((g, over)) = self.next.recv() { self.over = over; return g; }
        }
        eprintln!("exit: the replay behind the picture ended");
        std::process::exit(1);
    }
}

pub(crate) fn replay_one(path: &str, verbose: bool, lent: Option<Lent>) -> Option<Game> {
    // RRBTD6_REC_DATA: another local_extracted (compare.sh sets it to the folder it runs in, so one
    // shared program can test each session's own data).
    let data = std::env::var("RRBTD6_REC_DATA").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").to_string());
    let pre_buys = !env_flag!("RRBTD6_NO_MAPBUYPRE");
    // "# spawn <frame> <bloon> <count>" header lines (the recorder's Scenario.spawn: bloons sent at the track start at that frame,
    // outside the round's own sends): replayed, so a picture scene with a pile of MOABs can be drawn (a plain recording has none; read from the lines among the frames, small files only).
    let spawns: Vec<(u64, String, usize)> = std::fs::File::open(path).ok().filter(|f| f.metadata().is_ok_and(|m| m.len() < (16 << 20))).map(|f| {
        use std::io::BufRead;
        std::io::BufReader::new(f).split(b'\n').map_while(Result::ok).filter_map(|l| String::from_utf8(l).ok()).filter_map(|l| {
            let mut it = l.strip_prefix("# spawn ")?.split_whitespace().map(str::to_string);
            Some((it.next()?.parse().ok()?, it.next()?, it.next()?.parse().ok()?))
        }).collect()
    }).unwrap_or_default();
    // Streamed line by line: a long recording (rounds 1-100+, several GB) never sits in memory whole.
    // A gzipped recording (magic 1f 8b; kept under its .rec name on the Mac to save space) is
    // read through the decoder.
    let mut coop = coop_rec::Rec::default();
    let mut pointer = pointer_rec::Rec::default();
    let reader: std::io::BufReader<Box<dyn std::io::Read>> = {
        use std::io::Read;
        let mut f = std::fs::File::open(path).expect("recording");
        let mut magic = [0u8; 2];
        let gz = f.read_exact(&mut magic).is_ok() && magic == [0x1f, 0x8b];
        let f = std::fs::File::open(path).expect("recording");
        let r: Box<dyn std::io::Read> = if gz { Box::new(flate2::read::MultiGzDecoder::new(std::io::BufReader::with_capacity(1 << 20, f))) } else { Box::new(f) };
        std::io::BufReader::with_capacity(1 << 22, r)
    };
    let mut meta = std::collections::HashMap::new();
    let mut towers: Vec<(String, f32, f32)> = Vec::new();
    let mut knowledge = false;
    let mut knowledge_masks = String::new();
    let mut targets: Vec<(usize, String)> = Vec::new();
    // SimRecorder's `# herolevel k level model xp` (Hero.UpgradeToLevel after placing).
    let mut hero_levels: Vec<(usize, u8, f32)> = Vec::new();
    let mut points: Vec<(usize, [f32; 2])> = Vec::new();
    let mut ability_at: Option<usize> = None;
    let mut ability_only: Option<String> = None;
    // SimRecorder's `# power frame id x y`: a Power used after that frame.
    let mut powers_at: Vec<(usize, String, f32, f32)> = Vec::new();
    let mut geraldo_at: Vec<(usize, String, f32, f32)> = Vec::new();
    // SimRecorder's `# ability_auto`: after every frame, Activate(false) on each ready ability.
    let mut factory: Vec<(u64, String, Option<u64>)> = Vec::new();
    let mut ability_auto = false;
    // `# seed`: GameModel.randomSeed (freeplay rounds, the end screens' callout pick).
    let mut seed: Option<i32> = None;
    // SimRecorder save_exit + save_continue (saved_games.rs check): the game left at a frame and
    // came back from its map save; the frame the loaded game's F lines start at (its time goes back).
    let mut save_continue = false;
    // SECTION: lines of the recording: what is read from them, start values
    let mut save_start_round = false;
    // SimRecorder's `# golden` (GameModel.goldenBloonActive), or, in older recordings, its
    // buffered GoldenBloonManager.Init draws (`RES r 20 30 ...`).
    let mut golden = false;
    // SimRecorder's `# double_cash 1` (the profile's Double Cash on for the run).
    let mut rec_double = false;
    // `# fast_track 1 ...` (the run's Fast Track applied).
    let mut rec_fast = false;
    // SimRecorder's `# boss <family> <elite> <spawnRounds> gameType ...`.
    let mut boss: Option<BossGame> = None;
    let mut end_round: Option<usize> = None;
    let mut map_difficulty: Option<usize> = None;
    // SimRecorder's `# area i name .. x,y`: the moving platforms' first corners as the recording opens.
    let mut platform_at: Vec<[f32; 2]> = Vec::new();
    let mut start_lives: Option<f64> = None;
    // SimRecorder's `# camo k` (camo priority on) and `# upgrade k path frame`.
    let mut camos: Vec<usize> = Vec::new();
    let mut bounty: Vec<usize> = Vec::new();
    // `# set <k> <frame> target <id> True` / `marked 1 True` / `press <buttonId> True` (SimRecorder's
    // SetSpec): (spec, frame, mode or "press:<buttonId>"; None: the bounty hunter button).
    let mut sets: Vec<(usize, usize, Option<String>)> = Vec::new();
    // SimRecorder's `# forced k`: InputManager.CreateTowerAt refused tower k, so the recorder made
    // it with TowerManager.CreateTower at (x, y, 0): Position.z 0, no area (probe
    // map_coveredgarden_quincy_l01_r40_az: AC lines, Quincy at z 0, areaPlacedOn -1).
    let mut forced: Vec<usize> = Vec::new();
    // Older probes (`# forced` not yet written): the first area-probe line with towers, "AC|AZ frame
    // ... | id:z:areaPlacedOn ..." (SimRecorder AreaProbe.Towers: the tower factory's list, the
    // start towers in placement order). InputManager.CreateTowerAt (VERIFIED-DECOMP 58.1
    // @0x1812c6880) always passes Map.GetAreaAtPoint's area (the base area included), so
    // areaPlacedOn -1 at z 0 is the recorder's forced TowerManager.CreateTower. Recording
    // map_coveredgarden_quincy_l01_r40_az: "602:0:4294967295 635:200:29", Quincy forced, his
    // arrow stopped by HedgeTopBlocking at rt 221. P-PROBEFORCED, RRBTD6_NO_PROBEFORCED.
    let mut probe_forced: Option<Vec<usize>> = None;
    // Probes with neither (`_rt` / `_z`): each tower's first "RT ... tw x y z" line, its
    // Position.z. A tower at z 0 where the map's first area is higher was forced the same way
    // (RRBTD6_NO_RTFORCED: off; recordings map_coveredgarden_quincy_l01_r40_rt / _z: "tw -18 48 0" for Quincy inside
    // WindowLowerLeft, 200; the Dart "tw -18 64 200"). P-PROBEFORCED too.
    let mut rt_z: Vec<([f32; 2], f32)> = Vec::new();
    // Without RT lines (`_z`): each projectile's first "P id x y pierce rot ox oy z ..." (its
    // emit origin and z); the first one emitted within 12 of a tower (and nearer it than any
    // other) is that tower's: one below the area's height wasn't thrown from on top of it
    // (map_coveredgarden_quincy_l01_r40_z: Quincy's arrow from (-22.2, 43.1) at z 7.78, under
    // the 200 window).
    let mut proj_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut proj_first: Vec<([f32; 2], f32)> = Vec::new();
    // "# placedarea k towerId areaPlacedOn areaName z": where the game's start tower k stands
    // once placed (SimRecorder, read-only). The 58.2 Sanctuary recordings (mp_sanctuary_dart /
    // _mortar / _sub, 2026-12-09) have it on BaseArea at z 0 where the clone's moving platform
    // already is, the 58.1 ones (update58/) on the platform: the recorder's start towers went in
    // before the platforms reached their round-40 spots.
    let mut placed_base: Vec<bool> = Vec::new();
    // (Each placed start tower's id, `# placedarea k id ...`, in placement order.)
    let mut placed_ids: Vec<u64> = Vec::new();
    let mut placed_gear: Vec<bool> = Vec::new();
    let mut placed_platform: Vec<bool> = Vec::new();
    let mut placed_on: Vec<bool> = Vec::new();
    let mut placed_z: Vec<f32> = Vec::new();
    // SimRecorder's `# refused k`: the game refused start tower k (forcePlace off): not made.
    let mut refused: Vec<usize> = Vec::new();
    // `# checked k -1 ok`: start tower k was placed with the game's placement check on (DBGCANPLACE).
    let mut checked: Vec<usize> = Vec::new();
    let mut flips: Vec<usize> = Vec::new();
    let mut upgrades: Vec<(usize, usize, usize)> = Vec::new();
    let mut upgrades_no: Vec<(usize, usize, usize)> = Vec::new();
    let mut knows_refusals = false;
    // SimRecorder's `# merge src into slot frame`: a Beast Handler merge after that frame.
    let mut merges_in: Vec<(usize, usize, usize, usize)> = Vec::new();
    // SimRecorder's `# sell k frame`: the k-th placed non-sub tower sold after that frame.
    let mut sells_in: Vec<(usize, usize)> = Vec::new();
    let mut sell_list: Vec<u64> = Vec::new();
    // P-TOWERNUMBERS: the game's tower list by the TD lines, (frame, ids) where it changes, and the game's ids of our towers.
    let mut td_lists: Vec<(usize, Vec<u64>)> = Vec::new();
    let mut td_now: Vec<u64> = Vec::new();
    let mut td_ids: Vec<(u64, u64)> = Vec::new();
    // SimRecorder's `# tability k model frame force ok` (TowerSpec.abilities): the k-th placed
    // non-sub tower's ability whose name is in that model name, after that frame.
    let mut tabilities: Vec<(usize, String, usize, bool)> = Vec::new();
    // SimRecorder's `# degree <tower id> <degree>` (Scenario.paragon_investment, recorder of 2026-12-22 on:
    // the investment set and ParagonTower.UpdateDegree run between frames), after that many frames.
    // Older ones (_paragon_inv<n>, _paragon_auto_hi) have no such line: UpdateDegree ran after rt 89 all
    // the same, with the degree the Paragon already had (None).
    let mut degrees: Vec<(usize, Option<u32>)> = Vec::new();
    // SimRecorder's `# tabilityat k model frame target x y ok` (AbilitySpec.target / point): the
    // k-th placed non-sub tower's ability on the target-th non-sub tower (-1: none) or at the
    // game point (x, y), through UnityToSimulation.ApplyAbilityCustomInputData, after that frame.
    let mut tabilities_at: Vec<(usize, String, usize, i64, [f32; 2])> = Vec::new();
    // Used through the UI's own input (`# tabilityat_ui`): after that frame's lines are written (P-RECPRESSAFTER).
    let mut ability_ui = false;
    // P-ABILITYPOINTS (harness): SimRecorder's `# tabilitypoints k model frame x,y;x,y` (AbilitySpec.points),
    // written just before the `# tability` line it belongs to: the input points of Carpet Bomb
    // (CarpetBombAbility.ApplyCustomInputData @0x18114ddc0, rData). Not read before 2026-12-23: the bombs fell
    // along the default line. RRBTD6_NO_ABILITYPOINTS.
    let mut tability_points: Vec<(usize, String, usize, Vec<[f32; 2]>)> = Vec::new();
    // P-FREEPLAYIDLE (harness): SimRecorder's `# freeplay <frame>` (Scenario.freeplay): the victory in the frame
    // before the next F line, then StartRound from the menu's side some frames later (13-26 in the 30 full140
    // recordings, the round time standing still). Without it the clone stays at the victory for good.
    // RRBTD6_NO_FREEPLAYIDLE.
    let mut freeplay_from: Option<usize> = None;
    // P-DEFEATCHOICE (harness): SimRecorder's `# defeat_continue` / `# defeat_restart`, the button pressed on the defeat screen:
    // the frame it is first seen in, and whether it was Restart.
    let mut defeat_choice: Option<(usize, bool)> = None;
    // "# <word>" lines no arm below reads and that aren't on the list of pure diagnostics: named in one
    // UNREAD line, so a new recorder line can't be ignored in silence ("# degree" was).
    let mut unread: std::collections::BTreeMap<String, usize> = Default::default();
    // SECTION: map purchases, abilities, merges, resets asked for by the recorder
    // SimRecorder's `# mapbuy <kind> <name> <index> <frame> - model <i>` (Scenario.map_actions):
    // kind removeable is MapModel.removeables[i], taken as map.json's i-th removeable, sold after
    // that frame (Map.SellRemoveable); `# mapclicked <name> <frame>`: the interactable name the
    // simulation got.
    let mut map_buys: Vec<(String, String, usize, Option<usize>)> = Vec::new();
    // SimRecorder's `# maptheme <baseId> <k> <frame> ...` (map_actions kind "theme"): the k-th
    // live tower of that baseId's TSM theme button (UnityToSimulation.PerformTsmThemeAction);
    // `# mapsell <baseId> <k> <frame> ...` (kind "sell"): its sell button (InGame.SellTower).
    let mut map_themes: Vec<(String, usize, usize)> = Vec::new();
    let mut map_sells: Vec<(String, usize, usize)> = Vec::new();
    // `# mapitem removeable <i> RemoveableModel_<name> ...`: the game's model order (not map.json's:
    // Encrypted lists Support before Magic), so a buy finds the clone's removeable by name.
    let mut game_removeables: Vec<String> = Vec::new();
    // (A map point z up shows z * tan 30 higher on the screen.)
    let mut removeable_spots: Vec<[f32; 2]> = Vec::new();
    let mut removeable_lift: Vec<f32> = Vec::new();
    let mut map_selected: Option<usize> = None;
    let mut map_clicked: Option<[f32; 2]> = None;
    let mut panel_buys: Vec<(usize, [f32; 2], i32)> = Vec::new();
    // `# mapitem regen <i> RegenRemovableModel_<name> ...`: MapModel.regenRemovables' order.
    let mut game_regens: Vec<String> = Vec::new();
    // `# mapitem gizmo <i> MapGizmoModel_<name> ...`: Map.gizmos' order.
    let mut game_gizmos: Vec<String> = Vec::new();
    let mut map_clicks: Vec<(String, usize)> = Vec::new();
    let mut map_clicks_pre: Vec<(String, usize)> = Vec::new();
    // SimRecorder's `# place k frame`: tower k placed between recorded frames frame and
    // frame + 1 (InputManager.CreateTowerAt, as at the start) instead of before the first.
    let mut late: Vec<(usize, usize)> = Vec::new();
    // Per frame (roundTime): bloons (type, distance) and weapons (tower id, index, lastEmission).
    let mut frames: Vec<(i64, Vec<(String, f32)>, Vec<(u64, usize, i64)>)> = Vec::new();
    // Per frame: positions of bloons (0) and projectiles (1), in the game's frame.
    let mut places: Vec<Vec<(u8, u32, u32)>> = Vec::new();
    // SimRecorder PM lines (PathMovement planes' AirUnit transform): compared as kind 2.
    let mut has_pm = false;
    // P-RECNOPROJ (harness): a recording with no "# seed" header and no P line was made by an old
    // recorder that logged no projectiles (pending/_complex/ability_heli_040: only F/L/B lines,
    // cash 650 -> 790 from its pops), so the clone's projectile positions are not compared there,
    // and with no W line its throws aren't either. (A current recording always has the seed: a
    // Village's no W / no P still compares.)
    let (mut has_p, mut has_w) = (false, false);
    // SimRecorder HM lines (helis' heliTransformBehavior): compared as kind 2 too.
    let mut has_hm = false;
    // SimRecorder IN lines: the InputManager's cursor in that frame while active and not
    // ignored (FollowTouchSetting reads it).
    let mut cursors: Vec<Option<[f32; 2]>> = Vec::new();
    // "CM owner availableMana ...": Corvus's mana each frame.
    let mut manas: Vec<Option<i32>> = Vec::new();
    let mut first_mana: Option<(i64, i32, i32)> = None;
    // Per frame, all checked exactly: the F line's cash and lives (lives from 2026-11-30's
    // recorder), the bloons' (type, distance, health) and the projectiles' (x, y, pierce).
    #[allow(clippy::type_complexity)]
    let mut stats: Vec<(Option<f64>, Option<f64>, Vec<(String, u32, i64)>, Vec<(u32, u32, u32)>)> = Vec::new();
    // Each tower id's first W line: (frame index, its position), for UsePresetTarget below.
    let mut first_w: Vec<(u64, usize, [f32; 2], f32)> = Vec::new();
    // The first frame's flying heroes and helis (RM / HM lines), for P-STARTAIRPOS below.
    let mut first_air: Vec<[f32; 2]> = Vec::new();
    let mut first_ate: Vec<(u64, [f32; 2])> = Vec::new();
    let mut opens_at_one = false;
    // Per frame: Path.bloonsList as (type, distance), when recorded.
    let mut lists: Vec<Option<Vec<(String, u32)>>> = Vec::new();
    // (Per id every B line in turn: a boss game's first emitted bloon can share the boss's
    // Bloon.Id, recording x_boss_bloonarius_leak rt 30, "L 0 393 393" for Bloonarius1 and a MOAB.)
    let mut ids: std::collections::HashMap<u64, Vec<(String, u32)>> = Default::default();
    let (mut first_time, mut times): (Option<i64>, Vec<i64>) = (None, Vec::new());
    // The game's cash at the first recorded frame (F lines' 5th field).
    let mut first_cash: Option<f64> = None;
    let bits = |v: f32| (v + 0.0).to_bits();
    let mut is_58_1 = false;
    for line in std::io::BufRead::lines(reader) {
        let line = line.expect("recording line");
        let line = line.as_str();
        // (A call stack with 58.1's Simulation.Simulate, @0x180c13060.)
        is_58_1 |= !is_58_1 && line.starts_with("XS ") && line.contains(" 0x180c1352a");
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.first() == Some(&"#") && f.get(1) == Some(&"placedarea") && f.len() >= 7 {
            placed_base.push(f[5].starts_with("AreaModel_BaseArea") && f[6].parse::<f32>().is_ok_and(|z| z == 0.0));
            placed_ids.push(f[3].parse().unwrap_or(0));
            placed_gear.push(f[5].starts_with("AreaModel_GearArea"));
            placed_platform.push(f[5].starts_with("AreaModel_Platform"));
            placed_z.push(f[6].parse().unwrap_or(f32::NAN));
            placed_on.push(f[4].parse::<i64>().is_ok_and(|a| a > 0) && f[6].parse::<f32>().is_ok_and(|z| z > 0.5));
        }
        if f.first() == Some(&"P") && f.len() >= 9 && proj_first.len() < 400 && proj_seen.insert(f[1].to_string()) {
            if let (Ok(ox), Ok(oy), Ok(z)) = (f[6].parse::<f32>(), f[7].parse::<f32>(), f[8].parse::<f32>()) {
                proj_first.push(([ox, oy], z));
            }
        }
        pointer.read(&f);
        match f.first().copied() {
            Some("#") if f.get(1) == Some(&"SimRecorder") => {
                for kv in &f[3..] {
                    if let Some((k, v)) = kv.split_once('=') {
                        meta.insert(k.to_string(), v.to_string());
                    }
                }
                // Older recordings don't name the mode: their scenario does (all "Clicks",
                // CHIMPS: recording boomerang_paragon_r98 stops at the end of round 100).
                if !meta.contains_key("mode") {
                    let name = f.get(2).copied().unwrap_or("");
                    match scenario_mode(repo_dir("tools/mod/scenarios").as_deref(), name) {
                        Some(m) => { meta.insert("mode".into(), m); }
                        None => eprintln!("    no mode in the recording and no scenario {name}: replayed without one"),
                    }
                }
            }
            Some("#") if f.get(1) == Some(&"tower") => towers.push((f[2].into(), f[3].parse().unwrap(), f[4].parse().unwrap())),
            // "# knowledge masks": with any bit set, the game played with Monkey Knowledge.
            Some("#") if f.get(1) == Some(&"knowledge") => {
                knowledge = f.get(2).is_some_and(|m| m.split(',').any(|x| u64::from_str_radix(x, 16).is_ok_and(|v| v != 0)));
                knowledge_masks = f.get(2).map(|m| m.to_lowercase()).unwrap_or_default();
            }
            // SimRecorder inputs: a tower's targeting mode, and the frame abilities go off after.
            Some("#") if f.get(1) == Some(&"target") => targets.push((f[2].parse().unwrap(), f[3].to_string())),
            Some("#") if f.get(1) == Some(&"herolevel") => hero_levels.push((f[2].parse().unwrap(), f[3].parse().unwrap(), f.get(6).and_then(|x| x.parse().ok()).unwrap_or(0.0))),
            Some("#") if f.get(1) == Some(&"point") => points.push((f[2].parse::<usize>().unwrap(), [f[3].parse::<f32>().unwrap(), -f[4].parse::<f32>().unwrap()])),
            Some("#") if f.get(1) == Some(&"ability") => ability_at = f[2].parse().ok(),
            Some("#") if f.get(1) == Some(&"ability_only") => ability_only = f.get(2).map(|x| x.to_string()),
            Some("#") if f.get(1) == Some(&"power") => powers_at.push((f[2].parse().unwrap(), f[3].to_string(), f[4].parse().unwrap(), f[5].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"geraldo") => geraldo_at.push((f[2].parse().unwrap(), f[3].to_string(), f[4].parse().unwrap(), f[5].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"ability_auto") => ability_auto = true,
            Some("#") if f.get(1) == Some(&"seed") => seed = f[2].parse().ok(),
            Some("#") if f.get(1).is_some_and(|w| w.starts_with("coop") || *w == "send") => coop.header(&f),
            Some("C") => coop.line(frames.len(), &f),
            Some("#") if f.get(1) == Some(&"save_continue") => save_continue = true,
            Some("#") if f.get(1) == Some(&"save_start_round") => save_start_round = true,
            Some("#") if f.get(1) == Some(&"golden") => golden = true,
            Some("#") if f.get(1) == Some(&"double_cash") => rec_double = f.get(2) == Some(&"1"),
            Some("#") if f.get(1) == Some(&"fast_track") => rec_fast = f.get(2) == Some(&"1"),
            Some("#") if f.get(1) == Some(&"boss") => {
                boss = Some(BossGame {
                    family: f[2].to_string(),
                    elite: f.get(3) == Some(&"1"),
                    spawn_rounds: f.get(4).map(|x| x.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default(),
                    current: None,
                    tiers: std::sync::Arc::new(crate::boss_logic::load(std::path::Path::new(&data))),
                    curves: std::sync::Arc::new(crate::boss_logic::load_curves(std::path::Path::new(&data))),
                    rock: std::sync::Arc::new(crate::custom_maps::editor_data(std::path::Path::new(&data)).ok().and_then(|d| d.props.into_iter().find(|p| p.id == 30441))),
                    minions: std::sync::Arc::new(crate::boss_logic::load_minions(std::path::Path::new(&data))),
                    ..Default::default()
                })
            }
            Some("RES") if f.get(1..4) == Some(&["r", "20", "30"][..]) => golden = true,
            // `# xpscale <scales> map <mapDifficulty> ...`: the map's XP tier.
            // `# lives <v>`: the scenario's start lives, set before the first round with
            // Simulation.SetHealth(v, ignoreSoftCaps true) (long all-round runs on every map).
            Some("#") if matches!(f.get(1), Some(&"defeat_continue" | &"defeat_restart")) => {
                defeat_choice = Some((frames.len(), f[1] == "defeat_restart")).filter(|_| !env_flag!("RRBTD6_NO_DEFEATCHOICE"));
            }
            Some("#") if f.get(1) == Some(&"lives") => start_lives = f.get(2).and_then(|v| v.parse().ok()),
            Some("#") if f.get(1) == Some(&"area") && f.get(3).is_some_and(|n| n.contains("Platform")) => {
                if let Some((x, y)) = f.last().and_then(|q| q.split_once(',')) {
                    if let (Ok(x), Ok(y)) = (x.parse(), y.trim().parse()) {
                        platform_at.push([x, y]);
                    }
                }
            }
            // SECTION: reads each line: match settings and start towers
            Some("#") if f.get(1) == Some(&"xpscale") => {
                map_difficulty = f.iter().position(|x| *x == "map").and_then(|i| f.get(i + 1)?.parse().ok());
                end_round = f.iter().position(|x| *x == "endRound").and_then(|i| f.get(i + 1)?.parse().ok());
            }
            Some("#") if f.get(1) == Some(&"camo") => camos.push(f[2].parse().unwrap()),
            Some("#") if f.get(1) == Some(&"set") && f.len() > 6 && f[6] == "True" => {
                sets.push((f[2].parse().unwrap(), f[3].parse().unwrap(), match f[4] {
                    "target" => Some(f[5].to_string()),
                    "press" => Some(format!("press:{}", f[5])),
                    "patrol" => Some(format!("patrol:{}", f[5])),
                    _ => None,
                }));
            }
            Some("#") if f.get(1) == Some(&"marked") => bounty.push(f[2].parse().unwrap()),
            Some("#") if f.get(1) == Some(&"forced") => forced.push(f[2].parse().unwrap()),
            Some("AC") | Some("AZ") if probe_forced.is_none() && f.iter().position(|x| *x == "|").is_some_and(|i| i + 1 < f.len()) => {
                let i = f.iter().position(|x| *x == "|").unwrap();
                probe_forced = Some(
                    f[i + 1..]
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| {
                            let v: Vec<&str> = e.split(':').collect();
                            v.len() == 3 && v[1].parse::<f32>().ok() == Some(0.0) && v[2] == "4294967295"
                        })
                        .map(|(k, _)| k)
                        .collect(),
                );
            }
            Some("RT") => {
                if let Some(i) = f.iter().position(|x| *x == "tw") {
                    if let (Some(x), Some(y), Some(z)) = (f.get(i + 1).and_then(|v| v.parse::<f32>().ok()), f.get(i + 2).and_then(|v| v.parse::<f32>().ok()), f.get(i + 3).and_then(|v| v.parse::<f32>().ok())) {
                        if !rt_z.iter().any(|(p, _)| *p == [x, y]) {
                            rt_z.push(([x, y], z));
                        }
                    }
                }
            }
            Some("#") if f.get(1) == Some(&"checked") && f.get(3) == Some(&"-1") => checked.extend(f[2].parse::<usize>()),
            Some("#") if f.get(1) == Some(&"refused") => {
                let k = f[2].parse().unwrap();
                if !refused.contains(&k) {
                    refused.push(k);
                }
            }
            // P-PLACEDFALSE (harness): `# placed <tower> <frame> False` of a late tower without the UI's checks
            // has no `# refused` line: no tower either (x_edge_lateplace). RRBTD6_NO_PLACEDFALSE.
            Some("#") if f.get(1) == Some(&"placed") => {
                if f.get(4) == Some(&"False") && !env_flag!("RRBTD6_NO_PLACEDFALSE") {
                    let at = f[3].parse::<usize>().ok();
                    if let Some(&(k, _)) = late.iter().find(|l| Some(l.1) == at && towers.get(l.0).is_some_and(|t| t.0 == f[2])) {
                        if !refused.contains(&k) {
                            refused.push(k);
                        }
                    }
                }
            }
            Some("#") if f.get(1) == Some(&"flip") => flips.push(f[2].parse().unwrap()),
            Some("#") if f.get(1) == Some(&"upgrade") => upgrades.push((f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"seasonal_props") => knows_refusals = true,
            Some("#") if f.get(1) == Some(&"upgrade_refused") => upgrades_no.push((f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"merge") => merges_in.push((f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap(), f[5].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"sell") => sells_in.push((f[2].parse().unwrap(), f[3].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"degree") => degrees.push((frames.len(), f[3].parse().ok())),
            Some("#") if f.get(1) == Some(&"tability") => tabilities.push((f[2].parse().unwrap(), f[3].to_string(), f[4].parse().unwrap(), f.get(5) == Some(&"1"))),
            Some("#") if f.get(1) == Some(&"mapitem") && f.get(2) == Some(&"removeable") => {
                game_removeables.push(f[4].trim_start_matches("RemoveableModel_").replace('_', " "));
                let n = |i: usize| f.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(f32::MAX);
                removeable_spots.push([n(7), n(8)]);
                removeable_lift.push(n(10) * 0.57735);
            }
            // The game's own panel (Scenario.map_actions "select" and "confirm"): the obstacle clicked, sold if its price was paid.
            Some("#") if f.get(1) == Some(&"mapselect") && f.get(3) == Some(&"RemovableToSimulation") && f.len() > 6 => {
                let at: [f32; 2] = [f[5].parse().unwrap_or(0.0), f[6].parse().unwrap_or(0.0)];
                let d = |i: usize| (removeable_spots[i][0] - at[0]).hypot(removeable_spots[i][1] - removeable_lift[i] - at[1]);
                map_selected = (0..removeable_spots.len()).min_by(|&a, &b| d(a).total_cmp(&d(b)));
                // P-PANELSPOT (harness): Bazaar's trees all report the spot 0, 0: where the click went tells them apart (recording
                // popup_1_sale_bazaar, four at 500 each). RRBTD6_NO_PANELSPOT.
                map_clicked = (removeable_spots.len() > 1 && removeable_spots.iter().all(|s| *s == [0.0; 2]) && !env_flag!("RRBTD6_NO_PANELSPOT")).then_some(at);
            }
            Some("#") if f.get(1) == Some(&"mappanel_result") && f.get(2) == Some(&"confirm") && f.len() > 6 => {
                if let (Some(i), true) = (map_selected, f[5] != f[6]) {
                    let paid = f[5].parse::<f64>().unwrap_or(0.0) - f[6].parse::<f64>().unwrap_or(0.0);
                    let spot = map_clicked.unwrap_or(removeable_spots[i]);
                    panel_buys.push((f[3].parse().unwrap(), [spot[0], -spot[1]], paid as i32));
                }
            }
            Some("#") if f.get(1) == Some(&"mapitem") && f.get(2) == Some(&"gizmo") => {
                game_gizmos.push(f[4].trim_start_matches("MapGizmoModel_").replace('_', " "));
            }
            Some("#") if f.get(1) == Some(&"mapitem") && f.get(2) == Some(&"regen") => {
                game_regens.push(f[4].trim_start_matches("RegenRemovableModel_").replace('_', " "));
            }
            Some("#") if f.get(1) == Some(&"maptheme") && f.len() > 4 => map_themes.push((f[2].to_string(), f[3].parse().unwrap_or(0), f[4].parse().unwrap_or(usize::MAX))),
            Some("#") if f.get(1) == Some(&"mapsell") && f.len() > 4 => map_sells.push((f[2].to_string(), f[3].parse().unwrap_or(0), f[4].parse().unwrap_or(usize::MAX))),
            Some("#") if f.get(1) == Some(&"mapbuy") => map_buys.push((f[2].to_string(), f[3].to_string(), f[5].parse().unwrap(), f.iter().position(|x| *x == "model").and_then(|i| f.get(i + 1)?.parse().ok()))),
            // (The click runs in the frame of the F line after it, before that frame's Process:
            // map_scrapyard_crusher_tw's crusher (PO line before "mapclicked ... 3700", which
            // follows F rt 3699) is in the rt 3700 and 3701 dumps and its 3-frame Age expires
            // in rt 3702's. The label can be one on from that F line (Ravine's, Tinkerton's,
            // Ancient Portal's later clicks), so the clone runs it before stepping to the next
            // F line (`map_clicks_pre`). RRBTD6_NO_MAPCLICKPOS: the label, after its frame's step.)
            Some("#") if f.get(1) == Some(&"mapclicked") => {
                if env_flag!("RRBTD6_NO_MAPCLICKPOS") {
                    map_clicks.push((f[2].to_string(), f[3].parse().unwrap()))
                } else {
                    map_clicks_pre.push((f[2].to_string(), frames.len()))
                }
            }
            // SECTION: reads each line: actions with their frame
            Some("#") if f.get(1) == Some(&"tabilityat_ui") => ability_ui = true,
            Some("#") if f.get(1) == Some(&"tabilityat") => tabilities_at.push((f[2].parse().unwrap(), f[3].to_string(), f[4].parse().unwrap(), f[5].parse().unwrap(), [f[6].parse().unwrap(), -f[7].parse::<f32>().unwrap()])),
            Some("#") if f.get(1) == Some(&"place") => late.push((f[2].parse().unwrap(), f[3].parse().unwrap())),
            Some("#") if f.get(1) == Some(&"tabilitypoints") && f.len() > 5 => {
                let ps = f[5].split(';').filter_map(|p| p.split_once(',')).map(|(x, y)| [x.parse::<f32>().unwrap(), -y.parse::<f32>().unwrap()]).collect();
                tability_points.push((f[2].parse().unwrap(), f[3].to_string(), f[4].parse().unwrap(), ps));
            }
            Some("#") if f.get(1) == Some(&"freeplay") => freeplay_from = Some(frames.len()).filter(|_| !env_flag!("RRBTD6_NO_FREEPLAYIDLE")),
            Some("#") if !f.get(1).is_some_and(|w| REC_DIAGNOSTICS.contains(w)) => *unread.entry(f.get(1).copied().unwrap_or("").to_string()).or_default() += 1,
            Some("TD") if !times.is_empty() => td_now.extend(f.get(1).and_then(|v| v.parse::<u64>().ok())),
            Some("F") => {
                if !times.is_empty() && td_lists.last().is_none_or(|l| l.1 != td_now) {
                    td_lists.push((times.len() - 1, td_now.clone()));
                }
                td_now.clear();
                if frames.is_empty() {
                    opens_at_one = f.get(1).and_then(|x| x.parse::<i64>().ok()) == Some(1);
                }
                if first_time.is_none() {
                    first_time = f[1].parse::<i64>().ok();
                    first_cash = f.get(4).and_then(|c| c.parse::<f64>().ok());
                }
                times.push(f[1].parse::<i64>().unwrap_or(0));
                frames.push((f[2].parse().unwrap(), Vec::new(), Vec::new()));
                places.push(Vec::new());
                lists.push(None);
                cursors.push(None);
                manas.push(None);
                stats.push((f.get(4).and_then(|c| c.parse().ok()), f.get(5).and_then(|c| c.parse().ok()), Vec::new(), Vec::new()));
                ids.clear();
            }
            Some("B") if !frames.is_empty() => {
                frames.last_mut().unwrap().1.push((f[2].into(), f[3].parse().unwrap()));
                ids.entry(f[1].parse().unwrap()).or_default().push((f[2].to_string(), f[3].parse::<f32>().unwrap().to_bits()));
                places.last_mut().unwrap().push((0, bits(f[4].parse().unwrap()), bits(f[5].parse().unwrap())));
                if let Some(h) = f.get(6).and_then(|h| h.parse::<i64>().ok()) {
                    stats.last_mut().unwrap().2.push((f[2].into(), f[3].parse::<f32>().unwrap().to_bits(), h));
                }
            }
            Some("L") if !frames.is_empty() && f[1] == "0" => {
                let mut used: std::collections::HashMap<u64, usize> = Default::default();
                *lists.last_mut().unwrap() = Some(f[2..].iter().filter_map(|x| { let id = x.parse::<u64>().unwrap(); let k = used.entry(id).or_insert(0); *k += 1; ids.get(&id).and_then(|v| v.get(*k - 1)).cloned() }).collect());
            }
            Some("P") if !frames.is_empty() => {
                has_p = true;
                places.last_mut().unwrap().push((1, bits(f[2].parse().unwrap()), bits(f[3].parse().unwrap())));
                if let Some(pi) = f.get(4).and_then(|x| x.parse::<f32>().ok()) {
                    stats.last_mut().unwrap().3.push((bits(f[2].parse().unwrap()), bits(f[3].parse().unwrap()), pi.to_bits()));
                }
            }
            // SECTION: reads each line: the frames themselves (bloons, projectiles, cash)
            Some("RM") if frames.len() == 1 && f.len() >= 5 => first_air.push([f[2].parse().unwrap(), -f[3].parse::<f32>().unwrap()]),
            Some("PM") if !frames.is_empty() => {
                has_pm = true;
                // (3: as for HM below; x_int_h_rosalia5 rt 90, an Ace set down between two frames.)
                places.last_mut().unwrap().push((if f[4] == "0" { 3 } else { 2 }, bits(f[2].parse().unwrap()), bits(f[3].parse().unwrap())));
            }
            Some("HM") if !frames.is_empty() => {
                has_hm = true;
                if frames.len() == 1 {
                    first_air.push([f[2].parse().unwrap(), -f[3].parse::<f32>().unwrap()]);
                }
                // (3: at its pad's height, still, so set down and not flown yet; see P-RECPADPLANE. Flown once, it is at 250. On raised
                // ground the pad is higher: exam_a_046 rt 83824, 22.)
                let pad = f[4] == "0" || f[4] != "250" && f.len() > 7 && f[5..8].iter().all(|v| *v == "0");
                places.last_mut().unwrap().push((if pad { 3 } else { 2 }, bits(f[2].parse().unwrap()), bits(f[3].parse().unwrap())));
            }
            Some("CM") if !frames.is_empty() && f.len() >= 3 => {
                *manas.last_mut().unwrap() = f[2].parse().ok();
            }
            Some("IN") if !frames.is_empty() && f[3] == "1" && f[4] == "0" => {
                *cursors.last_mut().unwrap() = Some([f[1].parse().unwrap(), -f[2].parse::<f32>().unwrap()]);
            }
            Some("W") if !frames.is_empty() && f.len() >= 10 && !first_w.iter().any(|x| x.0.to_string() == f[1]) => {
                has_w = true;
                first_w.push((f[1].parse().unwrap(), frames.len() - 1, [f[8].parse().unwrap(), -f[9].parse::<f32>().unwrap()], f[7].parse().unwrap_or(0.0)));
                frames.last_mut().unwrap().2.push((f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].parse().unwrap()));
            }
            Some("ATE") if frames.len() == 1 && f.len() >= 5 && f[2] == "0" => {
                if let (Ok(id), Ok(x), Ok(y)) = (f[1].parse(), f[3].parse::<f32>(), f[4].parse::<f32>()) {
                    first_ate.push((id, [x, -y]));
                }
            }
            Some("W") if !frames.is_empty() => {
                has_w = true;
                frames.last_mut().unwrap().2.push((f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].parse().unwrap()));
            }
            _ => {}
        }
    }
    pointer.load_keys(repo_dir("tools/mod/scenarios"), std::path::Path::new(path).file_stem().and_then(|n| n.to_str()).unwrap_or(""));
    if !unread.is_empty() {
        println!("UNREAD {}", unread.iter().map(|(w, n)| format!("{w}:{n}")).collect::<Vec<_>>().join(" "));
    }
    // (Monkey Knowledge on: game/mk/<masks, "_" for ",">.json, from tools/rec/mk_subset.py build <masks>,
    // for every set, the owner's "full" one too: it lacks ParagonOfPower (Support bit 21, 1fffff), which
    // game_mk_all.json (every item) has; P-POP made that matter. RRBTD6_MK_ALL=1: the old game_mk_all.json.)
    let subset = (knowledge && !(env_flag!("RRBTD6_MK_ALL") && knowledge_masks == "ffffffff,3fffffff,3fffff,1fffff,1fff,7fff"))
        .then(|| format!("{data}/game/mk/{}.json", knowledge_masks.replace(',', "_")));
    // SECTION: game data and mods for this recording
    let p = &match subset {
        Some(s) => s,
        None if knowledge => format!("{data}/game/game_mk_all.json"),
        None => format!("{data}/game/game.json"),
    };
    let text = std::fs::read_to_string(p).unwrap_or_else(|_| panic!("{p}: python -I tools/rec/mk_subset.py build {knowledge_masks}"));
    // BTD6 Mod Maker mods the recording played with (SimRecorder scenario "btd6_mods": header
    // `btd6_mods=<CODE>`; the game plays that one package through InGameData.modPackage): the game
    // data compiled with each code's RustTD6 import, <repo>/mods (RRBTD6_BTD6_MODS overrides) folder
    // imported from <CODE>.json (community_mods::imported_manifest).
    let text = match meta.get("btd6_mods").filter(|c| !c.is_empty()) {
        Some(codes) => {
            let dir = std::env::var_os("RRBTD6_BTD6_MODS").map(std::path::PathBuf::from).or_else(|| repo_dir("mods")).unwrap_or_else(|| panic!("no mods folder beside this program (btd6_mods {codes})"));
            let mut ms: Vec<crate::modding::Manifest> = codes.split(',').map(|c| crate::community_mods::imported_manifest(&dir, c.trim()).unwrap_or_else(|e| panic!("btd6_mods {c}: {e}"))).collect();
            // The data of a recording's own Knowledge items (mk_subset.py) names no "mk_key", by which a mod's edits for the models with
            // Knowledge are chosen: without one it would get those for the plain models (btd6mod_vpu_knowledge: 6.5 - 6.49, not 0.01).
            let key = ms.iter().find_map(|m| m.knowledge.as_ref()).filter(|_| knowledge).map(|k| k.key.clone());
            let text = match key {
                Some(key) => {
                    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
                    // (Those edits name an item's model by its place in "mk_sim" of the data with every item: the ones this recording
                    // lacks take their places, without effect.)
                    let all: Option<serde_json::Value> = std::fs::read_to_string(format!("{data}/game/game_mk.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
                    if let Some(all) = all.filter(|a| a["mk_key"] == key.as_str()) {
                        let mut own = v["mk_sim"].as_array().cloned().unwrap_or_default();
                        let mut list = Vec::new();
                        for x in all["mk_sim"].as_array().into_iter().flatten() {
                            match own.iter().position(|o| o["_name"] == x["_name"] && o["type"] == x["type"]) {
                                Some(i) => list.push(own.remove(i)),
                                None => {
                                    let mut x = x.clone();
                                    for k in ["_name", "type", "knowledge"] {
                                        x[k] = "Absent".into();
                                    }
                                    list.push(x);
                                }
                            }
                        }
                        list.append(&mut own);
                        v["mk_sim"] = list.into();
                    }
                    v["mk_key"] = key.into();
                    // (Edits for every item don't fit where the recording lacks the one that makes the changed part: then those for the plain
                    // models, with the ones for the Knowledge items themselves.)
                    let all_items = v.to_string();
                    if crate::modding::content::compile(&all_items, &ms.iter().collect::<Vec<_>>()).is_err() {
                        let of_items = |e: &&crate::modding::content::Edit| matches!(e, crate::modding::content::Edit::Set { path, .. } if path.starts_with("/mk_sim/"));
                        for m in &mut ms {
                            let more: Vec<_> = m.content_for(v["mk_key"].as_str()).into_iter().filter(of_items).cloned().collect();
                            m.content.retain(|e| !of_items(&e));
                            m.content.extend(more);
                            m.knowledge = None;
                        }
                    }
                    all_items
                }
                None => text,
            };
            crate::modding::content::compile(&text, &ms.iter().collect::<Vec<_>>()).unwrap_or_else(|e| panic!("btd6_mods {codes}: {e}"))
        }
        None => text,
    };
    // (RRBTD6_NO_REC581: 58.2's data for a 58.1 recording too.)
    let is_58_1 = is_58_1 && !env_flag!("RRBTD6_NO_REC581");
    let text = if is_58_1 { data_as_58_1(&text) } else { text };
    let (diff, mode) = (meta.get("difficulty").cloned().unwrap_or("Medium".into()), meta.get("mode").cloned().unwrap_or("Standard".into()));
    // A mode on a difficulty the game's menus don't pair it with (SimRecorder's md_* scenarios: Hard
    // Reverse, Hard Apopalypse, Hard Deflation): the game builds it from the difficulty's model and the
    // mode's mutators, so the clone's mode is the difficulty's with what the exported pairing
    // (Medium Reverse, Easy Deflation, ...) changes against its own difficulty.
    // (Only such a pairing takes the way through a Value: reading game.json into one, writing it out and
    // reading it again was most of a short replay's time.)
    let key = format!("{diff} {mode}");
    let mut d: crate::data::GameData = parsed_game_data(p, is_58_1 || meta.contains_key("btd6_mods"), &text);
    // (As the program itself does: a boss that a mod's round sends runs the boss rules.)
    if meta.contains_key("btd6_mods") {
        crate::boss_event::dress_wave_bosses(std::path::Path::new(&data), &mut d);
    }
    // ("Standard" is never such a name: those recordings take the difficulty's own mode, below.)
    let paired = d.modes.keys().any(|k| k.split_once(' ').is_some_and(|(_, m)| m == mode));
    if paired && !d.modes.contains_key(&key) && !d.modes.contains_key(&mode) && d.modes.contains_key(&diff) {
        let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let modes = v["modes"].as_object().cloned().unwrap_or_default();
        if !modes.contains_key(&key) && !modes.contains_key(&mode) && modes.contains_key(&diff) {
            if let Some((other, sub)) = modes.iter().find(|(k, _)| k.split_once(' ').is_some_and(|(_, m)| m == mode)) {
                let other_diff = other.split_once(' ').map(|(d, _)| d).unwrap_or_default();
                if let (Some(base), Some(sub), Some(target)) = (modes.get(other_diff).and_then(|b| b.as_object()), sub.as_object(), modes.get(&diff).and_then(|b| b.as_object())) {
                    let mut m = target.clone();
                    for (k, val) in sub {
                        if base.get(k) != Some(val) {
                            m.insert(k.clone(), val.clone());
                        }
                    }
                    v["modes"][&key] = serde_json::Value::Object(m);
                }
            }
        }
        d = serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
    }
    drop(text);
    // A community custom map (SimRecorder scenario "custom_map": header `custom_map=<CODE>`): built
    // from <repo>/maps_btd6_community/<CODE>.json (custom_maps.rs).
    if let Some(code) = meta.get("custom_map") {
        let root = std::path::Path::new(&data);
        d.map = crate::custom_maps::load_map(root, &code.to_ascii_uppercase()).unwrap_or_else(|e| panic!("custom map {code}: {e}"));
    } else if let Some(m) = meta.get("map").filter(|m| !m.eq_ignore_ascii_case("Tutorial")) {
        let mp = format!("{data}/maps/{}/map.json", m.to_lowercase());
        d.map = serde_json::from_str(&std::fs::read_to_string(&mp).unwrap_or_else(|_| panic!("map {mp}"))).unwrap();
    }
    d.mode = match mode.as_str() {
        "Clicks" => "CHIMPS".into(),
        "Standard" => diff.clone(),
        // ("Impoppable" is its own key, no difficulty in front: recording
        // mode_hard_impoppable_dart_204.)
        m if !d.modes.contains_key(&format!("{diff} {m}")) && d.modes.contains_key(m) => m.to_string(),
        m => format!("{diff} {m}"),
    };
    let mut g = Game::new(d);
    // (RRBTD6_HERO_SKIN: worn from the start, as in the recording: what the hero made before the drawn part has its look.)
    if let Some((hero, skin)) = std::env::var("RRBTD6_HERO_SKIN").ok().as_deref().and_then(|v| v.split_once('=')) {
        g.wear_skin(None, Some(hero), Some(skin), &super::hero_skins::load(std::path::Path::new(&data)));
    }
    // (A picture of a Trophy Store scene: the blimps' looks.)
    if std::env::var_os("RRBTD6_TROPHIES").is_some() {
        let root = std::path::Path::new(&data);
        g.bloon_looks = std::sync::Arc::new(crate::trophy_cosmetics::BloonLooks::new(root, vec![crate::local_profile::enabled_trophy_items(root).to_vec()]));
    }
    // (P-DEFEATCHOICE: Restart plays this one, with the mode's own cash, lives and first round.)
    let g_restart = defeat_choice.is_some_and(|c| c.1).then(|| g.clone());
    g.cash = 1e9;
    // (A recording without `# seed` (made before SimRecorder wrote one) can't give the game's draws back;
    // a fixed seed at least makes its replay the same every run, where the clock seed made those with
    // random choices (the Acidic Mixture dip's tower pick, combo_alch_*_dart) match or not by chance.)
    g.freeplay_seed = seed.unwrap_or(1);
    g.synced = None;
    if golden {
        g.golden_init();
    }
    g.boss_game = boss;
    g.map_difficulty = map_difficulty;
    if rec_fast {
        g.apply_fast_track(true, 1);
    }
    if rec_double {
        g.apply_double_cash(true, [false; 4]);
    }
    // The recorder raises the lives cap so leaks don't end the run (SimRecorder).
    g.lives = 1e6;
    // `# lives <v>` (SimRecorder `lives`: SetHealth(v, ignoreSoftCaps) before the first round)
    // overrides it; the AddHealth cap below stays 1e6, as the game's maxHealth.
    if let Some(v) = start_lives {
        // SECTION: the Game: lives, cash, mode
        g.lives = v;
    }
    // (With MaxHealth / MaxSoftcapHealth 1e6: Simulation.AddHealth is set_Health(health + amount)
    // (VERIFIED-DISASM @0x180b434b0), capped there: recording druid_050_mk rt 175, a lives crate at the
    // maximum adds nothing; bananafarm_005_mk rt 1837, the farm's 15 under it go in. The starting health
    // stays the mode's: Heart of Vengeance counts lives lost below it, druid_002 etc.)
    if !env_flag!("RRBTD6_NO_RECLIVESMAX") {
        g.lives_max = Some(1e6);
    }
    g.simulate_after_loss = !env_flag!("RRBTD6_NO_SIMAFTERLOSS");
    // (save_continue: the match as Continue builds it, before any tower; saved_games::restore.)
    let g_fresh = save_continue.then(|| g.clone());
    let cont_fi = if save_continue { (1..times.len()).find(|&i| times[i] < times[i - 1]) } else { None };
    let mut last_save: Option<(crate::saved_games::Save, u64, i64)> = None;
    // "DartMonkey-205": base tower and tiers.
    // P-PLATFORMSCENE (harness): Sanctuary's platforms as the recording has them before its round is set: in some the game was
    // made with them still in the scene's pose (rt_0086, rt_0099 and rt_0531: PlatformRH2 at 87.7, 64.72 and not 102.83,
    // 71.41), and the round set carries the towers from there. RRBTD6_NO_PLATFORMSCENE.
    if !env_flag!("RRBTD6_NO_PLATFORMSCENE") {
        g.logic_platforms_scene(&platform_at);
    }
    // P-NOTREACHED (harness): a recording that ended (stuck, defeated) before its last towers' turn has neither a `# place` nor a
    // `# refused` line for them. With exactly the towers before the first late one on the map at the start (`# placedarea`), they
    // were late ones too: not made. Recording play_mkCheaperSolution_on (the Ninja). RRBTD6_NO_NOTREACHED.
    if let (Some(first), Some(last)) = (late.iter().map(|l| l.0).min(), late.iter().map(|l| l.0).max()) {
        if placed_ids.len() == first && !env_flag!("RRBTD6_NO_NOTREACHED") {
            for k in last + 1..towers.len() {
                if !refused.contains(&k) {
                    refused.push(k);
                }
            }
        }
    }
    // Where the game's first W lines have the towers (in placement order), when that isn't the
    // scenario's spot: map logic moved it before the recording opened (recording
    // map_geared_dart_205_r40: a tower on Geared's turning gear starts 90 degrees round).
    // (Only where the map's logic turns areas: elsewhere a first W line can be a sub-tower's,
    // recording beast_010's beast.)
    let start_w: Vec<([f32; 2], f32)> = if g.logic_turns_areas() { first_w.iter().filter(|w| w.1 == 0).map(|w| (w.2, w.3)).collect() } else { Vec::new() };
    // P-STARTWID (harness): with a refused start tower or one without weapons (no W line) the
    // first W lines don't line up with the scenario's towers; match them by tower id instead
    // (`# placedarea k id`, the placed towers in order, the refused ones skipped). Recordings
    // more_combo*/ on Geared (cmb1641_spike_alch_boomerang_obyn: towers 1 and 3 refused, the
    // Spike Factory placed at (60, -46) starts at (-3.36, -69.46) after the catch-up turn).
    // RRBTD6_NO_STARTWID.
    // P-STARTATE (harness): a tower without a weapon (a Village, a Beast Handler) has no W line; its first attack's own spot
    // (ATE) is where the gear took it: recordings _toplevel/rt_0587 (the Village of (60, -22) at (-60, 59.5)), rt_0381.
    // RRBTD6_NO_STARTATE.
    // P-STARTPLATFORM (harness): and a tower on Sanctuary's platform (`# placedarea ... AreaModel_PlatformRH2`) starts where
    // the platform took it (_toplevel/rt_0086: the Sniper of (76, 86) at (90.8, 92.5)). Only where the recording opens on its
    // first frame: a later opening's catch-up frames ride the platform by themselves (map_sanctuary_platforms_r40, elapsed 20).
    // Only without P-PLATFORMSCENE, which carries them there itself: with both, rt_0099's Wizard stays at (90.8, 92.5) as the platform
    // goes on, and rt_0086 differs from 32, not 321. RRBTD6_NO_STARTPLATFORM.
    // P-STARTWOWN (harness): as many first W lines as towers, yet one of a beast instead of its weaponless Handler's: by id too
    // (cov_pairs/cov_pair_171: the Beast Handler stood where Silas does). RRBTD6_NO_STARTWOWN.
    let w_ids: Vec<u64> = first_w.iter().filter(|w| w.1 == 0).map(|w| w.0).collect();
    let foreign_w = !env_flag!("RRBTD6_NO_STARTWOWN") && placed_ids.len() + refused.len() == towers.len() && w_ids.iter().any(|i| !placed_ids.contains(i));
    let start_w_id: Vec<Option<([f32; 2], f32)>> = if !g.logic_turns_areas() {
        if opens_at_one && placed_platform.contains(&true) && placed_ids.len() + refused.len() == towers.len() && env_flag!("RRBTD6_NO_PLATFORMSCENE")
            && !env_flag!("RRBTD6_NO_STARTPLATFORM") {
            let mut it = placed_ids.iter().zip(&placed_platform);
            (0..towers.len()).map(|ti| {
                let (id, on) = if refused.contains(&ti) { None } else { it.next() }?;
                first_w.iter().find(|w| *on && w.0 == *id && w.1 == 0).map(|w| (w.2, w.3))
                    .or_else(|| first_ate.iter().find(|a| *on && a.0 == *id).map(|a| (a.1, 0.0)))
            }).collect()
        } else {
            Vec::new()
        }
    } else if g.logic_turns_areas() && (start_w.len() != towers.len() || foreign_w) && !env_flag!("RRBTD6_NO_STARTWID") && placed_ids.len() + refused.len() == towers.len() {
        let mut ids = placed_ids.iter();
        (0..towers.len()).map(|ti| if refused.contains(&ti) { None } else { ids.next().and_then(|id| first_w.iter().find(|w| w.0 == *id && w.1 == 0).map(|w| (w.2, w.3))
            .or_else(|| first_ate.iter().find(|a| a.0 == *id && !env_flag!("RRBTD6_NO_STARTATE")).map(|a| (a.1, 0.0)))) }).collect()
    } else {
        Vec::new()
    };
    // (Placed on Geared's gear, `# placedarea k id AreaModel_GearArea`: the W line's spot even when the
    // catch-up's whole turns leave it only float error away (cmb0130_desperado_dart_spike_mortar_quincy:
    // Spike Factory (-20, -66) at (-19.99989, -66.00002) after 720 degrees). Same switch.)
    // P-PLACEDREFUSED (harness): so do the heights and areas the others were placed at (recording
    // more_combo7/cmb3559, Corvus refused: the Druid stands on Covered Garden's bench at 20, the first
    // potion flies to it at that height). RRBTD6_NO_PLACEDREFUSED: none of them with one refused.
    if !refused.is_empty() && placed_on.len() + refused.len() == towers.len() && !env_flag!("RRBTD6_NO_PLACEDREFUSED") {
        for ti in 0..towers.len() {
            if refused.contains(&ti) {
                placed_base.insert(ti, false);
                placed_on.insert(ti, false);
                placed_z.insert(ti, f32::NAN);
            }
        }
    }
    let on_gear: Vec<bool> = if placed_gear.len() + refused.len() == towers.len() && !env_flag!("RRBTD6_NO_STARTWID") {
        let mut it = placed_gear.iter();
        (0..towers.len()).map(|ti| !refused.contains(&ti) && it.next().copied().unwrap_or(false)).collect()
    } else {
        Vec::new()
    };
    // P-STARTWNONE (harness): a tower without weapons on a gear has no W line; it turned with the others on it. Recording
    // cov_pairs/cov_pair_056: the Village 0-1-3 at (74, 0) is at (-18.75, -55.25) by rt 1, where the Spike Factory has its
    // range (46.2, 14 points). RRBTD6_NO_STARTWNONE.
    let start_none: Vec<Option<[f32; 2]>> = (0..towers.len()).map(|ti| {
        // SECTION: start towers' weapon times; which towers are locked
        let w = |i: usize| if start_w.len() == towers.len() { start_w.get(i).map(|x| x.0) } else { start_w_id.get(i).and_then(|x| x.as_ref()).map(|x| x.0) };
        if on_gear.get(ti) != Some(&true) || w(ti).is_some() || env_flag!("RRBTD6_NO_STARTWNONE") {
            return None;
        }
        let on: Vec<([f32; 2], [f32; 2])> = (0..towers.len()).filter(|&i| on_gear[i]).filter_map(|i| w(i).map(|n| ([towers[i].1, towers[i].2], [n[0], -n[1]]))).collect();
        let (a, b) = (on.first()?, on.get(1)?);
        let ang = |p: [f32; 2], q: [f32; 2]| (q[1] - p[1]).datan2(q[0] - p[0]);
        let turn = ((ang(a.1, b.1) - ang(a.0, b.0)).to_degrees() / 45.0).round() * 45.0;
        let (s, c) = turn.to_radians().dsin_cos();
        let d = [towers[ti].1 - a.0[0], towers[ti].2 - a.0[1]];
        Some([a.1[0] + c * d[0] - s * d[1], a.1[1] + s * d[0] + c * d[1]])
    }).collect();
    // (The W-line rotations given to towers below, by tower id: P-STARTWROTAFTER.)
    let start_rots: std::cell::RefCell<Vec<(u64, f32)>> = std::cell::RefCell::new(Vec::new());
    let start_rots_near: std::cell::RefCell<Vec<(u64, f32)>> = std::cell::RefCell::new(Vec::new());
    let place_tower = |g: &mut Game, ti: usize| {
        let (id, x, y) = &towers[ti];
        // (And its rotation, Tower.Rotation, the W line's: the catch-up turned it with the gear;
        // recording gaps_los/geared_tack, the 2-0-0's ring at rt 714 goes out from -1530.0001
        // degrees, its tacks' low bits off at 0. RRBTD6_NO_STARTWROT.)
        let mut start_rot: Option<f32> = None;
        let (xv, yv): (f32, f32) = match start_w.get(ti).filter(|_| start_w.len() == towers.len() && !foreign_w).or_else(|| start_w_id.get(ti).and_then(|w| w.as_ref())) {
            Some((w, r)) if (w[0] - *x).abs() > 0.5 || (-w[1] - *y).abs() > 0.5 || (on_gear.get(ti) == Some(&true) && (w[0] != *x || -w[1] != *y)) => {
                start_rot = Some(*r);
                (w[0], -w[1])
            }
            _ => start_none.get(ti).copied().flatten().map_or((*x, *y), |n| (n[0], n[1])),
        };
        let (x, y) = (&xv, &yv);
        let (base, tiers) = match id.split_once('-') {
            Some((b, t)) if t.len() == 3 => (b, t.bytes().map(|c| c - b'0').collect::<Vec<u8>>()),
            _ => (id.as_str(), vec![0, 0, 0]),
        };
        // P-ITEMTOWERPUT (harness): Geraldo's item towers (Creepy Idol, turret, figure, bottle, totem) are no tower of our list: the item's own
        // model, where the recorder put it. CreateTowerAt makes the base id's first one, whatever level was asked for: the "ShootyTurretTowerV2"
        // of mech_item_towers_r40 throws every 90 frames (W; the V2's rate is 48) and its "GenieBottleTowerV2" has one Attack with a weapon
        // (ATR, WN; the V2 two). Recordings mech_idol_v1_r40, mech_idol_v3_r60, mech_item_towers_r40.
        if !g.tower_defs.iter().any(|(n, _)| n == base) {
            let spec = g.geraldo_items.iter().find(|it| it.towers.iter().any(|x| x.1.name == *id)).and_then(|it| it.towers.iter().min_by_key(|x| x.0)).map(|x| x.1.clone());
            let owner = g.geraldo().map(|t| g.towers[t].id);
            if let (Some(spec), Some(owner)) = (spec, owner) {
                g.spawn_sub(spec, [*x, -*y], owner, false);
                return;
            }
        }
        let def = g.tower_defs.iter().position(|(n, _)| n == base).unwrap();
        // InputManager.CreateTowerAt skips the mode's tower locks (recording farm_000: a
        // Banana Farm in CHIMPS).
        let locked = std::mem::take(&mut g.locked);
        let rng_before = g.synced.clone();
        // (SimRecorder's CreateTowerAt places free: the game's cash doesn't drop.)
        let cash0 = g.cash;
        assert!(g.place_at(def, [*x, -*y], false), "can't place {id} at {x},{}", -y);
        if g.power_tower_defs.values().any(|&d| d == def) {
            g.power_tower_placed(def);
        }
        g.cash = cash0;
        g.locked = locked;
        // (CreateTowerAt sets no worth: a sold one pays nothing (beast_merge_003_sold), and a
        // Paragon counts only the upgrades bought after (dart_paragon_deg_r40: degree 5).)
        // P-TOUCHPLACED (harness): FollowTouchSetting.Attatched (VERIFIED-DECOMP @0x180db8830) takes the airUnit's spot as the
        // desired position when the tower is placed, before Geared's catch-up carries it off, so the Heli flies back there
        // (recordings _toplevel/rt_0171, rt_0587 from rt 1). RRBTD6_NO_TOUCHPLACED.
        // P-PLANETURNSPOT (harness): the air unit made its own turn there, a float step off its tower's spot. Recordings
        // update58/rt_0017, rt_0044 rt 1 (Ace darts from 67.99981, not 67.9998). RRBTD6_NO_PLANETURNSPOT.
        if start_rot.is_some() && !env_flag!("RRBTD6_NO_PLANETURNSPOT") {
            if let Some(at) = g.opening_turn_spot([towers[ti].1, -towers[ti].2], [*x, -*y]) {
                if let Some(id) = g.towers.iter().rfind(|t| t.sub.is_none()).map(|t| t.id) {
                    g.air_placed.push((id, at));
                    if let Some(air) = g.towers.iter_mut().find(|t| t.id == id).and_then(|t| t.air.as_mut()) {
                        air.pos = at;
                    }
                }
            }
        }
        if start_rot.is_some() && !env_flag!("RRBTD6_NO_TOUCHPLACED") {
            if let Some(id) = g.towers.iter().rfind(|t| t.sub.is_none()).map(|t| t.id) {
                g.touch_placed.push((id, [towers[ti].1, -towers[ti].2]));
                // (Its airUnit may be made already.)
                if let Some(air) = g.towers.iter_mut().find(|t| t.id == id).and_then(|t| t.air.as_mut()) {
                    air.touch = [towers[ti].1, -towers[ti].2];
                }
            }
        }
        if let Some(t) = g.towers.iter().rposition(|t| t.sub.is_none()) {
            g.towers[t].invested = 0.0;
            if let Some(mut r) = start_rot.filter(|r| *r != 0.0 && !env_flag!("RRBTD6_NO_STARTWROT")) {
                // P-STARTWROTPTR (harness): a tower its RotateToPointer turns starts frame 1 at the
                // gear's own turn (a multiple of 90 degrees, with another tower's float error if one
                // on the gear hasn't turned), then turns from there with its yVelocity. An attack
                // with its own display (Dartling 5-x-x) turns only itself (RotateToPointer.SetRotation
                // 58.2 @0x18110b8a0: parentTransform set, the tower stays): recording cmb3073, the
                // 5-0-0's W rot -2070.0002 throughout, its beam at 97.39307 at rt 4, four turns from
                // 90. (A gear can rest at half such a turn: cmb0602, the Desperado's W rot -2385, the Dartling
                // at 133.597 on frame 1, from 135.) RRBTD6_NO_STARTWROTPTR.
                let turns = !env_flag!("RRBTD6_NO_STARTWROTPTR") && g.tier(t).is_some_and(|x| x.attacks.iter().any(|a| a.turn_rate.is_some() && a.turn_tower && !a.turn_on_emit));
                if turns {
                    // P-STARTWROTNEAR (harness): the gear's float error isn't known before that first frame, so after it such a tower
                    // takes the W line's rotation too when the clone's is within 0.01 of it. Recording more_combo*/cmb0365 rt 1: the
                    // Dartling at -90.163574, the clone's -90.16347, its darts 3e-5 off from rt 4 on. RRBTD6_NO_STARTWROTNEAR.
                    if !env_flag!("RRBTD6_NO_STARTWROTNEAR") {
                        start_rots_near.borrow_mut().push((g.towers[t].id, r));
                    }
                    let near = |x: f32| (x / 90.0).round() * 90.0;
                    let still = start_w.iter().map(|w| w.1).chain(start_w_id.iter().flatten().map(|w| w.1)).find(|&x| x != 0.0 && (x - (x / 45.0).round() * 45.0).abs() < 0.002 && round_angle(x - r).abs() < 45.0);
                    r = still.unwrap_or(near(r));
                }
                g.towers[t].game_rot = Some(r);
                if !turns {
                    start_rots.borrow_mut().push((g.towers[t].id, r));
                }
            }
        }
        // SECTION: places the start towers, with the ids and areas the game gave them
        let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
        let rt_forced = forced.is_empty() && probe_forced.is_none() && !env_flag!("RRBTD6_NO_PROBEFORCED") && !env_flag!("RRBTD6_NO_RTFORCED") && !(placed_on.len() == towers.len() && placed_on[ti] && !env_flag!("RRBTD6_NO_PLACEDZ")) && {
            // (Not where the placedarea line names the raised area it stands on, P-PLACEDZ: a
            // first projectile at z 2 near it, a pool, doesn't make it a forced tower; cmb3473.)
            let (_, x0, y0) = &towers[ti];
            let ground = g.terrain_z([*x0, -*y0]);
            ground > 0.5 && (rt_z.iter().any(|(p, z)| *p == [*x0, *y0] && *z == 0.0) || (rt_z.is_empty() && {
                let d2 = |a: [f32; 2], x: f32, y: f32| (a[0] - x).powi(2) + (a[1] - y).powi(2);
                proj_first.iter().find(|(o, _)| d2(*o, *x0, *y0) < 144.0 && towers.iter().all(|(_, x1, y1)| d2(*o, *x0, *y0) <= d2(*o, *x1, *y1))).is_some_and(|(_, z)| *z < ground)
            }))
        };
        // (Placed on the base area in the game, on a platform in the clone: it stays at z 0 on
        // the base area and isn't carried, as logic_platform_fix_z leaves a ground tower.
        // RRBTD6_NO_PLACEDBASE: the clone's own spot.)
        // (P-CREATEKEEPZ, harness: the game's own height for it when an area the clone has over the
        // spot already, Covered Garden's window for this round, came after it: cmb3687.)
        if !rt_forced && !forced.contains(&ti) && placed_on.len() == towers.len() && placed_on[ti] && placed_z[ti].is_finite() && !env_flag!("RRBTD6_NO_CREATEKEEPZ") && (g.stand_z(g.towers[t].pos) - placed_z[ti]).abs() > 0.5 {
            g.towers[t].z_area = Some(placed_z[ti]);
            // HYPOTHESIS P-PLACEDAREAOF (harness; from the recording's `# placedarea`): and it stands on the
            // area of that height, not on the window over it: Map.CreateArea moves no towers, and Map.DestroyArea
            // (VERIFIED-DECOMP 58.2 @0x181295230) tests only those whose Tower.AreaPlacedOn (+0x1e8) goes.
            // Recording update58/mp_coveredgarden_mortar: the Mortar on the Bench (z 20) stays when
            // WindowUpperLeft goes. RRBTD6_NO_PLACEDAREAOF.
            if !env_flag!("RRBTD6_NO_PLACEDAREAOF") {
                let (id, pos, z) = (g.towers[t].id, g.towers[t].pos, placed_z[ti]);
                let on = g.areas.iter().find(|a| a.id != 0 && (a.height + a.render_offset - z).abs() < 0.5 && Game::in_area(pos, a)).map(|a| a.id);
                if let Some(a) = on {
                    g.area_of.insert(id, a);
                }
            }
        }
        if !rt_forced && !forced.contains(&ti) && placed_base.len() == towers.len() && placed_base[ti] && !env_flag!("RRBTD6_NO_PLACEDBASE") && g.terrain_z(g.towers[t].pos) > 0.5 {
            g.towers[t].z_fixed = Some(0.0);
            let id = g.towers[t].id;
            g.area_of.insert(id, 0);
        }
        if forced.contains(&ti) || rt_forced || (forced.is_empty() && !env_flag!("RRBTD6_NO_PROBEFORCED") && probe_forced.as_ref().is_some_and(|v| v.contains(&ti))) {
            // (P-FORCEDZ, harness: at the height the recorder read, `# placedarea k id 4294967295 null z`: tier 5 boss scene
            // vq5_Blastapopoulos, a forced Sun God on the trees at 100, its blasts at 153 beside the others' 53. RRBTD6_NO_FORCEDZ: at 0.)
            let z = if placed_z.len() == towers.len() && placed_z[ti].is_finite() && !env_flag!("RRBTD6_NO_FORCEDZ") { placed_z[ti] } else { 0.0 };
            g.towers[t].z_fixed = Some(z);
            // (TowerManager.CreateTower with areaPlacedOn invalid: on no area, so no area buffs;
            // recording map_features_suspect/map_ancientportal_herozones_r40, the forced Quincy in
            // hero zone B throws first at rt 151, unbuffed.)
            // Its areaPlacedOn stays -1 (CreateTower's Tower.set_AreaPlacedOn files it in
            // Map.areaTowers under -1, VERIFIED-DECOMP TowerManager.CreateTower @0x180e3b390 /
            // Map.TowerAreaChanged @0x180f605d0), so Map.RotateArea never carries it (recordings
            // map_geared_farm_200_r40: the forced BananaFarm on the gear stays put; hero_maps/
            // map_geared_churchill_l10_r40, the forced Churchill). RRBTD6_NO_FORCEDNOAREA: the
            // area under it, as before.
            let id = g.towers[t].id;
            if env_flag!("RRBTD6_NO_FORCEDNOAREA") {
                g.area_of.remove(&id);
            } else {
                g.area_of.insert(id, -1);
                g.logic_forced_still(t);
            }
        }
        // (P-HELIGROUNDED: the recorder's game is a loaded save.)
        let id = g.towers[t].id;
        g.grounded_air.insert(id);
        // (P-DRONEAREA: Etienne's first drone is made with him. RRBTD6_NO_DRONEAREA.)
        if !env_flag!("RRBTD6_NO_DRONEAREA") {
            let own: Vec<u64> = g.towers.iter().filter(|x| x.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.drone.is_some())).map(|x| x.id).collect();
            for d in own {
                g.grounded_air.insert(d);
                if let Some(&a) = g.area_of.get(&id) {
                    g.area_of.insert(d, a);
                }
            }
        }
        // (A hero keeps the level 1 it is placed at.)
        if g.hero_def(def).is_none() {
            g.towers[t].tiers = [tiers[0], tiers[1], tiers[2]];
            // (Display only: a tower made upgraded shows no placement clip, as after an upgrade; real captures vb_*, 58.2: 60 of 62 upgraded
            // scenes, all but the Beast Handler's; and the Mermonkey's three, whose idle starts 59 steps in, at the placement's end.)
            if tiers.iter().any(|&x| x > 0) && !matches!(g.tower_defs[def].0.as_str(), "BeastHandler" | "Mermonkey") {
                g.towers[t].show = Some((g.upgrade_show(t), crate::anim::NEW_DISPLAY));
            }
            // (CreateTowerAt makes it at this tier: TowerPlacedTrigger.OnTowerCreated sees
            // these tiers; place_at saw the base tier. Recording
            // mapmech_luminouscove_cave_clicks_first_r40: the third tier-5 Mermonkey at 1320
            // readies the door, tapped at 2100.)
            g.logic_tower_placed(t);
        }
        // (Made at this tier in one go: the base tier's shuffles didn't happen.)
        g.synced = rng_before;
        // (Its drones' DroneIdle.Initialise draws stand: made with the tower.)
        // VERIFIED-DECOMP P-DRONEPROCESS: DroneSupport.Process (@0x180d1f650) spawns the drones
        // (SpawnDrones, each DroneIdle.Initialise drawing Next(idleMin, idleMax)) while
        // spawnAndUpdateDrones is set, so a tower made before the first frame draws them in
        // its own turn of that frame's process list, after the towers made before it
        // (recording rt_0058: Etienne, placed last, has R r 120 300 twice after the Alchemist's
        // and the Spike Factory's frame-1 draws; the clone drew them at placement). The
        // draw is in `towers_phase`, at the parent's first turn. RRBTD6_NO_DRONEPROCESS.
        let tid = g.towers[t].id;
        // SECTION: drones and first shots of the start towers
        for d in 0..g.towers.len() {
            let Some(ds) = g.towers[d].sub.as_ref().filter(|s| s.parent == tid).and_then(|s| s.spec.drone.clone()) else { continue };
            if !env_flag!("RRBTD6_NO_DRONEPROCESS") {
                if let Some(a) = g.towers[d].air.as_mut() {
                    a.drone.idle_pending = true;
                    g.drone_idle_pending = true;
                }
                continue;
            }
            let cur = g.synced_range(ds.idle_min, ds.idle_max);
            if let Some(a) = g.towers[d].air.as_mut() {
                a.drone.cur_idle = cur;
            }
        }
        g.towers[t].randpos.clear();
        g.towers[t].track_sets.clear();
        g.towers[t].pre_crit.clear();
        g.towers[t].temp_crit.clear();
        g.towers[t].crit_rolled = false;
        g.crit_preroll(t);
        g.random_pos_init(t);
        g.spirit_init(t);
        // (The tier's permanent sub-towers, as an upgrade makes them: Lord Phoenix. Not a hero:
        // placed at its level, place_at made its pets, and another sync would count as a level-up
        // for his drones' DroneSupport.SyncMutators (P-SYNCFROM); recording etienne_l03_mk,
        // EmpoweredHeroes puts him at 3 as he is made and his pets' darts keep Range:Etienne.)
        if g.hero_def(def).is_none() {
            g.sync_pets(t);
        }
        // SwitchTargetSupplierOnUpgrade.Attatched (VERIFIED-DISASM @0x180d9e5b0) runs when the behaviour
        // is attached, so made at the tier it sets the target too (recording sniper_250: Elite).
        // (Tower.UpdateTargetType: made with no target type, it takes the model's first.)
        if let Some(&m) = g.target_modes(t).first() {
            g.towers[t].target = m;
        }
        // MonkeyTemple.OnTowerCreated -> ActOnSacrifice (VERIFIED-DECOMP @0x180d3e140):
        // lastSacrificed = now, so CanFire (@0x180d3f010) holds its weapons weaponDelay frames
        // (recording super_400: the Sun Temple's first shot at rt 224).
        // (lastSacrificed is Simulation.time as the tower is made: 0 here, before the first
        // frame; the clone's mute counts from the frame it is placed in, so take that off.)
        // A tower made at a temple tier presets its sacrifice worth (OnTowerCreated, see
        // temple_created) instead of consuming towers in range.
        g.temple_created(t);
        if let Some(d) = g.tier(t).and_then(|x| x.temple.as_ref()).map(|tp| tp.delay) {
            // (The recording's first frame number is Simulation.time then: F 16 at rt 1.)
            let made_at = first_time.unwrap_or(1) - frames.first().map_or(1, |f| f.0 as i64);
            g.towers[t].mute = g.towers[t].mute.dmax(d * FPS - made_at as f32);
        }
        if let Some(m) = g.tier(t).and_then(|x| x.switch_target.as_deref()).and_then(TargetMode::parse) {
            g.towers[t].target = m;
        }
        // InputManager.CreateTowerAt as SimRecorder calls it leaves Tower.worth at 0
        // (logged); bought upgrades add to it.
        g.towers[t].invested = 0.0;
    };
    // Scenario tower k -> the clone tower made for it (a refused one makes none, so
    // counting placed towers would be off: more_combo4/cmb2059, "# refused 1" before
    // Etienne's "# herolevel 2").
    let mut placed_of: Vec<Option<usize>> = vec![None; towers.len()];
    for ti in 0..towers.len() {
        // DBGCANPLACE: what our own placement rule says of each start tower's spot, against the game's answer: only a `# checked` tower was
        // asked about (the others are put down with ignorePlacementChecks), and a hero is also refused when it isn't the profile's
        // (TowerInventory.HasInventory, InputManager.CreateTowerAt 58.2 @0x1812c1180: rosalia_l20_tier_price).
        if !late.iter().any(|l| l.0 == ti) && env_flag!("DBGCANPLACE") {
            let (id, x, y) = &towers[ti];
            let (base, tiers) = id.split_once('-').unwrap_or((id.as_str(), ""));
            if let Some(def) = g.tower_defs.iter().position(|(n, _)| n == base) {
                let mut at = [0u8; 3];
                at.iter_mut().zip(tiers.bytes().filter(u8::is_ascii_digit)).for_each(|(a, b)| *a = b - b'0');
                let game = match (checked.contains(&ti), refused.contains(&ti)) {
                    (false, _) => "not asked",
                    (_, true) if g.hero_def(def).is_some() => "refused (a hero)",
                    (_, true) => "refused",
                    _ => "placed",
                };
                eprintln!("DBGCANPLACE {ti} {id} at {x},{y}: ours {} game {game}", if g.can_place_tiered(def, at, [*x, -*y]) { "takes" } else { "refuses" });
            }
        }
        if !late.iter().any(|l| l.0 == ti) && !refused.contains(&ti) {
            place_tower(&mut g, ti);
            placed_of[ti] = g.towers.iter().rposition(|t| t.sub.is_none());
        }
    }
    // (Their ids: the indices may move before the settings below.)
    let placed_id: Vec<Option<u64>> = placed_of.iter().map(|i| i.map(|i| g.towers[i].id)).collect();
    // The recorder places the towers at 1e6 lives and sets `# lives` afterwards, so the Druid's pierce per life gained
    // counts from 1e6: cov_boss_lych_t2, phayze_t5, vortex_t4, vines of 9999998 while the lives rise from 100000.
    if start_lives.is_some() && !env_flag!("RRBTD6_NO_RECPLACEDLIVES") {
        g.placed_lives = Some(1_000_000);
    }
    // The game's own starting cash, so the clone's cash compares to the F lines' exactly
    // (RRBTD6_REC_CASH; at 1e9 a double can't hold 0.2-dollar pops exactly).
    if let Some(c) = first_cash.filter(|c| *c > 0.0) {
        g.cash = c;
    }
    let mut coop_why = coop.start(&mut g, &data, &towers, &placed_of);
    // (P-LEVELATTACKS: the Attacks the levels add, made after every tower's own.)
    let mut level_attacks: Vec<(u64, String)> = Vec::new();
    let mut levelled: Vec<u64> = Vec::new();
    // (P-LEVELABILPLACE: the Attacks of the abilities they add: (tower, ability, attack).)
    let mut level_abils: Vec<(u64, String, String)> = Vec::new();
    let abil_attacks = |g: &Game, t: usize| -> Vec<(String, String)> {
        g.tier(t).map_or(Vec::new(), |x| x.abilities.iter().flat_map(|a| a.activate.iter().flat_map(|v| v.attacks.iter()).map(move |at| (a.name.to_string(), at.model_name.to_string()))).collect())
    };
    for &(k, level, xp) in &hero_levels {
        let t = placed_of.get(k).copied().flatten().unwrap_or_else(|| panic!("# herolevel {k}: scenario tower {k} wasn't placed at the start"));
        // (Hero.UpgradeToLevel, VERIFIED-DECOMP @0x180d2eec0: no level to gain, the model stays
        // and nothing is upgraded; recording etienne_l03_mk, EmpoweredHeroes already put him at 3,
        // so his drones aren't synced again and keep Range:Etienne (darts 32 frames).)
        if g.towers[t].tiers[0] == level {
            continue;
        }
        let had: Vec<String> = g.tier(t).map_or(Vec::new(), |x| x.attacks.iter().map(|a| a.model_name.clone()).collect());
        let before = g.ability_snapshot(t);
        let had_attacks = g.attack_names(t);
        let had_abils = abil_attacks(&g, t);
        // SECTION: hero levels, target settings
        let old = g.towers[t].tiers[0];
        g.towers[t].tiers[0] = level;
        g.drone_modes_attached(t, old);
        // (P-ZONELATEPOP's order: as the level-up in play. cov_pair_052: Churchill's machine gun is newer than the Ice Monkey's zone.)
        g.note_attacks_made(t, &had_attacks);
        g.towers[t].xp = xp;
        levelled.push(g.towers[t].id);
        level_attacks.extend(g.tier(t).into_iter().flat_map(|x| x.attacks.iter()).filter(|a| !had.contains(&a.model_name)).map(|a| (g.towers[t].id, a.model_name.clone())));
        level_abils.extend(abil_attacks(&g, t).into_iter().filter(|x| !had_abils.contains(x)).map(|x| (g.towers[t].id, x.0, x.1)));
        // (Hero.UpgradeToLevel fires OnTowerUpgraded: Geraldo's shop unlocks at the start round.)
        // P-RECNORESTOCK (harness, VERIFIED-RECORDING): in a take whose first frame is the simulation's first, the recorder's levels
        // don't restock the shop: all ten *_paragon_totem2_r40 of 58.2 that open so are refused the second totem of one in stock; the
        // four that open later (ace, bomb, dart, tack) buy it. RRBTD6_NO_RECNORESTOCK.
        g.geraldo_unlock_items(t, g.round as i32, !opens_at_one || env_flag!("RRBTD6_NO_RECNORESTOCK"));
        g.init_point(t);
        g.init_air(t);
        g.hero_carry_abilities(t, &before);
        g.sync_abilities(t);
        // (Harness, the order of the ability bar: SimRecorder gives the levels after every start tower stands, so the hero's
        // abilities are made after the towers'; AbilityMenu.RebuildAbilities @0x180eb1da0 leaves equal FrameAdded in
        // GetAllAbilities' order, the order they were made. Real shot_adoras_temple_dark2 900: the two Super Monkeys' buttons,
        // then Adora's. Step 1 here, 0 for the towers (below). RRBTD6_NO_RECABILORDER.)
        if g.sim_elapsed == 0 && !env_flag!("RRBTD6_NO_RECABILORDER") {
            let mine: Vec<(String, u64)> = g.tier(t).map_or(Vec::new(), |x| x.abilities.iter().map(|a| (a.added_as().clone(), 1)).collect());
            g.towers[t].ability_added = mine;
        }
        // (P-DRONEPROCESS: a drone the new level adds is spawned by DroneSupport.Process too.)
        g.defer_drone_idle = !env_flag!("RRBTD6_NO_DRONEPROCESS");
        g.sync_pets(t);
        g.defer_drone_idle = false;
        // (P-UAVRESYNC: before the first frame no drone exists yet; DroneSupport.Process spawns them
        // all at the new level, so their first sync is a spawn: sync_from 0.)
        if !env_flag!("RRBTD6_NO_UAVRESYNC") {
            let id = g.towers[t].id;
            for o in g.towers.iter_mut() {
                if o.sub.as_ref().is_some_and(|s| s.pet && s.parent == id) {
                    if let Some(a) = o.air.as_mut() {
                        a.drone.sync_from = 0;
                    }
                }
            }
        }
        // VERIFIED-DECOMP P-HEROLEVELRANDPOS: the new level's model is the tower's model before the
        // first frame, and RandomPosition reshuffles its offsets for a new model then
        // (UpdatedModel), with the set-up draws: recording brickell_l07_r40, 230 `m 230` set-up
        // draws, the level-7 sea mines' list; rt_0006 etc. (Brickell 7+ among other towers) had the
        // clone 230 draws behind as frame 1 began, its shuffle waiting for her first turn.
        // RRBTD6_NO_HEROLEVELRANDPOS.
        if !env_flag!("RRBTD6_NO_HEROLEVELRANDPOS") {
            g.random_pos_init(t);
        }
    }
    // (The ability bar's order, as above: a tower that stands with abilities had them before a hero's level gave any.)
    if g.sim_elapsed == 0 && !hero_levels.is_empty() && !env_flag!("RRBTD6_NO_RECABILORDER") {
        for t in 0..g.towers.len() {
            if g.towers[t].ability_added.is_empty() {
                let had: Vec<(String, u64)> = g.tier(t).map_or(Vec::new(), |x| x.abilities.iter().map(|a| (a.added_as().clone(), 0)).collect());
                g.towers[t].ability_added = had;
            }
        }
    }
    g.pets_respot();
    // The late towers placed so far: (tower id, recorded index).
    let mut late_ids: Vec<(u64, usize)> = Vec::new();
    // P-TOWERNUMBERS (harness): the recorder's tower numbers (`# upgrade`, `# sell`, `# tability`) go by the game's own list, where the last
    // tower takes the place of one that goes, a sentry too. The TD lines give that list. Recordings exam_a_028 rt 107026 (upgrade 5 is the Super
    // Monkey, which had moved ahead of the Tack Shooter in a gone sentry's place) and exam_a_014 rt 117513 (4 is the Ice Monkey after one
    // sale). Without TD lines, or with other towers beside the start ones in the first frame: as before. RRBTD6_NO_TOWERNUMBERS.
    let start_ids: Vec<u64> = placed_id.iter().flatten().copied().collect();
    let numbered = !td_lists.is_empty() && !env_flag!("RRBTD6_NO_TOWERNUMBERS") && td_lists[0].0 == 0 && td_lists[0].1.len() == start_ids.len();
    if numbered {
        let mut ids = td_lists[0].1.clone();
        ids.sort_unstable();
        td_ids.extend(ids.into_iter().zip(start_ids));
    }
    // The scenario's settings of recorded tower `k`, whose index among the clone's is `n`: at the
    // start, or as a late one ("# place") is placed.
    let settings = |g: &mut Game, k: usize, n: usize| {
        let Some(t) = g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(n).map(|(i, _)| i) else {
            panic!("settings for tower {k}, which isn't placed");
        };
        for (_, name) in targets.iter().filter(|x| x.0 == k) {
            g.set_target(t, recorded_target(name));
        }
        // (TargetSelectedPoint.SetTargetPosition; game y flipped. SimRecorder.SetPoint runs for the
        // start towers and after an upgrade, not when a late tower is placed: that one keeps the
        // game's own point till then, recording mapmech_frozenover_mortar_late_r5.)
        for (_, q) in points.iter().filter(|x| x.0 == k && !late.iter().any(|l| l.0 == k)) {
            g.towers[t].point = Some(*q);
        }
        if camos.contains(&k) {
            g.towers[t].camo_prio = true;
        }
        if bounty.contains(&k) {
            g.towers[t].marked_prio = true;
        }
        if flips.contains(&k) {
            g.towers[t].flip = true;
        }
    };
    {
        let mut ks: Vec<usize> = targets.iter().map(|x| x.0).chain(points.iter().map(|x| x.0)).chain(camos.iter().copied()).chain(bounty.iter().copied()).chain(flips.iter().copied()).collect();
        ks.sort_unstable();
        ks.dedup();
        // P-SPECSETTINGS (harness): SimRecorder applies spec k's target/camo/flip/point to spec k's own
        // tower (Recorder.SpecTower, SpecIds since 2026-12-08) and to none when the game refused it, so
        // the clone's start tower k is the one placed for spec k, not the k-th placed one: with a refused
        // or late tower before it, that was the next spec's tower (cov_target_4, "# refused 0": the
        // settings for tower 5 of 5 placed panicked). RRBTD6_NO_SPECSETTINGS: the k-th placed tower.
        let spec_n = |g: &Game, k: usize| -> Option<usize> {
            let id = placed_id.get(k).copied().flatten()?;
            g.towers.iter().filter(|t| t.sub.is_none()).position(|t| t.id == id)
        };
        let old = env_flag!("RRBTD6_NO_SPECSETTINGS");
        for k in ks {
            if late.iter().any(|l| l.0 == k) {
                continue;
            }
            if old {
                settings(&mut g, k, k);
            } else if refused.contains(&k) {
                continue;
            } else {
                let n = spec_n(&g, k).unwrap_or_else(|| panic!("settings for tower {k}, which isn't placed"));
                settings(&mut g, k, n);
            }
        }
    }
    // (A custom map's start towers: SimRecorder places them 1 s after PropManager.CreateProps,
    // so its prop areas are in first; the old "towers before props" harness rule P-CMPROPSELL
    // is gone with those recordings, research/dumps/recordings/_old_props.)
    g.round = meta.get("round").and_then(|r| r.parse::<usize>().ok()).unwrap_or(1) - 1;
    g.logic_round_set();
    // (P-LEASHRETRY: the game makes a handler's pets in its first frame, after the round is set, so one that finds its
    // spot only now is still made in slot order, ahead of its handler's second: rt_0166, pets 1132, 1161, 1189, 1218.)
    let made_from = g.towers.len();
    g.leash_make_missing();
    for k in made_from..g.towers.len() {
        let Some(s) = g.towers[k].sub.as_ref() else { continue };
        let (parent, pid) = (s.parent, s.spec.id.clone());
        let slots: Vec<String> = g.towers.iter().position(|o| o.id == parent).and_then(|t| g.tier(t)).map(|x| x.pets.iter().map(|p| p.id.clone()).collect()).unwrap_or_default();
        let slot = |id: &str| slots.iter().position(|x| x == id);
        let at = (0..k).find(|&i| g.towers[i].sub.as_ref().is_some_and(|o| o.pet && o.parent == parent && slot(&o.spec.id) > slot(&pid)));
        if let Some(at) = at {
            let tw = g.towers.remove(k);
            g.towers.insert(at, tw);
            for i in at + 1..=k {
                let (a, b) = (g.towers[i - 1].id, g.towers[i].id);
                g.towers[i - 1].id = b;
                g.towers[i].id = a;
            }
        }
    }
    // (SimRecorder sets the round after placing the towers: TargetTrack.OnRoundSet generates the
    // Necromancer's track points; recording wizard_paragon_mk rt 57, the 0-0-5's first wave.)
    for tw in &mut g.towers {
        tw.necro_points = true;
    }
    // P-RECENDROUND (harness): the spawner's end round (0-based, Simulation.GetEndRound) the recorder set: a boss event's 139 where
    // Medium alone has 59 (cov_bosses: lives 0 as round 60 ended with the tier-2 boss out). RRBTD6_NO_RECENDROUND.
    // (Only a later one: an Apopalypse's header has its difficulty's 59, save_apop_fortified_mid plays from 63.)
    if let Some(e) = end_round.filter(|e| e + 1 > g.end_round && !env_flag!("RRBTD6_NO_RECENDROUND")) {
        g.end_round = e + 1;
    }
    // (Past the mode's last round the game plays on as freeplay: SetRound(89) on Hard.)
    if g.round >= g.end_round {
        g.freeplay = true;
        g.past_end_win = true;
    }
    // P-STARTCLOCK (harness): the clock is set before the round starts too, for P-EMITABS's f32 sum
    // (recording types_t44/ace_003_t44, started 19 frames in: 1010.00006 + 19 rounds to 1029, its Zebra
    // comes on frame 1010, 1011 in those started 4 in). RRBTD6_NO_STARTCLOCK.
    if let (Some(t0), Some((rt0, _, _)), false) = (first_time, frames.first(), env_flag!("RRBTD6_NO_STARTCLOCK")) {
        // SECTION: clocks at the recording's start
        g.sim_elapsed = (t0 - rt0).dmax(0) as u64;
    }
    g.start_round();
    // The game's frame count when the recording starts (its flush every 60 frames keys off it).
    if let (Some(t0), Some((rt0, _, _))) = (first_time, frames.first()) {
        g.sim_elapsed = (t0 - rt0).dmax(0) as u64;
    }
    // P-SETUPSHRED (harness; VERIFIED-DECOMP Bloonscrapper.Process 58.2 @0x18102c820 -> UpdateProjectile @0x18102d200 whenever it has none): the
    // towers' turns run between placing and the round's start too, so the standing shredHit projectile is made before any shot and
    // is first in the projectile list, with the first pooled object. Recording cov_bosses/cov_boss_bloonarius_t3: PL "151 490 498 ..."
    // on the first frame, 151 the Bloonscrapper 5-0-1's; ours was ninth, and other objects were used again from rt 609 on.
    // RRBTD6_NO_SETUPSHRED.
    // (With its buffs, P-SHREDPIERCE: recordings rt_0017, rt_0664, rt_0683, cmb0753 have it at pierce 3 on frame 1.)
    if g.sim_elapsed > 0 && !env_flag!("RRBTD6_NO_SETUPSHRED") {
        let models: Vec<_> = (0..g.towers.len()).filter_map(|t| g.scrapper_model(t).map(|m| (t, m))).collect();
        if !models.is_empty() {
            let now = g.compute_buffs();
            let kept = std::mem::replace(&mut g.buffs, now);
            for (t, m) in models {
                g.scrap_make_proj(t, &m);
            }
            g.buffs = kept;
        }
    }
    if !env_flag!("RRBTD6_NO_LEVELLISTS") && !env_flag!("RRBTD6_NO_LEVELATTACKS") {
        // (Only with a later tower to wait for: the last one's new attacks act in its own turn, its lists just
        // before them. Recordings hero_maps9/map_carved_obyn_l10_r40, update58/hr_obyngreenfoot_quad_l15 rt 1.)
        let last = g.towers.iter().rev().find(|x| x.sub.is_none()).map(|x| x.id);
        // P-TWOLEVELLED (harness): with two levelled heroes the last one waits as well, behind the other's new attacks.
        // Recordings _toplevel/rt_0242 (Silas, Obyn), rt_0163, rt_0525, rt_0527 rt 1. RRBTD6_NO_TWOLEVELLED.
        let both = levelled.len() > 1 && !env_flag!("RRBTD6_NO_TWOLEVELLED");
        g.level_supports = levelled.clone();
        g.level_stamp = (g.sim_elapsed + 1) * 4;
        if both && !env_flag!("RRBTD6_NO_LEVELORDER") {
            g.level_first = levelled.clone();
        }
        g.level_late = levelled.iter().copied().filter(|id| both || Some(*id) != last).collect();
    }
    // P-LEVELABILPLACE (harness; as P-LEVELATTACKS, VERIFIED-DECOMP P-ABILATTACKPLACE: an ability's Attacks take their place in the process list as
    // they are made): the levels are given after every tower is placed, so an ability's Attacks a level adds act after the later towers' own.
    // Recording diamondback_defence_normal_t4 rt 1703 and nine more frames (P lines): the Ninja's eight, there from the start, then Ezili's
    // Heartstopper pulse, then the Ninja Paragon's newer weapons. RRBTD6_NO_LEVELABILPLACE.
    if env_flag!("RRBTD6_NO_LEVELABILPLACE") {
        level_abils.clear();
    }
    if !(level_attacks.is_empty() && level_abils.is_empty()) && !env_flag!("RRBTD6_NO_LEVELATTACKS") {
        let s = (g.sim_elapsed + 1) * 4;
        for t in 0..g.towers.len() {
            if g.towers[t].sub.is_some() {
                continue;
            }
            let names: Vec<String> = g.tier(t).map_or(Vec::new(), |x| x.attacks.iter().map(|a| a.model_name.clone()).collect());
            let id = g.towers[t].id;
            for n in names {
                let late = level_attacks.iter().any(|(i, m)| *i == id && *m == n);
                // (P-LEVELORDER: the first levelled hero's before the second's; stamps are 4 a frame. The last one's is `s`: later
                // would be after the first frame's bloons, rt_0192 rt 221, Churchill's machine gun on a Pink that hasn't moved yet.)
                let last = g.level_first.len().saturating_sub(1).min(2) as u64;
                let nth = g.level_first.iter().position(|x| *x == id).unwrap_or(0).min(2) as u64;
                g.towers[t].attack_born.insert(n, if late { s - (last - nth) } else { s - 1 - last });
            }
            for (_, ability, attack) in level_abils.iter().filter(|x| x.0 == id) {
                let last = g.level_first.len().saturating_sub(1).min(2) as u64;
                let nth = g.level_first.iter().position(|x| *x == id).unwrap_or(0).min(2) as u64;
                g.towers[t].ability_born.push((ability.as_str().into(), attack.as_str().into(), s - (last - nth)));
            }
        }
    }
    // VERIFIED-DECOMP P-BOSSBORN: RotateToTarget.ApplyRotation (58.1 @0x181111150; @0x18110ce60 in
    // the build installed 2026-12-08) aims at Target.get_Position (2026-12-08 build @0x180d06c40 ->
    // Target.GetPosition @0x180d063e0: the bloon's live Position + bloonTargetOffset), so a tower aims at the boss
    // where it is when its Attack processes; the process list runs in creation order and the
    // towers (with their Attacks) are made before the round starts and BossBloonManager makes
    // the boss (recordings boss_bloonarius_super_300 / dart_204: tower 393, boss 418/416; the
    // first throws at the boss, rt 266 / 358, turn to 18.973278 / 26.427296, the boss's spot
    // before that frame's move, -108.08 / -105.97). The harness starts the round (and makes the
    // boss) before it sets the clock, so the boss's stamp (0) read as older than the towers'
    // Attacks (stamped at their first run, the first step's (clock + 1) x 4) and it moved ahead
    // of them (process_bloons_before). Give it that first step's stamp: a tie isn't older.
    // RRBTD6_NO_BOSSBORN.
    if !env_flag!("RRBTD6_NO_BOSSBORN") {
        let s = (g.sim_elapsed + 1) * 4;
        for b in g.bloons.iter_mut().filter(|b| b.spawn_round == u32::MAX) {
            b.born = b.born.max(s);
        }
    }
    if verbose {
        eprintln!("    clone track ends (spawnDist, leakDist): {:?}, lengths {:?}", g.track_ends, g.tracks.iter().map(|t| t.length()).collect::<Vec<_>>());
    }
    let mut frames_diff = 0usize;
    let mut first_diff: Option<(i64, Vec<(String, u32)>, Vec<(String, u32)>)> = None;
    // Throw frames per (tower order, weapon index): game and clone.
    let mut game_ids: Vec<u64> = Vec::new();
    let mut throws_game: std::collections::BTreeMap<(usize, usize), Vec<i64>> = Default::default();
    let mut throws_clone: std::collections::BTreeMap<(usize, usize), Vec<i64>> = Default::default();
    let mut morphed_before: std::collections::HashSet<u64> = Default::default();
    let mut clone_ids: Vec<u64> = Vec::new();
    let mut time_off: Option<(i64, i64, u64)> = None;
    let mut idled = false;
    let (mut lists_diff, mut first_list): (usize, Option<(i64, Vec<(String, f32)>, Vec<(String, f32)>)>) = (0, None);
    let (mut places_diff, mut first_place): (usize, Option<(i64, Vec<(u8, u32, u32)>, Vec<(u8, u32, u32)>)>) = (0, None);
    let (mut state_diff, mut first_state): (usize, Option<(i64, String)>) = (0, None);
    if degrees.is_empty() && (path.contains("_paragon_inv") || path.contains("_paragon_auto_hi")) {
        degrees.extend(frames.iter().position(|f| f.0 == 89).map(|i| (i + 1, None)));
    }
    let freeplay_until = freeplay_from.map(|n| (n + 1..frames.len()).find(|&i| frames[i].0 != frames[i - 1].0).unwrap_or(frames.len()));
    // (P-DEFEATCHOICE: after either button nothing starts until the round's time moves again.)
    let defeat_until = defeat_choice.map(|(n, _)| (n + 1..frames.len()).find(|&i| frames[i].0 != frames[i - 1].0).unwrap_or(frames.len()));
    let freeplay_hold = |fi: usize| freeplay_from.zip(freeplay_until).is_some_and(|(a, b)| (a..b).contains(&fi))
        || defeat_choice.zip(defeat_until).is_some_and(|((a, _), b)| (a..b).contains(&fi));
    for (fi, (rt, bloons, weapons)) in frames.iter().enumerate() {
        // (Here, and not after the step: all that belongs to the frame before is done.)
        if let Some(l) = lent.as_ref().filter(|_| fi > 0) { g = l.lend(g)?; }
        if let Some((_, restart)) = defeat_choice.filter(|c| c.0 == fi) {
            match &g_restart {
                Some(f0) if restart => g = f0.clone(),
                _ => g.continue_after_defeat(),
            }
            idled = false;
        }
        if cont_fi == Some(fi) {
            match (&g_fresh, &last_save) {
                (Some(f0), Some((s, t, rc))) => {
                    let mut ng = f0.clone();
                    if let Err(e) = crate::saved_games::restore(&mut ng, s) {
                        eprintln!("    save_continue: restore failed: {e}");
                    }
                    if verbose || std::env::var("RRBTD6_SAVECMP").is_ok() {
                        eprintln!("    save_continue at frame {fi}: restored round {} cash {} lives {} towers {} (saved at time {t} rt {rc}); game F time {} rt {rt}", ng.round, ng.cash, ng.lives, ng.towers.iter().filter(|t| t.sub.is_none()).count(), times[fi]);
                    }
                    g = ng;
                    // (SimRecorder's `# save_start_round`: StartRound as the loaded game opens.)
                    // P-SAVESTARTIDLE (harness): the loaded game's first frame is the between-rounds
                    // frame (roundTime repeats), the round's first bloon the frame after, as without
                    // the exit: recording _save/save_boss_bloonarius, Black 2716 at rt 2085 after the
                    // continue (and 2632 at 2085 before the exit); starting the round as the save
                    // loads sent it at 2084. RRBTD6_NO_SAVESTARTIDLE.
                    // Only in a boss game: the other _save recordings start it as the save loads
                    // (save_basic_mid's Yellow 930 at rt 375, not 376; 20 of 20 on 2026-12-23).
                    if save_start_round && g.boss_game.is_some() && !env_flag!("RRBTD6_NO_SAVESTARTIDLE") {
                        // (Not idled yet: the loop idles this frame and starts the round at the next.)
                        idled = false;
                    } else if save_start_round {
                        g.start_round();
                        idled = false;
                    }
                }
                _ => eprintln!("    save_continue at frame {fi}: no clone save to load"),
            }
        }
        // SECTION: each frame, before the step: towers placed late, upgrades, sales
        for &(k, at) in &late {
            // (A checked placement the game refused: "# refused k", no tower.)
            if at == fi && !refused.contains(&k) {
                coop.place(&mut g, k, |g| place_tower(g, k));
                let n = g.towers.iter().filter(|t| t.sub.is_none()).count();
                if numbered {
                    // (Listed from the frame before the one it's written for: exam_a_014's Alchemist, 97064. Placed before that frame's step, so
                    // its id is older than those of the sub-towers made in it.)
                    let before = if fi < 2 { &[][..] } else { td_list(&td_lists, fi - 2) };
                    let new = (fi.saturating_sub(1)..fi + 2)
                        .find_map(|j| td_list(&td_lists, j).iter().filter(|x| !before.contains(x) && !td_ids.iter().any(|i| i.0 == **x)).min().copied());
                    if let (Some(x), Some(w)) = (new, g.towers.iter().filter(|t| t.sub.is_none()).nth(n - 1)) {
                        td_ids.push((x, w.id));
                    }
                }
                // P-LATENOSET (harness): the recorder sets target, camo, marked and hand of the start towers only (SimRecorder's loops over
                // specT, which a late one isn't in), so a late Dartling with `# target 2 Locked` stays on Normal: recording
                // unlock_switch_late_mk rt 504, its first throw goes straight ahead. RRBTD6_NO_LATENOSET: set as it is placed.
                if env_flag!("RRBTD6_NO_LATENOSET") {
                    settings(&mut g, k, n - 1);
                }
                if let Some(w) = g.towers.iter().filter(|t| t.sub.is_none()).nth(n - 1) {
                    late_ids.push((w.id, k));
                }
            }
        }
        // SimRecorder's `# ability N`: every ability, cooldown ignored, between recorded frames
        // N and N + 1 (Ability.Activate(true) on each).
        let mut paid = 0.0;
        for (n, &(k, path, at)) in upgrades.iter().chain(&upgrades_no).enumerate() {
            if at == fi {
                // (No such tower: a recording made when the game never placed it, e.g. the
                // recorder's "X-000" ids before 2026-12-08 (GetTowerFromId null); skip, not panic.)
                // (P-SELLLIST.)
                let listed = if numbered {
                    td_tower(&g, &td_lists, &td_ids, k, at)
                } else {
                    sell_list.get(k).and_then(|id| g.towers.iter().position(|t| t.id == *id))
                };
                let Some(t) = listed.or_else(|| g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(k).map(|(i, _)| i)) else {
                    if verbose {
                        eprintln!("    upgrade tower {k} path {path} at frame {fi}: no tower {k}");
                    }
                    continue;
                };
                coop.act(&mut g, t);
                let cash = g.cash;
                // P-RECSAMEFRAME (harness): the recorder tells a refused upgrade by the tower's model a frame later, so of several
                // bought for one tower in the same frame, one there was no cash for is written as done when another goes
                // through. Judged by the recording's own cash alone (never the clone's, so a wrong income still shows): what was
                // left didn't cover it, and the frame's drop is less than with it paid. Recording cov_economy/cov_cash_01
                // rt 50453: 3232 -> 2582, the Farm's x-3-x (3650) refused, two of the bottom path (650) bought.
                // RRBTD6_NO_RECSAMEFRAME.
                let (before, after) = (fi.checked_sub(1).and_then(|f| stats[f].0), stats[fi].0);
                // P-RECREFUSED (harness): recordings made before 2026-12-23 write an upgrade the game refused as done. It wasn't
                // when the recording's own cash (never the clone's) takes less than half its cost over this frame and the two
                // after. Recording cmb1748 rt 1656: Beast Handler 4-0-2's top path (54000), 10000076 throughout.
                // RRBTD6_NO_RECREFUSED.
                // P-RECREFUSEDNEW (harness): not in a recording that has the game's refusals (`# upgrade_refused`, or `# seasonal_props`: recorded since 2026-12-24): there "upgrade" is one that
                // went through. Recording secret_vengeful_r60 frame 322: bought as the round's cash came, 99605140 -> 99607742.
                // RRBTD6_NO_RECREFUSEDNEW.
                let low = stats[fi..(fi + 3).min(stats.len())].iter().filter_map(|x| x.0).fold(f64::INFINITY, |m, c| m.min(c as f64));
                if path < 3 && upgrades.iter().filter(|u| u.2 + 3 > at && u.2 < at + 3).count() == 1 && low.is_finite() && !env_flag!("RRBTD6_NO_RECREFUSED")
                    && (!knows_refusals && upgrades_no.is_empty() || env_flag!("RRBTD6_NO_RECREFUSEDNEW"))
                    && g.next_upgrade(t, path).zip(before).is_some_and(|((_, cost), b): (_, f64)| b - low < cost as f64 * 0.5)
                    && !g.sandbox
                    // P-RECREFUSEDSALE (harness): not beside a sale, whose money hides the price. Recording exam_open/exam_a_032 rt 82286: the
                    // Engineer sold and the Spike Factory's 3-0-2 bought in one frame. RRBTD6_NO_RECREFUSEDSALE.
                    && (env_flag!("RRBTD6_NO_RECREFUSEDSALE") || !sells_in.iter().any(|x| x.1 + 1 >= at && x.1 < at + 3))
                {
                    if verbose {
                        eprintln!("    upgrade tower {k} path {path} at frame {fi}: refused, recorded cash {before:?} -> {after:?}");
                    }
                    continue;
                }
                if path < 3 && upgrades.iter().filter(|u| u.0 == k && u.2 == at).count() > 1 && !env_flag!("RRBTD6_NO_RECSAMEFRAME")
                    && g.next_upgrade(t, path).zip(before.zip(after)).is_some_and(|((_, cost), (b, a)): (_, (f64, f64))| cost > b - paid && b - a < paid + cost - 0.5)
                {
                    if verbose {
                        eprintln!("    upgrade tower {k} path {path} at frame {fi}: refused, recorded cash {before:?} -> {after:?}, {paid} spent");
                    }
                    continue;
                }
                // P-RECNOTREFUSED (harness): recordings of 2026-12-23 (before the game's own answer was read) also write an upgrade as refused
                // that went through a frame later. It did when the recording's own cash falls by its cost over this frame and the two
                // after. Recordings cmb0959 rt 1847 (Heli 0-1-1's bottom path, 10001904 -> 10001524), cmb0927 rt 1291. RRBTD6_NO_RECNOTREFUSED.
                // P-REFUSEDPAID (harness): less what the frame's other upgrades took. Recording exam_a_046 rt 30489: 541 -> 216, one of
                // two 325s bought. RRBTD6_NO_REFUSEDPAID.
                let spent = if env_flag!("RRBTD6_NO_REFUSEDPAID") { 0.0 } else { paid };
                if n >= upgrades.len() {
                    let bought = path < 3 && !env_flag!("RRBTD6_NO_RECNOTREFUSED")
                        && g.next_upgrade(t, path).zip(before).is_some_and(|((_, cost), b): (_, f64)| b - low - spent >= cost as f64 * 0.95 && b - low - spent <= cost as f64 * 1.05);
                    if verbose {
                        eprintln!("    upgrade tower {k} path {path} at frame {fi}: written as refused, bought {bought}");
                    }
                    if !bought {
                        g.coop_end_actor();
                        continue;
                    }
                }
                g.cash = 1e12;
                // Path 3 is the paragon's upgrade (its UpgradeModel.path; Tower.GetUpgrade).
                let tid = g.towers[t].id;
                let mut ok = if path == 3 || g.next_is_paragon(t, path) { g.buy_paragon(t, 0.0) } else { g.upgrade(t, path) };
                // P-RECPARAGON (harness): the line is written for an upgrade that happened, also with one of the three tier 5s
                // refused at the start (cov_bosses/cov_boss_bloonarius_elite_t5: no 0-0-5): another one stands in for it.
                if path == 3 && !ok && !env_flag!("RRBTD6_NO_RECPARAGON") {
                    let def = g.towers[t].def;
                    let kept: Vec<(u64, [u8; 3])> = g.towers.iter().filter(|w| w.def == def && w.sub.is_none() && w.paragon.is_none()).map(|w| (w.id, w.tiers)).collect();
                    // (On one it takes, so its own tier stays.)
                    let on = kept.iter().map(|k| k.0).find(|&id| id != tid).unwrap_or(tid);
                    if let Some(w) = g.towers.iter_mut().find(|w| w.id == on) {
                        w.tiers = [5; 3];
                    }
                    ok = g.buy_paragon(t, 0.0);
                    // (Its own tiers back either way: a sacrificed tower still acts in the next frame, cov_boss_bloonarius_elite_t5
                    // rt 11, the 0-5-0's Spike Storm.)
                    for (id, tiers) in kept {
                        if let Some(w) = g.towers.iter_mut().find(|w| w.id == id && (!ok || w.id != tid)) {
                            w.tiers = tiers;
                        }
                    }
                }
                if let Some(&(_, spec)) = late_ids.iter().find(|x| x.0 == tid) {
                    for (_, q) in points.iter().filter(|x| x.0 == spec) {
                        if let Some(w) = g.towers.iter_mut().find(|w| w.id == tid) {
                            w.point = Some(*q);
                        }
                    }
                }
                // What it cost comes off the clone's cash as off the game's (the F lines'
                // cash: recording village_002_std's discounted Dart upgrades).
                paid += 1e12 - g.cash;
                g.cash = cash - (1e12 - g.cash);
                g.coop_end_actor();
                if verbose {
                    eprintln!("    upgrade tower {k} path {path} at frame {fi}: {ok}, tiers {:?}, paragon {:?}", g.towers[t].tiers, g.towers[t].paragon.as_ref().map(|p| p.0));
                }
            }
        }
        // SECTION: each frame, before the step: merges, Corvus's mana
        // (The frame before's mana, after its abilities and before this frame's presses.)
        if let (Some(m), None, true) = (fi.checked_sub(1).and_then(|k| manas[k]), first_mana, fi > 0) {
            if m != g.corvus_first_mana() {
                first_mana = Some((times[fi - 1], m, g.corvus_first_mana()));
            }
        }
        for &(k, into, slot, at) in &merges_in {
            if at == fi {
                let nth = |g: &Game, k: usize| g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(k).map(|(i, _)| i);
                let ok = match (nth(&g, k), nth(&g, into)) {
                    (Some(a), Some(b)) => g.merge_beast(a, slot, b),
                    _ => false,
                };
                if verbose {
                    eprintln!("    merge tower {k} slot {slot} into {into} at frame {fi}: {ok}");
                }
            }
        }
        // P-SELLLIST (harness): the recorder's tower numbers go by the game's own list, where the last one takes a sold one's place
        // (its W lines' order). Recording test_multi_sell: 0 sold, then 2 is the third placed, not the fourth. RRBTD6_NO_SELLLIST.
        if sells_in.len() > 1 && !env_flag!("RRBTD6_NO_SELLLIST") {
            while let Some(i) = sell_list.iter().position(|id| !g.towers.iter().any(|t| t.id == *id)) {
                sell_list.swap_remove(i);
            }
            for t in g.towers.iter().filter(|t| t.sub.is_none()) {
                if !sell_list.contains(&t.id) {
                    sell_list.push(t.id);
                }
            }
        }
        coop.sends(&mut g, fi);
        pointer.play(&mut g, fi, &data, verbose);
        for (k, _, mode) in sets.iter().filter(|x| x.1 == fi) {
            // P-RECLATESETS (harness): a tower placed during the match ("# place") has its settings changed too. Recordings
            // sniper_paragon_target_close / _strong: the 0-0-0 and 2-0-5 of frame 80 go on S.P.I.D.E.R. targeting at 120. RRBTD6_NO_RECLATESETS.
            let later = || late_ids.iter().find(|l| l.1 == *k && !env_flag!("RRBTD6_NO_RECLATESETS")).map(|l| l.0);
            let Some(t) = placed_id.get(*k).copied().flatten().or_else(later).and_then(|id| g.towers.iter().position(|t| t.id == id)) else { continue };
            match mode {
                Some(m) if m.starts_with("press:") => match &m[6..] {
                    "Recharge" => _ = g.recharge(t),
                    // (The spellbook, by CorvusSpellType; a cast that is not allowed does nothing, as the game.)
                    // RRBTD6_SKIPCAST=<spell> leaves out that spell's presses: a recording that then differs proves the game's
                    // cast went through. RRBTD6_CASTLOG=1 prints each cast's result and the mana.
                    b if b.starts_with("Spell:") => {
                        let spell: u8 = b[6..].parse().unwrap();
                        if std::env::var("RRBTD6_SKIPCAST").is_ok_and(|x| x == b[6..]) {
                            continue;
                        }
                        let id = g.towers[t].id;
                        let before = g.corvus.get(&id).map(|c| c.mana);
                        let ok = g.corvus_cast(t, spell);
                        if std::env::var_os("RRBTD6_CASTLOG").is_some() {
                            println!("CAST {fi} {spell} {ok} mana {before:?} {:?}", g.corvus.get(&id).map(|c| c.mana));
                        }
                    }
                    // (Scenario coordinates, y up in the game.)
                    b if b.starts_with("Jump:") => {
                        let v: Vec<f32> = b[5..].split(',').map(|x| x.parse().unwrap()).collect();
                        g.rosalia_jump_sim(t, [v[0], -v[1]]);
                    }
                    b if b.starts_with("Move:") || b.starts_with("MoveSecond:") => {
                        let (id, xy) = b.split_once(':').unwrap();
                        let v: Vec<f32> = xy.split(',').map(|x| x.parse().unwrap()).collect();
                        g.move_pet(t, (id == "MoveSecond") as usize, [v[0], -v[1]]);
                    }
                    "Deposit" => g.bank_deposit(t),
                    // (The other tower-menu buttons, by their TSMButton buttonId in ui/prefabs/TSMTheme*: the recorder sends each through
                    // PerformTsmThemeAction; here what our own panel's button does (main.rs, hud::Action).)
                    "Collect" => g.collect_bank(t),
                    "CollectAll" => (0..g.towers.len()).filter(|&o| g.towers[o].bank > 0.0).collect::<Vec<_>>().into_iter().for_each(|o| g.collect_bank(o)),
                    "Reverse" => g.reverse_air(t),
                    "ShortStance" | "LongStance" => _ = g.toggle_stance(t),
                    "SelectDefault" => g.default_point(t),
                    "ManualFire" | "AutoFire" => _ = g.tech_set_manual(t, &m[6..] == "ManualFire"),
                    "SetCamoOn" => g.towers[t].camo_prio = !g.towers[t].camo_prio,
                    "LeftNext" | "LeftPrev" => g.towers[t].left_target = g.cycle_left_target(t, &m[6..] == "LeftPrev"),
                    "RightNext" | "RightPrev" => {
                        let mode = g.cycle_target(t, &m[6..] == "RightPrev");
                        g.set_target(t, mode);
                    }
                    "MonkeySubSubmerge" if g.can_submerge(t) => {
                        g.towers[t].submerged = !g.towers[t].submerged;
                        if !g.towers[t].submerged && g.towers[t].target == TargetMode::Submerge {
                            g.towers[t].target = TargetMode::First;
                        }
                    }
                    "DrainingBeamToggle" => g.queued_themes.push((g.towers[t].id, None)),
                    "ToggleAbility" => _ = g.toggle_ability(t),
                    "PursuitOn" | "PursuitOff" => _ = g.rosalia_pursuit(t, &m[6..] == "PursuitOn"),
                    "UseLeftHand" | "UseRightHand" if g.has_weapon_swap(t) => _ = g.swap_weapon(t, &m[6..] == "UseLeftHand"),
                    // (The Boomerang's hand: FlipFollowPath.)
                    "UseLeftHand" | "UseRightHand" => g.towers[t].flip = &m[6..] == "UseLeftHand",
                    other => panic!("button {other}"),
                },
                // (Two points "x1,y1;x2,y2", y up in the game.)
                Some(m) if m.starts_with("patrol:") => {
                    let v: Vec<f32> = m[7..].split([',', ';']).map(|x| x.parse().unwrap()).collect();
                    g.set_patrol(t, [[v[0], -v[1]], [v[2], -v[3]]]);
                }
                Some(m) => g.set_target(t, recorded_target(m)),
                None => {
                    let on = !g.towers[t].marked_prio;
                    g.set_marked_prio(t, on);
                }
            }
        }
        // P-MAPSELLFIRST (harness): `# mapsell` at frame n is paid "at n + 1" and gone before that step, as a `# sell`: recording sound_basics
        // rt 3899, the Ultra-Juggernaut of the Dart Monkey sold then splits without a tower (P-SOLDSPLIT). RRBTD6_NO_MAPSELLFIRST: after the step.
        let sell_first = !env_flag!("RRBTD6_NO_MAPSELLFIRST");
        for (name, k, _) in map_sells.iter().filter(|x| sell_first && x.2 == fi) {
            let t = g.towers.iter().enumerate().filter(|(_, t)| g.tower_defs.get(t.def).is_some_and(|d| d.0 == *name)).nth(*k).map(|(i, _)| i);
            let ok = t.map(|t| g.sell_ui(t));
            if verbose {
                eprintln!("    map sell {name} {k} before frame {fi}: {ok:?}");
            }
        }
        for &(k, at) in &sells_in {
            // P-RECSELLLANDS (harness): the game sells when it next drains its queue, at speed 10 up to some steps later: after the last frame that
            // lists the tower. Recording ctl_carried_sell_air: asked after 976, gone (and paid) in 980. RRBTD6_NO_RECSELLLANDS.
            let lands = if numbered && !env_flag!("RRBTD6_NO_RECSELLLANDS") { td_last(&td_lists, k, at).unwrap_or(at) } else { at };
            if lands == fi {
                let t = if numbered {
                    td_tower(&g, &td_lists, &td_ids, k, at)
                } else if sell_list.is_empty() {
                    g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(k).map(|(i, _)| i)
                } else {
                    sell_list.get(k).and_then(|id| g.towers.iter().position(|t| t.id == *id))
                };
                // (UnityToSimulation.SellTower -> TowerManager.SellTower @0x180c2d0f0 has no
                // CHIMPS test: DisableSellTowerModModel only clears GameModel.towerSellEnabled,
                // which hides the sell button; recording beast_merge_003_sold sells in CHIMPS.)
                if let Some(t) = t {
                    let ns = std::mem::replace(&mut g.no_sell, false);
                    coop.act(&mut g, t);
                    g.sell(t);
                    g.coop_end_actor();
                    g.no_sell = ns;
                }
                if verbose {
                    eprintln!("    sell tower {k} at frame {fi}: {}", t.is_some());
                }
            }
        }
        let mut guard = 0;
        // P-STARTPLANEROT (harness): a plane on an area turned before the first frame starts with its tower's
        // rotation (AirUnit.Attatched copies it): rt_0017 and rt_0044 on Geared, the first burst's eject point half
        // a turn round. Only a gear at rest (whole 45 degree steps); a platform
        // turning in the first frame (Sanctuary) gives its turn itself. RRBTD6_NO_STARTPLANEROT.
        if fi == 0 && !env_flag!("RRBTD6_NO_STARTPLANEROT") {
            for (id, r) in start_rots.borrow().iter().filter(|(_, r)| (r / 45.0 - (r / 45.0).round()).abs() < 1e-3) {
                let Some(t) = g.towers.iter().position(|tw| tw.id == *id) else { continue };
                let plane = g.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|x| !x.patterns.is_empty() || x.heli.is_some());
                // P-STARTPLANEFLIES (harness): an Ace's PathMovement turns it from its first frame on, so only a Heli keeps this one.
                // Recording update58/rt_0044 rt 3: the 3-0-1's two missiles leave along 90, not -3420. RRBTD6_NO_STARTPLANEFLIES.
                let flies = !env_flag!("RRBTD6_NO_STARTPLANEFLIES") && g.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|x| x.heli.is_none());
                let tw = &mut g.towers[t];
                if let Some(a) = tw.air.as_mut().filter(|_| plane) {
                    a.pm_rot = *r;
                    if !flies {
                        a.hm_rot = *r;
                    }
                    tw.game_rot = Some(*r);
                }
            }
        }
        g.cursor = cursors[fi];
        // HYPOTHESIS P-RECPOINTER: TargetPointer reads the InputManager's cursor while it is
        // active (an off-map one keeps the last, DartlingMaintainLastPos); inactive, none.
        if !env_flag!("RRBTD6_NO_RECPOINTER") {
            match g.cursor {
                Some(c) if on_map(c, 0.0) => g.pointer = Some(c),
                Some(_) => {}
                None => g.pointer = None,
            }
        }
        // Map clicks before this frame's step (`map_clicks_pre`).
        for (name, at) in &map_clicks_pre {
            if *at == fi {
                let ok = g.map_click(name);
                if verbose {
                    eprintln!("    map click {name} before frame {fi}: {ok}");
                }
            }
        }
        // SECTION: each frame, before the step: map purchases, rounds that start
        // Map purchases (`# mapbuy`) of removeables and regens, queued before this frame's step
        // (`Game::queued_map_sales`, P-MAPSALESTEP). RRBTD6_NO_MAPBUYPRE: sold after the step,
        // as before (the same cash frame, the towers a frame later).
        for (kind, name, at, model) in map_buys.iter().filter(|_| pre_buys) {
            if *at != fi || kind == "gizmo" {
                continue;
            }
            // The game's k-th removeable of that name -> the clone's k-th of that name.
            let found = if kind == "removeable" {
                model.and_then(|i| {
                    let want = game_removeables.get(i)?;
                    let k = game_removeables[..i].iter().filter(|n| *n == want).count();
                    // (Else the same index: map.json names some by their GameObject, Cracked's
                    // "Rock" is the model "CrackedRemovableRock".)
                    (0..).map_while(|j| g.removeable(j)).enumerate().filter(|(_, r)| &r.name == want).nth(k).map(|(j, _)| j).or(Some(i).filter(|i| g.removeable(*i).is_some()))
                })
            } else if kind == "regen" {
                // By name (Ancient Portal's two switches are the other way round in map.json).
                model.and_then(|i| {
                    let want = game_regens.get(i)?;
                    (0..).map_while(|j| g.regen(j)).position(|r| &r.name == want).map(|j| (0..).map_while(|k| g.removeable(k)).count() + j)
                })
            } else {
                None
            };
            let ok = found.map(|i| { g.queued_map_sales.push(i); true });
            if verbose {
                let clone = found.and_then(|i| g.removeable(i)).map(|r| r.name.clone()).unwrap_or_default();
                eprintln!("    map buy {kind} {name} (model {model:?}, clone {clone:?}) at frame {fi}: {}", match ok { Some(o) => format!("{o}"), None => "no clone support / no such removeable".into() });
            }
        }
        // Bought in the game's own panel: the clone's obstacle at that spot, or the only one at that price.
        for &(_, at, paid) in panel_buys.iter().filter(|b| b.0 == fi) {
            let price = |g: &Game, i: usize| g.removeable_price(i) == Some(paid);
            let priced: Vec<usize> = (0..).take_while(|&j| g.removeable(j).is_some()).filter(|&j| price(&g, j)).collect();
            let found = g.removeable_at(at).filter(|&i| price(&g, i)).or(if priced.len() == 1 { Some(priced[0]) } else { None });
            g.queued_map_sales.extend(found);
            if verbose {
                eprintln!("    map panel buy at {at:?} for {paid} at frame {fi}: {found:?}");
            }
        }
        // Frame by frame on the game's own count (roundTime repeats on the frame between
        // rounds, which the next round starts at the end of: Simulation.Simulate,
        // BossBloonManager.AutoStartNextRound).
        while (g.sim_elapsed as i64) < times[fi] && guard < 100_000 {
            // (Rocks hold no round: IsRoundOver's 0x80 test, P-ROUNDROCK.)
            if !g.round_active && !g.boss_victory() && g.bloons.iter().all(|b| b.spawn_round == u32::MAX || (!env_flag!("RRBTD6_NO_ROUNDROCK") && g.defs[b.kind].tags.iter().any(|t| t == "Rock"))) {
                if g.won && freeplay_from.is_some_and(|n| fi >= n) {
                    g.start_freeplay();
                }
                if !idled {
                    idled = true;
                } else if !freeplay_hold(fi) {
                    g.start_round();
                    idled = false;
                }
            }
            let r0 = g.round;
            let now = g.round_clock as u64; // (the recorder's frame counts the round's time, like the F lines' second number)
            for (_, name, n) in spawns.iter().filter(|s| s.0 == now) {
                if !g.debug_spawn(name, *n, 0.0) {
                    eprintln!("rec: spawn of {name}: no such bloon");
                }
            }
            let first_step = g.steps == 0;
            // P-COOPENDLOST (harness): in the two co-op recordings from a boss match the frame round 40 ends in is missing: what the recorder's
            // made-up second player leaves out throws there, so Spawner.CheckForRoundEnd (58.2 @0x1812b1a70) never comes to FactoryFactory.Flush.
            // coop2_diamondback_normal_t1 rt 105: Moab 954 and the dead shots (PL's x) stay listed till the flush at 162. RRBTD6_NO_COOPENDLOST.
            let next = g.sim_elapsed as i64 + 1;
            #[cfg(test)]
            { g.end_unflushed = coop.on() && next < times[fi] && fi > 0 && next > times[fi - 1] && !env_flag!("RRBTD6_NO_COOPENDLOST"); }
            g.step();
            #[cfg(test)]
            { g.end_unflushed = false; }
            if first_step && !env_flag!("RRBTD6_NO_SHREDSETUP") {
                g.rec_shreds_first();
            }
            if first_step {
                g.minis_first();
            }
            // DBGW=from:to:tower index: that tower's weapons, last throw, rate and target, after each step.
            if let Ok(v) = std::env::var("DBGW") {
                let n: Vec<i64> = v.split(':').filter_map(|x| x.parse().ok()).collect();
                if n.len() == 3 && g.round_clock >= n[0] && g.round_clock <= n[1] {
                    if let Some(tw) = g.towers.get(n[2] as usize) {
                        for (k, w) in tw.weapons.iter().enumerate() {
                            eprintln!("DBGW rt {} tower {} {k} {:?} last {} rate {} missed {} anim {} hold {:?} aim {} {:?} cleared {} at {} limit {} stun {}", g.round_clock, tw.id, w.key, w.last, w.rate_frames, w.missed, w.anim, w.hold_rate, w.aim_id, w.aim_at, w.tgt_cleared, w.clr_at, w.limit_until, w.stun_hold);
                        }
                    }
                }
            }
            // DBGNEAR=from:to:x:y:r (game coordinates, y down as in the recording): the shots and bloons within r of the spot.
            if let Ok(v) = std::env::var("DBGNEAR") {
                let n: Vec<f32> = v.split(':').filter_map(|x| x.parse().ok()).collect();
                let at = g.round_clock as f32;
                if n.len() == 5 && at >= n[0] && at <= n[1] {
                    let near = |q: [f32; 2]| (q[0] - n[2]).dhypot(-q[1] - n[3]) <= n[4];
                    for p in g.projectiles.iter().filter(|p| near(p.pos)) {
                        eprintln!("DBGNEAR rt {at} shot {} {} at {:.3} {:.3} z {} rot {:?} pierce {} left {} camo {} target {:?} seek {:?} born {} slow {:?} of {:?}", p.uid, p.spec.pid, p.pos[0], -p.pos[1], p.z, p.grot, p.pierce, p.frames_left, p.camo, p.target, p.seek, p.born, p.slow, p.spec.slowdown);
                    }
                    for b in g.bloons.iter().filter(|b| near(b.pos)) {
                        let fx: Vec<&str> = b.effects.iter().map(|e| &*e.id).collect();
                        eprintln!("DBGNEAR rt {at} bloon {} {} hp {} at {:.3} {:.3} dist {} path {} nontarget {} held {} off {} layer {:?} lineage {:?} fx {fx:?} rot {} family {:?}", b.id, g.names[b.kind], b.hp, b.pos[0], -b.pos[1], b.dist, b.path, g.bloon_nontarget_now(b), b.held, b.off_track(), b.layer, b.lineage, b.rot, g.kind_rot.get(&g.coll_group[b.kind]));
                    }
                }
            }
            guard += 1;
            // RRBTD6_REC_PROJLOG=60,120,..: at each of those sim frames print every projectile (pid, display,
            // position, pierce) and the counts of the bursts / bloons (a picture comparison needs the sim frame, not a render frame).
            if let Ok(list) = std::env::var("RRBTD6_REC_PROJLOG") {
                if list.split(',').any(|v| v.trim().parse::<u64>().ok() == Some(g.sim_elapsed)) {
                    println!("projlog rt {} projectiles {} bursts {} bloons {}", g.sim_elapsed, g.projectiles.len(), g.bursts.len(), g.bloons.len());
                    for p in g.projectiles.iter() {
                        println!("projlog   {} display {:?} pos [{:.1},{:.1}] pierce {} vel {:?} born {} hits {}", p.spec.pid, p.spec.display, p.pos[0], p.pos[1], p.pierce, p.vel, p.born, p.hit.ids().len());
                    }
                    for t in g.towers.iter() {
                        let air = t.air.as_ref().map(|a| format!("air pos [{:.1},{:.1}] height {} scale {} pitch {} bank {}", a.pos[0], a.pos[1], a.height, a.scale, a.pitch, a.bank));
                        println!("projlog   tower {} tiers {:?} pos [{:.1},{:.1}] {:?}", g.tower_defs[t.def].0, t.tiers, t.pos[0], t.pos[1], air);
                    }
                }
            }
            // RRBTD6_REC_ANGLES=1: each sim frame, every tower's drawn angle (deg, game frame: angle + 90) and game_rot.
            if env_flag!("RRBTD6_REC_ANGLES") {
                let v: Vec<String> = g.towers.iter().map(|t| format!("{}:{:.2}/{:?}", t.id, t.angle.to_degrees() + 90.0, t.game_rot)).collect();
                println!("angles {} {}", g.sim_elapsed, v.join(" "));
            }
            // (Several steps to one recorded frame: each is drawn.)
            if let Some(l) = lent.as_ref().filter(|_| (g.sim_elapsed as i64) < times[fi]) { g = l.lend(g)?; }
            if save_continue && g.round != r0 && crate::saved_games::saves_now(&g) && cont_fi.is_none_or(|c| fi < c) {
                last_save = Some((crate::saved_games::snapshot(&g, "rec", "", None, "rec"), g.sim_elapsed, g.round_clock));
            }
        }
        // P-AUTOROUNDEND (harness): the next round starts at the end of the frame between rounds
        // (Simulation.Simulate 58.2 @0x180bf99d0: Spawner.StartRound after the frame's processing),
        // before SimRecorder's ability_auto asks IsReady (@0x181126900: AreRoundsActive), so an ability
        // held back by the round's end goes off there, not after the round's first bloon has entered
        // (types_t42/bomb_005_t42: Bomb Blitz's AB on the second frame of rt 1492, the Rainbow of 1493
        // lives). RRBTD6_NO_AUTOROUNDEND.
        // P-FREEPLAYSTART (harness): not after the victory screen: there its button starts the round, between two frames, so an
        // ability finds rounds active only once the round's first frame has run. Recording cov_late_r128 step 2380: Bomb Blitz
        // takes 2000 off the round's first ZOMG. RRBTD6_NO_FREEPLAYSTART.
        let by_button = freeplay_hold(fi) && !env_flag!("RRBTD6_NO_FREEPLAYSTART");
        // P-AUTOROUNDBOSS (harness): without ability_auto too in a boss game, where that StartRound puts the boss out
        // (BossBloonManager.OnRoundStart 58.x, `boss_round_start`): it stands there on the second frame of the pair already. Recording
        // exam_a_037 rt 60752 (Vortex1 in round 40), its only differing frame. RRBTD6_NO_AUTOROUNDBOSS.
        let boss_auto = g.boss_game.is_some() && !env_flag!("RRBTD6_NO_AUTOROUNDBOSS");
        if (ability_auto || boss_auto) && idled && !g.round_active && !freeplay_hold(fi + 1) && !by_button && !env_flag!("RRBTD6_NO_AUTOROUNDEND") {
            g.start_round();
            idled = false;
        }
        // P-STARTWROTAFTER (harness): the first W line's rotation is the tower's after the game's
        // first frame, which has turned it already, so the clone takes it after its own first
        // frame rather than turning it once more (more_combo2/cmb1205 on Geared: the Dartling at
        // -89.582275 at rt 1, the clone's -89.1602, then the same steps a frame). RRBTD6_NO_STARTWROTAFTER.
        if fi == 0 && !env_flag!("RRBTD6_NO_STARTWROTAFTER") {
            for (id, r) in start_rots.borrow().iter() {
                if let Some(tw) = g.towers.iter_mut().find(|tw| tw.id == *id) {
                    tw.game_rot = Some(*r);
                }
            }
            for (id, r) in start_rots_near.borrow().iter() {
                if let Some(tw) = g.towers.iter_mut().find(|tw| tw.id == *id && tw.game_rot.is_some_and(|x| (x - *r).abs() < 0.01)) {
                    tw.game_rot = Some(*r);
                }
            }
        }
        // P-STARTAIRPOS (harness): on an area turned before the first frame, the game's Rosalia or heli stands a last digit off its tower's
        // turned spot: the clone takes its first place. cov_pairs/cov_pair_056 on Geared (24.75176, the tower 24.751762; it grows to 5e-5
        // by rt 1374), rt_0587 rt 1. RRBTD6_NO_STARTAIRPOS.
        if fi == 0 && !(start_rots.borrow().is_empty() && start_rots_near.borrow().is_empty()) && !env_flag!("RRBTD6_NO_STARTAIRPOS") {
            // SECTION: each frame, before the step: planes' first place, target changes
            for a in g.towers.iter_mut().filter_map(|tw| tw.air.as_mut()) {
                if let Some(p) = first_air.iter().find(|p| (p[0] - a.pos[0]).abs() < 1e-5 && (p[1] - a.pos[1]).abs() < 1e-5) {
                    a.pos = *p;
                }
            }
        }
        // RRBTD6_REC_CASH: the clone's cash each recorded frame (DBGAIM so --one keeps it), to
        // set against the F lines' cash.
        if env_flag!("RRBTD6_REC_CASH") {
            eprintln!("DBGAIM CASH {} {}", rt, g.cash);
        }
        // RRBTD6_REC_ICONS=<x>:<y>:<frame>,.. (our coordinates): the buff icons the tower nearest x, y shows after that frame.
        if let Ok(v) = std::env::var("RRBTD6_REC_ICONS") {
            for at in v.split(',').filter_map(|e| e.split(':').map(|x| x.parse::<f32>().ok()).collect::<Option<Vec<_>>>()) {
                let [x, y, f] = at[..] else { continue };
                if f as i64 != *rt as i64 { continue; }
                let far = |t: &Tower| (t.pos[0] - x).hypot(t.pos[1] - y);
                if let Some(t) = (0..g.towers.len()).min_by(|&a, &b| far(&g.towers[a]).total_cmp(&far(&g.towers[b]))) {
                    eprintln!("ICONS {rt} {} {:?} {:?}", g.tower_defs[g.towers[t].def].0, g.towers[t].tiers, g.buff_icons_shown(t));
                }
            }
        }
        // RRBTD6_REC_FD: the whole sim state's digest each recorded frame (the co-op checksum), to
        // diff two platforms' runs of one recording and find the first frame they part.
        if env_flag!("RRBTD6_REC_FD") {
            let d = g.coop_digest();
            eprintln!("DBGAIM FD {} {}", rt, d[..8].iter().map(|x| format!("{x:02x}")).collect::<String>());
            // RRBTD6_REC_FDT=<rt>: what that frame's digest hashes, value by value (diff two builds' to name the field).
            #[cfg(test)] { if std::env::var("RRBTD6_REC_FDT").is_ok_and(|v| v == rt.to_string()) {
                for (i, (label, bytes)) in g.coop_digest_trace().into_iter().enumerate() {
                    eprintln!("DBGAIM FDT {i} {label} {}", bytes.iter().map(|x| format!("{x:02x}")).collect::<String>());
                }
            } }
        }
        // RRBTD6_REC_TD: each tower's damage dealt and cash earned (the recorder's TD lines).
        if env_flag!("RRBTD6_REC_TD") {
            for tw in &g.towers {
                eprintln!("DBGAIM TD {} {} {} {}", rt, tw.id, tw.damage, tw.cash_earned);
            }
        }
            // (P-FACTORYORDER: the Ability factory's list, below.)
            if (ability_auto || ability_at.is_some_and(|at| at >= fi + 1)) && !env_flag!("RRBTD6_NO_FACTORYORDER") {
                let step = g.steps as u64;
                let mut live: Vec<(u64, String)> = (0..g.towers.len()).flat_map(|t| {
                    let id = g.towers[t].id;
                    // VERIFIED-RECORDING, backed by the decompile, P-WRATHOFFPAY (harness): what a Primordial Wrath hides stays in the list, and is
                    // asked at its own turn: the Jungle's Bounty behind the Wrath that switches off pays in that frame
                    // (cov_boss_dreadbloon_t5, bloonarius_elite_t5, blastapopoulos_t5, lych_t3 rt 643). 58.2 PrimordialWrath.Activate @0x181182570
                    // switching off destroys the cash zone there and then (RootObject.Destroy @0x181280ca0 calls its listeners at once),
                    // and RemoveDebuff @0x181183eb0 applies the tower's model again in the call. (The Zone's own OnDestroy in between
                    // isn't read.) RRBTD6_NO_WRATHOFFPAY.
                    let tr = if env_flag!("RRBTD6_NO_WRATHOFFPAY") { g.tier(t) } else { g.tier_plain(&g.towers[t]) };
                    tr.map(|tr| tr.abilities.iter().filter(|a| !a.hidden).map(|a| (id, a.name.clone())).collect::<Vec<_>>()).unwrap_or_default()
                }).collect();
                // P-FACTORYLEVEL (harness): a hero is levelled after every tower is placed, so the abilities of its
                // levels are made after theirs. Recording cov_pairs/cov_pair_140 rt 1187: the later Ninja's Sabotage
                // goes off before Psi's Psionic Scream. RRBTD6_NO_FACTORYLEVEL.
                if factory.is_empty() && !env_flag!("RRBTD6_NO_FACTORYLEVEL") {
                    live.sort_by_key(|l| levelled.contains(&l.0));
                }
                for e in factory.iter_mut().filter(|e| e.2.is_none()) {
                    if !live.iter().any(|l| l.0 == e.0 && l.1 == e.1) {
                        e.2 = Some(step);
                    }
                }
                for (id, name) in live {
                    if !factory.iter().any(|e| e.2.is_none() && e.0 == id && e.1 == name) {
                        factory.push((id, name, None));
                    }
                }
                let mut i = 0;
                while i < factory.len() {
                    if factory[i].2.is_some_and(|d| step >= d + 30) { factory.swap_remove(i); } else { i += 1; }
                }
            }
        // SECTION: each frame, before the step: abilities the recorder used
        // `ability_auto`: every ability whenever it is ready (Ability.Activate(false): IsReady
        // and CanUseAbility, the cooldown started), towers in order.
        if ability_auto {
            // HYPOTHESIS P-IDLEREADY (harness): the round after the frame between two starts at that frame's
            // end, so an ability ready then goes off after it. Recordings fullgame_hard/fg_hard_haunted
            // rt 101988 and fg_hard_ancientportal rt 69588: Pop and Awe, its cooldown run out in the frame
            // that ended the round, is used after the next one. RRBTD6_NO_IDLEREADY.
            g.round_due = idled && !freeplay_hold(fi + 1) && !by_button && !env_flag!("RRBTD6_NO_IDLEREADY");
            // P-AUTOONCE (harness): each tower's ability at most once a frame. Jungle's Bounty is a
            // PassiveAbility with cooldown 0, still ready after its use, so "the first ready tower"
            // took the same Druid again for every tower in the game (more_combo5/cmb2874_beast_druid:
            // game +120 a frame, one AB line; the clone +360 with three towers). RRBTD6_NO_AUTOONCE.
            let once = !env_flag!("RRBTD6_NO_AUTOONCE");
            // P-FACTORYORDER (harness): the recorder walks GetAllAbilities (58.2 @0x1807d9280), the Ability
            // factory's list: creation order, a dead one taken out some 30 frames later by the last entry
            // moving into its place. DanD's first Transform so puts Warcry before LeapingSmash (recordings
            // hr_dandmonke_{ravine,quad}_l15 rt 1224: both ready, Warcry goes off). RRBTD6_NO_FACTORYORDER.
            if once && !env_flag!("RRBTD6_NO_FACTORYORDER") {
                let mut used: Vec<(u64, String)> = Vec::new();
                for (id, name, dead) in factory.clone() {
                    if dead.is_some() || used.contains(&(id, name.clone())) {
                        continue;
                    }
                    if let Some(t) = g.towers.iter().position(|w| w.id == id) {
                        if g.tier(t).is_some_and(|tr| tr.abilities.iter().any(|a| a.name == name && a.hidden)) {
                            continue;
                        }
                        if g.ability_on_tower_plain(t, &name) && env_flag!("DBGE") {
                            eprintln!("DBGAB rt {} {}", g.round_clock, name);
                        }
                    }
                    used.push((id, name));
                }
            }
            for name in g.ability_groups().into_iter().map(|a| a.name).collect::<Vec<_>>() {
                if once && !env_flag!("RRBTD6_NO_FACTORYORDER") {
                    break;
                }
                if once {
                    for t in 0..g.towers.len() {
                        if g.ability_on_tower_plain(t, &name) && env_flag!("DBGE") {
                            eprintln!("DBGAB rt {} {}", g.round_clock, name);
                        }
                    }
                    continue;
                }
                for _ in 0..g.towers.len() {
                    if !g.activate_ability(&name) {
                        break;
                    }
                    if env_flag!("DBGE") { eprintln!("DBGAB rt {} {}", g.round_clock, name); }
                }
            }
            // (P-ICEFRAGLATE.)
            g.ice_frag_late();
            g.round_due = false;
        }
        // The first F line's cash is the game's after its first frame and that frame's
        // ability_auto uses (the AB lines come before the F line: pending/gaps_boss/*_druid_050,
        // Jungle's Bounty's +120 already in 10000120), so the clone starts from it less what it
        // made in that frame. RRBTD6_NO_FIRSTCASHAFTER.
        if fi == 0 && !env_flag!("RRBTD6_NO_FIRSTCASHAFTER") {
            if let Some(c) = first_cash.filter(|c| *c > 0.0) {
                g.cash = c;
            }
        }
        // Powers: UnityToSimulation.ActivatePower queues the Power for the simulation's next
        // step, so it shows a frame after `frame` (recordings pending/powers: the road spikes and
        // the storm at rt 121 in the game). Game y flipped.
        for (pf, id, x, y) in &powers_at {
            // A tower Power through UnityToSimulation.ActivatePower: the game makes no tower
            // (probes power_energisingtotem_probe / power_lakepro_areaorder / power_lakepro_knock,
            // 58.2: no totem, no Lake area, no tower lines; the UI places them in placement mode,
            // InputManager.CursorUp -> TryPlace, not power mode). A scenario places them as towers.
            if g.power_tower_defs.contains_key(id.as_str()) {
                continue;
            }
            if *pf == fi + 1 {
                let root = std::path::Path::new(&data).join("game/powers.json");
                let all: serde_json::Value = serde_json::from_slice(&std::fs::read(&root).expect("powers.json")).expect("powers.json");
                let b = all[id.as_str()]["behaviors"].clone();
                g.queued_powers.push((id.clone(), b, [*x, -*y], None));
            }
        }
        // Geraldo items (SimRecorder: UnityToSimulation.PurchaseGeraldoItem after `frame`, a
        // queued PurchaseGeraldoItemAction as a Power's: bought as the next step starts, cash
        // at rt frame + 1). Game y flipped.
        for (gf, item, x, y) in &geraldo_at {
            if *gf == fi + 1 {
                if let Some(i) = g.geraldo_items().iter().position(|it| &it.name == item) {
                    g.queued_items.push((i, [*x, -*y]));
                }
            }
        }
        // The Paragon's degree set (`# degree`): VERIFIED-DECOMP ParagonTower.UpdateDegree @0x181087860,
        // the degree mutator taken off and the new degree's added, so the model is worked out again and
        // Ability.UpdatedModel keeps each cooldown's fraction. Recording update58/bomb_paragon_inv1_r40:
        // degree 20 set at rt 90, the throw after rt 181's comes 197 frames later, not degree 1's 258.
        // Then every tower whose parentTowerId is the Paragon's is destroyed (Simulation.DestroyTower) and
        // its spawners make new ones in their own time: recording update58/bucc_paragon_inv1_r40, plane
        // 808 gone after rt 89, new ones at rt 183, 240 and 297. RRBTD6_NO_DEGREESUBS.
        // P-DEGREEAFTER (harness): the line is written before the F line of the frame it follows, as the AB lines are, so the
        // degree comes after that frame's step: Phoenix Rebirth has counted 30 of its 2400 frames, not 29 (recordings cov_paragons/
        // cov_par_wizardmonkey_high rt 1480, _mid rt 1644, _low rt 1839). RRBTD6_NO_DEGREEAFTER: before that step.
        let degree_after = !env_flag!("RRBTD6_NO_DEGREEAFTER");
        // SECTION: each frame: paragons, powers, map sales
        for (_, d) in degrees.iter().filter(|(at, _)| *at == fi + !degree_after as usize) {
            let paragons: Vec<u64> = g.towers.iter().filter(|w| w.paragon.is_some() && w.sub.is_none()).map(|w| w.id).collect();
            for id in paragons {
                let Some(t) = g.towers.iter().position(|w| w.id == id).filter(|_| !env_flag!("RRBTD6_NO_RECDEGREE")) else { continue };
                let d = &d.or(g.towers[t].paragon.as_ref().map(|p| p.0)).unwrap_or(1);
                let def = g.towers[t].def;
                let Some(base) = g.tower_tiers[def].as_ref().and_then(|x| x.paragon.as_ref()).map(|p| p.tier.clone()) else { continue };
                let (old, top) = g.ability_snapshot(t);
                g.towers[t].paragon = Some((*d, std::sync::Arc::new(g.paragon_tier(&base, *d))));
                g.carry_abilities(t, &old, top);
                g.towers[t].degree_at = g.sim_elapsed + !degree_after as u64;
                // (P-ZONESTAMP: its zones are made again as the degree is set: cov_par_druid_high, no zone mutator left at rt 90.)
                g.zone_stamps();
                if !env_flag!("RRBTD6_NO_DEGREESUBS") {
                    while let Some(sub) = g.towers.iter().find(|o| o.sub.as_ref().is_some_and(|s| s.parent == id)).map(|o| o.id) {
                        // (DestroyTower alone, no expireImmediately: what it leaves keeps its fuse. P-SENTRYLATE.)
                        let Some(i) = g.towers.iter().position(|o| o.id == sub).filter(|_| !env_flag!("RRBTD6_NO_SENTRYLATE")) else {
                            g.destroy_sub(sub);
                            continue;
                        };
                        let made = g.projectiles.len();
                        g.fire_on_destroy(i, false);
                        // (Before that step: its fuse starts in it.)
                        let born = (g.sim_elapsed + 1) * 4;
                        for pr in g.projectiles[made..].iter_mut().filter(|_| !degree_after) {
                            pr.frames_left += 1.0;
                            pr.born = born;
                        }
                        g.towers.remove(i);
                        g.removed.push((i, usize::MAX));
                        g.destroy_children(sub);
                    }
                }
            }
        }
        // One tower's ability (`# tability`), after its frame as `ability`'s: force is
        // Activate(true), which neither needs nor starts the cooldown (its cooldown kept).
        for (k, model, at, force) in &tabilities {
            if *at != fi + 1 {
                continue;
            }
            let points = tability_points.iter().find(|x| x.0 == *k && x.1 == *model && x.2 == *at).map(|x| &x.3[..]);
            // (P-TOWERNUMBERS: its place among our towers.)
            let k = &numbered.then(|| td_tower(&g, &td_lists, &td_ids, *k, *at)).flatten().map_or(*k, |t| g.towers[..t].iter().filter(|x| x.sub.is_none()).count());
            let own = g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(*k).map(|(i, _)| i);
            if let Some(t) = own {
                coop.act(&mut g, t);
            }
            let done = tower_ability(&mut g, *k, model, *force, points);
            g.coop_end_actor();
            if verbose {
                eprintln!("    tower ability {model} of tower {k} at frame {fi}: {done:?}");
            }
        }
        // TSM theme buttons / sell buttons on map towers (`# maptheme` / `# mapsell`): the k-th
        // live tower of that baseId. HYPOTHESIS P-THEMEFRAME: PerformTsmThemeAction is queued
        // like OnInteractWithGizmo (bought as the step to the recorded frame starts); the sell
        // button's SellTower as the `# sell` lines (after the recorded frame). No recording yet
        // (probes map_darkdungeons_statue_upgrade_tw / _sell_tw). RRBTD6_NO_THEMEFRAME: the
        // theme after the recorded frame too.
        let find_base = |g: &Game, name: &str, k: usize| g.towers.iter().enumerate().filter(|(_, t)| g.tower_defs.get(t.def).is_some_and(|d| d.0 == name)).nth(k).map(|(i, _)| i);
        for (name, k, at) in &map_themes {
            if *at != fi + (!env_flag!("RRBTD6_NO_THEMEFRAME")) as usize {
                continue;
            }
            let t = find_base(&g, name, *k);
            if let Some(t) = t {
                let id = g.towers[t].id;
                g.queued_themes.push((id, None));
            }
            if verbose {
                eprintln!("    map theme {name} {k} at frame {fi}: tower {t:?}");
            }
        }
        for (name, k, at) in &map_sells {
            if *at != fi || sell_first {
                continue;
            }
            let t = find_base(&g, name, *k);
            let ok = t.map(|t| g.sell_ui(t));
            if verbose {
                eprintln!("    map sell {name} {k} at frame {fi}: {ok:?}");
            }
        }
        // Map purchases (`# mapbuy`): the clone has Removeable sells only (sell_removeable;
        // its removeables in map.json order, matched by name and index among that name).
        // The bridge queues the sale (UnityToSimulation.SellRemoveable): cash moves a frame after
        // the recorded one ("mapbuy_result ... at f+1").
        for (kind, name, at, model) in &map_buys {
            // (A gizmo is queued after `at` - 1, so it is bought as the step to `at` starts, like
            // a Geraldo item: recording map_workshop_powercore_tw, the ReverseMotor's bloon speed
            // shows at rt 1800 and its 1800 frames end at 3599; the PowerCore's cash at 2700.)
            if *at != fi + (kind == "gizmo") as usize || (kind != "gizmo" && pre_buys) {
                continue;
            }
            // A gizmo (`- cost C`, no model index): the clone's of that name (the recorded index is
            // Map.gizmos', in `# mapitem gizmo` order).
            if kind == "gizmo" {
                let i: Option<usize> = name.strip_prefix("gizmo#").and_then(|k| k.parse::<usize>().ok()).and_then(|k| game_gizmos.get(k).cloned()).or(Some(name.replace('_', " ")))
                    .and_then(|n| (0..g.gizmo_count()).find(|&j| g.gizmo(j).is_some_and(|d| d.name == n)));
                let ok = i.map(|j| g.queued_gizmos.push((j, None)));
                if verbose {
                    eprintln!("    map buy gizmo {name} (clone {i:?}) at frame {fi}: {ok:?}");
                }
                continue;
            }
            // The game's k-th removeable of that name -> the clone's k-th of that name.
            let found = if kind == "removeable" {
                model.and_then(|i| {
                    let want = game_removeables.get(i)?;
                    let k = game_removeables[..i].iter().filter(|n| *n == want).count();
                    // (Else the same index: map.json names some by their GameObject, Cracked's
                    // "Rock" is the model "CrackedRemovableRock".)
                    (0..).map_while(|j| g.removeable(j)).enumerate().filter(|(_, r)| &r.name == want).nth(k).map(|(j, _)| j).or(Some(i).filter(|i| g.removeable(*i).is_some()))
                })
            } else if kind == "regen" {
                // By name (Ancient Portal's two switches are the other way round in map.json).
                model.and_then(|i| {
                    let want = game_regens.get(i)?;
                    (0..).map_while(|j| g.regen(j)).position(|r| &r.name == want).map(|j| (0..).map_while(|k| g.removeable(k)).count() + j)
                })
            } else {
                None
            };
            let ok = found.map(|i| g.sell_removeable(i));
            if verbose {
                let clone = found.and_then(|i| g.removeable(i)).map(|r| r.name.clone()).unwrap_or_default();
                eprintln!("    map buy {kind} {name} (model {model:?}, clone {clone:?}) at frame {fi}: {}", match ok { Some(o) => format!("{o}"), None => "no clone support / no such removeable".into() });
            }
        }
        // Map clicks (`# mapclicked`, the name the simulation got): Map.InteractableClicked, the
        // frame the game ran it (as a sale, after the recorded frame).
        for (name, at) in &map_clicks {
            if *at == fi {
                let ok = g.map_click(name);
                if verbose {
                    eprintln!("    map click {name} at frame {fi}: {ok}");
                }
            }
        }
        // A targeted use (`# tabilityat`): DoorGunner / Tech Bot / Overclock on a tower
        // (ability_tower_on), Deploy / Darkshift / Mega Mine at a point (ability_at_tower).
        // P-RECPRESSAFTER (harness): a press through the UI comes after the frame's lines, so a plane whose tower it destroys is still in
        // them. Recording adora_sac_l07_super500_placed rt 659: Blood Sacrifice takes the Temple, its two avatars are listed once
        // more. RRBTD6_NO_RECPRESSAFTER.
        let planes_before: Vec<(u64, [f32; 2])> = if ability_ui && tabilities_at.iter().any(|x| x.2 == fi + 1) && !env_flag!("RRBTD6_NO_RECPRESSAFTER") {
            (0..g.towers.len()).filter(|&i| g.tier(i).and_then(|tr| tr.air.as_ref()).is_some_and(|a| (has_pm && !a.patterns.is_empty()) || (has_hm && a.heli.is_some())))
                .filter_map(|i| g.towers[i].air.as_ref().map(|a| (g.towers[i].id, a.pos))).collect()
        } else {
            Vec::new()
        };
        for (k, model, at, target, p) in &tabilities_at {
            if *at != fi + 1 {
                continue;
            }
            let main = |g: &Game, n: usize| g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(n).map(|(i, _)| i);
            let Some(t) = main(&g, *k) else { continue };
            let m = model.to_lowercase();
            // (By AbilityModel name first: Turbo Charge's is plain "AbilityModel_Ability".)
            let abs: Vec<(String, String)> = g.tier(t).map(|tr| tr.abilities.iter().map(|a| (a.name.clone(), a.model.clone())).collect()).unwrap_or_default();
            let names: Vec<String> = abs.iter().map(|a| a.0.clone()).collect();
            let by_model = abs.iter().find(|a| !a.1.is_empty() && a.1.replace(' ', "_") == *model).map(|a| a.0.clone());
            let Some(name) = by_model.or_else(|| names.iter().find(|n| m.contains(&n.replace(' ', "").to_lowercase())).cloned()) else {
                if verbose {
                    eprintln!("    targeted ability {model} of tower {k}: no clone ability in {names:?}");
                }
                continue;
            };
            let redeploy = g.tier(t).is_some_and(|tr| tr.abilities.iter().any(|a| a.name == name && Game::is_redeploy(a)));
            // SECTION: each frame: abilities with a target, then the step
            let ok = if *target >= 0 && redeploy {
                main(&g, *target as usize).is_some_and(|tt| g.ability_redeploy(t, &name, tt, *p))
            } else if *target >= 0 {
                main(&g, *target as usize).is_some_and(|tt| g.ability_tower_on(t, &name, tt))
            } else {
                g.ability_at_tower(t, &name, *p)
            };
            if verbose {
                eprintln!("    targeted ability {name} of tower {k} on {target} / {p:?} at frame {fi}: {ok}");
            }
        }
        // SimRecorder activates after its `ability`-th frame and before writing that frame's
        // lines: after stepping the frame at index ability - 1.
        if ability_at == Some(fi + 1) {
            // (UsePresetTarget's point, the player's pick: where the first tower made within 10
            // frames after the abilities stands; recording heli_050's Marine.)
            g.preset_target = first_w.iter().find(|x| x.1 > fi && x.1 <= fi + 10).map(|x| x.2);
            // Ability.Activate(true) neither needs nor starts the cooldown (VERIFIED-DISASM
            // @0x180df7e20: IsReady(true), cooldown set only when false): keep what each had.
            // (Nor the additional charges, P-CHARGES.)
            let saved: Vec<_> = g.towers.iter().map(|tw| tw.ability_cd.clone()).collect();
            let charges: Vec<_> = g.towers.iter_mut().map(|tw| std::mem::take(&mut tw.ability_charges)).collect();
            for tw in &mut g.towers {
                tw.ability_cd.clear();
            }
            // (At most once per tower: an ability with no cooldown would otherwise go on
            // forever, as Jungle's Bounty did in druid_040.)
            // (P-SHARECD: an earlier forced ability's AbilityShareCooldownWithAbility sets the
            // others' cooldowns, which IsReady(true) ignores: cleared again per ability, and set
            // once the forcing is done, as the game leaves them.)
            let share = !env_flag!("RRBTD6_NO_SHARECD");
            // P-ONLYMODEL (harness; SimRecorder: `model.name.Contains(ability_only)`): by the ability's model, which can be named otherwise than its
            // button. Recordings jones_l10_artillery_r40, jones_l20_artillery_r80 rt 400: "ArtillerySupport" is Artillery Command.
            // RRBTD6_NO_ONLYMODEL.
            let wanted = |g: &Game, name: &str| ability_only.as_ref().is_none_or(|o| {
                name.replace(' ', "").contains(o.as_str())
                    || !env_flag!("RRBTD6_NO_ONLYMODEL")
                        && (0..g.towers.len()).filter_map(|t| g.tier(t)).flat_map(|t| t.abilities.iter()).any(|a| a.name == name && a.model.contains(o.as_str()))
            });
                // P-FORCEFACTORY (harness): GetAllAbilities again, so the factory's order (P-FACTORYORDER), not the
                // groups'. Recording gaps_abil/dand_l20_a0_early rt 399: DanD, transformed at 181, has Warcry before
                // LeapingSmash, which would block it. RRBTD6_NO_FORCEFACTORY.
                let forced = !env_flag!("RRBTD6_NO_AUTOONCE") && !env_flag!("RRBTD6_NO_FACTORYORDER") && !env_flag!("RRBTD6_NO_FORCEFACTORY");
                if forced {
                    // P-FORCEDALONE (harness): Activate(true) ignores the cooldown, but what it sets off in other towers (ActivateAbilitiesOnAbility)
                    // goes by Activate(false): none as long as theirs cool down. Recording ctl_supply_all rt 400: three planes, by the
                    // towers, not five. RRBTD6_NO_FORCEDALONE.
                    let cools = |g: &Game, id: u64, name: &str| !env_flag!("RRBTD6_NO_FORCEDALONE")
                        && (0..g.towers.len()).filter(|&o| g.towers[o].id != id).all(|o| {
                            g.tier(o).is_none_or(|x| x.abilities.iter().all(|a| !a.name.starts_with(name) && !name.starts_with(&a.name) || saved.get(o).and_then(|s| s.get(&a.name)).is_some_and(|c| *c > 0.0)))
                        });
                    for (id, name, dead) in factory.clone() {
                        if dead.is_some() || !wanted(&g, &name) {
                            continue;
                        }
                        let Some(t) = g.towers.iter().position(|w| w.id == id) else { continue };
                        if share {
                            g.towers[t].ability_cd.remove(&name);
                        }
                        g.by_other = cools(&g, id, &name);
                        g.ability_on_tower_plain(t, &name);
                        g.by_other = false;
                    }
                }
                for name in g.ability_groups().into_iter().map(|a| a.name).filter(|n| !forced && wanted(&g, n)).collect::<Vec<_>>() {
                if share {
                    for tw in &mut g.towers {
                        tw.ability_cd.remove(&name);
                    }
                }
                // (P-AUTOONCE: each tower once, also for a cooldown-0 ability. Same switch.)
                if !env_flag!("RRBTD6_NO_AUTOONCE") {
                    for t in 0..g.towers.len() {
                        g.ability_on_tower_plain(t, &name);
                    }
                    continue;
                }
                for _ in 0..g.towers.len() {
                    if !g.activate_ability(&name) {
                        break;
                    }
                }
            }
            let used: Vec<Vec<String>> = g.towers.iter().map(|tw| tw.ability_cd.iter().filter(|(_, v)| **v > 0.0).map(|(k, _)| k.clone()).collect()).collect();
            for ((tw, cd), n) in g.towers.iter_mut().zip(saved).zip(charges) {
                (tw.ability_cd, tw.ability_charges) = (cd, n);
            }
            // (P-ICEFRAGLATE.)
            g.ice_frag_late();
            let used_any = used.clone();
            if share {
                for (t, names) in used.into_iter().enumerate() {
                    let sets: Vec<(String, f32)> = g.tier(t).map_or(Vec::new(), |tr| {
                        tr.abilities.iter().filter(|a| names.contains(&a.name) && !a.share_cd.is_empty())
                            .flat_map(|a| tr.abilities.iter().filter(move |o| o.model != a.model && a.share_cd.iter().any(|id| o.model.contains(id.as_str()))).map(|o| (o.name.clone(), (o.cooldown * FPS).round())))
                            .collect()
                    });
                    for (n, c) in sets {
                        g.towers[t].ability_cd.insert(n, c);
                    }
                }
            }
            // (P-TOGGLESYNC: a synced toggleable ability's own Activate resets the cooldowns, forced or not.)
            if !env_flag!("RRBTD6_NO_TOGGLESYNC") {
                for t in 0..g.towers.len() {
                    if g.tower_defs[g.towers[t].def].0 != "SniperMonkey" || used_any.get(t).is_none_or(|u| u.is_empty()) {
                        continue;
                    }
                    let sets: Vec<(String, f32)> = g.tier(t).filter(|tr| tr.abilities.iter().any(|a| a.toggled_off)).map_or(Vec::new(), |tr| {
                        tr.abilities.iter().map(|a| (a.name.clone(), (a.cooldown * FPS).round())).collect()
                    });
                    for (n, c) in sets {
                        g.towers[t].ability_cd.insert(n, c);
                    }
                }
            }
            // HYPOTHESIS P-PRELEAKCD: an activateOnPreLeak ability's forced activation does start its
            // cooldown (recording hero_maps2/map_darkdungeons_dand_l10_r40: Magic Barrier forced at 399,
            // then pre-leak at 1129 = 399 + 12 s + the next leak, not at 1016 where a Black leaks
            // unbarred; the barriers of 399 are gone at 633). Not Bomb Blitz (also activateOnLivesLost,
            // once a round): bomb_* break with it. RRBTD6_NO_PRELEAKCD.
            if !env_flag!("RRBTD6_NO_PRELEAKCD") {
                for t in 0..g.towers.len() {
                    // (P-PRELEAKUSED: only one the forcing did use; Ability.Activate(true) needs
                    // IsReady(true) (VERIFIED-DECOMP 58.2 @0x181126900: not IsActive, among others)
                    // and CanUseAbility. Recording types_t17/dand_l10_t17: Magic Barrier, used at rt
                    // 237 by ability_auto, is refused by the forcing at 400 and goes off again 720
                    // frames after 237, at 958. RRBTD6_NO_PRELEAKUSED.)
                    // (P-PRELEAKQT: not QuickThinking, the one with an immunity: Activate(true)
                    // leaves the cooldown, VERIFIED-DECOMP 58.2 @0x1811248c0; recordings
                    // gaps_boss/*_dand_l20: forced at 399, ability_auto's goes off at 1187, its
                    // opening cooldown's end. Magic Barrier stays unexplained. RRBTD6_NO_PRELEAKQT.)
                    let only_used = !env_flag!("RRBTD6_NO_PRELEAKUSED");
                    // (P-PRELEAKQT, harness: Quick Thinking forced at 399 is used again at 1187, its first 1188 frames
                    // up, in gaps_boss/*_dand_l20 as in the recordings without the forcing. RRBTD6_NO_PRELEAKQT.)
                    let qt = !env_flag!("RRBTD6_NO_PRELEAKQT");
                    let pl: Vec<(String, f32)> = g.tier(t).map(|tr| tr.abilities.iter().filter(|a| a.pre_leak && !a.on_lives_lost && (!qt || !a.model.contains("QuickThinking")) && (!only_used || used_any.get(t).is_some_and(|u| u.contains(&a.name)))).map(|a| (a.name.clone(), a.cooldown * FPS)).collect()).unwrap_or_default();
                    for (n, c) in pl {
                        g.towers[t].ability_cd.insert(n, c);
                    }
                }
            }
            // SECTION: after the step: throws of one-shot weapons
            // The ability's one-shot weapons fire now and are gone after the next frame:
            // their throws count here.
            for tw in g.towers.iter().filter(|tw| !tw.weapons.is_empty()) {
                // (Keyed by the tower's order of first appearance, as the game's are; a tower
                // without weapons, a village, has no W lines and no slot.)
                let ti = match clone_ids.iter().position(|x| *x == tw.id) {
                    Some(i) => i,
                    None => {
                        clone_ids.push(tw.id);
                        clone_ids.len() - 1
                    }
                };
                // (At the game's slots: the tier's weapons, then each ability's by ability order.)
                let extra: usize = tw.temp.iter().map(|x| x.attack.weapons.len()).sum();
                let base = tw.weapons.len().saturating_sub(extra);
                // (Also when an ability comes before a tier attack by unlock level: a hero's, e.g.
                // Psi with EmpoweredHeroes starting at level 3; recording psi_l10_mk.)
                let slots: Vec<usize> = match g.tier(g.towers.iter().position(|o| o.id == tw.id).unwrap()).filter(|tr| tr.abilities.iter().any(|a| !a.activate.is_empty() && (a.attack_pos < tr.attacks.len() || tr.attacks.iter().any(|x| x.unlock > a.unlock)))) {
                    Some(tier) => {
                        let mut v = Vec::new();
                        for (ai, a) in tier.attacks.iter().enumerate() {
                            let sh = ability_weapons_before(tier, ai, &tw.abil_order);
                            let before: usize = tier.attacks[..ai].iter().map(|x| x.weapons.len()).sum();
                            v.extend((0..a.weapons.len()).map(|k| before + k + sh));
                        }
                        v.truncate(base);
                        while v.len() < base {
                            v.push(v.len());
                        }
                        v.into_iter().chain(tw.temp.iter().flat_map(|x| { let b = tier_weapons_before_ability(tier, x.slot, &tw.abil_order); (0..x.attack.weapons.len()).map(move |k| b + x.slot + k) })).collect()
                    }
                    None => (0..base).chain(tw.temp.iter().flat_map(|x| (0..x.attack.weapons.len()).map(move |k| base + x.slot + k))).collect(),
                };
                for (wi, st) in tw.weapons.iter().enumerate() {
                    let wi = slots.get(wi).copied().unwrap_or(st.slot);
                    // (A weapon made anew later in the step it fired in, its last throw -2147483648 again: the game's line doesn't show that
                    // throw. types_t60/alch_050_t60 rt 1320, its Transforming Tonic used again.)
                    if st.last as i64 == *rt as i64 && weapons.iter().any(|w| w.1 == wi && w.2 == i32::MIN as i64 && game_ids.iter().position(|x| *x == w.0) == Some(ti)) {
                        continue;
                    }
                    let v = throws_clone.entry((ti, wi)).or_default();
                    if v.last() != Some(&st.last) && st.last > NEVER {
                        v.push(st.last);
                    }
                }
            }
        }
        // SECTION: after the step: state printed for RRBTD6_REC_AT
        if let Some((lo, hi)) = std::env::var("RRBTD6_REC_AT").ok().and_then(|v| v.split_once("..").map(|(a, b)| (a.parse::<i64>().unwrap_or(0), b.parse::<i64>().unwrap_or(0)))) {
            if (lo..=hi).contains(rt) {
                eprintln!("  rt {rt} clone bloons {:?}", g.bloons.iter().map(|b| (b.id, g.names[b.kind].as_str(), b.dist, b.hp, b.rot, g.mrot(b), b.path, b.pos)).collect::<Vec<_>>());
                if env_flag!("DBGFX") {
                    eprintln!("  rt {rt} clone effects {:?}", g.bloons.iter().filter(|b| !b.effects.is_empty()).map(|b| (b.id, b.effects.iter().map(|e| (&*e.id, e.frames_left)).collect::<Vec<_>>())).collect::<Vec<_>>());
                }
                eprintln!("  rt {rt} clone effects {:?}", g.bloons.iter().map(|b| (b.id, b.effects.iter().map(|e| (e.id.clone(), e.frames_left, if let EffectKind::Dot { tick, .. } = e.kind { tick } else if let EffectKind::Slow { mult, .. } = e.kind { mult * 1000.0 + e.layers as f32 } else { e.layers as f32 })).collect::<Vec<_>>())).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone darts {:?}", g.projectiles.iter().map(|p| (p.pos, p.vel, p.pierce, p.frames_left, p.grot, p.z, g.blocker_hit(p.prev, p.spec.vs_blocker_radius, p.z), p.target.is_some(), p.aim, p.seek, p.seek_t)).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone arrive {:?}", g.projectiles.iter().map(|p| (p.uid, p.arrive_at, p.target, p.spec.arrive.as_ref().map(|a| a.time))).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone towerpos {:?}", g.towers.iter().map(|t| (t.pos[0], -t.pos[1])).collect::<Vec<_>>());
                // (DBGVIS: tower DBGVIST's (else 0's) first attack: its spot, the segments it sees, and which bloons.)
                let vt: usize = std::env::var("DBGVIST").ok().and_then(|v| v.parse().ok()).unwrap_or(0); if env_flag!("DBGVIS") { if let Some(at) = g.tier(vt).and_then(|tr| tr.attacks.first()).cloned() { let pos = g.attack_pos(vt); let r = g.buffs.get(vt).map_or(at.range, |b| b.attack_range(&at)); eprintln!("  rt {rt} DBGVIS mode {:?} aims {:?}", g.towers[vt].target, g.towers[vt].aims); eprintln!("  rt {rt} DBGVIS at {pos:?} z {} areas {:?} range {r} segs {:?} visible {:?}", g.stand_z(pos), g.areas.iter().enumerate().filter(|(_, ar)| Game::in_area(pos, ar)).map(|(i, ar)| (i, ar.kind, ar.height, ar.is_blocker)).collect::<Vec<_>>(), g.visible_segments(pos, r, false, Los::of(&at)), g.bloons.iter().filter(|b| g.visible_spot(b, pos, r, true, false, &at).is_some()).map(|b| b.id).collect::<Vec<_>>()); } } if env_flag!("DBGVIS2") { if let Some(at) = g.tier(vt).and_then(|tr| tr.attacks.first()).cloned() { let pos = g.attack_pos(vt); for b in &g.bloons { let k = (b.wind_seg.unwrap_or(b.prev_dist) / 7.0).dmax(0.0) as usize; let q = g.track_segs[b.path as usize].get(k).copied(); eprintln!("  rt {rt} DBGVIS2 {} path {} k {} q {:?} ok {:?} minr {} angle {} clear {:?} centre {:?} z {} eject {:?} tags {:?}/{:?}", b.id, b.path, k, q, g.track_seg_ok[b.path as usize].get(k), at.min_range, g.target_angle_ok(vt, &at, b.pos), q.map(|q| g.seg_line_clear(&at, pos, q)), q.map(|q| g.line_clear(pos, g.stand_z(pos), q)), g.stand_z(pos), Los::of(&at).eject, at.require_tags, at.exclude_tags); } } }
                eprintln!("  rt {rt} clone towers {:?}", g.towers.iter().enumerate().map(|(i, t)| (t.game_rot, t.base_rot, g.range(i), t.weapons.iter().map(|w| (w.last, w.anim, w.rate_frames)).collect::<Vec<_>>(), t.orbit.as_ref().map(|o| (o.speed, o.angle, o.seen)))).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone hits {:?} layers {:?}", g.projectiles.iter().map(|p| (p.hit.small.clone(), p.clear_t, p.clear_hits_next)).collect::<Vec<_>>(), g.bloons.iter().map(|b| (b.id, b.layer, b.lineage.clone())).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone subs {:?}", g.towers.iter().filter(|t| t.sub.is_some()).map(|t| (t.id, t.pos[0], -t.pos[1])).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone air {:?}", g.towers.iter().filter_map(|t| t.air.as_ref().map(|a| (t.id, a.pos[0], -a.pos[1]))).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone hover {:?}", g.towers.iter().filter_map(|t| t.hover.as_ref().map(|h| (t.id, h.pos[0], -h.pos[1]))).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone scrap {:?}", g.scrappers.iter().map(|(k, v)| (*k, v.bloons.clone(), v.scrap)).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone objs {:?} pool {:?} shots {:?}", g.bloons.iter().map(|b| (b.id, b.obj)).collect::<Vec<_>>(), g.pool.iter().rev().take(12).collect::<Vec<_>>(), g.projectiles.iter().map(|p| (p.uid, p.target_obj, p.target_cache)).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone armour {:?} pops {:?} suns {:?}", g.boss_game.as_ref().map(|b| b.armour.iter().map(|l| l.hp).collect::<Vec<_>>()), g.towers.iter().map(|t| (t.pops, t.damage)).collect::<Vec<_>>(), g.towers.iter().map(|t| t.weapons.iter().map(|w| w.sun_stacks).collect::<Vec<_>>()).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone subpos {:?}", g.towers.iter().filter(|t| t.sub.is_some()).map(|t| (t.pos, t.game_rot, t.sub.as_ref().and_then(|s| s.path_index))).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone plist {:?} live {:?}", g.proj_list, g.projectiles.iter().map(|p| p.uid).collect::<Vec<_>>());
                eprintln!("  rt {rt} clone clock {} steps {} round {} active {} pending {} elapsed {} end {} won {} freeplay {} mana {} will {}", g.round_clock, g.steps, g.round, g.round_active, g.pending.len(), g.sim_elapsed, g.end_round, g.won, g.freeplay, g.corvus_first_mana(), g.corvus.values().next().map_or(0, |c| c.will));
                eprintln!("  rt {rt} clone list {:?}", g.path_lists.first());
            }
        }
        // Exact: the recording prints each f32 so it reads back to the same value.
        let mut fg: Vec<(String, u32)> = bloons.iter().map(|b| (b.0.clone(), b.1.to_bits())).collect();
        let mut fc: Vec<(String, u32)> = g.bloons.iter().map(|b| (g.names[b.kind].clone(), b.dist.to_bits())).collect();
        fg.sort();
        fc.sort();
        let same_bloons = fg == fc;
        if !same_bloons {
            frames_diff += 1;
            if std::env::var("RRBTD6_REC_ALLDIFF").is_ok() {
                let og: Vec<_> = fg.iter().filter(|x| !fc.contains(x)).map(|(k, d)| (k.clone(), f32::from_bits(*d))).collect();
                let oc: Vec<_> = fc.iter().filter(|x| !fg.contains(x)).map(|(k, d)| (k.clone(), f32::from_bits(*d))).collect();
                eprintln!("  bloondiff rt {rt}: game {og:?} clone {oc:?}");
                for b in g.bloons.iter().filter(|b| oc.iter().any(|o| o.1 == b.dist)).take(6) {
                    eprintln!("  bloon {} {} effects {:?} zone n {} stuck {:?} made {:?} before {:?} wl {}", b.id, g.names[b.kind], b.effects.iter().map(|e| (e.id.to_string(), e.frames_left, e.layers, e.owner)).collect::<Vec<_>>(), b.zone_n, b.zone_stuck, b.zone_made, b.zone_before, b.wl.is_some());
                }
            }
            if first_diff.is_none() {
                first_diff = Some((*rt, fg, fc));
            }
        }
        // SECTION: compares cash, lives, health, pierce
        // Cash, lives, health and pierce (a bloon's health only where the bloons themselves
        // agree: a set that differs is the bloon count above).
        {
            let st = &stats[fi];
            let mut why: Vec<String> = Vec::new();
            if let Some(c) = st.0.filter(|c| *c != g.cash) {
                why.push(format!("cash game {c} clone {}", g.cash));
            }
            why.extend(coop_why.take());
            why.extend(coop.differs(&mut g, fi));
            if let Some(l) = st.1.filter(|l| *l != g.lives) {
                why.push(format!("lives game {l} clone {}", g.lives));
            }
            if same_bloons && !st.2.is_empty() {
                let mut hg = st.2.clone();
                let mut hc: Vec<(String, u32, i64)> = g.bloons.iter().map(|b| (g.names[b.kind].clone(), b.dist.to_bits(), b.hp as i64)).collect();
                hg.sort();
                hc.sort();
                if hg != hc {
                    let one = hg.iter().zip(&hc).find(|(a, b)| a != b);
                    why.push(format!("health {:?}", one.map(|(a, b)| (a.0.clone(), f32::from_bits(a.1), a.2, b.2))));
                }
            }
            for &(x, y, pi) in &st.3 {
                let at: Vec<u32> = g.projectiles.iter().filter(|p| bits(p.pos[0]) == x && bits(-p.pos[1]) == y).map(|p| p.pierce.to_bits()).collect();
                // (A Takedown's hook is kept apart from the projectiles, without its 9999999.)
                let hook = f32::from_bits(pi) == 9_999_999.0 && g.hooks.iter().any(|h| bits(h.pos[0]) == x && bits(-h.pos[1]) == y);
                // (Two of the game's at one spot, one of them a bolt or shot in its last frame, which ours no longer has: rt_0656 rt 2547,
                // a bolt under the explosion it left, rt_0106 rt 3596.)
                let twin = st.3.iter().any(|o| (o.0, o.1) == (x, y) && at.contains(&o.2));
                if !at.is_empty() && !at.contains(&pi) && !hook && !twin {
                    why.push(format!("pierce at ({}, {}) game {} clone {:?}", f32::from_bits(x), f32::from_bits(y), f32::from_bits(pi), at.iter().map(|b| f32::from_bits(*b)).collect::<Vec<_>>()));
                    break;
                }
            }
            if !why.is_empty() {
                state_diff += 1;
                if std::env::var("RRBTD6_REC_ALLDIFF").is_ok() {
                    eprintln!("  statediff rt {rt}: {}", why.join("; "));
                }
                if first_state.is_none() {
                    first_state = Some((*rt, why.join("; ")));
                }
            }
        }
        if g.sim_elapsed as i64 != times[fi] && time_off.is_none() {
            time_off = Some((*rt, times[fi], g.sim_elapsed));
        }
        // SECTION: compares bloons' order, positions, projectiles
        if let Some(l) = &lists[fi] {
            let by_id: std::collections::HashMap<u64, &Bloon> = g.bloons.iter().map(|b| (b.id, b)).collect();
            let c: Vec<(String, u32)> = g.path_lists.first().into_iter().flatten().filter(|e| e.1).filter_map(|e| by_id.get(&e.0)).map(|b| (g.names[b.kind].clone(), b.dist.to_bits())).collect();
            if *l != c {
                lists_diff += 1;
                if first_list.is_none() {
                    first_list = Some((*rt, l.iter().map(|(k, d)| (k.clone(), f32::from_bits(*d))).collect::<Vec<_>>(), c.iter().map(|(k, d)| (k.clone(), f32::from_bits(*d))).collect::<Vec<_>>()));
                }
            }
        }
        let mut pg = places[fi].clone();
        let mut pc: Vec<(u8, u32, u32)> = g.bloons.iter().map(|b| (0, bits(b.pos[0]), bits(-b.pos[1]))).chain(g.projectiles.iter().map(|p| (1, bits(p.pos[0]), bits(-p.pos[1])))).chain(g.towers.iter().flat_map(|t| t.orbit.iter().flat_map(|o| o.glaives.iter())).map(|p| (1, bits(p[0]), bits(-p[1])))).chain(g.hooks.iter().map(|h| (1, bits(h.pos[0]), bits(-h.pos[1]))))
            .chain((0..g.towers.len()).filter(|&i| g.tier(i).and_then(|tr| tr.air.as_ref()).is_some_and(|a| (has_pm && !a.patterns.is_empty()) || (has_hm && a.heli.is_some())))
                .filter_map(|i| g.towers[i].air.as_ref().map(|a| (2, bits(a.pos[0]), bits(-a.pos[1])))))
            // (A grapple pet's AirUnit (the Condor's PathMovement, no pattern): the bird,
            // at its pet's spot until it first flies: recording map_cornfield_beast_204_r40
            // PM 849 (-10, -2) at rt 1, (-10, -32) after.)
            .chain((0..g.towers.len()).filter(|&i| has_pm && g.tier(i).is_some_and(|tr| tr.air.as_ref().is_some_and(|a| a.patterns.is_empty() && a.heli.is_none()) && tr.grapple.is_some()))
                .map(|i| { let tw = &g.towers[i]; let first = tw.sub.as_ref().is_some_and(|s| s.age < 2.0); let p = if first { tw.pos } else { tw.air.as_ref().map_or(tw.pos, |a| a.pos) }; (2, bits(p[0]), bits(-p[1])) }))
            .collect();
        pc.extend(planes_before.iter().filter(|x| !pc.contains(&(2, bits(x.1[0]), bits(-x.1[1])))).collect::<Vec<_>>().into_iter().map(|x| (2, bits(x.1[0]), bits(-x.1[1]))));
        if !has_p && seed.is_none() && !env_flag!("RRBTD6_NO_RECNOPROJ") {
            pc.retain(|x| x.0 != 1);
        }
        // P-RECPADPLANE (harness): a Heli Pilot set down between two frames stands on its pad at height 0 in the game's first; the clone
        // sets it down with the next step, so a missing one there is no difference. cov_economy/cov_cash_10 rt 46591, one placed as the
        // round ends. RRBTD6_NO_RECPADPLANE.
        pg = pg.into_iter().filter_map(|(kind, x, y)| match kind {
            3 => (env_flag!("RRBTD6_NO_RECPADPLANE") || pc.contains(&(2, x, y))).then_some((2, x, y)),
            _ => Some((kind, x, y)),
        }).collect();
        // P-RECSHREDPLACED (harness, as P-RECPADPLANE): a Bloonscrapper set down between two frames has its standing shredHit projectile in the
        // game's first (P-SHREDPLACED); the clone sets it down with the next step, so one missing at its spot there is no difference.
        // x_int_h_rosalia5, 6 rt 180. RRBTD6_NO_RECSHREDPLACED.
        if !env_flag!("RRBTD6_NO_RECSHREDPLACED") {
            for &(k, _) in late.iter().filter(|l| l.1 == fi + 1 && !refused.contains(&l.0)) {
                let (id, x, y) = (&towers[k].0, towers[k].1, towers[k].2);
                let shot = (1, bits(x), bits(y));
                if id.starts_with("Bloonscrapper") && !pc.contains(&shot) {
                    if let Some(i) = pg.iter().position(|q| *q == shot) {
                        pg.remove(i);
                    }
                }
            }
        }
        // P-RECPADRAISED (harness, P-RECPADPLANE on raised ground): the same for a plane or Heli whose tower stands higher than 0, at its tower's
        // spot in the game's first frame. exam_open/exam_a_013 rt 36778 (a Heli at 245), exam_a_057 rt 38342 (an Ace at 55). RRBTD6_NO_RECPADRAISED.
        if !env_flag!("RRBTD6_NO_RECPADRAISED") {
            for &(k, _) in late.iter().filter(|l| l.1 == fi + 1 && !refused.contains(&l.0)) {
                let plane = (2, bits(towers[k].1), bits(towers[k].2));
                if !pc.contains(&plane) {
                    if let Some(i) = pg.iter().position(|q| *q == plane) {
                        pg.remove(i);
                    }
                }
            }
        }
        pg.sort();
        pc.sort();
        if std::env::var("TMPWIN").ok().and_then(|v| v.parse::<i64>().ok()).is_some_and(|w| (*rt as i64 - w).abs() <= 6) {
            let k1 = |v: &Vec<(u8, u32, u32)>| v.iter().filter(|x| x.0 == 1).map(|&(_, x, y)| (f32::from_bits(x), f32::from_bits(y))).collect::<Vec<_>>();
            eprintln!("  WIN rt {rt}: game {:?}\n  WIN rt {rt}: clone {:?}", k1(&pg), k1(&pc));
        }
        if pg != pc {
            places_diff += 1;
            if std::env::var("RRBTD6_REC_ALLDIFF").is_ok() {
                let only = |v: &Vec<(u8, u32, u32)>, o: &Vec<(u8, u32, u32)>| v.iter().filter(|x| !o.contains(x)).map(|&(k, x, y)| (k, f32::from_bits(x), f32::from_bits(y))).collect::<Vec<_>>();
                eprintln!("  posdiff rt {rt}: game {:?} clone {:?}", only(&pg, &pc), only(&pc, &pg));
                if std::env::var("DBGPROJ").is_ok() { for p in &g.projectiles { eprintln!("  PROJ rt {rt} {} pos ({}, {}) vel {:?} born {} dir {:?} rot {:?}", p.spec.pid, p.pos[0], -p.pos[1], p.vel, p.born, p.dir, p.grot); } }
            }
            if first_place.is_none() {
                first_place = Some((*rt, pg, pc));
            }
        }
        // SECTION: compares the weapons' throws
        for (tid, wi, last) in weapons {
            let ti = match game_ids.iter().position(|x| x == tid) {
                Some(i) => i,
                None => {
                    game_ids.push(*tid);
                    game_ids.len() - 1
                }
            };
            let v = throws_game.entry((ti, *wi)).or_default();
            if v.last() != Some(last) && *last > i32::MIN as i64 {
                v.push(*last);
            }
        }
        // (The recorder lists towers with weapons only; an ability's ActivateAttack weapons are listed from
        // its Initialise, used or not: P-ABILNEWWEAPON's marks count too.)
        for tw in g.towers.iter().filter(|tw| !tw.weapons.is_empty() || !tw.takedown_throws.is_empty()) {
            let ti = match clone_ids.iter().position(|x| *x == tw.id) {
                Some(i) => i,
                None => {
                    clone_ids.push(tw.id);
                    clone_ids.len() - 1
                }
            };
            // (A tower Total Transformation has just taken: the game's W lines have the form's weapons from this
            // frame on, the clone's list only from the next, so a throw of this very frame isn't in the
            // recording: more_combo2/cmb1140 rt 3193, a Sentry thrown as the Engineer transforms.)
            let fresh_form = tw.morph.is_some() && !morphed_before.contains(&tw.id);
            for st in tw.weapons.iter().filter(|_| !fresh_form) {
                let wi = st.slot;
                // (Made anew in the step it fired in, as above: cov_pairs/cov_pair_009 rt 1850, a Bomb Shooter's ability just before Striker Jones's
                // Artillery Support resets it.)
                if st.last as i64 == *rt as i64 && weapons.iter().any(|w| w.1 == wi && w.2 == i32::MIN as i64 && game_ids.iter().position(|x| *x == w.0) == Some(ti)) {
                    continue;
                }
                let v = throws_clone.entry((ti, wi)).or_default();
                if v.last() != Some(&st.last) && st.last > NEVER {
                    v.push(st.last);
                }
            }
            for &(wi, at) in &tw.takedown_throws {
                let v = throws_clone.entry((ti, wi)).or_default();
                if !v.contains(&at) {
                    v.push(at);
                }
            }
        }
        morphed_before = g.towers.iter().filter(|tw| tw.morph.is_some()).map(|tw| tw.id).collect();
    }
    if let Some(l) = lent {
        _ = l.to.send((g, true));
        return None;
    }
    let name = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().to_string();
    let mut throw_report = Vec::new();
    let keys: std::collections::BTreeSet<(usize, usize)> = throws_game.keys().chain(throws_clone.keys()).copied().collect();
    let mut throws_ok = true;
    for k in keys.into_iter().filter(|_| has_w || seed.is_some() || env_flag!("RRBTD6_NO_RECNOPROJ")) {
        let (a, b) = (throws_game.get(&k).cloned().unwrap_or_default(), throws_clone.get(&k).cloned().unwrap_or_default());
        let first = (0..a.len().dmax(b.len())).find(|&i| a.get(i) != b.get(i));
        if let Some(i) = first {
            throws_ok = false;
            throw_report.push(format!("tower {} weapon {}: {} vs {} throws, #{i} game {:?} clone {:?}", k.0, k.1, a.len(), b.len(), a.get(i), b.get(i)));
        }
    }
    // (Towers are numbered as they first list weapons; two that start in one frame, a Beast Handler's beast and a
    // Mermonkey's totem, can come in the other order (recording rt_0016): the same towers' throws in any order.)
    if !throws_ok {
        let by_tower = |m: &std::collections::BTreeMap<(usize, usize), Vec<i64>>| {
            let mut t: std::collections::BTreeMap<usize, Vec<(usize, Vec<i64>)>> = Default::default();
            for (k, v) in m.iter().filter(|(_, v)| !v.is_empty()) {
                t.entry(k.0).or_default().push((k.1, v.clone()));
            }
            let mut v: Vec<_> = t.into_values().collect();
            v.sort();
            v
        };
        throws_ok = by_tower(&throws_game) == by_tower(&throws_clone);
    }
    let ok = frames_diff == 0 && throws_ok && places_diff == 0 && lists_diff == 0 && state_diff == 0 && time_off.is_none();
    eprintln!(
        "{} {name}: {} frames, bloon frames differing {frames_diff}, position frames differing {places_diff}, list order frames differing {lists_diff}, weapons {}, state frames differing {state_diff}",
        if ok { "MATCH" } else { "DIFF " },
        frames.len(),
        if throws_ok { "same".to_string() } else { throw_report.join("; ") }
    );
    if let Some((rt, why)) = &first_state {
        eprintln!("    first state difference (cash / lives / health / pierce) at roundTime {rt}: {why}");
    }
    if let Some((rt, a, b)) = &first_diff {
        let only_game: Vec<_> = a.iter().filter(|x| !b.contains(x)).map(|(t, d)| (t, f32::from_bits(*d))).collect();
        let only_clone: Vec<_> = b.iter().filter(|x| !a.contains(x)).map(|(t, d)| (t, f32::from_bits(*d))).collect();
        eprintln!("    first bloon difference at roundTime {rt}: only in game {:?}, only in clone {:?}", only_game, only_clone);
    }
    if let Some((rt, t, c)) = time_off {
        eprintln!("    frame count out of step from roundTime {rt}: game {t}, clone {c}");
    }
    // SECTION: prints the result: MATCH or DIFF with the first differences
    if let Some((rt, a, b)) = &first_list {
        eprintln!("    first list order difference at roundTime {rt}:
  game  {:?}
  clone {:?}", a, b);
    }
    if let Some((rt, a, b)) = &first_place {
        // (With how often: two lists of the same spots can differ in how many stand on one.)
        let show = |v: &Vec<(u8, u32, u32)>, o: &Vec<(u8, u32, u32)>| { let mut left = o.clone(); v.iter().filter(move |x| match left.iter().position(|y| y == *x) { Some(i) => { left.swap_remove(i); false } None => true }).map(|&(k, x, y)| (match k { 0 => "bloon", 1 => "proj", _ => "plane" }, f32::from_bits(x), f32::from_bits(y))).collect::<Vec<_>>() };
        eprintln!("    first position difference at roundTime {rt}: only in game {:?}, only in clone {:?}", show(a, b), show(b, a));
    }
    if let Some((t, m, c)) = first_mana {
        eprintln!("    first mana difference at time {t}: game {m}, clone {c}");
    }
    // The end screens' player stats after the replay (compare a recording's end-screen text).
    let star = g.towers.iter().filter(|t| t.sub.is_none()).max_by_key(|t| t.pops).map(|t| (t.tiers, t.pops));
    eprintln!("    stats {:?} monkey star {star:?} callout {:?}", g.stats, crate::callouts::pick(&g.stats, &g.difficulty, g.freeplay_seed));
    for t in &g.towers {
        eprintln!("    tower {} {:?} pops {} cash earned {}", g.tower_defs[t.def].0, t.tiers, t.pops, t.cash_earned);
    }
    // Monkey XP earned (the game's per round: its "X" lines, Btd6Player.DrainXP).
    eprintln!("    xp account {} towers {:?}", g.xp_account, g.xp_towers);
    if verbose {
        eprintln!("    throws game {:?}", throws_game);
        eprintln!("    throws clone {:?}", throws_clone);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program built elsewhere replays an old recording (no mode in its header) in its scenario's mode, and stops
    /// when it can't look the mode up.
    #[test]
    fn an_old_recordings_mode_comes_from_its_scenario_wherever_the_program_was_built() {
        let here = std::env::current_dir().unwrap();
        assert!(here.join("../tools/mod/scenarios").is_dir(), "tests run in renderer/");
        let dir = repo_dir("tools/mod/scenarios").unwrap();
        assert!(dir.is_relative(), "the folder it runs in goes before the one it was built in: {dir:?}");
        assert_eq!(scenario_mode(Some(&dir), "dart_paragon_deg_r40").as_deref(), Some("Clicks"));
        assert_eq!(scenario_mode(Some(&dir), "no such scenario"), None);
        assert!(std::panic::catch_unwind(|| scenario_mode(None, "dart_paragon_deg_r40")).is_err(), "no folder: no guess");
        // Every other folder the replayer needs at run time goes the same way or through an environment variable.
        let src = include_str!("rec_replay.rs");
        let built_in = src.lines().filter(|l| l.contains(concat!("env!(\"CARGO_", "MANIFEST_DIR\")")) && !l.contains("RRBTD6_REC_DATA")).count();
        assert_eq!(built_in, 1, "only repo_dir may use the folder the program was built in");
    }
}

/// The game's tower list (TD lines) after frame `fi`.
fn td_list(lists: &[(usize, Vec<u64>)], fi: usize) -> &[u64] {
    let n = lists.partition_point(|l| l.0 <= fi);
    if n == 0 { &[] } else { &lists[n - 1].1 }
}

/// The last frame that lists the recorder's tower `k` of frame `at`, when it goes within ten frames.
fn td_last(lists: &[(usize, Vec<u64>)], k: usize, at: usize) -> Option<usize> {
    let id = *td_list(lists, at.checked_sub(1)?).get(k)?;
    (at..at + 10).find(|&f| !td_list(lists, f).contains(&id))
}

/// P-TOWERNUMBERS: our tower for the recorder's number `k` in what it did before frame `at` (`ids`: the game's id, ours). A tower placed for
/// that same frame isn't in the list yet: it stands at the end.
fn td_tower(g: &Game, lists: &[(usize, Vec<u64>)], ids: &[(u64, u64)], k: usize, at: usize) -> Option<usize> {
    let list = if at == 0 { &[][..] } else { td_list(lists, at - 1) };
    let ours = |x: &u64| ids.iter().find(|i| i.0 == *x).map(|i| i.1);
    let new = ids.iter().filter(|i| !list.contains(&i.0) && (at == 0 || td_list(lists, at).contains(&i.0))).map(|i| i.1);
    let id = list.iter().filter_map(ours).chain(new).nth(k)?;
    g.towers.iter().position(|t| t.id == id)
}

/// One tower's ability (`# tability`): the k-th placed tower's, by AbilityModel name. force is Activate(true), which neither
/// needs nor starts the cooldown. Err: no such tower or ability.
fn tower_ability(g: &mut Game, k: usize, model: &str, force: bool, points: Option<&[[f32; 2]]>) -> Result<bool, Vec<String>> {
    let Some(t) = g.towers.iter().enumerate().filter(|(_, t)| t.sub.is_none()).nth(k).map(|(i, _)| i) else { return Err(vec![]) };
    let m = model.to_lowercase();
    // (By AbilityModel name first: Turbo Charge's is plain "AbilityModel_Ability".)
    let abs: Vec<(String, String)> = g.tier(t).map(|tr| tr.abilities.iter().map(|a| (a.name.clone(), a.model.clone())).collect()).unwrap_or_default();
    let by_model = abs.iter().find(|a| !a.1.is_empty() && a.1.replace(' ', "_") == model).map(|a| a.0.clone());
    let Some(name) = by_model.or_else(|| abs.iter().map(|a| &a.0).find(|n| m.contains(&n.replace(' ', "").to_lowercase())).cloned()) else {
        return Err(abs.into_iter().map(|a| a.0).collect());
    };
    let saved = (g.towers[t].ability_cd.clone(), g.towers[t].ability_charges.clone());
    if force {
        g.towers[t].ability_cd.remove(&name);
        g.towers[t].ability_charges.remove(&name);
    }
    let ok = g.ability_on_tower_plain(t, &name);
    if force {
        (g.towers[t].ability_cd, g.towers[t].ability_charges) = saved;
    }
    // (SetAbilityCustomInputData is queued, the recorder's Activate isn't: the activation still has the
    // points before these. Recording visual/vis_carpet rt 592: the bombs fall along the default line.)
    if let Some([a, b]) = points.filter(|_| !env_flag!("RRBTD6_NO_ABILITYPOINTS")) {
        g.towers[t].pab.carpet_line = Some([*a, *b]);
    }
    Ok(ok)
}

/// A "# target" / "# set ... target" id: the game's TargetType id, which for a set point (Spike Factory, Skywarden) is
/// "TargetSelectedPoint" (TowerModel.targetTypes).
fn recorded_target(id: &str) -> TargetMode {
    let id = if id == "TargetSelectedPoint" { "Point" } else { id };
    TargetMode::parse(id).unwrap_or_else(|| panic!("target {id}"))
}
