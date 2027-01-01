//! The boss fight HUD: the game's BossUI prefab (ui/prefabs/BossUi.json, script
//! Races.BossUI), shown in a boss event game. UpdateHealthAndShield: the health bar's InnerBar
//! (a horizontal filled Image) at health / maxHealth and BossHpTxt; StarsOn: one star per tier
//! (the current tier's lit); the skull markers (AbilityMarkersGroup, filled by ShowSkulls with
//! skullPrefab = ui/prefabs/BossAbilityMarker.json). Not drawn yet (docs/dev/BOSSES.md): the
//! frozen skulls (SkullIce), the tail bar, the score a beaten tier shows (BossLeaderboardScoreReached)
//! in a ranked boss event with a leaderboard.
use crate::game::Game;
use crate::uitree::{draw_tree, Ctx, Node, R};
use crate::frontend::apply_animation;
use serde_json::Value;
use std::path::Path;

const OBJ: &str = "BossUiPosition/AnimatedContainerBoss/BossObj";

/// Helpers.ToGameCompletionTimeDisplay (@0x1806888b0) of a TimeSpan from seconds (TimeSpan.FromSeconds:
/// whole milliseconds, half away from zero): "mm\\:ss\\.ff" under an hour, "hh\\:mm\\:ss\\.ff" under a
/// day, else "d\\ hh\\:mm\\:ss\\.ff"; "-" before a negative one.
pub fn completion_time(secs: f64) -> String {
    let ms = (secs * 1000.0 + if secs < 0.0 { -0.5 } else { 0.5 }) as i64;
    let a = ms.unsigned_abs();
    let (ff, s, m, h, d) = (a / 10 % 100, a / 1000 % 60, a / 60_000 % 60, a / 3_600_000 % 24, a / 86_400_000);
    let t = if d >= 1 { format!("{d} {h:02}:{m:02}:{s:02}.{ff:02}") } else if h >= 1 { format!("{h:02}:{m:02}:{s:02}.{ff:02}") } else { format!("{m:02}:{s:02}.{ff:02}") };
    if ms < 0 { format!("-{t}") } else { t }
}

/// Whether the penalty timer's stopwatch and plus are off at step `now` (BossPenaltyTimerUpdate 58.2
/// @0x180eb6260: "PenaltyWarning" 300 frames before the penalty starts, at the game's own speed; its
/// clip PenaltyWarningAnim, 4 s: off in the second and the fourth second. OnRoundEnd cancels it).
fn penalty_blinks(now: u64, from: u64) -> bool {
    (now + 300).checked_sub(from).is_some_and(|t| matches!(t / 60, 1 | 3))
}

const CONDITIONS: &str = "BossUiPosition/VictoryConditions";

pub(super) struct BossHud {
    tree: Option<Node>,
    /// ui/runtime/boss_ui.json (tools/assets/export_boss_ui.py): BossData's sprites by BossType.
    sprites: serde_json::Value,
    /// BossUI.skullPrefab (AbilityMarker) and the fractions its copies stand for.
    marker: Option<Node>,
    skulls: Vec<f32>,
    /// The panel's own Animators (ui/runtime/BossUi.json, BossAbilityMarker.json) and what they play.
    clips: Value,
    marker_clips: Value,
    play: Play,
    /// The rounds the next boss comes in (bossArrivalTxt), as last written: with the panel's opening and
    /// each round's start.
    arrival: Option<i32>,
}

/// What the panel's Animators are at: seconds of the panel's clock, the simulation step it was last drawn in.
#[derive(Default)]
struct Play {
    clock: f32,
    step: u64,
    /// The boss's bar and the wait panel: out or slid away, and since when (None: not yet out).
    shown: Option<(bool, f32)>,
    waits: Option<(bool, f32)>,
    armour: Option<f32>,
    /// Since when the Diamondback's tail shield is broken.
    emptied: Option<f32>,
    /// The armour last seen, and until when its edge plays (UpdateArmourUI: 60 frames after it changed).
    filled: f32,
    edge: Option<(f32, f32)>,
    immune: (i32, f32),
    heat: Option<f32>,
    /// The Lych's regrow icon: whether it is on, and since when.
    regrow: Option<(bool, f32)>,
    /// Health last seen, since when the green pluses rise.
    health: i32,
    healed: Option<f32>,
    /// Since when each skull burns.
    burns: Vec<Option<f32>>,
    alive: bool,
}

/// The regrow icon's scale curve (BossUi.json, Regrow/On and /Disabled: keys of time, value and tangent).
fn icon_scale(t: f32) -> f32 {
    const K: [[f32; 3]; 3] = [[0.0, 0.0, 2.435_621], [0.387_984, 0.944_982, 1.262_758_7], [1.0, 1.0, 0.089_896_45]];
    let t = t.clamp(0.0, 1.0);
    let [a, b] = if t < K[1][0] { [K[0], K[1]] } else { [K[1], K[2]] };
    let d = b[0] - a[0];
    let u = (t - a[0]) / d;
    let (u2, u3) = (u * u, u * u * u);
    (2.0 * u3 - 3.0 * u2 + 1.0) * a[1] + (u3 - 2.0 * u2 + u) * d * a[2] + (3.0 * u2 - 2.0 * u3) * b[1] + (u3 - u2) * d * b[2]
}

/// A panel's slide Animator on its bool "VisibleState": the clip and the time into it; None: not (or no longer) on the screen.
fn slide(was: &mut Option<(bool, f32)>, open: bool, now: f32) -> Option<f32> {
    match *was {
        Some((o, _)) if o == open => {}
        None if !open => return None,
        _ => *was = Some((open, now)),
    }
    was.map(|(_, t)| now - t).filter(|t| open || *t < 1.0 / 6.0)
}

/// Animator clips from a UI prefab's runtime export, their paths as `Node::find` wants them (without the prefab's root).
pub(crate) fn clips(ui: &Path, name: &str, root: &str) -> Value {
    let mut all: Value = std::fs::read_to_string(ui.join(format!("runtime/{name}.json"))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    for animator in all["animators"].as_array_mut().into_iter().flatten() {
        for clip in animator["clips"].as_array_mut().into_iter().flatten() {
            for binding in clip["bindings"].as_array_mut().into_iter().flatten() {
                if let Some(p) = binding["path"].as_str().and_then(|p| p.strip_prefix(root)) {
                    binding["path"] = p.trim_start_matches('/').to_owned().into();
                }
            }
        }
    }
    all
}

impl BossHud {
    pub fn load(dir: &Path) -> Self {
        // BossUi.prefab is the boss events' HUD (script BossUI). Older data has only Boss Rush's
        // variant (RushUI): its rush-only parts go there, as RushUI.SetupRushUI hides killCounter
        // outside Rogue rush and only RushUI.ShowBossAliveUI fills standardImg.
        let event = Node::load(&dir.join("BossUi.json"));
        let rush = event.is_none();
        let mut tree = event.or_else(|| Node::load(&dir.join("BossUI-RushUi.json")));
        if let Some(n) = &mut tree {
            if rush {
                n.set_active(&format!("{OBJ}/StandardIcon"), false);
                n.set_active(&format!("{OBJ}/KillCounter"), false);
            }
            for p in ["BossUiPosition/CtObject", "BossUiPosition/LeaderboardsGroup"] {
                n.set_active(p, false);
            }
            for p in ["HeatBar", "DiamondbackTailBar", "HealthGain", "DiamondbackHealthBar", "BossImmunityObject", "DreadbloonArmourBar", "PhayzeArmourBar", "LychArmourBar", "HPBar/RedFlash", "TimerSmall",
                // bossTimerObj: Initialise (58.2 @0x180ec7c60) shows it in no Boss Challenge.
                "TimerBG", "HPBar/CamoIcon", "HPBar/Regrow"] {
                n.set_active(&format!("{OBJ}/{p}"), false);
            }
        }
        let sprites = dir.parent().and_then(|ui| std::fs::read_to_string(ui.join("runtime/boss_ui.json")).ok())
            .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let marker = Node::load(&dir.join("BossAbilityMarker.json")).map(|mut m| {
            // The Animator's idle state, as on screen: the grey skull on its line, no ice.
            m.set_active("SkullIce", false);
            m
        });
        BossHud { tree, sprites, marker, skulls: Vec::new(),
            clips: dir.parent().map(|ui| clips(ui, "BossUi", "BossUi")).unwrap_or_default(),
            marker_clips: dir.parent().map(|ui| clips(ui, "BossAbilityMarker", "AbilityMarker")).unwrap_or_default(),
            play: Play::default(), arrival: None }
    }

    /// Draws the panel over the map in a boss game: the boss's bar, or while none is out how long till the next comes.
    /// The bars of the bosses a mod's normal rounds send: the event's panel, one under the other.
    fn draw_waves(&mut self, game: &Game, placing: bool, map: R, ctx: &mut Ctx) {
        let bosses = game.wave_bosses();
        let Some(n) = &mut self.tree else { return };
        if bosses.is_empty() || placing { return; }
        n.set_active(CONDITIONS, false);
        n.set_active("BossUiPosition/AnimatedContainerBossWait", false);
        n.set_active("BossUiPosition/AnimatedContainerBoss", true);
        apply_animation(n, &self.clips, "BossUiSlide", "BossUiSlideOpen", Some(10.0));
        for off in ["HealthGain", "HeatBar", "HPBar/CamoIcon", "HPBar/Regrow", "BossImmunityObject", "DreadbloonArmourBar", "LychArmourBar", "PhayzeArmourBar", "TimerSmall"] {
            n.set_active(&format!("{OBJ}/{off}"), false);
        }
        // (Name and health on one line, smaller when long; the event's own panel keeps its text as it was.)
        let hp = format!("{OBJ}/BossHpTxt");
        let was = n.find_mut(&hp).and_then(|x| x.txt.as_mut()).map(|t| { let was = (t.wrap, t.auto); (t.wrap, t.auto) = (false, true); was });
        for (k, (health, max, boss)) in bosses.into_iter().enumerate() {
            let prop = if max > 0 { health.max(0) as f32 / max as f32 } else { 0.0 };
            if let Some(img) = n.find_mut(&format!("{OBJ}/HPBar/InnerBar")).and_then(|x| x.img.as_mut()) {
                img.fill_amount = prop;
            }
            let n0 = |v: i32| crate::tower_xp::format_n0(v.max(0) as f64);
            let name = format!("{}{}", if boss.elite { "Elite " } else { "" }, boss.family);
            n.set_text(&format!("{OBJ}/BossHpTxt"), &format!("{name}  {} / {}", n0(health), n0(max)));
            let icon = self.sprites[boss.family.as_str()][if boss.elite { "eliteHudIcon" } else { "normalHudIcon" }].as_str();
            n.set_sprite(&format!("{OBJ}/BossIcon"), icon);
            n.set_active(&format!("{OBJ}/BossIcon"), icon.is_some());
            for s in 1..=5 {
                n.set_img_color(&format!("{OBJ}/StarsOn/Star{s}"), if s > boss.tier as usize { macroquad::prelude::Color::new(0.0, 0.0, 0.0, 0.396) } else { macroquad::prelude::WHITE });
            }
            let bar = n.rect(&format!("{OBJ}/HPBar/InnerBar")).map_or(0.0, |r| r.w);
            let width = n.rect(&format!("{OBJ}/AbilityMarkersGroup")).map_or(0.0, |r| r.w);
            if let (Some(group), Some(marker)) = (n.find_mut(&format!("{OBJ}/AbilityMarkersGroup")), &self.marker) {
                group.children = boss.skulls.iter().map(|&v| {
                    let mut m = marker.clone();
                    m.active = width > 0.0;
                    let x = if width > 0.0 { bar * v / width } else { 0.0 };
                    (m.rt.amin.x, m.rt.amax.x, m.rt.pos.x) = (x, x, 0.0);
                    m.set_active("SkullActivated", prop <= v);
                    m
                }).collect();
            }
            draw_tree(n, R { min: map.min + macroquad::math::vec2(0.0, map.size.y * -0.12 * k as f32), ..map }, ctx);
        }
        if let (Some((wrap, auto)), Some(t)) = (was, n.find_mut(&hp).and_then(|x| x.txt.as_mut())) { (t.wrap, t.auto) = (wrap, auto); }
        // (The event's own panel sets its skulls afresh.)
        self.skulls.clear();
    }

    pub fn draw(&mut self, game: &Game, placing: bool, map: R, ctx: &mut Ctx) {
        if game.boss_event().is_none() {
            return self.draw_waves(game, placing, map, ctx);
        }
        let Some(n) = &mut self.tree else { return };
        const WAIT: &str = "BossUiPosition/AnimatedContainerBossWait";
        let wait = game.boss_wait();
        // (One step's worth per picture that has a new step: the panel's Animators don't fast-forward and stand in a pause.)
        let p = &mut self.play;
        if game.sim_elapsed != p.step {
            if game.sim_elapsed < p.step {
                *p = Play::default();
                // (A match begun again: <Initialise>d__95 @0x180ec7c60 sets the text anew, before any round runs.)
                self.arrival = None;
            }
            p.step = game.sim_elapsed;
            p.clock += crate::particles::real_clock_dt(p.step).unwrap_or(1.0 / 60.0);
        }
        let now = p.clock;
        let clips = &self.clips;
        let boss = game.boss_event();
        // BossUI.Initialise (<Initialise>d__95 @0x180ec7c60): Battle Mode shows what it is played for (the
        // small timer, the tiers or the cash used) and the penalty timer.
        let ranked = boss.is_some_and(|b| b.ranked);
        let playing = |scoring: u8| ranked && boss.is_some_and(|b| b.scoring == scoring);
        n.set_active(CONDITIONS, playing(1) || playing(2));
        n.set_active(&format!("{CONDITIONS}/LeastTiersUsed"), playing(1));
        n.set_active(&format!("{CONDITIONS}/LeastCashUsed"), playing(2));
        n.set_text(&format!("{CONDITIONS}/LeastTiersUsed/Text"), &crate::tower_xp::format_n0(game.stats.tiers_used as f64));
        n.set_text(&format!("{CONDITIONS}/LeastCashUsed/Text"), &crate::tower_xp::format_n0(game.stats.cash_spent.floor()));
        n.set_active(&format!("{OBJ}/TimerSmall"), playing(0));
        n.set_text(&format!("{OBJ}/TimerSmall/TimerTxt"), &completion_time(game.boss_time().unwrap_or(0.0)));
        // BossData.normalHudIcon / eliteHudIcon (GameData.bosses) on the panels' BossIcon.
        let icon = boss.and_then(|b| self.sprites[b.family.as_str()][if b.elite { "eliteHudIcon" } else { "normalHudIcon" }].as_str());
        // ShowBossAliveUI (@0x180eb71c0), ShowInBetweenBossesUI (@0x180eb7650): one panel comes as the other goes; both are away while
        // a tower is being placed (HideShowOnPlacement @0x180eb69f0).
        let status = game.boss_status();
        let fresh = p.shown.is_none() || !p.alive && status.is_some();
        p.alive = status.is_some();
        let bar = slide(&mut p.shown, status.is_some() && !placing, now);
        let next = slide(&mut p.waits, wait.is_some() && !placing, now);
        n.set_active(WAIT, next.is_some());
        n.set_active("BossUiPosition/AnimatedContainerBoss", bar.is_some());
        if let (Some(t), Some((open, _))) = (bar, p.shown) {
            apply_animation(n, clips, "BossUiSlide", if open { "BossUiSlideOpen" } else { "BossUiSlideClose" }, Some(t));
        }
        if let (Some(t), Some((open, _))) = (next, p.waits) {
            apply_animation(n, clips, "BossWaitUISlide", if open { "BossWaitUiSlideOpen" } else { "BossWaitUiSlideClose" }, Some(t));
        }
        if game.round_active || wait.is_none() || self.arrival.is_none() {
            self.arrival = wait;
        }
        if let Some(rounds) = self.arrival {
            // SetArriveInTxt (58.2 @0x180eb6df0).
            let text = |key: &str| crate::uitree::game_text(key).unwrap_or_default();
            let left = if rounds > 1 { text("SomeRounds").replace("{0}", &rounds.to_string()) } else { text("ARound") };
            n.set_text(&format!("{WAIT}/NoBossObj/BossArrivalTxt"), &text("NextBossIn").replace("{0}", &left));
            n.set_sprite(&format!("{WAIT}/NoBossObj/BossIcon"), icon);
            n.set_active(&format!("{WAIT}/NoBossObj/BossIcon"), icon.is_some());
            // BossPenaltyTimerUpdate (@0x180eb6260): white at first, red once there is a penalty.
            let penalty = &format!("{WAIT}/NoBossObj/PenaltyTimerBG");
            let late = boss.map_or(0, |b| b.penalty);
            n.set_active(penalty, ranked);
            let blink = boss.and_then(|b| b.penalty_from).is_some_and(|from| penalty_blinks(game.sim_elapsed, from));
            n.set_active(&format!("{penalty}/Icon"), !blink);
            n.set_active(&format!("{penalty}/Plus"), !blink);
            n.set_text(&format!("{penalty}/TimerTxt"), &if late > 0 { completion_time(late as f64 / 60.0) } else { "00:00:00".into() });
            n.set_text_color(&format!("{penalty}/TimerTxt"), if late > 0 { macroquad::color::Color::new(1.0, 0.0, 0.0, 1.0) } else { macroquad::color::WHITE });
        }
        let Some((health, max, tier)) = status else {
            if bar.is_some() || next.is_some() || ranked {
                draw_tree(n, map, ctx);
            }
            return;
        };
        if fresh {
            (p.health, p.healed, p.armour, p.emptied, p.edge, p.immune, p.heat) = (health, None, None, None, None, (0, now), None);
            p.burns.clear();
        }
        // OnTargetHealed: the "HealthGain" clip from its start.
        if health > p.health {
            p.healed = Some(now);
        }
        p.health = health;
        let heals = p.healed.map(|t| now - t).filter(|t| *t < 1.5833);
        n.set_active(&format!("{OBJ}/HealthGain"), heals.is_some());
        apply_animation(n, clips, "HealthGain", if heals.is_some() { "HealthGain" } else { "HealthGainIdle" }, heals);
        if let Some(img) = n.find_mut(&format!("{OBJ}/HPBar/InnerBar")).and_then(|x| x.img.as_mut()) {
            img.fill_amount = if max > 0 { health.max(0) as f32 / max as f32 } else { 0.0 };
        }
        // BossUI.Update (@0x180eb9500): FormatInt(health, "N0") + " / " + FormatInt(maxHealth, "N0").
        let n0 = |v: i32| crate::tower_xp::format_n0(v.max(0) as f64);
        n.set_text(&format!("{OBJ}/BossHpTxt"), &format!("{} / {}", n0(health), n0(max)));
        // UpdateHealthAndShield (@0x180eb8460): the boss's own armour bar (BossArmourUI.bossID) while it has armour, filled with
        // what is left, its edge at width x fill - width / 2; UpdateHeat (@0x180eb8e50); the immunity badge with its text.
        let (heat, armour, immune, regrow) = game.boss_bar_state();
        if let Some(b) = game.boss_event() {
            let bar = format!("{OBJ}/{}ArmourBar", b.family);
            n.set_active(&bar, armour.is_some());
            if let Some(a) = armour {
                let inner = format!("{bar}/AnimatedArmour/ArmourInnerBar");
                if let Some(i) = n.find_mut(&inner).and_then(|x| x.img.as_mut()) {
                    i.fill_amount = a;
                }
                // (The bar's width in its own units: AnimatedArmour's less the inner bar's inset.)
                let width = n.find(&format!("{bar}/AnimatedArmour")).map_or(0.0, |x| x.rt.size.x) + n.find(&inner).map_or(0.0, |x| x.rt.size.x);
                for edge in ["RockEdgeContainer/RockTextureMask/RockEdge", "EdgeContainer/Edge"] {
                    if let Some(e) = n.find_mut(&format!("{bar}/AnimatedArmour/{edge}")) {
                        e.rt.pos.x = width * (a - 0.5);
                    }
                }
                let came = *p.armour.get_or_insert(now);
                apply_animation(n, clips, "DreadbloonArmourAnim", "DreadbloonArmourIn", Some(now - came));
                if came == now {
                    p.filled = a;
                }
                if a != p.filled {
                    p.filled = a;
                    p.edge = Some((p.edge.map_or(now, |e| e.0), now + 1.0));
                }
                p.edge = p.edge.filter(|e| e.1 > now);
                let (own, hit, idle, len) = match b.family.as_str() {
                    "Dreadbloon" => ("DreadbloonArmourEdgeAnim", "DreadbloonArmourEdgeLoop", "DreadbloonArmourEdgeIdle", 1.0),
                    "Lych" => ("LychEdgeAnimOverride", "LychEdgeHit", "LychEdgeIdle", 0.6667),
                    _ => ("PhayzeEdgeAnimOverride", "PhayzeEdgeHit", "PhayzeEdgeIdle", 1.0),
                };
                apply_animation(n, clips, own, if p.edge.is_some() { hit } else { idle }, p.edge.map(|e| (now - e.0) % len));
            } else {
                p.armour = None;
            }
        }
        n.set_active(&format!("{OBJ}/HeatBar"), heat.is_some());
        // UpdateHeat's triggers: "Overheated" as the fill comes to 1, "OverheatEnd" as it leaves it.
        p.heat = heat.filter(|h| *h >= 1.0).map(|_| p.heat.unwrap_or(now));
        let (clip, at) = match p.heat.map(|t| now - t) {
            Some(t) if t < 0.5 => ("HeatBarOverheat", t),
            Some(t) => ("HeatBarOverheatIdle", (t - 0.5) % 0.3333),
            None => ("HeatBarIdle", now % 0.3333),
        };
        apply_animation(n, clips, "HeatBar", clip, Some(at));
        if let Some(i) = n.find_mut(&format!("{OBJ}/HeatBar/InnerBar")).and_then(|x| x.img.as_mut()) {
            i.fill_amount = heat.unwrap_or(0.0);
        }
        n.set_active(&format!("{OBJ}/HPBar/CamoIcon"), game.boss_camo());
        n.set_active(&format!("{OBJ}/HPBar/Regrow"), regrow.is_some());
        let (shown, on) = regrow.unwrap_or_default();
        n.set_active(&format!("{OBJ}/HPBar/Regrow/On"), shown && on);
        n.set_active(&format!("{OBJ}/HPBar/Regrow/Disabled"), shown && !on);
        // (Each comes with its CustomScaleAnimator, in half a second.)
        p.regrow = shown.then(|| p.regrow.filter(|r| r.0 == on).unwrap_or((on, now)));
        if let Some(x) = p.regrow.and_then(|(on, t)| Some((n.find_mut(&format!("{OBJ}/HPBar/Regrow/{}", if on { "On" } else { "Disabled" }))?, now - t))) {
            x.0.rt.scale = macroquad::prelude::Vec2::splat(icon_scale(x.1 * 2.0));
        }
        n.set_active(&format!("{OBJ}/BossImmunityObject"), immune != 0);
        let set = match immune { 1 => "Primary", 2 => "Military", 4 => "Magic", _ => "Support" };
        if immune != 0 {
            n.set_sprite(&format!("{OBJ}/BossImmunityObject/Group/Icon1"), Some(&format!("Immunity{set}")));
            let text = crate::uitree::game_text(&format!("Dreadbloon{set}Immunity"));
            n.set_text(&format!("{OBJ}/BossImmunityObject/Group/TextGroup/BossImmunityTxt"), text.as_deref().unwrap_or_default());
        }
        if immune as i32 != p.immune.0 {
            p.immune = (immune as i32, now);
        }
        let t = now - p.immune.1;
        // (The Animator's own default while the text comes: only the idle clip switches the glow on, at alpha 0.)
        n.set_active(&format!("{OBJ}/BossImmunityObject/Group/TextGroup/TextGlow"), false);
        apply_animation(n, clips, "DreadbloonImmunityIndicator", if t < 2.35 { "DreadbloonImmunityIn" } else { "DreadbloonImmunityIdle" }, (t < 2.35).then_some(t));
        n.set_sprite(&format!("{OBJ}/BossIcon"), icon);
        // (Data from before frontend 20 has no ui/runtime/boss_ui.json: no icon rather than the Image's plain white.)
        n.set_active(&format!("{OBJ}/BossIcon"), icon.is_some());
        // BossUI.UpdateTail (VERIFIED-DECOMP 58.2 @0x180eb9340): the Diamondback's tail bar, filled by its shield's share,
        // gone without its behaviour. At 0 both of the boss's bars get "Empty", back at 1 "Refill" (isShieldEmptyTriggered).
        // UpdateHealthAndShield (@0x180eb8460): its armour bar shows the boss's health (currentHealthProportion).
        let shield = game.diamond_shield();
        let (tail, own) = (format!("{OBJ}/DiamondbackTailBar"), format!("{OBJ}/DiamondbackHealthBar"));
        n.set_active(&tail, shield.is_some());
        n.set_active(&own, shield.is_some());
        if let Some((left, whole)) = shield {
            let share = left as f32 / whole.max(1) as f32;
            if share <= 0.0 {
                p.emptied.get_or_insert(now);
            } else if share >= 1.0 {
                p.emptied = None;
            }
            for (bar, fill) in [(format!("{tail}/InnerBar"), share), (format!("{own}/AnimatedArmour/ArmourInnerBar"), if max > 0 { health.max(0) as f32 / max as f32 } else { 0.0 })] {
                if let Some(img) = n.find_mut(&bar).and_then(|x| x.img.as_mut()) {
                    img.fill_amount = fill;
                }
            }
            match p.emptied.map(|t| now - t) {
                None => {
                    apply_animation(n, clips, "FortifiedBar", "FortfiedBarIdle", None);
                    apply_animation(n, clips, "DiamondbackHealthBar", "DiamondbackFortifiedON", None);
                }
                Some(t) => {
                    apply_animation(n, clips, "FortifiedBar", if t < 0.5 { "FortfiedBarEmpty" } else { "FortfiedBarEmptyIdle" }, (t < 0.5).then_some(t));
                    apply_animation(n, clips, "DiamondbackHealthBar", "DiamondbackFortifiedOFF", Some(t));
                }
            }
        }
        for s in 1..=5 {
            // starColorOn / starColorOff.
            n.set_img_color(&format!("{OBJ}/StarsOn/Star{s}"), if s > tier { macroquad::prelude::Color::new(0.0, 0.0, 0.0, 0.396) } else { macroquad::prelude::WHITE });
        }
        // ShowSkulls (@0x180eb7770): one skullPrefab per value under skullParent
        // (AbilityMarkersGroup), anchoredPosition.x = hpBarImg.rect.width x value; the group and
        // HPBar share their left edge, so as a fraction of the group: bar width x value / group
        // width (from the last layout). Update (@0x180eb9500): the Animator bool "Ability" is on
        // while currentHealthProportion <= value (SkullActivated, the lit skull with its flames).
        let skulls = game.boss_skulls();
        if skulls != self.skulls {
            self.skulls = skulls;
            if let (Some(group), Some(m)) = (n.find_mut(&format!("{OBJ}/AbilityMarkersGroup")), &self.marker) {
                group.children = self.skulls.iter().map(|_| m.clone()).collect();
            }
        }
        let bar = n.rect(&format!("{OBJ}/HPBar/InnerBar")).map_or(0.0, |r| r.w);
        let width = n.rect(&format!("{OBJ}/AbilityMarkersGroup")).map_or(0.0, |r| r.w);
        let prop = if max > 0 { health.max(0) as f32 / max as f32 } else { 0.0 };
        if let Some(group) = n.find_mut(&format!("{OBJ}/AbilityMarkersGroup")) {
            p.burns.resize(self.skulls.len(), None);
            for ((m, &v), burn) in group.children.iter_mut().zip(&self.skulls).zip(&mut p.burns) {
                m.active = width > 0.0;
                let x = if width > 0.0 { bar * v / width } else { 0.0 };
                m.rt.amin.x = x;
                m.rt.amax.x = x;
                m.rt.pos.x = 0.0;
                // (Once: a boss that heals past a skull again keeps it burnt, the game's Animator state has no way back.)
                if burn.is_none() && prop <= v {
                    *burn = Some(now);
                }
                match *burn {
                    Some(t) if self.marker_clips["animators"].is_array() => { apply_animation(m, &self.marker_clips, "AbilityMarkerStates", "AbilityActivated", Some(now - t)); }
                    _ => { m.set_active("SkullActivated", burn.is_some()); }
                }
            }
        }
        draw_tree(n, map, ctx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_penalty_warning_blinks_twice_before_the_penalty() {
        let off: Vec<u64> = (0..2000).filter(|&now| super::penalty_blinks(now, 1000)).collect();
        assert_eq!(off, (760..820).chain(880..940).collect::<Vec<_>>());
        assert!(!super::penalty_blinks(5, 1000));
    }

    #[test]
    fn the_boss_timer_reads_as_the_game_shows_a_completion_time() {
        use super::completion_time as t;
        assert_eq!(t(0.0), "00:00.00");
        assert_eq!(t(61.0 / 60.0), "00:01.01");
        assert_eq!(t(754.5), "12:34.50");
        assert_eq!(t(3600.0 + 5.0), "01:00:05.00");
        assert_eq!(t(90000.0), "1 01:00:00.00");
        assert_eq!(t(-2.0), "-00:02.00");
    }
}
