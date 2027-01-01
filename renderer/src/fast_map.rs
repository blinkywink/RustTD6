//! The drawing's lookups by name and id, some thousands a frame: std's maps with rustc's hash in place of the attack-proof one.
//! Nothing depends on these maps' order (std's changes it on every run).
use std::hash::{BuildHasherDefault, Hasher};

pub type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Fast>>;
pub type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<Fast>>;

#[derive(Default, Clone, Copy)]
pub struct Fast(u64);

impl Fast {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}
impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for w in words {
            self.add(u64::from_le_bytes(*w));
        }
        if !rest.is_empty() {
            let mut w = [0u8; 8];
            w[..rest.len()].copy_from_slice(rest);
            w[7] = rest.len() as u8; // (at most 7 bytes: the last is free, and tells "a" from "a\0")
            self.add(u64::from_le_bytes(w));
        }
    }
    fn write_u8(&mut self, i: u8) { self.add(i as u64); }
    fn write_u32(&mut self, i: u32) { self.add(i as u64); }
    fn write_u64(&mut self, i: u64) { self.add(i); }
    fn write_usize(&mut self, i: usize) { self.add(i as u64); }
    // (The table picks its slot by the low bits, which a multiplication mixes least: the high half goes over them, twice.)
    fn finish(&self) -> u64 {
        let x = (self.0 ^ (self.0 >> 32)).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
        x ^ (x >> 32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Names that differ in one place, and ids in a row, land in different slots (ids in steps too).
    #[test]
    fn names_and_ids_spread() {
        use std::hash::BuildHasher;
        let h = BuildHasherDefault::<Fast>::default();
        let slots = |v: Vec<u64>| v.into_iter().map(|x| x & 1023).collect::<std::collections::HashSet<_>>().len();
        // (1000 into 1024 slots: some 640 by chance.)
        for step in [1, 2, 8, 16, 1000] {
            assert!(slots((0..1000u64).map(|i| h.hash_one(i * step)).collect()) > 550);
        }
        assert!(slots((0..1000u64).map(|i| h.hash_one(format!("models/tier-{i}"))).collect()) > 550);
        assert!(slots((0..1000u64).map(|i| h.hash_one((i, "Dart".to_owned()))).collect()) > 550);
        assert_ne!(h.hash_one("a"), h.hash_one("a\0"));
    }
}
