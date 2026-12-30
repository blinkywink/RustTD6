//! The selected tower's own ability buttons beside its panel: TowerSelectionMenu.UpdateAbilities (VERIFIED-DECOMP 58.2
//! @0x180ede2b0) fills "Ability 1".."Ability 6" of Abilities/AbilityButtons with what Ability.ShowInAbilityMenu allows
//! (`Game::tower_ability_menu`). The panel's clips SlideInFromLeft / SlideInFromRight put them 920 to the map's side, filled from
//! the upper left / upper right corner.

use crate::game::{AbilityGroup, Game};
use crate::hud::{Action, Hud};
use crate::uitree::Layout;
use macroquad::prelude::*;

const BUTTONS: &str = "Ratio/Scaler/Abilities/AbilityButtons";

impl Hud {
    pub(crate) fn tower_ability_buttons(&mut self, game: &Game, t: usize, open_right: bool, mine: bool, out: &mut Vec<Action>) {
        let list = game.tower_ability_menu(t);
        self.tsm.set_active("Ratio/Scaler/Abilities", !list.is_empty());
        if list.is_empty() { return; }
        if let Some(n) = self.tsm.find_mut(BUTTONS) {
            n.rt.pos.x = if open_right { -920.0 } else { 920.0 };
            if let Some(Layout::Grid { corner, align, .. }) = &mut n.layout { (*corner, *align) = if open_right { (1, 2) } else { (0, 0) }; }
        }
        // (TSMThemeCorvus.WillBumpAbilityButtonPositioning @0x180527790: the first cell stays empty.)
        self.tsm.set_active(&format!("{BUTTONS}/Empty"), game.tower_defs[game.towers[t].def].0 == "Corvus");
        for i in 0..6 {
            let b = format!("{BUTTONS}/Ability {}", i + 1);
            self.tsm.set_active(&b, i < list.len());
            let Some(g) = list.get(i) else { continue };
            self.tower_ability_button(game, &b, g, mine);
            if mine && g.ready > 0 && self.tsm.clicked(&b) { out.push(Action::TowerAbility(game.towers[g.tower].id, g.name.clone())); }
        }
    }

    /// AbilityButton.UpdateButton / CheckCooldown / UpdateCount (@0x180eca370, @0x180ec9660, @0x180eca9a0).
    fn tower_ability_button(&mut self, game: &Game, b: &str, g: &AbilityGroup, mine: bool) {
        let ready = g.ready > 0;
        let icon = self.ability_button_icon(game, g);
        self.tsm.set_sprite(&format!("{b}/Icon"), icon.as_deref());
        self.tsm.set_img_color(&format!("{b}/Icon"), if ready { WHITE } else { Color::new(0.5, 0.5, 0.5, 1.0) });
        if let Some(i) = self.tsm.find_mut(&format!("{b}/CooldownEffect")).and_then(|n| n.img.as_mut()) {
            i.fill_amount = if ready || g.off { 0.0 } else { g.frac_left.clamp(0.0, 1.0) };
        }
        self.tsm.set_interactable(b, ready && mine);
        // The button darkens while it can't be used (its animator's Disabled clip; colour measured
        // on the real 58.2 pictures).
        self.tsm.set_img_color(b, if ready && mine { WHITE } else { Color::new(164.0 / 255.0, 184.0 / 255.0, 187.0 / 255.0, 1.0) });
        for n in ["ActiveEffect", "Button", "MaxGraveyardPip", "GlowPulse"] { self.tsm.set_active(&format!("{b}/{n}"), false); }
        self.tsm.set_text(&format!("{b}/Count"), &if g.stack >= 2 { g.stack.to_string() } else { String::new() });
        let timer = format!("{b}/TimerCountContainer/TimerCount");
        let shown = self.ability_timers && g.secs_left > 0.0;
        self.tsm.set_active(&timer, shown);
        if shown {
            self.tsm.set_text(&timer, &if g.secs_left >= 100.0 { format!("{:.0}", g.secs_left) } else { format!("{:.1}", g.secs_left) });
            let f = g.frac_left.clamp(0.0, 1.0);
            let c = Color::new(1.0, 1.0 - f, 1.0 - f, 1.0);
            self.tsm.set_text_color(&timer, c);
            self.tsm.set_text_color(&format!("{timer}/SecondsText"), c);
        }
    }
}
