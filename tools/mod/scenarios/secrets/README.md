# Map secrets: recordings wanted from the real game 

14 scenarios, 135,500 frames in all (38 minutes at normal speed); each quits by itself. What each one proves:

- `secret_portal_bomb_r63`: Ancient Portal's bomb is armed by 15,000 pops beside it, a tap throws it (50 damage, 9 s stun), and it counts again.
- `secret_portal_bomb_far_r63`: pops elsewhere don't arm it; taps do nothing.
- `secret_lotus_trees_r55`: the five trees: 3 s stun (MOABs 1 s), ready again after 180 s.
- `secret_lotus_trees_sungod_r55`: a Sun Temple on the platform makes them ready 60 s sooner.
- `secret_lotus_trees_vengeful_r55`: with the Vengeful True Sun God there, 5 s stun (MOABs 2 s) and dark trees.
- `secret_vengeful_r60`: the Vengeful True Sun God's making and its shots; the two legends go.
- `secret_vengeful_r90`: the same against big MOABs.
- `secret_vengeful_cheap_r60`: sacrifices too cheap: a plain True Sun God, the legends stay.
- `secret_vengeful_no_legend_r60`: no Legend of the Night on the map: a plain one.
- `secret_adora_sungod_r60`: a level 20 Adora beside a new Sun God becomes the Sun God form.
- `secret_adora_level19_r60`: at level 19 she doesn't.
- `secret_adora_vengeful_r60`: she goes dark beside the Vengeful one: its bonus and lines.
- `secret_adora_out_of_range_r60`: too far away, nothing happens.
- `secret_adoras_temple_dark_r60`: Adora's Temple fades to dark (8 pictures).

## First recording, 2026-12-29: 9 of the 14 have to be made again

- Good as they are: `secret_adora_sungod_r60`, `secret_adora_level19_r60`, `secret_lotus_trees_sungod_r55`, `secret_portal_bomb_r63`, `secret_portal_bomb_far_r63`.
- No Vengeful True Sun God came in any of the others: the second sacrifice's only Primary tower, a Tack Shooter 5-0-0, is worth $43,900 and each kind has to be worth
  more than $50,000 (MonkeyTemple.StartSacrifice 58.2 @0x181073f00). Now a Bomb Shooter 5-0-0: $52,000 after the Sun Temple's own 20% discount. Again: `secret_vengeful_r60`, `_r90`, `_cheap_r60`,
  `_no_legend_r60`, `secret_adora_vengeful_r60`, `secret_adora_out_of_range_r60`, `secret_adoras_temple_dark_r60`, `secret_lotus_trees_vengeful_r55`.
- `secret_vengeful_r90` also stopped its clock at 757, the win after round 80; Impoppable now. `secret_lotus_trees_vengeful_r55` starts at round 88 (Impoppable), so
  big MOABs live long enough to be stunned.
- `secret_lotus_trees_r55`: every tap counted, but its towers had popped all bloons: nothing was stunned. Now one Dart Monkey. Again.
- Proof that it triggered: both legends' ids end 5 s after the 5-x-x (frame 1001), and in Lotus Island `M add .. LotusTreeStun`.

## Second recording, 2026-12-29 (with the Dart Monkey of dbd69b0eb)

- The god came in `secret_vengeful_r90` and `secret_lotus_trees_vengeful_r55` (Impoppable), not in the six on Hard: those prove the refusal under $50,000. `secret_lotus_trees_r55` is good (3 s and 1 s stuns).
- Still wanted, with the Bomb Shooter: the eight Vengeful ones. No bloon stood stunned for 5 s in `secret_lotus_trees_vengeful_r55` yet.
- `secret_adora_out_of_range_r60`: Adora stood 60 from the temple, whose own range (65, 75 with its sacrifices) counts too (CheckTransformation 58.2 @0x18100bb30): she transformed.
  Now at (-74, 40), 85 away. `secret_vengeful_cheap_r60` need not be made again: six recordings show the refusal.
