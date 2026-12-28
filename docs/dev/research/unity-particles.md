# Unity's particle system as BTD6 58.2 runs it (UnityPlayer.dll 6000.3.28f1)

Read from the engine's own code (Ghidra, addresses below are VAs with base 0x180000000), 2026-12-24.
Purpose: our particles drawn exactly as the real game's for the same seed and the same frames.

## Random numbers
- Generator (everywhere): `x, y, z, w`; `t = x ^ x<<11; x=y; y=z; z=w; w = w ^ w>>19 ^ t ^ t>>8`; float = `(w & 0x7fffff) * 1.192093e-7` (0x34000001, so 0..1 with both ends).
- Seeding: `x = seed`, `y = x*0x6c078965+1`, `z = y*0x6c078965+1`, `w = z*0x6c078965+1`.
- Four-lane generator (0x18058d8c0): the same with lane seeds `seed, seed+0x16f, seed+0x2de, seed+0x44d`. The initial module and the shape module each own one,
  seeded with the system's `randomSeed` when it (re)starts (0x180f6b4f0). Particles are made in blocks of 4: a block of 1 to 4 new particles uses one draw per property, lane i for particle i.
- The emission module owns a one-lane generator, same seed. `useAutoRandomSeed`: a new seed from the engine's global generator at each restart.
- Values over a particle's life: a fresh generator each time, seeded with `particle.randomSeed + constant`:
  start speed 0x96aa4de3, flip rotation 0xff2bb1a4, force 0x12460f3b, speed limit 0x13371337, texture sheet 0x56b3dbb0 (its random row 0xaf502044), colour 0x591bc05c, rotation 0x6aed452e, size 0x8d2c8431,
  gravity 0xe2b7c3c3, velocity 0xe0fbd834, its speed modifier 0xba821f34, size by speed 0xf3857f6f, lifetime by emitter speed / inherit velocity / sub-emitters: the system's own seed + the particle's.

## One frame (0x180f75430)
1. Emitter velocity = moved / dt. 2. Rate over distance (0x180f05960). 3. Step (0x180f75b50): time += dt; the living particles: modules set velocities (0x180f73f00),
   then age, `pos += (velocity + animated velocity) * dt * speed modifier`, dead ones out (0x180f676a0), rotation; then emission.
- Rate (0x180f057a0): each step draws ONE random for the rate, count = floor(rate*dt + kept fraction); births are spread over the step:
  particle i is born at share `(i + kept fraction before) / (rate*dt)` of it and moves for the rest of the step at once (0x180f72ec0). Bursts (0x180f05450, 0x180f051b0):
  a draw only when probability < 1, then the count (constant: none).
- Lifetime, size, rotation and colour curves over the system's cycle are read at the step's END; the start speed alone (0x180f735d0) at each
  particle's own birth time, `end - share x step` clamped to 0..1 (a burst at 0: the curve's first value). 55 effects have a start speed curve that changes within a step (MolotovExplosion 50 -> 33.4, Ground Zero, Tsar Bomba, Carpet Bomb, Rosalia's guns).
- New particle (0x180f35de0), draws in this order per block of 4: particle seed (the raw 32 bits), lifetime, size (x; y, z when 3D), rotation (z; then x, y when 3D), colour.
- Shapes (draws in this order; `th` thickness, angle A, all before the shape's own transform):
  cone 4: arc, u -> r = sqrt(1 - u + (1-th)^2 u), direction (c r sinA, s r sinA, cosA); cone volume 8: + the length along that direction; circle 10:
  r = sqrt((1-th)^2 + (1-(1-th)^2) u); box 5 / 15 / 16: x, y, z - 0.5; sphere 0: arc, z = 2u - 1, radius cbrt(1 + ((1-th)^3 - 1) u); hemisphere 2: |z|;
  donut 17: ring arc, tube angle, tube radius; edge 12; rectangle 18: x, y. Arc mode 3 (burst spread): i / n, no draw.
  Then: random direction (2 draws, a lerp by its amount), spherize (toward the position), random position (2 draws, unit vector x randomPositionAmount: `jitter`).
  Then the module's transform: **m_Scale applies to every shape type** (388 effects scale a shape that isn't a box), rotation, position.
- Age is a percent in single precision: `pct = min(100 * dt * (1 / life) + pct, 100.0000076)`; it dies when over 100.
- The system's clock: looping subtracts the duration; not looping it stops at the duration, and the step that reaches it emits nothing. A step is split only above about 0.2 s.
- Prewarm (0x180f6ae80, 0x180f6be90, 0x180f6ba90): the longest lifetime L is run beforehand, ending at time 0 of a cycle. How depends on "supports
  procedural" (the test at 0x180f6ac10). Procedural: births are laid out in fixed 0.05 s steps, each drawing its lifetime before its seed
  (0x180f38550). Not procedural: ordinary updates of L / ceil(L / 0.2). A step is chunked at 0x180f75b50; one as long as the cycle emits the whole
  cycle. Checked on the Wall of Fire's flames: 0.95000017 = 19 x 0.05 in single precision and no particle in the first picture. Any prewarmed looping
  system does this, also when the effect's others don't prewarm.
- The fixed steps are added up in single precision while they fit: 1 s takes 19, 5 s 99 (0.05 s left over), 0.3 s 6, 2 s 40 (nothing left). What is
  left goes onto the first update. INFERRED, cause not found in the code: systems with both size and rotation over lifetime only get their
  clock moved by it (7 systems do, in vb_Druid_500 and vb_Mermonkey_500; RadiusSparks, Dark, WallOfFire's flames, Suction's Glow and
  SuctionBase, without one of the two, carry it). The same for a cycle no longer than a fixed step (RayofDoomVfx' SunBeamCore, 0.05 s: 2 to 3 particles,
  births and deaths of 9 captured steps fit only 9 fixed steps with nothing carried).
- ForceModule with "randomize per frame" (0x180f05e60, 0x180f0b870): its own four-lane generator, seeded with the system's seed; each step x, y, z
  drawn for every block of four living particles (and again for the block just born); value lo + (hi - lo) * u, x dt onto the velocity.
- A dead particle's place goes to the last one (seen in the engine's own lists): that is the draw order of systems without a sort mode.
- **A world-space force on a Local system is divided by the system's own scale** (RingOfFireBurst's ExplosionOp2, scale 0.5: its flames rise half as far as ours
  did). Seen in captured positions; the same for world-space velocity is inferred, not measured.
- **Gravity isn't scaled**: a local-space system's own gravity is -9.81 x modifier divided by its scale (Hierarchy: the whole one, Local: its own), so the
  world always sees the plain value. Exact in captured velocities: Dreadbloon's ExplosionRocks (Hierarchy 3.5, 490.5 / 3.5), Blastapopoulos' Splash01
  (Local 0.142857, 88.29 / 0.142857 = 618.03).
- **Limit velocity's dampen is per 1/30 s**: each step takes 1 - (1 - dampen)^(30 dt) of what is over the limit, after gravity. 58 rocks over 15 steps: no error.
- **Trails with sizeAffectsWidth take the particle's size now** (size over lifetime included), not its starting size.
- Particle systems step after the animators of the frame: what a clip switches on is one step old in the first picture it is in (bosses: `update_posed`).
- Not modelled: noise's exact field, trails, collision.

## Checked against the engine
`tools/rec/uparticle.py` (reference model) on the lab recording: 72 systems of 9 effects x 2 seeds, 40 steps: 130 the same particle by particle (seed, place within
0.02), 10 not (random position: 2 systems, and per-frame force: 1, neither exported yet; the MoabMauler's SmokeTrail one birth early at step 2; WallOfFireExit's
Embers 0.025 off after 10 steps), 4 without data. With the two exported (particles step 28): 136 of 140, the same in the renderer's own test (lab_particles).
`renderer/src/particles.rs` is a port of the same rules, tested by `lab_particles` (RRBTD6_PARTICLE_LAB=<uparticle.py --dump>).

## What else decides the picture
- **Texture size**: the game loads its Full bundles only when the screen is wider than 1920 px at the start, else the Half ones (DeviceScaleCheck.GetDesiredDeviceScale
  58.2 @0x1818510c0: `Screen.width > 0x780`). The textures have no mips and are sampled bilinearly. Meadow's ground at 1920x1080: Half bundle 91 % of pixels within one level,
  Full 43 %, our mipmapped Full 51 %. For comparisons: recorder `full_textures` with our `RRBTD6_NO_MIPS=1`.
- **Clocks**: recorder `visual_seed` restarts particles, animators and `_Time` (100 s) at the first recorded frame (`# visual_restart`, VC lines); ours: `RRBTD6_VISUAL_SEED=<n>
  RRBTD6_VISUAL_START=<sim step of that frame>` with RRBTD6_PLAY_REC.

Tools: `SimRecorder` `visual_seed`, `lab_*` (tools/mod/README.md) write the engine's own particles per step to check against.
- A mesh particle's pivot counts in shares of the mesh's extent: a Quad's z does nothing (Sniper's muzzle flash stood 2 px off).
