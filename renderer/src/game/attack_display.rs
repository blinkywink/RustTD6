//! Display-only animation state for attack models of their own (AttackModel's DisplayModel, or a mod's).
//! Weapon.SetAnimation @0x180c51220 ignores nonpositive states and keeps the
//! highest pending state on each display until the next simulation frame.
#[derive(Default, Clone, rrbtd6_snap::Snap)]
pub struct DisplayAnimations {
    tiers: [u8; 3],
    /// Per attack: (step, state) of its last throws, oldest first.
    slots: Vec<Vec<(u64, i32)>>,
    /// Each slot's last state named and its step.
    held: Vec<(u64, i32)>,
}

impl DisplayAnimations {
    pub fn set(&mut self, tiers: [u8; 3], index: usize, frame: u64, state: i32) {
        if state < 1 {
            return;
        }
        if self.tiers != tiers {
            self.slots.clear();
            self.held.clear();
            self.tiers = tiers;
        }
        if self.slots.len() <= index {
            self.slots.resize(index + 1, Vec::new());
        }
        let slot = &mut self.slots[index];
        // (A state named frame after frame plays once, as `set_tower_anim`.)
        if self.held.len() <= index {
            self.held.resize(index + 1, (0, 0));
        }
        let held = std::mem::replace(&mut self.held[index], (frame, state));
        if held.1 == state && held.0 + 1 == frame {
            return;
        }
        if held.0 == frame && held.1 > state {
            self.held[index] = held;
        }
        match slot.last_mut() {
            Some(e) if e.0 == frame => e.1 = e.1.max(state),
            _ => {
                if slot.len() >= 24 {
                    slot.remove(0);
                }
                slot.push((frame, state));
            }
        }
    }

    /// What `AnimModel::playing` reads.
    pub fn log(&self, tiers: [u8; 3], index: usize) -> &[(u64, i32)] {
        if tiers == self.tiers { self.slots.get(index).map_or(&[], |s| s) } else { &[] }
    }

    pub fn playback(&self, tiers: [u8; 3], index: usize, now: u64) -> (i32, f32) {
        if tiers == self.tiers
            && let Some(&(frame, state)) = self.slots.get(index).and_then(|s| s.last())
            && state > 0
        {
            return (state, now.saturating_sub(frame) as f32 / super::FPS);
        }
        (0, f32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_clips_keep_their_own_priority_and_start_time() {
        let mut displays = DisplayAnimations::default();
        let tiers = [5; 3];
        displays.set(tiers, 2, 5, 3);
        displays.set(tiers, 2, 5, 1);
        displays.set(tiers, 1, 6, 2);
        displays.set(tiers, 2, 6, -1);
        assert_eq!(displays.playback(tiers, 2, 65), (3, 1.0));
        assert_eq!(displays.playback(tiers, 1, 6), (2, 0.0));
        assert_eq!(displays.playback(tiers, 0, 6), (0, f32::MAX));
        assert_eq!(displays.playback([5, 5, 4], 2, 6), (0, f32::MAX));
        displays.set(tiers, 2, 66, 1);
        assert_eq!(displays.playback(tiers, 2, 66), (1, 0.0));
    }
}
