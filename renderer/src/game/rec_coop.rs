//! Co-op recordings (SimRecorder `coop_players`: the game's couch co-op): each player's wallet, whose
//! each tower is, the sends, and every player's cash compared frame by frame (the "C" lines). In a
//! single-player recording every call here does nothing.
use crate::game::Game;

#[derive(Default)]
pub(super) struct Rec {
    players: u8,
    /// "# coop n division D": the game's CoopDivision.
    division: String,
    /// "# coop_owner k p": scenario tower k is player p's.
    owners: Vec<(usize, u8)>,
    /// "# coop_split": each player's cash as the game dealt the match's start.
    split: Vec<f64>,
    /// "# send from to amount frame".
    sends: Vec<(usize, u8, u8, f64)>,
    /// Each frame's "C" line.
    cash: Vec<Vec<f64>>,
}

fn numbers(f: &[&str]) -> Vec<f64> {
    f.iter().filter_map(|v| v.trim().parse().ok()).collect()
}

impl Rec {
    pub(super) fn on(&self) -> bool {
        self.players > 1
    }

    pub(super) fn header(&mut self, f: &[&str]) {
        let n = |i: usize| f.get(i).and_then(|v| v.trim().parse::<usize>().ok());
        match f.get(1).copied() {
            Some("coop") => {
                self.players = n(2).unwrap_or(0).min(4) as u8;
                self.division = f.get(4).map_or(String::new(), |d| d.trim().to_string());
            }
            Some("coop_owner") => self.owners.extend(n(2).zip(n(3)).map(|(k, p)| (k, p as u8))),
            Some("coop_split") => self.split = numbers(&f[2..]),
            Some("send") => {
                if let (Some(from), Some(to), Some(amount), Some(at)) = (n(2), n(3), f.get(4).and_then(|v| v.parse().ok()), n(5)) {
                    self.sends.push((at, from as u8, to as u8, amount));
                }
            }
            // (coop_heroes, coop_start, coop_try, coop_result: said for the reader of the file.)
            _ => {}
        }
    }

    pub(super) fn line(&mut self, frames: usize, f: &[&str]) {
        if let Some(i) = frames.checked_sub(1) {
            self.cash.resize(frames, Vec::new());
            self.cash[i] = numbers(&f[1..]);
        }
    }

    fn owner(&self, k: usize) -> u8 {
        self.owners.iter().find(|o| o.0 == k).map_or(0, |o| o.1)
    }

    /// The wallets once the start towers stand: the first frame's balances, each tower its owner.
    /// Says where the start already differs: the split of the starting cash, or a placement the
    /// areas answer otherwise than the game did.
    pub(super) fn start(&self, g: &mut Game, data: &str, towers: &[(String, f32, f32)], placed_of: &[Option<usize>]) -> Option<String> {
        if self.players == 0 {
            return None;
        }
        let slots: Vec<u8> = (0..self.players).collect();
        g.boss_health_for(self.players as usize);
        let mut why = Vec::new();
        let total: f64 = self.split.iter().sum();
        if let Ok(w) = rrbtd6_coop::economy::Wallets::new(total as f32, slots.clone())
            && let Some(p) = (0..self.split.len()).find(|&p| w.balances[p] != self.split[p])
        {
            why.push(format!("split of {total}: player {p} game {} clone {}", self.split[p], w.balances[p]));
        }
        let plain = |s: &str| s.replace('_', "").to_lowercase();
        let areas = std::fs::read(std::path::Path::new(data).join("game/coop_areas.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|j| {
            let key = j.as_object()?.keys().find(|k| plain(k) == plain(&self.division))?.clone();
            crate::game::coop_areas::CoopAreas::load(&j, &key, &slots).ok()
        });
        match areas {
            Some(a) => g.coop_areas = Some(a),
            // (A boss game's DailyChallengeModel says DEFAULT: the map's own, which the file doesn't name. The areas only decide where one may place.)
            None if self.division == "DEFAULT" => {}
            None => why.push(format!("no co-op areas for division '{}'", self.division)),
        }
        if let Some(a) = &g.coop_areas {
            for (k, (id, x, y)) in towers.iter().enumerate() {
                let placed = placed_of.get(k).copied().flatten().is_some();
                if placed != a.allows(self.owner(k), [*x, -*y]) {
                    why.push(format!("area: {id} of player {} at {x},{y}: game {}", self.owner(k), if placed { "placed it" } else { "refused it" }));
                }
            }
        }
        if let Err(e) = g.coop_init_cash(slots) {
            why.push(e);
        }
        if let Some(w) = &mut g.coop_wallets {
            for (p, v) in self.cash.first().into_iter().flatten().enumerate().take(4) {
                w.balances[p] = *v;
            }
            for &(k, p) in &self.owners {
                if let Some(i) = placed_of.get(k).copied().flatten() {
                    w.owners.insert(g.towers[i].id, p);
                }
            }
        }
        g.coop_restore_cash();
        (!why.is_empty()).then(|| why.join("; "))
    }

    /// What tower `t`'s owner does next (`Game::coop_end_actor` after).
    pub(super) fn act(&self, g: &mut Game, t: usize) {
        if self.players > 0 {
            let owner = g.towers.get(t).and_then(|t| g.cash_owner(t.id)).unwrap_or(0);
            g.coop_actor(owner);
        }
    }

    /// Scenario tower `k`, bought between frames, placed by its owner.
    pub(super) fn place(&self, g: &mut Game, k: usize, place: impl FnOnce(&mut Game)) {
        if self.players == 0 {
            return place(g);
        }
        let (p, before) = (self.owner(k), g.towers.len());
        g.coop_actor(p);
        place(g);
        g.coop_end_actor();
        let made: Vec<u64> = g.towers.iter().skip(before).filter(|t| t.sub.is_none()).map(|t| t.id).collect();
        if let Some(w) = &mut g.coop_wallets {
            for id in made {
                w.owners.insert(id, p);
            }
        }
    }

    pub(super) fn sends(&self, g: &mut Game, frame: usize) {
        for &(_, from, to, amount) in self.sends.iter().filter(|s| s.0 == frame) {
            if let Some(w) = &mut g.coop_wallets {
                w.transfer(from, to, amount);
            }
            g.coop_restore_cash();
        }
    }

    /// Frame `frame`'s first player whose cash isn't the game's.
    pub(super) fn differs(&self, g: &mut Game, frame: usize) -> Option<String> {
        let want = self.cash.get(frame)?;
        g.coop_restore_cash();
        let w = g.coop_wallets.as_ref()?;
        want.iter().enumerate().take(4).find(|(p, v)| w.balances[*p] != **v).map(|(p, v)| format!("player {p} cash game {v} clone {}", w.balances[p]))
    }
}
