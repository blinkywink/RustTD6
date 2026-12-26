//! The boss fight HUD: the game's BossUI prefab (ui/prefabs/BossUi.json, script
//! Races.BossUI), shown in a boss event game. UpdateHealthAndShield: the health bar's InnerBar
//! (a horizontal filled Image) at health / maxHealth and BossHpTxt; StarsOn: one star per tier
//! (the current tier's lit); the skull markers (AbilityMarkersGroup, filled by ShowSkulls with
//! skullPrefab = ui/prefabs/BossAbilityMarker.json). Not drawn yet (docs/dev/BOSSES.md): the
//! frozen skulls (SkullIce), the armour / heat / tail bars,
//! immunity icons, the timers and the panel's animations.
use crate::game::Game;
use crate::uitree::{draw_tree, Ctx, Node, R};
use std::path::Path;

const OBJ: &str = "BossUiPosition/AnimatedContainerBoss/BossObj";

pub(super) struct BossHud {
    tree: Option<Node>,
    /// ui/runtime/boss_ui.json (tools/assets/export_boss_ui.py): BossData's sprites by BossType.
    sprites: serde_json::Value,
    /// BossUI.skullPrefab (AbilityMarker) and the fractions its copies stand for.
    marker: Option<Node>,
    skulls: Vec<f32>,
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
            for p in ["BossUiPosition/AnimatedContainerBossWait", "BossUiPosition/CtObject", "BossUiPosition/VictoryConditions", "BossUiPosition/LeaderboardsGroup"] {
                n.set_active(p, false);
            }
            for p in ["HeatBar", "DiamondbackTailBar", "HealthGain", "DiamondbackHealthBar", "BossImmunityObject", "DreadbloonArmourBar", "PhayzeArmourBar", "LychArmourBar", "HPBar/RedFlash", "TimerSmall", "HPBar/CamoIcon", "HPBar/Regrow"] {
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
        BossHud { tree, sprites, marker, skulls: Vec::new() }
    }

    /// Draws the panel over the map while a boss game has a boss out.
    pub fn draw(&mut self, game: &Game, map: R, ctx: &mut Ctx) {
        let Some(n) = &mut self.tree else { return };
        let Some((health, max, tier)) = game.boss_status() else { return };
        if let Some(img) = n.find_mut(&format!("{OBJ}/HPBar/InnerBar")).and_then(|x| x.img.as_mut()) {
            img.fill_amount = if max > 0 { health.max(0) as f32 / max as f32 } else { 0.0 };
        }
        // BossUI.Update (@0x180eb9500): FormatInt(health, "N0") + " / " + FormatInt(maxHealth, "N0"),
        // and bossTimerTxt = ToGameCompletionTimeDisplay(GetBossTime()).
        let n0 = |v: i32| crate::tower_xp::format_n0(v.max(0) as f64);
        n.set_text(&format!("{OBJ}/BossHpTxt"), &format!("{} / {}", n0(health), n0(max)));
        n.set_text(&format!("{OBJ}/TimerBG/TimerTxt"), &completion_time(game.boss_time().unwrap_or(0.0)));
        // BossData.normalHudIcon / eliteHudIcon (GameData.bosses) on the panel's BossIcon.
        if let Some(b) = &game.boss_game {
            let icon = self.sprites[b.family.as_str()][if b.elite { "eliteHudIcon" } else { "normalHudIcon" }].as_str();
            n.set_sprite(&format!("{OBJ}/BossIcon"), icon);
            // (Data from before frontend 20 has no ui/runtime/boss_ui.json: no icon rather than
            // the Image's plain white.)
            n.set_active(&format!("{OBJ}/BossIcon"), icon.is_some());
        }
        for s in 1..=5 {
            n.set_img_gray(&format!("{OBJ}/StarsOn/Star{s}"), s > tier);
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
            for (m, &v) in group.children.iter_mut().zip(&self.skulls) {
                m.active = width > 0.0;
                let x = if width > 0.0 { bar * v / width } else { 0.0 };
                m.rt.amin.x = x;
                m.rt.amax.x = x;
                m.rt.pos.x = 0.0;
                m.set_active("SkullActivated", prop <= v);
            }
        }
        draw_tree(n, map, ctx);
    }
}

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

#[cfg(test)]
mod tests {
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
