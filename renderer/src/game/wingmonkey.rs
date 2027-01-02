//! VERIFIED-DECOMP P-WINGMONKEY: the Ace's targeting mode of the Wingmonkey Knowledge item (WingmonkeyPattern, 58.2: OnSwitchedTo
//! @0x181138c20, Process @0x181138f40, UpdateMovement @0x1811393d0, ApplyMovement @0x181137de0, GetBloonTarget @0x181138330,
//! IsBloonAdjacentAndValid @0x1811388f0, GetRandomFlyoverPosition @0x1811385b0; WingmonkeySimulation @0x18126f240..@0x18126f820).
//! WingmonkeyModModel.Mutate (@0x18160a810 the towers, @0x18160aa60 the match) puts it on every Attack with a CirclePatternModel.
//! While it is on, PathMovement is off. The first of every three planes on it leads; the others fly to its goal, 20 to its sides and
//! 10 behind. It is one of its Attack's behaviors, which Attack.Initialise (@0x1810d8430) makes before its weapons (AttackModel +0x38, then
//! +0x30), so the plane has moved when they fire (`flies_before`). Recordings ace_wingmonkey_solo, ace_wingmonkey_group. RRBTD6_NO_WINGMONKEY.
use super::*;

/// WingmonkeySimulationModel (its numbers are in WingmonkeyModModel.Mutate).
const SPACING: [f32; 2] = [20.0, -10.0];

/// WingmonkeyPattern's own state (positions in game units, y up).
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct WingState {
    target: Option<u64>,
    flyover: bool,
    dest: [f32; 2],
    elapsed: u64,
    bank: f32,
    random_angle: f32,
    was_valid: bool,
    last_pos: [f32; 2],
    can_check: bool,
    until: f32,
    /// LastMovementDestination, which the planes behind it take.
    goal: [f32; 2],
}

fn turned(v: [f32; 2], deg: f32) -> [f32; 2] {
    let (s, c) = crt_sin_cos(DEG2RAD * -deg);
    [c * v[0] - s * v[1], c * v[1] + s * v[0]]
}

fn angle_of(v: [f32; 2]) -> f32 {
    RAD2DEG * crt_atan2(v[0], v[1])
}

impl Game {
    /// The plane's move of a frame comes before the weapons of its Attack `name`: one made after the PathMovement, or, flying by the
    /// pattern, the Attack that has it and those made later (Neva-Miss's three, made before it, fire where the plane was; recording
    /// ace_wingmonkey_group rt 1948).
    pub(super) fn flies_before(&self, t: usize, a: &AirUnit, name: &str) -> bool {
        if a.wing.is_none() {
            return !a.pm_before.iter().any(|n| n == name);
        }
        let Some(tr) = self.tier(t) else { return false };
        let own = tr.air.as_ref().and_then(|s| s.wing.as_ref()).map_or("", |w| w.attack.as_str());
        let place = |n: &str| (self.attack_made(t, n), tr.attacks.iter().position(|x| x.model_name == n));
        place(name) >= place(own)
    }

    fn on_wing(&self, t: usize) -> bool {
        self.towers[t].target == TargetMode::Wingmonkey
            && self.towers[t].air.is_some()
            && self.tier(t).and_then(|tr| tr.air.as_ref()).is_some_and(|a| a.wing.is_some())
            && !env_flag!("RRBTD6_NO_WINGMONKEY")
    }

    /// OnSwitchedTo / OnSwitchedFrom (Tower.SetTargetType calls them at once).
    pub(super) fn wing_switch(&mut self, t: usize) {
        let (id, on) = (self.towers[t].id, self.on_wing(t));
        let had = self.towers[t].air.as_ref().is_some_and(|a| a.wing.is_some());
        if on == had {
            return;
        }
        if !on {
            self.wings.retain(|&w| w != id);
            // (PathMovement goes on where its t was, off its path: it finds its supplier by the new mode.)
            if let Some(a) = self.towers[t].air.as_mut() {
                a.wing = None;
                a.on_path = false;
            }
            return;
        }
        let delay = self.tier(t).and_then(|tr| tr.air.as_ref()?.wing.as_ref()).map_or(0.0, |w| w.delay);
        let target = self.wing_target(t, false);
        let elapsed = self.sim_elapsed as u64;
        let a = self.towers[t].air.as_mut().unwrap();
        let here = [a.pos[0], -a.pos[1]];
        a.wing = Some(Box::new(WingState {
            target,
            dest: here,
            elapsed,
            bank: a.bank,
            was_valid: target.is_some(),
            can_check: target.is_none(),
            until: delay,
            goal: here,
            ..Default::default()
        }));
        self.wings.push(id);
    }

    /// GetBloonTarget: BloonManager.GetTarget, First, from the tower without a range, of those its Attack sees; `adjacent`: of those at least
    /// maximumAdjacentTargetAngle to the plane's right only.
    fn wing_target(&self, t: usize, adjacent: bool) -> Option<u64> {
        let tier = self.tier(t)?;
        let least = tier.air.as_ref()?.wing.as_ref()?.adjacent;
        let camo = tier.attacks.first().is_some_and(|a| a.camo) || self.buffs.get(t).is_some_and(|b| b.camo);
        let a = self.towers[t].air.as_ref()?;
        let (here, up) = ([a.pos[0], -a.pos[1]], turned([0.0, 1.0], a.pm_rot));
        let pi = std::f32::consts::PI;
        let ok = |g: &Self, b: &Bloon| {
            if !b.lives() || b.psi_held() || g.boss_is_invulnerable(b) || !camo && b.camo(&g.defs[b.kind]) {
                return false;
            }
            if !adjacent {
                return true;
            }
            // Vector3.AngleBetween (@0x181287190), signed.
            let mut d = crt_atan2(-b.pos[1] - here[1], b.pos[0] - here[0]) - crt_atan2(up[1], up[0]);
            if d > pi {
                d -= std::f32::consts::TAU;
            } else if d < -pi {
                d += std::f32::consts::TAU;
            }
            RAD2DEG * -d >= least
        };
        self.typed_target_from_ex(self.towers[t].pos, 1e9, TargetMode::First, &ok, true, Some(camo))
    }

    fn wing_random_spot(&mut self, last: f32) -> (f32, [f32; 2]) {
        let right = self.synced_range(0, 2) != 0;
        let angle = self.synced_double() as f32 * 130.0 + 50.0;
        let angle = if right { angle } else { -angle } + last;
        let v = turned([0.0, 1.0], angle);
        (angle, [v[0] * 100.0, v[1] * 100.0])
    }

    fn wing_apply(&mut self, t: usize, st: &mut WingState, w: &crate::data::WingSpec, goal: [f32; 2], dt: f32) {
        let a = self.towers[t].air.as_mut().unwrap();
        let (here, rot) = ([a.pos[0], -a.pos[1]], a.pm_rot);
        let v = turned([0.0, 1.0], lerp_angle(rot, angle_of([goal[0] - here[0], goal[1] - here[1]]), w.turn));
        let now = angle_of(v);
        let bank = ((now - rot) / (w.turn / dt) * w.bank).dmin(w.bank).dmax(-w.bank);
        st.bank = lerp_angle(st.bank, bank, w.bank_smooth);
        let step = dt * w.speed;
        let np = [here[0] + v[0] * step, here[1] + v[1] * step];
        st.goal = goal;
        a.pos = [np[0], -np[1]];
        a.pm_rot = now;
        a.bank = st.bank;
        a.vel = [(np[0] - here[0]) * FPS, (here[1] - np[1]) * FPS];
        a.angle = (now - 90.0) * DEG2RAD;
        a.height = 40.0;
        self.towers[t].angle = (now - 90.0) * DEG2RAD;
    }

    /// WingmonkeyPattern.Process; false: the tower isn't on the mode.
    pub(super) fn fly_wing(&mut self, t: usize, spec: &crate::data::AirSpec) -> bool {
        self.wing_switch(t);
        if !self.on_wing(t) {
            return false;
        }
        let Some(w) = spec.wing.clone() else { return false };
        let now = self.sim_elapsed as u64;
        let a = self.towers[t].air.as_mut().unwrap();
        a.pm_moved = self.sim_elapsed;
        let mut st = a.wing.take().unwrap();
        let dt = now.saturating_sub(st.elapsed) as f32 * (1.0 / 60.0);
        st.elapsed = now;
        if dt > 0.0 {
            self.wing_step(t, &mut st, &w, dt);
        }
        if let Some(a) = self.towers[t].air.as_mut() {
            a.wing = Some(st);
        }
        true
    }

    fn wing_step(&mut self, t: usize, st: &mut WingState, w: &crate::data::WingSpec, dt: f32) {
        if w.group {
            // (OnDestroy takes a sold one's plane off the list.)
            let gone: Vec<u64> = self.wings.iter().copied().filter(|&id| !self.towers.iter().any(|x| x.id == id)).collect();
            self.wings.retain(|id| !gone.contains(id));
            let id = self.towers[t].id;
            let at = self.wings.iter().position(|&x| x == id).unwrap_or(0);
            if at % 3 != 0 {
                let lead = self.towers.iter().find(|x| x.id == self.wings[at / 3 * 3]).and_then(|x| x.air.as_ref());
                if let Some((goal, rot)) = lead.and_then(|a| Some((a.wing.as_ref()?.goal, a.pm_rot))) {
                    let off = turned([if at % 3 == 1 { SPACING[0] } else { -SPACING[0] }, SPACING[1]], rot);
                    self.wing_apply(t, st, w, [goal[0] + off[0], goal[1] + off[1]], dt);
                }
                return;
            }
        }
        st.until -= dt;
        let lives = |g: &Self, id: Option<u64>| id.and_then(|id| bloon_idx(&g.bloons, &g.bidx, id));
        if st.flyover {
            if st.can_check && st.until <= 0.0 {
                if lives(self, st.target).is_some() {
                    (st.flyover, st.was_valid, st.can_check) = (false, true, false);
                }
                st.until = w.delay;
            }
        } else if lives(self, st.target).is_none() {
            if st.was_valid {
                st.target = self.wing_target(t, true);
                if st.target.is_none() {
                    (st.dest, st.flyover) = (st.last_pos, true);
                }
            } else {
                (st.random_angle, st.dest) = self.wing_random_spot(st.random_angle);
                st.flyover = true;
            }
        }
        match lives(self, st.target) {
            Some(i) => (st.was_valid, st.last_pos) = (true, [self.bloons[i].pos[0], -self.bloons[i].pos[1]]),
            None => (st.was_valid, st.last_pos) = (false, [0.0; 2]),
        }
        // UpdateMovement.
        let here = |g: &Self| g.towers[t].air.as_ref().map_or([0.0; 2], |a| [a.pos[0], -a.pos[1]]);
        let mut goal = if st.flyover { st.dest } else { [0.0; 2] };
        if let Some(i) = lives(self, st.target) {
            let b = &self.bloons[i];
            let ahead = self.defs[b.kind].radius * 0.5 + w.overshoot;
            let (d, path, at) = (b.dist + ahead, &self.tracks[b.path as usize], [b.pos[0], -b.pos[1]]);
            goal = if d >= 0.0 && d <= path.length() {
                let p = path.pos(d);
                [p[0], -p[1]]
            } else {
                // (Bloon.Heading, the path's direction where it is.)
                let (p, q) = (path.pos(b.dist - 1.0), path.pos(b.dist));
                let h = turned([0.0, 1.0], angle_of([q[0] - p[0], p[1] - q[1]]));
                [at[0] + h[0] * ahead, at[1] + h[1] * ahead]
            };
            let me = here(self);
            let v = [goal[0] - me[0], goal[1] - me[1]];
            let sq = v[0] * v[0] + v[1] * v[1];
            if sq <= 1600.0 {
                let l = sq.sqrt();
                let n = if l > 0.0 { [v[0] / l, v[1] / l] } else { [0.0; 2] };
                st.dest = [at[0] + n[0] * 90.0, at[1] + n[1] * 90.0];
                (st.flyover, st.target) = (true, None);
                goal = st.dest;
            }
        }
        self.wing_apply(t, st, w, goal, dt);
        let me = here(self);
        if ((me[0] - goal[0]) * (me[0] - goal[0]) + (me[1] - goal[1]) * (me[1] - goal[1])).sqrt() <= 30.0 {
            st.target = self.wing_target(t, false);
            if st.target.is_some() {
                (st.flyover, st.was_valid, st.can_check) = (false, true, false);
            } else {
                (st.random_angle, st.dest) = self.wing_random_spot(st.random_angle);
                (st.flyover, st.was_valid, st.can_check, st.until) = (true, false, true, w.delay);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three Aces with the Knowledge item: the first flies on its own, the second to a place beside its goal.
    #[test]
    fn the_first_leads_and_the_next_fly_beside_its_goal() {
        let mut g = crate::game::tests_support::game();
        g.cash = 1e9;
        let ace = g.tower_defs.iter().position(|(n, _)| n == "MonkeyAce").unwrap();
        let mut tiers = (*g.tower_tiers).clone();
        for tier in tiers[ace].as_mut().unwrap().tiers.values_mut() {
            let mut t = Tier::clone(tier);
            let air = t.air.as_mut().unwrap();
            air.wing = Some(crate::data::WingSpec { speed: 60.0, turn: 0.025, bank: 70.0, bank_smooth: 0.025, delay: 0.25, adjacent: 30.0, overshoot: 32.0, group: true, attack: "AttackAirUnitModel_Attack_".into() });
            *tier = t.into();
        }
        g.tower_tiers = tiers.into();
        'all: for y in (-200..200).step_by(20) {
            for x in (-300..300).step_by(20) {
                g.place(ace, [x as f32, y as f32]);
                if g.towers.len() == 3 {
                    break 'all;
                }
            }
        }
        for _ in 0..200 {
            g.step();
        }
        for t in 0..3 {
            g.set_target(t, TargetMode::Wingmonkey);
        }
        let ids: Vec<u64> = g.towers.iter().map(|t| t.id).collect();
        assert_eq!(g.wings, ids);
        for _ in 0..30 {
            let was: Vec<[f32; 2]> = g.towers.iter().map(|t| t.air.as_ref().unwrap().pos).collect();
            g.step();
            for (t, w) in g.towers.iter().zip(&was) {
                let p = t.air.as_ref().unwrap().pos;
                let d = ((p[0] - w[0]).powi(2) + (p[1] - w[1]).powi(2)).sqrt();
                assert!((d - 1.0).abs() < 1e-3, "60 a second, whatever way it turns: {d}");
            }
        }
        let goal = |g: &Game, t: usize| g.towers[t].air.as_ref().unwrap().wing.as_ref().unwrap().goal;
        let (a, b, c) = (goal(&g, 0), goal(&g, 1), goal(&g, 2));
        let far = |p: [f32; 2], q: [f32; 2]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
        assert!((far(a, b) - 500f32.sqrt()).abs() < 1e-2 && (far(a, c) - 500f32.sqrt()).abs() < 1e-2 && (far(b, c) - 40.0).abs() < 1e-2);
        g.set_target(0, TargetMode::Circle);
        assert!(g.wings == ids[1..] && g.towers[0].air.as_ref().unwrap().wing.is_none(), "the second leads now");
        g.sell(1);
        g.step();
        assert_eq!(g.wings, ids[2..]);
    }
}
