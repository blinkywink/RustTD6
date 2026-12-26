# Building and testing without waiting (since 2026-12-22)

Three machines are shared by all sessions. Measured on 2026-12-22: the Mac was full (load 50 on 14 cores, swapping),
the PC had 8 jobs in line, the mini PC was idle.

| You want | Command | Where |
|---|---|---|
| Does it compile? | `sh C:/Users/Admin/pc_check.sh` (in your worktree) | PC, own lane beside the builds |
| A test build | commit, then `sh tools/rec/train.sh build claude/<branch>` | Mac; one build serves everyone waiting |
| Off / on test | `TRAIN_EXE=<commit> sh tools/rec/train.sh ab RRBTD6_NO_X=1 -- <sets>` | Mac; results are kept per build, switches and data |
| The same, wide | `sh tools/rec/minipc_ab.sh <commit> ...`, or ask minipc-host | mini PC (the big sets are copied there) |
| A step number | `sh tools/rec/next_step.sh game_data "<who: what>"` | never pick one yourself. Another branch landed with a higher one before you? Take a fresh number when you merge pubsync: a step that goes backwards never exports. Same for co-op `VERSION` |
| Merge into pubsync | `sh tools/rec/land.sh <commit>` (manager) | moves pubsync only when the merge compiles |

Rules
1. Check with pc_check.sh before you ask for a test build. A build that fails costs everyone 3 minutes.
2. Don't build in a folder of your own on the Mac, and don't run your own compare scripts there: they skip the kept
   results, the numbered data and the shared builds.
3. While working, test the recordings your rule touches (some dozens, up to about 300). The wide off/on (all sets) runs
   once, for the hash you hand over.
4. Several rules in one build and one off/on run. Only when something is lost, split by switch.
5. Never wait for a run: start it in the background and write or research the next fix. Always have a second lead.
6. Game data: `~/rrbtd6-data/<step>` on the Mac, never changed once made; `current` is the newest. "DATA OLDER THAN THE
   BUILD" in the output means differences can be false: get the newer data first, don't look for causes.
7. No replays on the PC (blocked: they used up its memory). Recordings over 200 MB run one at a time (compare.sh does it).
8. Fixing a differing recording: the steps are in `.claude/skills/fix-mismatch/SKILL.md` (skill `fix-mismatch`).
9. The Mac must be FULLY awake: with its lid closed macOS runs half asleep (`pmset -g systemstate` says `CPU Network` without `Graphics`)
   and everything takes 3-4 times as long. `nohup sh ~/keep_awake.sh &` on the Mac fixes it (runs until 2026-12-25).
10. Every Mac build goes through `~/mac_build.sh` (one at a time; `~/mac_slot.sh` sends cargo commands there by itself). Co-op matches on
    the PC go through `sh C:/Users/Admin/pc_match.sh`, never pc_slot.sh: they hardly use the PC and held up its builds for 43 minutes.
11. Hand over small: every proven batch of about 10 recordings, or whatever is proven after 2 hours. A rule that isn't proven yet is
    switched off in the hash, it doesn't hold the others back. Merge pubsync every time you start a build.
12. `tools/rec/rule_sweep.sh` (Mac) replays differing recordings once per RRBTD6_NO_ switch and lists the switches that make one match:
    computer time instead of yours. Results in `~/sweep*`; ask the manager to add recordings.

13. On the Mac, runs of at most 650 recordings (no whole games, no more_combo7) go through a line of their own and start within
    minutes; wider ones wait for one of three slots. So test small while you work, wide once.
14. The real game on the PC (recordings, screenshots; owner, 2026-12-22) starts only through
    `sh C:/Users/Admin/pc_game.sh <command>`: it waits for the co-op match and build lines, holds both and needs 7 GB free.
    Never beside anything heavy; the command must not call pc_slot / pc_match / pc_check; at most about 25 recordings (20
    minutes) per call, RECORD_BATCH=1 RECORD_SPEED=10. The recorder session runs all recording: send it your requests.
15. **New types in the sim need `rrbtd6_snap::Snap` in their derive** (since 2026-12-22): every field of `Game` goes into a co-op match's
    saved state. Without it: "the trait bound `X: Snap` is not satisfied", pointing at the type that holds X; add the derive to X.
    A field may be left out only with `#[snap(skip = "why")]` (a cache that rebuilds the same, timings, drawn things a step never reads).

## Who owns what (2026-12-22, until the failure board says otherwise)

One bug shows up in many sets, so a cause belongs to the tower's owner, whichever set it was seen in. Found one in another's tower?
Send the owner the recording, the frame and what you know, and go on with yours.

| Session | Towers and areas |
|---|---|
| sim-knowledge | Druid, Skywarden, Ice, Mermonkey, Silas; Monkey Knowledge |
| sim-types | Ace, Heli, Engineer, Desperado, Sniper; bloon types |
| sim-modes | Bloonscrapper, Boomerang, Bomb, Mortar, Dartling, Ninja; modes, Overclock, abilities |
| sim-combo2 | Super, Wizard, Alchemist, Tack, Glue, Dart; the more_combo sets' leftovers |
| sim-heroes-maps | heroes, Beast Handler, Village, Sub, Buccaneer; maps |
| recorder | Etienne; detailed recordings |
| sim-bosses | bosses, Spike Factory, Farm; the bad set |
| agents | Paragons (sim-paragons); full games (sim-fullgame); reused targets (reaim-rule) |
