# Overall Stats: what each row counts, and when (58.2)

Code: `renderer/src/lifetime.rs` (counts, what is new, the profile's part), tests
`renderer/src/game/lifetime_tests.rs`. Rows: `account_preview.rs` `OVERALL_STATS`.

## When

Each player has an AnalyticsGameSessionInfo (AnalyticsTrackerSim +0x60) and a copy of what the
profile already has (+0x68). `GetProfileInfoChange` @0x180cfdd40 gives the difference and copies the
session over, so nothing is added twice after a Continue or in Freeplay.

- Added by `InGame.UpdateProfileAnalytics` @0x180de4ae0 (`AnalyticsKonFuze.Combine` @0x18140b980): at a loss
  (`Lose` @0x180dd6d50), a win (`OnVictory` @0x180dd83d0), on leaving (`Quit` @0x180dda230) and as a boss tier
  falls (`BossDefeated` @0x180dc4d50). Not each round.
- `Restart` @0x180ddbd30 adds nothing: what wasn't added yet is lost.
- A saved game: `AnalyticsTrackerSim.Load` @0x180d005c0 sets the copy to what it loaded, so it counts from there.
  Rounds played again after leaving mid-round count again, as in the game.
- Games played: `IncrementGamesPlayed` @0x180dd5780, as a match starts and at each Restart; not for a loaded save.
- Highest round: `RoundStart` @0x180dde4a0 -> `SeenRound` @0x1817af0b0, the round that starts.
- Best round in CHIMPS / Deflation: `RoundEnd` @0x180dddb60 -> `MapInfoManager.CompletedRound` @0x1814182b0, rounds
  completed, alone; the page takes the best of all maps (`GetBestRoundForMode` @0x181418440).

## Which matches

`InGame.AreStatsRecorded` @0x180dc4930: not with mods, not Sandbox, not a challenge or map a player made
(test plays too). Standard, bosses and co-op count. Ours: also no co-op room with custom rules.
Tests: `sandbox_adds_nothing` (alone and co-op, left or won), `leaving_a_match_adds_its_counts` (added once, neither won nor lost; a Restart loses the rest).

## Rows

| Row | Counts |
|---|---|
| Monkeys Placed | OnTowerPlaced @0x180d040c0: towers, heroes, Insta Monkeys; not Power towers, not a loaded save's |
| Bloons Popped | layers (Bloon.UpdateTracking @0x1812f5e30); one without a tower counts for the first player |
| Co-op pops | the same, of co-op matches (in both rows) |
| Camo, Regrow | layers popped off such a bloon |
| Lead, Purple, Ceramic, MOAB to BAD, bosses | one per hit that pops it; a boss isn't a BAD |
| Bloons Leaked | the bloon's whole leak damage (OnBloonLeaked @0x180d00fb0), for every co-op player |
| Cash Generated | OnCashEarned @0x180d01b80: every AddCash after a loan's share, sales too; not the round's bonus (type 3), not a partner's gift (type 5) |
| Cash given | UnityToSimulation.SendCash @0x1807f4310, in any match without mods |
| Abilities Used | the player's own presses (OnAbilityActivated @0x180d00720) |
| Powers, Insta Monkeys | own uses |
| Necro bloons | the undead of each wave (NecromancerEmission.Emit @0x180f38ba0); not the Prince's |
| Transforming Tonics | "Transforming Tonic" and "Total Transforming Tonic" presses |
| Lifetime trophies | ours: Monkey Money ever won (DEVIATIONS.md) |
| Daily rewards, daily challenges, Odysseys | 0: this game has none |

PlayerStatsMonkeysUpgraded is only in the text file: neither Btd6PlayerStats' constructor (@0x1817bf8b0) nor
GetPlayerStatValue (@0x180f60bf0) has it, so the row is gone. The constructor's order is the page's.

Top towers and heroes: `PopulateTowers` @0x180f6a9d0, the three placed most.

## Old profiles

Once (`overall_migrated`): games played = wins + losses; the rows start from the sums of the named monkeys' stats
(each base tower's first and the heroes, so less than the truth); 100 / 60 for CHIMPS / Deflation when won.

Named monkeys go through the same difference: before, a Continue or Freeplay added the whole match again.
