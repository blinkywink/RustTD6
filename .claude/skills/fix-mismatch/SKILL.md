---
name: fix-mismatch
description: Find and fix why a RustTD6 recording doesn't match (DIFF in compare.sh / train.sh). Use before starting on any differing recording or group of them.
---

# From a differing recording to a landed rule

Building, test runs and machines: `docs/dev/WORKING_FAST.md`. This is the order that has worked.

1. **Pick a group, not a recording.** Use the failure board (`tools/rec/failure_board.py`, once it's there) or
   `python tools/rec/first_diffs.py --set <set>`. Take the group with the most recordings and the EARLIEST example in it.
   Skip what isn't a bug: names in `research/dumps/wip/rerecord_58_2.txt`, `*_old` sets, "DATA OLDER THAN THE BUILD".
2. **Has it been solved or tried?** `grep -n` the tower, behaviour and method in `docs/dev/history/sim-fixes-done.md`,
   `docs/dev/research/sim/open-issues.md` and other sessions' branches (`git log --all --oneline -S'<name>' -- renderer/src/game.rs`).
3. **Read the first difference only.** Everything after it is a consequence. `compare.sh --one <rec>` gives the report,
   `RRBTD6_REC_AT=a..b` the clone's bloons, shots and towers in that range. The kind tells where to look:
   - random draw: an extra, missing or reordered draw. Who drew? The recorder's caller lines (`rstack`), if there are any.
   - position: a frame early or late, list order, or wind / knockback / a zone.
   - health or pops: damage, immunity, which bloon was hit first.
   - tower / attack: target choice, cooldown, a buff that comes or goes a frame off.
   - cash only: pop cash, round end, sell value.
4. **Read the game's code before writing a rule.** `research/dumps/decomp/<Type>` first, then
   `python tools/il2cpp/decompile.py "Type::Method"`. Compare order of steps, `<` against `<=`, float against double,
   list against grid order, the value before or after the frame's move.
5. **Write it as one rule** with a name and a switch: `RRBTD6_NO_<NAME>`, comment with VERIFIED-DECOMP @address, or
   HYPOTHESIS when only the recordings say so. No special cases for a recording or a frame.
6. **Measure off / on in one build**: first the group, then every set with that behaviour. Newly match AND newly differ
   both count. A recording that newly differs is a second bug or a wrong rule: find out which before you go on.
7. **A new game value?** Reserve the step (`next_step.sh`), never patch the shared data.
8. **Write it down once** (sim-fixes-done.md, 3-6 lines: rule, address, sets, numbers) and hand over the hash.

Stop after about 45 minutes without a cause: write what you ruled out and the first differing frame in open-issues.md,
then take the next group. A dead end that is written down saves the next session the same 45 minutes.
