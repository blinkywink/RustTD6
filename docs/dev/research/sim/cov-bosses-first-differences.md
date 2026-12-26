# cov_bosses: first difference and suspected owner per recording

State of 2026-12-25, build d60c80529 (667d42c7d), data 161b: 22 of 53 match (blastapopoulos_elite_t1, blastapopoulos_elite_t3, bloonarius_elite_t2, bloonarius_elite_t1, bloonarius_t2, bloonarius_elite_t3, dreadbloon_elite_t1, dreadbloon_elite_t2, dreadbloon_t2, dreadbloon_t3, dreadbloon_elite_t3, lych_elite_t1, lych_elite_t2, lych_elite_t3, lych_t2, lych_elite_t4, phayze_elite_t2, phayze_elite_t5, phayze_t4, vortex_elite_t2, vortex_t3, vortex_elite_t4).
Numbers are round times. `pos` = projectiles, planes and bloons drawn; `state` = cash, lives, health, pierce; `bloon` = the bloon list.
A `-` means it never differs. "Shot of" lists the towers that threw when the differing shot was made, so with several names the cause is only
narrowed down. **Suspected** means exactly that: only rows marked TRACED were followed to a cause.

Owners: types = sim-types (Ace, Heli, Engineer, Desperado, Sniper), modes = sim-modes (Bloonscrapper, Boomerang, Bomb, Mortar, Dartling, Ninja),
combo2 = Super, Wizard, Alchemist, Tack, Glue, Dart; knowledge = Druid, Skywarden, Ice, Mermonkey, Silas; heroes = heroes, Beast Handler, Village,
Sub, Buccaneer; bosses = bosses, Spike Factory, Farm.

| Recording | pos | state | bloon | What is known | Suspected owner |
|---|---|---|---|---|---|
| blastapopoulos_elite_t2 | 1904 | 1907 | 2082 | parked in open-issues.md | parked |
| blastapopoulos_t2 | 2358 | 2395 | 2395 | Etienne's drones after the boss's stun | heroes |
| blastapopoulos_t3 | 3556 | - | - | Druid's Ball Lightning: a bolt starts elsewhere | knowledge |
| blastapopoulos_elite_t5 | 4331 | 4331 | 4484 | 4331 the Bloonscrapper facing as a stun ends, parked in open-issues.md | bosses (parked) |
| blastapopoulos_t4 | 125 | 1104 | 1104 | parked in open-issues.md | modes |
| blastapopoulos_elite_t4 | 1220 | 1784 | 2166 | the Ace 834's waypoint | types |
| blastapopoulos_t5 | 1144 | 485 | 1144 | 485 the Druid's zones (P-ZONESTAMP), parked | bosses (parked) |
| bloonarius_t3 | 1691 | 2117 | 2123 | parked in open-issues.md | parked |
| bloonarius_elite_t4 | 472 | 759 | 948 | the Ice Paragon's delayed ShardSpawnerSpawner on Geared | knowledge |
| bloonarius_t4 | 567 | 571 | 567 | 567 the Sniper Paragon, as dreadbloon_t4 and _elite_t5; 362 parked | types |
| bloonarius_elite_t5 | 1165 | 1230 | 1230 | the Ace's SpectreDart aim, as lych_t2 | types |
| dreadbloon_elite_t4 | 2697 | 2697 | 2697 | Controlled Burst's zone, parked | bosses (parked) |
| dreadbloon_elite_t5 | 1310 | 1310 | 1310 | the Sniper Paragon | types |
| dreadbloon_t4 | 1310 | 1560 | 3475 | 1310 the Sniper Paragon; the cash at 1560 parked | types |
| bloonarius_t5 | 1475 | 2200 | 2266 | Ball Lightning's bolt start again | knowledge |
| dreadbloon_t5 | 1920 | 1918 | 1920 | 1918 the Druid's vines tick a frame apart | knowledge |
| lych_t3 | 226 | 226 | 226 | the Druid's zones (P-ZONESTAMP), parked | bosses (parked) |
| lych_elite_t5 | 1602 | 976 | 1762 | 976 Sauda's Sword Charge | heroes |
| lych_t4 | 536 | 602 | 772 | Wizard 0-0-5 | combo2 |
| phayze_elite_t1 | 909 | 1265 | 1100 | the Mermonkey 5-1-0's throw | knowledge |
| phayze_elite_t3 | 4417 | 4446 | 4448 | parked in open-issues.md | parked |
| phayze_t2 | 961 | 1395 | 1396 | a plane | types |
| phayze_elite_t4 | 1546 | 3690 | 4784 | 1546 Sniper Paragon shards that lose a dead Target, parked in open-issues.md | parked |
| vortex_elite_t1 | 1081 | 328 | 1246 | Obyn | heroes |
| vortex_elite_t3 | 3607 | 3680 | 3949 | 3607 the Dark Phoenix (Wizard 0-5-0) throws its eight Flaming Balls only in the game | combo2 |
| lych_t5 | 1752 | 3700 | 3700 | 1752 one last digit of a sentry's muzzle; 3699 the Desperado 0-5-2's shot lands two projectiles in the game (the second hits a frame later), one here | types |
| phayze_t5 | 4336 | 4339 | 4339 | Druid 2-5-0 shots at (-71.99, -9.87) only in the game | knowledge |
| vortex_t2 | 1095 | 1170 | 2013 | parked in open-issues.md | parked |
| vortex_elite_t5 | 1996 | 1997 | 1997 | 1996 the Ice Monkey's Snowstorm a frame early, P-CDREFRACHEAT (written after this build) | bosses |
| vortex_t4 | 1682 | 4575 | 4575 | Silas | knowledge |
| vortex_t5 | 2091 | 2093 | 2414 | Corvus's Spirit | heroes |

## bloonarius_elite_t1, as far as it was followed

- 2043 is only the last float bit of an Ezili Splat. The first bloon difference is 2251: Bloonarius's thrown Pink takes the next random number
  (0.1756 in the game, 0.6118 ours), because the game's Desperado-025 hits Pink 36977 in that frame and draws once for it. Ours doesn't throw.
- The Desperado's throws part earlier: 2102 in the game, 2098 ours. In the game it has range 76 from 1783 (60 + loseLifeRangeBuff 16) and never
  Ezili's Totem's 20% from 1787, standing 85.1 away. Ours gives it that, because the Totem's own range goes from 78 to 93.6 by way of Ezili.
- P-TOTEMOWNRANGE (now P-IGNOREMUTATORS, on, `RRBTD6_NO_IGNOREMUTATORS`) keeps the Totem at 78. It is not enough: with it the first bloon difference comes earlier, at 2117.
  Next: why the Desperado aims at 2117 differently with range 76.

## Next to these

- cov_paragons/cov_par_monkeybuccaneer_low: P-DIPLISTS moved its first position difference from 799 to 1924 (a shot at (-68.7, -29.3) in the game, (-72.7, -41.1)
  ours) and its differing bloon frames from 16 to 3.
- cov_powers_0 and _1 are untraced: first a plane position at 1100 / 1101, just after the first power. _3 and _4 are handed over.

## Open: the Spike Factory Paragon's own zone is made again when Controlled Burst starts (dreadbloon_elite_t4 2878, dreadbloon_t5 3074, bloonarius_elite_t3 1899)

- Game: cast at R (2236 / 3074 / 1899), no bloon has CarpetSpikes at R+1, every one has a fresh one (last tick -999999999) at R+2. The boss's damage
  ticks move with it (dreadbloon_elite_t4: 2839 / 2869 in the game, 2848 / 2878 ours).
- Code: DamageOverTimeZone.UpdatedModel 58.2 @0x181046770 always makes its zone again (InitialiseZone @0x1810463c0), but Mutable.UpdateModelIfDifferent
  @0x1812778d0 calls it only for a model that differs.
- NOT made again: at the first cast in any recording (538), when the burst ends (1439, 4037), dreadbloon_t5 4500, bloonarius_elite_t5 3063 / 4659,
  dreadbloon_elite_t5 3108 / 4153 / 5355. Ruled out as the condition: the round change, Spikeageddon, the burst's end, StartOfRoundRateBuff.
- Only pattern seen: it happens where the zone had held no bloon yet at the first cast. Not understood, so there is no rule for it.

## Smaller finds, by owner (not followed)

- Damage counters, not part of a match: bloonarius_t3 from 603, some towers are credited 1 a hit in the game, 5 ours.
- Unlogged random draws, not differences: bloonarius_t3 606, blastapopoulos_elite_t5 91, vortex_elite_t3 224.
- heroes: Beast Handler pet throw timing lych_t3 511 / 515, lych_t4 259 / 264, vortex_elite_t4 1646 / 1706; vortex_t5 Corvus 2297 / 2298; phayze_t4 Village.
- knowledge: lych_t2 Druid throws at 647 only in ours; vortex_t4 Silas 1676 / 1681.
- modes: Mortar throws blastapopoulos_t2 752 / 756, blastapopoulos_elite_t5 1682 / 1684, phayze_elite_t4 221 / 226.
- types: dreadbloon_elite_t5 1091 a Desperado a frame early; blastapopoulos_elite_t2 Heli 1352 / 1328; bloonarius_elite_t3 Engineer 948 / 949.
- combo2: vortex_elite_t3 Wizard 1321 / 1324.
