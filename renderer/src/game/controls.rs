//! Tower menu buttons whose rule is small: Rosalia's Pursuit and Jump, the Sniper's Supply Drop / Ammo Swap switch, stored
//! ability charges and the Pro Powers' Recharge (docs/dev/research/controls-and-mechanics.md).
use super::*;

/// RosaliaMovement.GetSaveMetaData (VERIFIED-DECOMP 58.2 @0x1810b4b00), with AirUnit's Position (@0x18100ca40).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RosaliaSave {
    pub pos: [f32; 2],
    pub height: f32,
    pub rotation: f32,
    pub vel: [f32; 2],
    pub last: Option<[f32; 2]>,
    pub pursuit: bool,
    pub jump_dest: Option<[f32; 2]>,
    /// currentJumpState, and the frames since jumpStateLastUpdatedAt and jumpStartedAt.
    pub jump: i32,
    pub in_state: i64,
    pub jumping: i64,
}

impl Game {
    // SECTION: Rosalia's Pursuit and Jump

    fn is_rosalia(&self, t: usize) -> bool {
        self.tier(t).and_then(|tr| tr.air.as_ref()).is_some_and(|a| a.rosalia.is_some()) && !env_flag!("RRBTD6_NO_ROSACONTROLS")
    }

    /// RosaliaMovement.GetTsmThemeInfo (VERIFIED-DECOMP 58.2 @0x1810b5920) as TSMThemeRosalia.UpdateFromSimInfo (@0x180eeafe0)
    /// shows it: whether pursuit is on, and the Jump button's shade, 1 to 0 over the 120 frames after jumpStartedAt (EndJump sets
    /// that back to -1); it can be pressed once that is 0. None: not Rosalia.
    pub fn rosalia_menu(&self, t: usize) -> Option<(bool, f32)> {
        if !self.is_rosalia(t) {
            return None;
        }
        let (pursuit, start) = self.towers[t].air.as_ref().map_or((false, -1), |a| (a.rm_pursuit, if a.rm_jump == 0 { -1 } else { a.rm_jump_start }));
        let since = self.steps as i64 - start;
        Some((pursuit, if start >= 0 && since < 120 { 1.0 - since as f32 / 120.0 } else { 0.0 }))
    }

    /// VERIFIED-DECOMP P-ROSACONTROLS: RosaliaMovement.OnTsmThemeAction (58.2 @0x1810b6070): "PursuitOn" / "PursuitOff" ->
    /// TogglePursuit (@0x1810b74d0), at any level. RRBTD6_NO_ROSACONTROLS: neither this nor the jump.
    pub fn rosalia_pursuit(&mut self, t: usize, on: bool) -> bool {
        if !self.is_rosalia(t) {
            return false;
        }
        self.init_air(t);
        self.rosalia_toggle(t, on);
        true
    }

    /// DeployInput.IsPositionValid (VERIFIED-DECOMP 58.2 @0x180db2c40) with RosaliaMovement.GetTowerBehaviorCustomInputData's
    /// (@0x1810b5050): deployRange TowerModel.range round the tower's own Position, the footprint ignoring every placement rule
    /// (jumpBlockerRadius 0).
    pub fn rosalia_jump_ok(&self, t: usize, p: [f32; 2]) -> bool {
        let (h, r) = (self.towers[t].pos, self.range(t));
        self.is_rosalia(t) && on_map(p, 0.0) && (p[0] - h[0]).powi(2) + (p[1] - h[1]).powi(2) <= r * r
    }

    /// RosaliaMovement.ApplyCustomInputData "JumpButton" (VERIFIED-DECOMP 58.2 @0x1810b2f60) -> StartJump (@0x1810b7000):
    /// pursuit off (TogglePursuit), then up, over to `p` and down. False when the point isn't valid.
    pub fn rosalia_jump(&mut self, t: usize, p: [f32; 2]) -> bool {
        if !self.rosalia_jump_ok(t, p) {
            return false;
        }
        self.init_air(t);
        self.rosalia_toggle(t, false);
        self.rosalia_start_jump(t, p);
        true
    }

    pub(crate) fn rosalia_save(&self, t: usize) -> Option<RosaliaSave> {
        let (a, now) = (self.towers[t].air.as_ref().filter(|_| self.is_rosalia(t))?, self.steps as i64);
        Some(RosaliaSave {
            pos: a.pos, height: a.height, rotation: a.hm_rot, vel: a.vel, last: a.rm_last, pursuit: a.rm_pursuit,
            jump_dest: a.rm_jump_dest, jump: a.rm_jump, in_state: now - a.rm_jump_at, jumping: now - a.rm_jump_start,
        })
    }

    pub(crate) fn rosalia_restore(&mut self, t: usize, s: &RosaliaSave) {
        if !self.is_rosalia(t) {
            return;
        }
        self.init_air(t);
        let now = self.steps as i64;
        let Some(a) = self.towers[t].air.as_mut() else { return };
        (a.pos, a.height, a.rm_z, a.hm_rot, a.vel) = (s.pos, s.height, s.height, s.rotation, s.vel);
        a.angle = (s.rotation - 90.0) * DEG2RAD;
        (a.rm_last, a.rm_pursuit, a.rm_jump_dest, a.rm_jump) = (s.last, s.pursuit, s.jump_dest, s.jump);
        if s.jump != 0 {
            (a.rm_jump_at, a.rm_jump_start) = (now - s.in_state, now - s.jumping);
        }
    }

    // SECTION: Etienne's target types

    /// VERIFIED-DECOMP P-ETIENNETARGET: Etienne's targetTypes (58.2): First, DivideAndConquer from level 7, ZoneDefense from level 11.
    /// DroneSupport.OnChangeTargetPriority (@0x18104aa50) gives the drones theirs by it (`drone_ttype`).
    /// RRBTD6_NO_ETIENNETARGET: no choice, the last one always.
    pub(super) fn drone_modes(&self, t: usize) -> Vec<TargetMode> {
        if self.towers[t].sub.is_some() || self.tower_defs[self.towers[t].def].0 != "Etienne" || env_flag!("RRBTD6_NO_ETIENNETARGET") {
            return Vec::new();
        }
        [(7, TargetMode::DivideAndConquer), (11, TargetMode::ZoneDefense)].into_iter().filter(|x| self.towers[t].tiers[0] >= x.0).map(|x| x.1).collect()
    }

    /// TargetDivideAndConquer.Attatched / TargetZoneDefence's (the same, 58.2 @0x181113780): new on the attack, it makes itself the
    /// tower's target type. `old`: the level before.
    pub(super) fn drone_modes_attached(&mut self, t: usize, old: u8) {
        let had = if old >= 11 { 2 } else { (old >= 7) as usize };
        if let Some(&m) = self.drone_modes(t).get(had..).and_then(|x| x.last()) {
            self.towers[t].target = m;
        }
    }

    // SECTION: Tech Bot's ambush

    /// VERIFIED-DECOMP P-AMBUSHPOINTS: a Tech Bot with Ambush Tech (Monkey Knowledge's on the Tech Bot, every Prime but 0-0-1+) has the target
    /// types AmbushPoints ("Set Ambush", with the panel's button for the spot) and NoAmbushPoints. NoAmbushSetting.OnSwitchedTo (58.2
    /// @0x1810fe340) takes the zone away (AmbushTech.Deselect @0x1811467d0), AmbushPointsSetting's (@0x1810d4110) makes it again
    /// at the saved spot. RRBTD6_NO_AMBUSHPOINTS: neither, the zone can't be set.
    pub fn ambush_tech(&self, t: usize) -> bool {
        self.tier(t).is_some_and(|x| x.abilities.iter().any(|a| a.ambush_radius.is_some()) && x.abilities.iter().any(|a| a.tech_link.as_ref().is_some_and(|l| l.ambush)))
            && !env_flag!("RRBTD6_NO_AMBUSHPOINTS")
    }

    /// Ambush Tech's zone at `p`; false when the tower hasn't it or is on No Ambush.
    pub(crate) fn ambush_at(&mut self, t: usize, p: [f32; 2]) -> bool {
        if !self.ambush_tech(t) || self.towers[t].target == TargetMode::NoAmbushPoints {
            return false;
        }
        let Some(a) = self.tier(t).and_then(|x| x.abilities.iter().find(|a| a.ambush_radius.is_some())).cloned() else { return false };
        self.tower_ability_used(t, &a);
        self.tech_ambush(t, p);
        true
    }

    // SECTION: ability toggles (Supply Drop / Ammo Swap)

    /// The tower's menu has the "ToggleAbility" button (ToggeableAbilityBehavior: the Sniper 0-4-0 and 0-5-0 only).
    pub fn can_toggle_ability(&self, t: usize) -> bool {
        self.tier(t).is_some_and(|tr| tr.abilities.iter().any(|a| a.toggled_off)) && !env_flag!("RRBTD6_NO_ABILITYTOGGLE")
    }

    /// VERIFIED-DECOMP P-ABILITYTOGGLE: ToggeableAbilityBehavior.OnTsmThemeAction (58.2 @0x1811a02b0): "ToggleAbility" flips
    /// `toggled` of each of the tower's (Supply Drop starts on, Ammo Swap off); the one off is hidden and can't be used
    /// (CanUseAbility @0x180ed1bf0). An upgrade keeps it (UpdatedModel @0x1811a04b0), a save too (@0x1811a0010).
    /// RRBTD6_NO_ABILITYTOGGLE: Ammo Swap can never be switched on.
    pub fn toggle_ability(&mut self, t: usize) -> bool {
        if !self.can_toggle_ability(t) {
            return false;
        }
        self.towers[t].ability_swap = !self.towers[t].ability_swap;
        true
    }

    /// Ability `a` of tower `t` is switched off.
    pub(crate) fn toggled_off(&self, t: usize, a: &crate::data::Ability) -> bool {
        if self.towers[t].ability_swap && self.can_toggle_ability(t) { !a.toggled_off } else { a.toggled_off }
    }

    // SECTION: stored ability charges, Recharge

    /// AbilityModel.additionalCharges, in the 58.2 data for these two by displayName (Super Monkey Beacon 1/2/3-0-0, Monkey
    /// Boost Pro 0-0-1/2/3); both have a rechargeMonkeyMoneyCost.
    fn additional_charges(name: &str) -> i32 {
        match name {
            _ if env_flag!("RRBTD6_NO_ABILITYCHARGES") => 0,
            "Super Monkey Beacon 3" => 4,
            "Monkey Boost Pro 4" => 2,
            _ => 0,
        }
    }

    /// Ability `name` of tower `t` waits for its cooldown.
    /// VERIFIED-DECOMP P-ABILITYCHARGES: Ability.IsReady (58.2 @0x181126900) wants the cooldown over or a charge stored;
    /// Activate (@0x1811248c0) takes a charge, or without one starts the cooldown; Process (@0x181127a00), the cooldown over,
    /// stores another and starts it again until the model's additionalCharges are there; Initialise (@0x181126160) starts with
    /// none. RRBTD6_NO_ABILITYCHARGES: one use a cooldown.
    pub(crate) fn ability_cooling(&self, t: usize, name: &str) -> bool {
        self.towers[t].ability_cd.get(name).copied().unwrap_or(0.0) > 0.0 && self.stored_charges(t, name) == 0
    }

    pub(crate) fn stored_charges(&self, t: usize, name: &str) -> i32 {
        if Self::additional_charges(name) > 0 { self.towers[t].ability_charges } else { 0 }
    }

    /// How often it can be used now (StackedAbilityButton.GetReadyCount, VERIFIED-DECOMP 58.2 @0x180ed6340).
    pub(crate) fn ability_uses(&self, t: usize, name: &str) -> usize {
        let over = self.towers[t].ability_cd.get(name).copied().unwrap_or(0.0) <= 0.0;
        self.stored_charges(t, name) as usize + over as usize
    }

    /// Ability.Activate's cooldown, or the charge it takes.
    pub(crate) fn start_cooldown(&mut self, t: usize, name: &str, cooldown: f32) {
        if self.stored_charges(t, name) > 0 {
            self.towers[t].ability_charges -= 1;
        } else {
            self.towers[t].ability_cd.insert(name.to_string(), cooldown_frames(cooldown));
        }
    }

    /// The cooldownFrames of tower `t`'s abilities that store charges.
    pub(crate) fn charge_frames(&self, t: usize) -> Vec<(String, f32)> {
        self.tier(t).map_or(Vec::new(), |tr| tr.abilities.iter().filter(|a| Self::additional_charges(&a.name) > 0).map(|a| (a.name.clone(), cooldown_frames(a.cooldown))).collect())
    }

    /// Ability.Process, the cooldown `cd` just run on: a charge stored (`tw` holds the tower's).
    pub(crate) fn store_charge(charges: &mut i32, name: &str, frames: f32, cd: &mut f32) {
        if *cd <= 0.0 && *charges < Self::additional_charges(name) {
            *charges += 1;
            *cd = frames;
        }
    }

    /// Ability.ClearCooldown (VERIFIED-DECOMP 58.2 @0x1811259b0): no cooldown, every charge back.
    pub(crate) fn clear_cooldown(&mut self, t: usize, name: &str) {
        self.towers[t].ability_cd.insert(name.to_string(), 0.0);
        if Self::additional_charges(name) > 0 {
            self.towers[t].ability_charges = Self::additional_charges(name);
        }
    }

    /// The Recharge button: Some(it can be pressed). Ability.GetTsmThemeInfo (VERIFIED-DECOMP 58.2 @0x181126090): on an
    /// ability with charges, while some are missing. EnergisingTotemBehavior.CanRecharge (@0x18104ff50): rounds are missing.
    pub fn recharge_menu(&self, t: usize) -> Option<bool> {
        if let Some(&(_, td)) = self.totem_defs.iter().find(|x| x.0 == self.towers[t].def) {
            return Some(self.totem_rounds.iter().any(|x| x.0 == self.towers[t].id && x.1 < td.rounds));
        }
        let a = self.tier(t)?.abilities.iter().find(|a| Self::additional_charges(&a.name) > 0)?;
        Some(self.towers[t].ability_charges < Self::additional_charges(&a.name))
    }

    /// Ability.PerformCustomUIAction "AbilityRecharge" (VERIFIED-DECOMP 58.2 @0x1811277b0): every charge back, with some left
    /// the cooldown gone too. An Energising Totem: `recharge_totem`. (The buttons' price is Monkey Money, which RustTD6 never
    /// spends.)
    pub fn recharge(&mut self, t: usize) -> bool {
        if self.recharge_menu(t) != Some(true) {
            return false;
        }
        if self.totem_defs.iter().any(|x| x.0 == self.towers[t].def) {
            return self.recharge_totem(t);
        }
        let Some(name) = self.tier(t).and_then(|tr| tr.abilities.iter().find(|a| Self::additional_charges(&a.name) > 0)).map(|a| a.name.clone()) else { return false };
        if self.towers[t].ability_charges == 0 {
            self.towers[t].ability_charges = Self::additional_charges(&name);
        } else {
            self.clear_cooldown(t, &name);
        }
        true
    }

    // SECTION: abilities that set others off

    /// VERIFIED-DECOMP P-ALSOALL: ActivateAbilitiesOnAbility.Activate (58.2 @0x181128840): every other tower of the same owner
    /// whose ability has the displayName abilityToFind and can be used goes too (Ability.Activate(false)); those set off this way
    /// set off none (isActivatedByOther). So a Supply Drop drops every 0-4-x Sniper's (a 0-4-0's the 0-5-0s' as well), a Support
    /// Drop every Comanche's. RRBTD6_NO_ALSOALL: at most one, never of its own name.
    pub(crate) fn also_activate(&mut self, t: usize, a: &crate::data::Ability) {
        let Some(also) = a.also.clone() else { return };
        if env_flag!("RRBTD6_NO_ALSOALL") {
            if also != a.name {
                self.activate_ability(&also);
            }
            return;
        }
        if self.by_other {
            return;
        }
        // (The export has the last abilityToFind; a 0-4-0's Supply Drop names itself first.)
        let mut names = vec![also];
        if a.name == "Supply Drop" && names[0] != a.name {
            names.insert(0, a.name.clone());
        }
        let me = self.towers[t].id;
        let owner = self.cash_owner(me);
        self.by_other = true;
        for name in names {
            let ids: Vec<u64> = self.towers.iter().map(|o| o.id).filter(|&id| id != me && self.cash_owner(id) == owner).collect();
            for id in ids {
                if let Some(o) = self.towers.iter().position(|x| x.id == id) {
                    self.ability_on_tower_plain(o, &name);
                }
            }
        }
        self.by_other = false;
    }
}
