# cov_bosses: first difference and suspected owner per recording

State of 2026-12-27, build 6a62b6efc (same as 0a8751d58), data 173: 37 of 53 match (blastapopoulos_elite_t1, blastapopoulos_elite_t3, bloonarius_elite_t2, bloonarius_elite_t1, bloonarius_t2, bloonarius_elite_t3, bloonarius_t3, dreadbloon_elite_t1, bloonarius_t4, dreadbloon_elite_t2, dreadbloon_t2, dreadbloon_elite_t5, dreadbloon_t3, dreadbloon_t4, dreadbloon_elite_t3, bloonarius_t5, dreadbloon_t5, lych_elite_t1, lych_elite_t2, lych_elite_t3, lych_t2, lych_t3, lych_elite_t4, lych_t4, phayze_elite_t1, phayze_elite_t2, phayze_elite_t3, phayze_elite_t5, phayze_t2, phayze_elite_t4, phayze_t4, vortex_elite_t2, phayze_t5, vortex_t3, vortex_elite_t5, vortex_t2, vortex_elite_t4).
Numbers are round times. `pos` = projectiles, planes and bloons drawn; `state` = cash, lives, health, pierce; `bloon` = the bloon list.
A `-` means it never differs. "Shot of" lists the towers that threw when the differing shot was made, so with several names the cause is only
narrowed down. **Suspected** means exactly that: only rows marked TRACED were followed to a cause.

Owners: types = sim-types (Ace, Heli, Engineer, Desperado, Sniper), modes = sim-modes (Bloonscrapper, Boomerang, Bomb, Mortar, Dartling, Ninja),
combo2 = Super, Wizard, Alchemist, Tack, Glue, Dart; knowledge = Druid, Skywarden, Ice, Mermonkey, Silas; heroes = heroes, Beast Handler, Village,
Sub, Buccaneer; bosses = bosses, Spike Factory, Farm.

| Recording | pos | state | bloon | What is known | Suspected owner |
|---|---|---|---|---|---|
| blastapopoulos_elite_t2 | 1904 | 1907 | 2082 | 1904 the game's Overheat comes 1 to 3 frames before ours; tried and parked, open-issues.md (3083) | bosses (parked) |
| blastapopoulos_t2 | 3698 | 4407 | 4407 | Etienne's drones after the boss's stun (earlier note); not followed further | heroes |
| blastapopoulos_t3 | 4931 | - | - | 4931 one float step in a shot's place (6.082751 / 6.0827513), 110 frames; looks like lych_t5's kind, shooter not checked | bosses |
| blastapopoulos_t4 | 125 | 1104 | 1104 | 125 parked in open-issues.md | modes (parked) |
| blastapopoulos_elite_t5 | 4331 | 4331 | - | 4331 a shot the Ace's Carpet Bomb ends or leaves (projectile pool order), parked in open-issues.md; the cash at 1888 is P-SYPHON (off) | bosses (parked) |
| blastapopoulos_elite_t4 | 1787 | 1784 | 2166 | 1784 the Ace 834's waypoint (earlier note); not followed further | types |
| blastapopoulos_t5 | 5377 | - | - | 5377 the Druid Paragon's Spawner skips one spot. Tried: a blocking tower come or gone since rt 131 (none). Parked in open-issues.md | bosses (parked) |
| bloonarius_elite_t4 | 509 | 759 | 948 | 509 the Ice Paragon's delayed ShardSpawnerSpawner on Geared: one gear turn past its parent, two in ours; parked in open-issues.md (rt 471) | knowledge (parked) |
| bloonarius_elite_t5 | 1594 | 1592 | 1594 | 1592 Ddt 72648, blown back by a Wind in the Druid 0-5-0's Far zone, loses 160 more in the game; open-issues.md | knowledge |
| dreadbloon_elite_t4 | 2697 | 2697 | 2697 | 2697 a new Purple popped by Carpet of Spikes in the frame it is made; one sample, parked in open-issues.md | bosses (parked) |
| lych_elite_t5 | 3901 | 3621 | 3901 | 3621 state, 3901 the rest; not followed (the earlier note, Sauda's Sword Charge at 976, is solved or no longer first) | open |
| vortex_elite_t1 | 2813 | 2961 | 2961 | 2813 Obyn; suspected: his late level lists at the end of the attack pass. Not tested | heroes |
| vortex_elite_t3 | 4900 | - | - | 4900, the only frame: a Super Monkey 2-0-5's shot lives 37 frames, ours 36: the Skywarden's + 3 range must stand before Thunder Charge's speed in the mutator list. Tried: Biohack, Tower.OnPlace, the supporter's suspension. Next: the real list (TM lines, recording queued 2026-12-27); open-issues.md | bosses |
| lych_t5 | 1752 | - | - | 1752 one float step in a Sentry's shot angle, by Sentry (r, or tower + (r - tower)). Tried: P-ATAN2F, quarter and whole turns, the last throw's angle; open-issues.md | bosses |
| vortex_t4 | 3718 | 4575 | 4575 | 3718 Silas. Tried: his Ice Wall list at 4175 (parked, next DBGSIGPARTS 4174 / 4175); open-issues.md | knowledge (parked) |
| vortex_t5 | 2772 | 2773 | 2777 | 2772 a Sentry's pulse; P-SENTRYPULSE is off by default | bosses |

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
