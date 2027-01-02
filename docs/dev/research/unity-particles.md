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
  start speed 0x96aa4de3, flip rotation 0xff2bb1a4, force 0x12460f3b, speed limit 0x13371337, texture sheet start 0x56b3dbb0, frame over time 0x13740583, random row 0xaf502044 (start and frame are shares of the sheet: `frac(start + frame) x n`), colour 0x591bc05c, rotation 0x6aed452e, size 0x8d2c8431,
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
- **A world-space system under a node an animator scales**: a particle's start speed takes the node's scale at its birth, its start size stays whole in the list
  and is scaled when drawn (real skin_Adora_JoanOfArcAdora_abilities 1205 to 1212, Ball of Light's Fire: born at a tenth of the scale with a tenth of the speed;
  the drawing half is inferred, pictures 1203, 1206, 1222 slightly nearer with it, none farther in 90 of Adora's, Corvus's and Rosalia's scenes). `RRBTD6_NO_WPARTSCALE`.
- **Gravity isn't scaled**: a local-space system's own gravity is -9.81 x modifier divided by its scale (Hierarchy: the whole one, Local: its own), so the
  world always sees the plain value. Exact in captured velocities: Dreadbloon's ExplosionRocks (Hierarchy 3.5, 490.5 / 3.5), Blastapopoulos' Splash01
  (Local 0.142857, 88.29 / 0.142857 = 618.03).
- **Limit velocity's dampen is per 1/30 s**: each step takes 1 - (1 - dampen)^(30 dt) of what is over the limit, after gravity. 58 rocks over 15 steps: no error.
- **Trails with sizeAffectsWidth take the particle's size now** (size over lifetime included), not its starting size.
- Particle systems step after the animators of the frame: what a clip switches on is one step old in the first picture it is in (bosses: `update_posed`).
- **Noise** (NoiseModule, 0x181498700 -> by quality 0x1814a6270 high, 0x1814a2be0 medium, 0x18149f540 low; more octaves 0x1814a4720 ...; `renderer/src/particle_noise.rs`):
  gradient noise with Perlin's table (0x181df1250), fade 6t^5 - 15t^4 + 10t^3, and its own slopes d1, d2 along the first two axes x frequency (1D x 2, 2D x sqrt 2, 3D x 1).
  Place = particle in the system's own space + 100 x the first three draws of a generator seeded with the system's seed; s = scroll speed x time run so far, only while a particle lives (0x180f73f00 runs no module without one: the first prewarm step doesn't count). After a prewarm under Play the first step in the match doesn't count either (measured on DiamondbackAmbientMapFx/Sand; cause not found in the code).
  High: A = N(z, y, x + s), B = N(x + 100, z, y + s), C = N(y, x + 100, z + s). Medium: A = N(z, y + s), B = N(x + 100, z + s), C = N(y, x + 100 + s). Low: N(z + s), N(x + 100 + s), N(y + s).
  Curl = (C1 - B2, A1 - C2, B1 - A2), x strength (/ frequency with damping), seed + 0x3edcba94. As velocity x positionAmount (seed + 0xb77ce39a), before the speed limit; octaves are
  averaged by weight. Rotation: + 0.5 degrees x rotationAmount x noise z x dt (seed + 0xa92bedcb). Size x max(0, 1 + 0.5 x sizeAmount x noise), axis by axis with 3D sizes (0x181498920).
  In the game: high 805, medium 153 (16 of them with 4 octaves), no low, no remap. Torch glows of the maps flicker by the size amount alone.
- **Automatic culling**: a looping system stands still while none of its particles is on the picture. The Debris of Diamondback's and Blastapopoulos' ambient map effects is born beyond
  the edge and stays at 0.067 s with one particle for the whole match; the same for Dreadbloon's Rocks_(4). With no particle at all it runs on. Ours: ambient map effects only (`Instance::update`).
- Not modelled: trails' exact width curve per point, collision.

## Checked against the engine
`tools/rec/uparticle.py` (reference model) on the lab recording: 72 systems of 9 effects x 2 seeds, 40 steps: 130 the same particle by particle (seed, place within
0.02), 10 not (random position: 2 systems, and per-frame force: 1, neither exported yet; the MoabMauler's SmokeTrail one birth early at step 2; WallOfFireExit's
Embers 0.025 off after 10 steps), 4 without data. With the two exported (particles step 28): 136 of 140, the same in the renderer's own test (lab_particles).
`renderer/src/particles.rs` is a port of the same rules, tested by `lab_particles` (RRBTD6_PARTICLE_LAB=<uparticle.py --dump>).

## What else decides the picture
- **Texture size**: the game loads its Full bundles only when the screen is wider than 1920 px at the start, else the Half ones (DeviceScaleCheck.GetDesiredDeviceScale
  58.2 @0x1818510c0: `Screen.width > 0x780`). The textures have no mips and are sampled bilinearly. Meadow's ground at 1920x1080: Half bundle 91 % of pixels within one level,
  Full 43 %, our mipmapped Full 51 %. For comparisons: recorder `full_textures` with our `RRBTD6_NO_MIPS=1`.
  Half against Full, all 8,306 textures of asset_library and asset_references (same path ids): about 98 % exactly half (odd sides rounded up), 95 the same size, 50
  small differences more; made with a Lanczos-like filter (mean colour difference: Lanczos 1.5, bicubic 2.2, our box mean 2.7 of 255). Ours follows the rule
  (render3d::half_textures, set at the start from the window's width; `RRBTD6_HALF_TEXTURES=0 / 1`): the world's textures start at the second level of their
  `.bct`, PNGs are halved when loaded. RRBTD6_NO_MIPS keeps them full, so comparisons with `full_textures` pictures don't change. Not done: menu and HUD pictures,
  and the Half bundles' own pixels as that second level (export_compressed.py makes it by box mean).
- **Clocks**: recorder `visual_seed` restarts particles, animators and `_Time` (100 s) at the first recorded frame (`# visual_restart`, VC lines); ours: `RRBTD6_VISUAL_SEED=<n>
  RRBTD6_VISUAL_START=<sim step of that frame>` with RRBTD6_PLAY_REC.

Tools: `SimRecorder` `visual_seed`, `lab_*` (tools/mod/README.md) write the engine's own particles per step to check against.
- A mesh particle's pivot counts in shares of the mesh's extent: a Quad's z does nothing (Sniper's muzzle flash stood 2 px off).

## Stretched billboards and the speed limit (2026-12-27)
- Render mode 1: 0x18153c5b0 (from 0x1815348f0), the quad itself 0x18154ca80. With `P` the particle and `v` its whole velocity in the camera's axes:
  tail `E = P - v * (size.y * lengthScale / |v| + velocityScale)`, side = the x, y part of `E x P`, normalised, times half of size.x. Corners and texture:
  P+side (0,1), E+side (1,1), E-side (1,0), P-side (0,0): U runs from the particle back. Rotation and pivot do nothing (without freeform stretching).
- `P` is measured from the camera's own place, and the game's Scene camera stands at the world's origin (recorder `C Scene 5 .. 0 0 0`, size 100.459), amid the map.
  So a quad's front depends on which side of the camera's plane its particle is, and a material with Cull 2 is hidden behind it. Only `Droplets` (145 systems) and
  `IceShard` cull; the Lych's SoulBurst (230 high) never shows in the game, and showed as blue blobs in ours.
- Limit Velocity over Lifetime brakes the whole velocity (own + over lifetime + orbital and radial), and the particle's own velocity takes the difference
  (SoulBurst seed 4255743009 after 4 steps: .816, computed .81).

## Emitters under OffsetTowardsCamera lag a frame (2026-12-28)

Unity updates particles in PreLateUpdate, before the scripts' LateUpdate. A world-space system whose node (or one above) has OffsetTowardsCamera (its LateUpdate sets localPosition = Inverse(parent rotation) x the offset) therefore emits where the turn of this frame has swung the old offset: 30 x sin 6 degrees = 3.1 units for a circling GoldenHomingMissile (real vq5_Lych 1500, 2100, 2880; straight flights exact, vq5_Phayze 1440, 1860). In a new copy no LateUpdate has run yet: its prewarmed puffs lie at the prefab's own place (real vqd_Lych 270: height 53, not 105). A reused copy starts from the offset of its last use, not modelled (its first 18 steps).

## Effect texts: a step late, sorted with the particles (2026-12-28)

The rise of CashUp and the other texts (TextFloatUp) is a legacy Animation: it stands at its start in the display's first step, so one step behind the display's age, in new and used copies alike (real vq5_Phayze 2700, 2730, 2760: every "+$200" 2 to 3 px lower). Texts sort among the particles of the same layer and order by render queue, then distance to the camera (ground z x -0.5, height x 0.866), the newer one on top only in a tie: the star burst of a pickup further up the screen lies under a text, its own over it (2760). `Particles::draw_under_text`.

## unlit/Flag waves along the object's z axis (2026-12-28)

The flag shader moves a vertex by sin(_Frequency (u - _Speed t)) u^_Stiffness _Amplitude along the object's own z. Our vertices reach it posed in the world, so everything waved along the world's z: Phayze's tags up to 5 px off (real vq5_Phayze 2670, 2700, 2730). Now `Fx::waves`: a boss part takes its rig matrix, a tower or prop part (Psi's capes and candles, the Ascended Shadow's scarves, the trophy flags, the Pontoon) the z axis of its slot matrix in skin.bin (`Skin::z_axis`). OPEN: the static ones of maps, whose meta.json has no axis (map_coveredgarden, map_encrypted, map_ravine, map_shipcapture, and boss_worlds/Phayze).

## Smaller rules found with the boss and tower scenes (2026-12-28)

- **Sub-emitters** (playback 0x180f67ec0 to 0x180f68820): the child's shape is turned by the parent's particle.
- **Sub-emitters, birth** (0x180f39c10, 0x180f569e0): every step a fresh generator, seeded with the parent particle's seed + the first word of the parent
  system's emission generator, draws the child's rate, then its bursts. Emitted per step: (rate + rate over distance x |velocity + the modules' velocity|) x dt;
  the rest is kept per particle (its two `acc` floats; real Firecracker 723 to 780: 211 of 261 to four decimals, the others differ by the third burst's
  share; HeMan's stars at 285 and 300). emitProbability: the particle's seed + 0x5aa47f98. The third and later birth sub-emitters keep nothing (not built).
- **PauseAndCatchup** (cullingMode 1) on a sub-emitter's system: its first birth takes the time since the system's start along (32 of 32 of the Fire Storm's
  rings). Set for the two with pictures (`CATCH_UP`); the same mode, no pictures: ArcticRadialFreeze, Firework / PumpkinClusterExplosion, FinalStrikeEffectOnLaunchEject,
  PreemptiveStrikeMissilePodFX.
- **Prewarm** places procedural systems' particles in blocks of four.
- **Animator clock:** normalized time is an f32; keys near a loop's end can come a frame late by it.
- **Play On Awake off** and no script that plays it: the system never shows. A disabled OffsetTowardsCamera (m_Enabled 0) never moves its node.
- **TrailRenderer** alignment 1 (TransformZ) faces the node's own z axis.
- **Flipbook keys:** start frame 0x56b3dbb0, frame over time 0x13740583, random row 0xaf502044.
- **Local scaling takes the system's own scale only**, not its parents' (Ancient Portal's glow was their size too): an effect's root has it as `"own"`.

## Settings followed since 2027-01-01 (found by tools/rec/effects_audit.py)

- `autoRandomSeed` off: the system plays from its own `randomSeed` every time (PlacementEffect: the eight sizes of its first burst, worked out from the seed, equal the real quads). The recorder's `visual_seed` overrides it, so recorded pictures do not show it.
- Renderer flip: three draws (x, y, z) from seed + 0xee4f2bc1, mirrored when the draw is under the share. Read from the mesh particle code (0x181536ca1, 0x1815384f4, 0x18153951f); for billboards the same key is assumed (a share of 1 needs none).
- Sort mode 2 draws the youngest first, the oldest in front (real quads of SuperStormTornado / DruidStormTornado InnerDust); 3 is the reverse by its name. 1 (distance) and 4 are not followed: seven displays have more than one such particle.
- Camera-facing billboards with a 3D start rotation are tilted about X / Y: order Y, X, Z (2,085 real quads of DustTrail, mean error 0.0015).
- `RRBTD6_NO_FXDATA=1` draws without all of these, for a before picture.
