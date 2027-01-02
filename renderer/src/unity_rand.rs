//! Unity's particle random numbers, as the engine makes them (UnityPlayer.dll 6000.3.28f1; the addresses and the
//! check against the real game's own particles: docs/dev/research/unity-particles.md).

const MT: u32 = 0x6c07_8965;

/// One lane: xorshift128 seeded from 32 bits.
#[derive(Clone, Copy, Default)]
pub struct Rand([u32; 4]);

impl Rand {
    pub fn new(seed: u32) -> Self {
        let next = |v: u32| v.wrapping_mul(MT).wrapping_add(1);
        let y = next(seed);
        let z = next(y);
        Self([seed, y, z, next(z)])
    }

    /// Its first word as it stands: what a sub-emitter's parent particles seed theirs with.
    pub fn x(&self) -> u32 {
        self.0[0]
    }

    pub fn bits(&mut self) -> u32 {
        let [x, y, z, w] = self.0;
        let t = x ^ (x << 11);
        let n = w ^ (w >> 19) ^ t ^ (t >> 8);
        self.0 = [y, z, w, n];
        n
    }

    pub fn f(&mut self) -> f32 {
        unit(self.bits())
    }
}

pub fn unit(bits: u32) -> f32 {
    (bits & 0x7f_ffff) as f32 * f32::from_bits(0x3400_0001)
}

/// Four lanes side by side: particles are made in blocks of four, one draw per property, lane i for the i-th.
#[derive(Clone, Copy, Default)]
pub struct Rand4([Rand; 4]);

impl Rand4 {
    pub fn new(seed: u32) -> Self {
        Self([0, 1, 2, 3].map(|k: u32| Rand::new(seed.wrapping_add(k * 0x16f))))
    }

    pub fn bits(&mut self) -> [u32; 4] {
        let mut o = [0; 4];
        for (o, r) in o.iter_mut().zip(&mut self.0) {
            *o = r.bits();
        }
        o
    }

    pub fn f(&mut self) -> [f32; 4] {
        self.bits().map(unit)
    }
}

/// What a module adds to a particle's own seed for its random (the first float of a fresh generator).
pub mod key {
    pub const SPEED: u32 = 0x96aa_4de3;
    pub const FLIP: u32 = 0xff2b_b1a4;
    pub const FORCE: u32 = 0x1246_0f3b;
    pub const VELOCITY: u32 = 0xe0fb_d834;
    pub const SPEED_MOD: u32 = 0xba82_1f34;
    pub const GRAVITY: u32 = 0xe2b7_c3c3;
    pub const LIMIT: u32 = 0x1337_1337;
    pub const COLOR: u32 = 0x591b_c05c;
    pub const ROTATION: u32 = 0x6aed_452e;
    pub const SIZE: u32 = 0x8d2c_8431;
    pub const SIZE_SPEED: u32 = 0xf385_7f6f;
    pub const ROT_SPEED: u32 = 0xdec4_aea1;
    /// The renderer's Flip, three draws (read in the mesh particles' code, 0x181536ca1: drawn < share turns the axis round). That
    /// billboards use the same one is INFERRED.
    pub const MIRROR: u32 = 0xee4f_2bc1;
    pub const SHEET: u32 = 0x1374_0583;
    pub const SHEET_START: u32 = 0x56b3_dbb0;
    /// The noise's strength (three draws with separate axes), its position, rotation and size amounts.
    pub const NOISE: u32 = 0x3edc_ba94;
    pub const NOISE_AMOUNT: u32 = 0xb77c_e39a;
    pub const NOISE_ROT: u32 = 0xa92b_edcb;
    pub const NOISE_SIZE: u32 = 0x3868_3aaf;
    /// (Not traced to their modules yet; any fixed number keeps them apart.)
    pub const TRAIL: u32 = 0xcab3_921d;
    /// SubModule's emit probability (0x180f569e0).
    pub const SUB: u32 = 0x5aa4_7f98;
    pub const OTHER: u32 = 0x3089_705f;
}

/// The random a module uses for the particle seeded `seed`.
pub fn of(seed: u32, key: u32) -> f32 {
    Rand::new(seed.wrapping_add(key)).f()
}

pub fn of3(seed: u32, key: u32) -> [f32; 3] {
    let mut r = Rand::new(seed.wrapping_add(key));
    [r.f(), r.f(), r.f()]
}

/// SimRecorder's `visual_seed`: a system's seed from its path below the prefab root (FNV-1a), xor the salt.
pub fn seed_of(path: &str, salt: u32) -> u32 {
    let h = path.bytes().fold(2_166_136_261u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619));
    ((h ^ salt).wrapping_mul(16_777_619)).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first particle seeds the real engine drew for systems seeded 1 (SimRecorder lab, 2026-12-24).
    #[test]
    fn draws_what_the_engine_draws() {
        let mut r = Rand4::new(1);
        assert_eq!(r.bits()[..3], [3_690_984_874, 3_584_683_178, 3_478_382_287]);
        assert_eq!(r.bits()[..3], [2_346_916_618, 865_280_807, 4_244_964_161]);
        assert_eq!(Rand::new(1).bits(), 3_690_984_874);
    }
}
