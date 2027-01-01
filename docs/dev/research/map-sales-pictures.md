# A map's sales and tapped props, beside BTD6's pictures (58.2)

Real pictures: recordings `popup_*` and `prop_*` (written by `tools/mod/gen_popup_scenarios.py`). Ours: the same recordings replayed with their own taps,
`tools/rec/popup_compare.py` (plan, run, table), on the Mac with the PC's map data, models, effects and shaders of 2026-12-29. Each map is looked at side by
side; the share of differing pixels alone says little, as water, leaves and mist run on clocks of their own.

## The panel (RemovablePanel): what was wrong, and is changed

| What | BTD6 | Ours before | Source |
|---|---|---|---|
| Place | at the obstacle's own position, 20 to 80 % across the map and 20 to 90 % up | at the tapped point, no limit | GetDisplayPosition @0x1807f96c0, GetUIFromWorld @0x180dd3540 (world 300 x 232); measured in 60 pictures |
| Text of a switch | "Realign Portal", "Activate Pressure Valve $n" | "Remove for $0" / "$n" | RegenRemovableToSimulation.GetButtonText @0x1807f8f40; no picture yet |
| Map machines | the same panel, over the middle of the machine's area; a RegenRemovable's over the middle of the map | a button of the tower menu | MapGizmo @0x181828370 (mean of the area's points), RegenRemovable.GetCenterPoint @0x18182ade0; same in batch 2's pictures |
| Train controller | no panel (IsDisabled) | a button | code only |
| Dark Dungeons' statue | no panel until both fires are lit, none once used | a panel | DarkDungeonsStatue.IsDisabled @0x1812a4630; same in batch 2's pictures |
| Rising price | Scrapyard Derby's guard rails: $500, $1,000 ... $3,000 | $500 each | Removeable.GetCost @0x1812b0750, OnSold @0x1812b0970; prices in recording popup_2_sale_scrapyardderby |
| A tower on the obstacle | no panel (#ouch, Ship Capture, Skull Tweak, Sunken Columns: denySellIfStackedTowers) | a panel | RemovableToSimulation.IsDisabled @0x1807f98b0, Map.CheckForStackedTowers @0x181292570 |

## Batch 1 (24 games, 21 maps): the panel's place, text and price are the same on all of them

At 19 frames after the tap the panel is still opening, so its size there says nothing. The machines, switches, refusals and too little cash are
in batch 2; the props aren't recorded yet.

| Map | The map itself, before and after the sale |
|---|---|
| Another Brick, #ouch, Cornfield | same |
| Dark Castle, Downstream, High Finance, Last Resort, Peninsula | same but for the clocks of leaves, water, snow and smoke |
| Mesa | fixed: the holiday decorations on the bought hills stayed in ours |
| all others | differed, see batch 3 |

Candy Falls' and Scrapyard's last step: not compared by picture (they write to the profile, see `map-secrets.md`).

## Batch 2 (49 games): machines, switches, refusals, too little cash

Panel, price, texts and what a sale takes away are the same wherever both have a picture. Found by these pictures and fixed:

| Map | What was wrong in ours |
|---|---|
| Scrapyard Derby | every guard rail cost $500 (above) |
| Ship Capture | the two pirate ships and their planks were never seen; they come, dock and leave with the rounds (ShipCaptureController.UpdateShips @0x1812ce700); the planks' and the leaving ship's sounds played at the first round's start |
| Three Mines Around | the largest vein's three miners stood there before it was bought |
| Polyphemus, Tinkerton, Hedge, Encrypted, Dark Dungeons | the Animators' second layer didn't play (P-MAPLAYERS): force field, three robots, butterflies, creature, slime; Polyphemus' eye began open |

## Batch 3 (30 Dec): all 36 games again (508 pictures), then 13 and 12 more for what differed

The same but for mist, water, swaying leaves and the moments of particles. Found by these pictures and fixed:

| Map | What was wrong in ours |
|---|---|
| Chutes, Encrypted, Quiet Street, Bloody Puddles, The Cabin, Spa Pits | what was bought vanished at once: an exporter's stand-in hid what the sale's own animation takes away (helicopters, bulldozer, tow truck, lids, lightning) |
| Mushroom Grotto | the unlit cave wasn't dark (its own NightModeSettings and light discs, queue Overlay); a bought corner lost its light instead of getting a larger one (the same stand-in) |
| Encrypted | rubble stayed: its wall is too big for one draw and is two meshes, which moved every later part's number by one (`Model::source`; Quarry's fossils too); the four rings weren't exported; the coffins stood 1.6 too low (below) |
| Encrypted, Midnight Mansion, Sanctuary, Tinkerton | an Animator above another one also moves what the inner one leaves alone (`"outer"` in motion.json): the coffins' height and fall, the knights' fire hair |
| Ancient Portal | the green glow took its parents' scale (Local scaling: its own only); shaders MoonDistort, DroneLight |
| The Cabin, Erosion, Sanctuary, Geared, Mesa, Flooded Valley | plain textures for WPOShadow, FakeLit, ColorSwap, FogOfWarInfluence, MoonDistort |
| Quarry, Sulfur Springs, every flag | waterfalls and flags moved in the world's axes, not their own |
| Skull Tweak | its skull could be tapped after its area was gone (round 1); BTD6 shows no pop-up then |
| Workshop, Four Circles, One Two Tree | text in the world is drawn |

Still different: Firing Range (no soft shadow round the tank traps), Midnight Mansion (a stray glow at the left, and no soft glow under the stairs' fires), Dark Path (a small piece by the pit, top right),
Bloody Puddles (the wrecks' smoke drifts right and is thicker, in BTD6 up and to the left; fewer water drops in the rain), Polyphemus (the top right palm is missing). Fixed since the first round (builds of 2026-12-30): Encrypted's rings and green coffin, Bloody Puddles' scorch marks, Midnight Mansion's fire hair,
falling books and the portraits' eyelids, the dark outline of the monkeys and vehicles on 30 maps. The tower panel is up a frame or
more earlier after a tap than in BTD6.

## Batch 4 (31 Dec): the five maps left, with a clean setup's models and maps exported again

- Same by picture: Polyphemus (all palms), Midnight Mansion, Firing Range (tank trap shadows), Dark Path (the pit). Their differences above
  came from old test data.
- Fixed: rain (Bloody Puddles) and the large falling snow (Dark Path) were invisible. Such particles are drawn with Unity's built-in Plane, ten units
  wide and flat on the ground; ours drew an upright sheet of one unit, seen edge-on (`plane_mesh`, particles.rs; RRBTD6_NO_PLANEMESH). 60
  effects use it: water splashes, the streams' glints, Cornfield's flowers too (those not compared by picture).
- Still different on Bloody Puddles: about 7 s after the second sale smoke of the wrecks still lies there, none in BTD6; the fireflies' tails are longer.
  The smoke's systems do follow the wrecks (`follow_rigs`), are in world space and live 5 to 8 s, so by the data it should linger. The real pictures
  were taken at speed 10, which may change particles: compare at speed 1 before changing anything.
- **The hosted data pack undoes the maps' part lists.** `data-5bf4a4204061` (0.876) holds 91 mechanics.json, 89 with an empty "parts" (from before
  P-MAPPARTS), and setup lays it over the good ones it has just written: a sold obstacle's model stays (Firing Range's tower). The exporter is
  right (250 of 250 parts there). A new pack (`tools/publish_data.sh`) from data made with the present code is needed with the next release.

No picture: Castle Revenge's sale and the pressure valve's panel (`popup_3_state_valve_cancel`, `_poor`: tapped while the Engine can't be used), so the
valve's text is unseen. Workshop's "Time remaining" and Tricky Tracks' later trains differ by how the recordings were made.
