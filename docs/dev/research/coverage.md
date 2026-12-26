# What the recordings cover, and the plan to close the gaps

Counted 2026-12-23 from the headers of the 19,899 recordings with a newest result on the Mac, joined with
their scenario files. Towers the game refused and knowledge that was never switched on are not counted.
Limits: refusals written after the first frame (late placements) are not in the header; bloon types were not
counted (they follow from the rounds played); the scenario join needs the same name, map, round and mode.

## Matrix

| What | Recorded | Missing or thin |
|---|---|---|
| Version | 19,044 of 58.x: 18,020 match (94.6 %) | 855 are of 57.x (554 match): should not count |
| Towers in the game (match / recordings) | 1: 12,276/12,602 (97 %); 2: 3,839/4,018; 3-4: 1,657/1,978; 5-7: 163/258 (63 %); 8+: 85/188 (45 %) | two thirds have one tower |
| Upgrade states (27 towers x 64) | all but 30 | Sub 14, Buccaneer 11, Ace 4, Super 1 |
| Tower-tower pairs (351) | all, 3 or more times | by path not balanced |
| Hero-tower pairs (486) | 316 | 170 never, 327 under 3 times; 366 recordings in all (299 match) |
| Hero levels | nearly every level, mostly once; 10 and 20 about 30 times | mostly without other towers |
| Paragons | all 14 | investment series for 8 only (not Ace, Sniper, Sub, Spike Factory, Tack, Wizard) |
| Bosses | normal tier 1 (round 40), ~100 each | tier 2: 1; tiers 3-5: 0; elite: 6, all started at round 20-39 |
| Modes | CHIMPS 14,347, Standard 2,985, Reverse / Impoppable / Double HP / ABR ~400 each, Half Cash 86 | Apopalypse 11, Easy 6, Deflation 5, Primary / Military / Magic only 1 each |
| Knowledge | 917 with a mask, most with everything on | 1,425 meant to have it ran with none (CHIMPS ignores it); few single items |
| Freeplay | 78 (1 match), 68 started past round 100 | nothing started at 140 or later |
| Real cash | in effect none: `gaps_play`'s 15 put every tower on one spot, all but the first refused | whole economy |
| Sales 538, upgrades in play 958, timed abilities 986, map actions 70 | fine alone | hardly in full games |
| Powers 14, Geraldo items 31 | 1 each | with other towers |
| Save and load | 23 (1 match) | known open |
| Maps | 85 of 86 dumped maps | Tricky Tracks 0; Peninsula, High Finance, Cornfield, Glacial Trail, Flooded Valley 2-3 with 2+ towers; no dump of Scrapyard Derby and X Factor |
| Never recorded | camo priority, Corvus spells, targeting changed in play, a scripted pointer, co-op | recorder features below |

Placements in "checked" recordings: 3,895 of 13,053 towers and 1,689 of 1,776 heroes were refused (no `hero`
field), so `more_combo` holds far less than its scenarios say.

**The `*_old` sets.** 207 of the 855 recordings of 57.x are in `*_old` sets, others in `_complex` and `_place`.
They are earlier recordings of sets recorded again since. Those of 57.x test a game that no longer exists and
should leave the count. `super_old`, `bucc_old`, `village_old` and `mermonkey_old` also hold 58.x recordings:
drop by date (the gzip header's time), not by set name.

## Gaps by risk (how often players meet it x how often it was wrong)

1. Full games with many towers (match rate falls from 97 % with one to 45 % with eight).
2. Real economy: cash decides when things are bought; no evidence at all.
3. Heroes beside towers.
4. Boss tiers 2-5 and elites.
5. Knowledge items one by one.
6. Freeplay past round 100 (1 of 78).
7. The pointer: Dartling Gunner, Heli Pilot, bananas.
8. Paragons beside other towers, and six without a degree series.
9. Thin modes; thin maps; powers and Geraldo items among towers; camo priority.

Save / load is known to fail and is worked on in its own set. Cosmetics, Golden Bloons and teams are left out.

## A: targeted recordings (454, `tools/mod/scenarios/coverage/`)

| Folder | Count | Why this many |
|---|---|---|
| pairs | 219 | a hero and 7 towers each, until 98 % of the 4,617 pairs of (tower, path) and (hero) met at tier 3+; least recorded states first |
| bosses | 54 | 6 bosses x tiers 1-5 x normal / elite, less the 6 done |
| paragons | 42 | 14 x three investments, with Village, Alchemist and three towers |
| knowledge | 41 | all 145 items; items grouped only if they touch different towers |
| maps | 24 | 8 thin maps x rounds 12, 40, 78 |
| pointer | 16 | Dartling 6, Heli 6, Ace 2, farms 2 (no sign in our data that an Ace follows the pointer: a control) |
| modes, shop | 14 + 14 | 7 thin modes x 2; 8 Geraldo games (all 16 items) and 6 with powers |
| late, economy | 12 + 12 | starts from round 101 to 200; real cash with farms, merchants, Villages, sales |
| targeting | 6 | camo priority with every target choice |

They close 25 of the 30 states never recorded.

## B: the blind exam (`tools/mod/scenarios/exam/`, DO NOT OPEN)

Whole games as played: random map, mode, difficulty, hero, a first tower bought from the starting cash, towers and
upgrades bought as the cash comes in, abilities, sales, some knowledge, powers, bosses and freeplay to round 105-130.
A scripted pointer moves in about 60 %.

- `exam_a`: 60 games. Taken first; may be opened and tuned on after grading.
- `exam_b`: 300 games. The final. `exam_spare`: 30, only for replacements.

Strata of 300: CHIMPS 60, Hard 43, Medium 35, Easy 20, Impoppable 20, freeplay 20, ABR 15, normal boss 12,
elite boss 5, Reverse / Double HP / Half Cash 10 each, Apopalypse / Deflation / Primary / Military / Magic 8 each.
Every map 3-4 times, every hero 13-16, every tower 76 or more.

### What a result says

Upper limit (95 %, one-sided, Clopper-Pearson) of the share of such games that would differ:

| Games | 0 differ | 1 | 2 | 3 | 5 | 10 |
|---|---|---|---|---|---|---|
| 60 | 4.9 % | 7.7 | 10.1 | 12.4 | 16.7 | 26.6 |
| 100 | 3.0 % | 4.7 | 6.2 | 7.6 | 10.2 | 16.4 |
| 150 | 2.0 % | 3.1 | 4.1 | 5.1 | 6.9 | 11.1 |
| 300 | 1.0 % | 1.6 | 2.1 | 2.6 | 3.5 | 5.6 |

Recommended: 300. With none differing: "95 % sure that at least 99 of 100 games like these match exactly". No number
of games proves 100 %, and the statement covers only what the generator makes: not co-op, save / load, Corvus
spells, targeting changed in play, custom maps, or the two maps without a dump. If time is short, choose 100 or 150
before starting and take the lowest numbers: the order is random.

### Rules

1. No session that works on matching opens these files, their recordings or single results before grading. Only
   totals are published.
2. Take `exam_b` when A and `exam_a` match, on one fixed build and one BTD6 version, both written down first.
3. Every game counts, whatever the clone does. A game is replaced (next spare number) only for something seen in
   the real game or recorder alone: a broken recording, or defeat before half its rounds.
4. Grade once: exact match of the whole recording or not. After any fix made from its results the paper is used:
   generate a new one with a new seed.

Assumed, not checked: that most of these games survive in the real game (budgets use the cash measured in
`full140` with 15 % off). Seeds and code are in the repository, so blindness rests on rule 1.

## Before recording

- **Recorder: refused purchases (needed for real cash).** SimRecorder writes `# upgrade k path frame` even if the game
  refused it for lack of cash, and `rec_replay.rs` then forces the upgrade: a false difference. Write the line only
  if the tower's model changed, otherwise `# upgrade_refused`. Needed for `exam` and `coverage/economy`.
- **Recorder: `pointer`,** a list of [frame, x, y, active], last entry holding, in map coordinates (those of `TowerSpec.x/y`).
  Being added; the name is `POINTER` in `gen_coverage.py`. Until it lands do not record `coverage/pointer` or `exam`:
  the game would run without a pointer. The replay already reads the `IN` lines.
- Each knowledge mask needs its own data build for the replay (`mk_subset.py`, ~75 s): A has 41, the exam papers 4 each.

Other recorder features wanted, by value: (1) targeting, camo priority, `point` and `flip` changed at a frame or
round, and on late-placed towers; (2) `pay` on a tower (placements are free today, so real-cash games are a little richer);
(3) Corvus spells (`CorvusManager.CastSpell`); (4) powers and Geraldo items at a round, and a delay after a round's
start; (5) bank withdrawals; (6) a second player.

## Time

The recorder at speed 10 was measured at about 5 + frames / 170 seconds. Older full games ran faster by their
timestamps (`fullgame_chimps`: median 452 s for ~152,000 frames), so both are given. Exam lengths are estimated
from the rounds; a lost piece now and then comes on top.

| Set | Recordings | At 5 + N/170 | At the older pace |
|---|---|---|---|
| A | 454 | 5.6 h | 3.1 h |
| exam_a | 60 | 11.5 h | 6 h |
| exam_b | 300 | 57 h | 29 h |
| first 100 of exam_b | 100 | 19 h | 10 h |

Full-length recordings were 50-150 MB each: 300 do not fit in the Mac's 16 GB free. Keep them on the PC.

## Again

    python3 coverage_scan.py                                    # on the Mac, headers only
    python tools/rec/coverage_matrix.py coverage_hdr.jsonl.gz   # the matrix, coverage_seen.json
    python tools/rec/gen_coverage.py targeted                   # A
    python tools/rec/gen_coverage.py exam exam/exam_a 1223-a 60 # also exam_b 1223-b 300, exam_spare 1223-s 30
    python tools/rec/gen_coverage.py check coverage exam        # validates; prints problems by file

Every file was validated offline: recorder fields (from SimRecorder.cs), towers, tiers, knowledge, items, mode rules,
upgrade order, running budget, placement. `placer.py` agreed with about 98 % of recorded placements (most of the
rest are farms in CHIMPS); moving platforms and Erosion's water are its weak spots.

Erosion round jump (2026-12-23): towers placed before the start round is set past 18 are all gone at the first
recorded frame except water towers (cov_pair_046/102/190; the generator's AfterRound land data said the spots
stayed). A normal game never jumps rounds with towers down, so Erosion scenarios starting past round 18 place
every tower after the round start (place_frame), as a player at that round would. The other maps with
round-dependent areas (BloonariusPrime, Cargo, Quarry, Workshop, OneTwoTree) kept every tower in the pairs run.
