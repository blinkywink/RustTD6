# Map secrets: every tapped or hidden thing that does something (58.2)

From the maps' own components (`local_extracted/maps/<key>/mechanics.json`), the event data in `map.json` "logic", the shots in game.json
`map_projectiles` and the trigger code (`Simulation.Map.Triggers.*`, map_logic.rs has each address). Rows with only looks are at the end.

How all of them work:

- A tap is `InteractableClicked(player, name)`, a synced action: anyone in co-op may tap, all see it. No mode is asked there (@0x18129b4e0), nor
  any cash taken (Castle Revenge's engine, Polyphemus' eye and the portals are purchases: `RegenRemovable.Remove`, the tapper pays).
- "Wait" is simulation time, so it stands still while paused and runs three times as fast in fast forward. "Round time" (Lotus
  trees, portals, engine) also stands still between rounds.
- After Continue: BTD6 saves which events are on, their triggers' clocks and the machines; ours the same since P-SAVEMAP.
- A shot's damage type is Normal unless given; "all" bloons: camo and lead too (no filter, no immunity). Bosses take them as any
  other bloon, except that they shrug off stuns.

## Things that hit, stun or slow bloons

| Map | Set off by | Wait, uses | What it does (all from the shot's model) | Ours | Seen in a recording |
|---|---|---|---|---|---|
| Ancient Portal, bomb | 15,000 pops within 70 of (96, 67.3) (counts of 3,000, 6,000, 9,000, 12,000 show its stages), then one tap | counts again after each throw | 50 damage to everything on the map, 9 s stun | same (P-MAPPOPS; until then it could never be armed) | not yet: `secret_portal_bomb_*` |
| Castle Revenge, engine | bought, $500 (+$999,999 each time: once), after 75 s of round time | 1 s | two clouds, radius 30, 15 s, each up to 5 bloons every 0.4 s: they run backwards at full speed for 1 s; no MOAB class | same | exact |
| Dark Dungeons, 2 fires | one tap | 60 s each | radius 5 for 10 s: 5 damage, Ceramics 10, 1 s stun; no MOAB class | same | exact |
| Lotus Island, 5 trees | one tap | ready after 180 s of round time, again after each; 60 s less once a Super Monkey 5-x-x is on the platform | radius 40: 3 s stun, MOAB class 1 s, no damage | same | not yet: `secret_lotus_trees_*` |
| Lotus Island, dark trees | as above, with a Vengeful True Sun God on the platform | as above | 5 s stun, MOAB class 2 s | same (new, P-VENGEFUL) | not yet: `secret_lotus_trees_vengeful_r55` |
| Ravine, sword | 23 taps, then one more | once a game | after 0.5 s flies at the strongest bloon: 3 damage | same | exact |
| Scrapyard, crusher | one tap | 60 s | radius 30: 5 damage, Ceramics 10, 6 s stun; no MOAB class | same | exact |
| Tinkerton, missile | taps, then one more | once a game | after 1 s flies at the strongest bloon: 3 damage, then a blast of 50 (Explosion: not Black), radius 16, 16 bloons, 3 s stun | same | exact |
| Tricky Tracks, train | bought (gizmo) | see `map-logic-gaps.md` | see there | same | exact |

## Things that open, place or pay

| Map | Set off by | What it does | Ours |
|---|---|---|---|
| Encrypted | a Primary, Military, Magic and Support Monkey sacrificed on the four graves, then a Super Monkey 4-x-x in the middle | the temple goes, the Anti-Bloon statue tower comes, the middle opens | same, recordings `mapmech_encrypted_*` |
| Frozen Over | 30 Mortar hits on the block of ice (its cracks show at 10 and 20) | the Cave Monkey | same, recordings `mapmech_frozenover_*` |
| Flooded Valley | the buttons in the right order, at most 5 s between two | an obstacle goes | same |
| Luminous Cove | a Mermonkey 5-x-x, x-5-x and x-x-5, two taps on the debris, one on the door | the cave opens for towers | same |
| Skull Tweak | the skulls in order, at most 10 s between two | an obstacle goes | same |
| Spa Pits | its sequence (no time limit to speak of: 999 s) | an obstacle goes | same |
| Polyphemus | the eye bought: free from round 16, $500 more each time, 10 rounds apart | towers on the lid sleep, the area closes | same, recordings `mapmech_polyphemus_*` |
| Dark Dungeons, statue | bought, $30,000 | the Dungeon Statue tower | same, recordings `mapmech_darkdungeons_statue_*` |

Nothing tapped on a map gives cash or lives.

## Vengeful True Sun God and Vengeful Adora: how to get them

Not of a map, but the owner wants them here. Both same as the game's code (P-VENGEFUL, P-SUNGODBONUS in sim-fixes-done.md), unit tests, no recording yet.

1. Monkey Knowledge "There Can Be Only One" (not in CHIMPS or with knowledge off).
2. A Super Monkey x-5-x (The Anti-Bloon) and one x-x-5 (Legend of the Night) anywhere on the map, outside the temple's range (taken in, they don't count).
3. A Super Monkey 4-x-x whose sacrifices are worth more than $50,000 in each of three of the four kinds (Primary, Military, Magic, Support), then
   the same again in all four for 5-x-x.
4. Buying 5-x-x: after 5 s the two legends go and the temple turns dark: 25 damage more, its sacrifices' attacks twice the damage. Its owner can't buy
   another x-5-x or x-x-5.
5. Vengeful Adora: a level 20 Adora within range of the temple as it turns. (Beside a plain Sun God or True Sun God made after she is level 20: the Sun God form,
   24 damage and 30 pierce more.) On Adora's Temple the whole map goes dark with her; on Lotus Island the trees do with the temple on the platform.

## Only for the eye (and the ear)

No damage, cash or lives anywhere in this table, no limit on uses, and no cost. Each player taps for themselves: the look and the sound are that
player's alone, except where a sequence tells the simulation (table above). "Wait" is real time from the tap that worked, so it runs on while paused and
isn't faster in fast forward. A saved game doesn't keep any of it, in BTD6 neither. Sounds: volume 1 on the effects slider, never two of the
same clip at once (PlaySoundOnMapInteractableClick). "By chance": one of the numbered clips.

| Map | Taps, wait | What happens | Sound | Ours |
|---|---|---|---|---|
| Adora's Temple | an Adora gone dark (a Vengeful True Sun God within her range) | 34 objects fade to their second texture in 2 s | none | same |
| Another Brick, 9 pigeons | each tap, 15 s | flies off, feathers | UIPropPigeon01-03 by chance | same; feathers were beside the pigeons until 2026-12-29 |
| Bazaar, kiwi / Ezili's cat | every 5 taps | pops up / moves | UIPropSmudgeChirp or UIPropRustle | same |
| Bazaar, lamp | every 5 taps, 4 s | the genie | UIPropSummonInit, UIPropSummon 1 s later | same |
| Bloody Puddles, kiwi | every 5 taps | runs | none | same |
| Bloonarius Prime, crocodile | every 3 taps, 10 s | snaps and dives | UIPropCrocodile, UIPropCrocodileSubmerge 2 s later | same |
| Candy Falls, 8 monkeys | each tap (one of them 6 s) | pops up; all 8 in order, at most 3 s between two, sing | UIPropOompa01-07, wrong one UIPropOompaFail | same |
| Covered Garden, 3 panes | each tap | nothing to see | UIPropTapGlass01-03 by chance | same |
| Dark Dungeons, slime | every 2 taps, 1 s | moves | none | same |
| Dark Dungeons, statue | both fires burning at once | wakes, once a game; awake after Continue | UIPropMagicGlassDrone; when released UIPropMagicImpact, UIPropMagicWoosh 0.5 s later | same (new) |
| Encrypted, 4 hands and 2 fish | every 3 taps, 3 s | move, 4 of them with an effect | none | same |
| Flooded Valley, 2 hatches | every 5 taps | opens, the button under it can be tapped | UILever | same |
| Flooded Valley, 2 buttons | each tap, once its hatch is open | goes in | UIPowerOn | fixed 2026-12-29: they took no taps, so the secret couldn't be done by hand |
| Hedge, statue | each tap, 2 s | its top turns 90 degrees on | none | **missing until 2026-12-29** (see below) |
| High Finance, crane | each tap, 2 s | turns 90 degrees on | none | same (new) |
| Lotus Island, crab | every 3 taps, 5 s | peeks out | none | same |
| Luminous Cove, debris | each tap | an effect | none | same; its place fixed 2026-12-29 |
| Mushroom Grotto, 18 mushrooms | each tap; every 3 taps | wobbles; a puff of spores | CTPropGenericClick; UIPropPuff01-03 by chance | same |
| One Two Tree, 24 spots | each tap | wobble | UIPopup2 | same |
| Quarry, 3 cracks | 3 spots each in order, at most 10 s apart; then 3 taps on the fossil under it | chips at each spot and at the waterfall; then the fossils and the egg | UIPropStoneSuccess, wrong one UIPropStoneFail | same |
| Ravine, sword | each tap | wiggles, from the 24th on flies (table above); no taps while it flies | none | same; the "no taps" new |
| Scrapyard, 3 dirt piles | 6 taps each, in order, at most 2 s apart | parts, then the Bloonchipper pet | UIPropStoneSuccess, wrong one UIPropStoneFail | same; effects' place fixed 2026-12-29; the pet is everyone's here |
| Skates, 3 penguins | each tap, 15 s | dives | none | same |
| Skull Tweak, 4 skulls | in order, at most 10 s apart | an effect each (table above) | RemovableWaterTone01-04, wrong one UIPropSmallSplash | same |
| Spa Pits, 4 cave doors | each tap (3 in order: second table) | knock and an effect each | UIPropStoneFail | same |
| Sulfur Springs, 4 geysers | in order, at most 3 s apart | an effect each | SulfurSpringsSequence1-4, wrong one SulfurSpringsFail | same; effects' place fixed 2026-12-29 |
| The Cabin | each tap: 3 bridge planks, tyre swing, axe, cabin door; bat (15 s) | move; all 7 in order, at most 3 s apart: the scare | UIPropWoodSteps01-03, UIPropAxe0*, UIPropWoodKnock, UIPropRope0*, UIPropBat01-03; UIPropHorrorSuccess for each right one | same |
| Tinkerton, orange tree / whiteboard / journal / missile | each tap; waits 5 s / 1 s / 1.5 s / none | move; the missile flies after its taps (first table) | UIPropRustle or CTPropFoliage / UIPropFlip01-03 / UIPaper01 and UIPaper02 1.3 s later / CTPropGenericClick | same; the missile takes no taps while it flies (new) |
| Ascent, a tree and 3 splashes | each tap | shakes / splashes | none | missing until 2026-12-29 |
| Blons, 7 pigeons | each tap, 15 s | fly off, feathers | UIPropPigeon01-03 by chance | missing until 2026-12-29 |
| Carved, cauldron | each tap (sound 2 s); every 5 taps | boils; an effect | UIPropCauldron | missing until 2026-12-29 |
| Logs, 12 mushrooms | each tap; every 3 taps | wobble; a puff of spores | UIPropPuff01-03 by chance, with the puff | missing until 2026-12-29 |
| Resort, palms and crab / 2 umbrellas | each tap, 5 s / each tap | rustle, the crab peeks out / open and close | UIPropRustle / UIPropUmbrella | missing until 2026-12-29 |
| Tree Stump, mushrooms / axe | each tap (9 of them 1 s), a puff every 3 (one: each tap, 5 s) / each tap | wobble, spores / moves | UIPropPuff01-03 / UIPropAxe0* by chance | missing until 2026-12-29 |
| Underground, 8 bats | each tap, 15 s | fly off | UIPropBat01-03 by chance | missing until 2026-12-29 |
| Tricky Tracks, 3 trains; Workshop, 2 machines | bought (table above) | signal, running, waiting, ready again; belts and lights | RemovableTrainMetroWarning; RemovablePowerCoreOn / Off, RemovableWorkshopMotorOn / Off | same (new) |

**Eight maps' props took no taps at all in ours until 2026-12-29:** Ascent, Blons, Carved, Hedge, Logs, Resort, Tree Stump, Underground. The export
wrote a map's logic only when it had events, obstacles or machines, and these maps have nothing but props.

Only on the home screen: the fireworks, pumpkins, crabs and lamps of the holiday looks take taps in the menu alone (InteractionChecker.Update
@0x180bb9c70 asks MenuManager.AreOnlyMainMenusOpen), so in a match they do nothing, in ours too.

## For the visuals session: compare these with the real game

Nothing of this has been compared with a picture or a sound of BTD6 yet; the rules come from its code and data.

1. Workshop: the machine's belts, lights and countdown, idle, running (10 s after it was bought, and when it ends) and ready again.
2. Tricky Tracks: the train's signs before, during and after a run.
3. Dark Dungeons: the statue waking once both fires have burnt at the same time, and that it stays awake after Continue.
4. Adora's Temple: light to dark (`secret_adoras_temple_dark_r60` takes 8 pictures over the 2 s).
5. Lotus Island: trees ready, waiting and dark; Ancient Portal: its five stages and the bomb.
6. Hedge's statue and High Finance's crane: which way they turn and how fast.
7. Every prop of the table above: one tap each, picture 0.2 s and 1 s after it. Another Brick, Mushroom Grotto, One Two Tree, Encrypted and The Cabin first
   (most props).
8. The Ice Paragon's Snowstorm shot has its sound again (AttackSnowStorm01-05).

What still doesn't move by script on maps (scrolling textures, swaying leaves, blinking eyes, clocks) is listed in `docs/dev/NOT_BUILT.md`.

## Proven by recordings of the real game (2026-12-29)

- Triggered and matching frame for frame: Sun God Adora (level 20), Lotus Island's trees with a True Sun God, Ancient Portal's bomb. Nothing happens, as meant, and matching: Adora at level 19, the bomb far off.
- Lotus Island's trees alone (`secret_lotus_trees_r55`): triggered and matching; Ceramics stand still for 180 frames (3 s), a MOAB for 60 (1 s).
- The Vengeful True Sun God came in `secret_vengeful_r90` and `secret_lotus_trees_vengeful_r55` (both legends gone at frame 1002, mutator TCBOO): on Impoppable the Dart Monkey is worth more
  than $50,000. It didn't in `secret_vengeful_r60`, `_cheap_r60`, `_no_legend_r60`, `secret_adora_vengeful_r60`, `secret_adora_out_of_range_r60`, `secret_adoras_temple_dark_r60` (Hard, under $50,000).
  Ours agrees on all eight; its first frames were wrong (P-GODHOLD). Not seen yet: dark Adora, the trees' 5 s stun with the god there.
- There Can Be Only One is in the Knowledge data (`game/mk/*.json`: `only_one`): files made before that field never let the god come.
