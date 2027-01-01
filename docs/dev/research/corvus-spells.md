# Corvus's spells (P-CORVUSSPELLS, BTD6 58.2)

Code: `renderer/src/game/corvus.rs` (the manager, the calls, the spells), data: each Corvus tier's
`spells` (`data::CorvusSpell`, game_data 79). Recordings that cast them: `ctl_corvus_*` (2026-12-29). The rules come from the
58.2 decompile (`CorvusManager`, `CorvusSpell` and one class per spell).

## Interface for the UI

```rust
use crate::game::corvus::{SpellState, SpellView};
game.is_corvus(t) -> bool                    // tower index t is a Corvus with spells
game.corvus_spells(t) -> Vec<SpellView>      // all 16, in the game's order, locked ones too
game.corvus_mana(tower_id) -> i32            // of 800 (CORVUS_MANA_MAX)
game.corvus_cast(t, spell_id) -> bool        // cast, or end an active continuous spell
```

- One call for both kinds, as the game's `CorvusManager.CastSpell`: an instant spell is cast; a
  continuous one is switched on, and off when it is on. `false`: nothing happened. Call it between
  steps, like an ability.
- Co-op: send `rrbtd6_coop::Action::Spell { tower: <tower id>, spell: <spell id> }` instead of calling
  it (protocol 35).
- `SpellView`: `id`, `name` (text key: `"Spear"`), `icon` (sprite name), `level` (unlocks at),
  `cost`, `upkeep` (mana a second while on), `continuous`, `state`, `castable` (the call acts now),
  `left` / `total` in seconds.

| state | shown when | left / total |
|---|---|---|
| `Locked` | Corvus's level is below `level` | 0 |
| `Ready` | can be cast | 0 |
| `Active` | running; `castable` stays true for a continuous one (casting it again ends it) | the spell's time; a continuous one: until its next drain; Trample: 0 (ends when its spirits reach the entrance) |
| `Cooldown` | instant spell on cooldown | the cooldown |
| `Recovery` | Corvus is recovering: nothing but Recovery can be cast | 0 |
| `NoMana` | less mana than `cost` | 0 |
| `Unavailable` | blocked by another active spell (below), no round running, Corvus or the Spirit stunned, Echo while the Spirit is absorbed, Nourishment in Deflation / Clicks | 0 |

The tier's `spells[i]` also carries what is shown and heard on a cast: `corvus_fx`, `spirit_fx`
(prefab, seconds), `corvus_during_fx`, `spirit_during_fx` while it runs, `corvus_anim`, `spirit_anim`,
`sound`, `swap` (Aggression's Spirit; Ancestral Might's display with Echo).

## The spells

Costs, times and levels are data (`spells`), read at Corvus's current level.

| id | spell | kind | level | mana | time / cooldown |
|---|---|---|---|---|---|
| 0 | Aggression | continuous | 5 | 50, 5/s | |
| 1 | Malevolence | continuous | 7 | 60, 6/s | |
| 2 | Spear | continuous | 1 | 100, 10/s | |
| 3 | Storm | continuous | 8 | 120, 12/s | |
| 4 | Ancestral Might | instant | 7 | 550 | 15 / 90 |
| 5 | Recovery | instant | 10 | 140 | at most 90 / 30 |
| 6 | Soul Barrier | instant | 4 | 40, 1 a life | 10 / 60 |
| 7 | Frostbound | instant | 5 | 220 | 10 / 60 |
| 8 | Ember | instant | 6 | 150 | 15 / 45 |
| 9 | Overload | instant | 13 | 620 | 10 / 90 |
| 10 | Repel | instant | 1 | 150 | 15 / 45 |
| 11 | Haste | instant | 3 | 50 | 20 / 5 |
| 12 | Echo | instant | 3 | 300 | 25 / 55 |
| 13 | Trample | instant | 4 | 180 | until done / 45 |
| 14 | Nourishment | instant | 1 | all of it | - / 60 |
| 15 | Vision | instant | 5 | 170 | 15 / 30 |

## The manager

- Process runs before the bloons and towers, only while a round runs; between rounds nothing drains,
  ends or cools down.
- Mana for a cast: every spell but Nourishment needs its full cost, tested before anything else happens
  (CanSpellBeCast @0x1812d3290, again in CastInstantSpell @0x1812d3c90 and ToggleContinuousSpell
  @0x1812dd3b0), then loses it before its effect. Recovery has no rule of its own there: only the
  "nothing else while recovering" test names it (CastSpell @0x1812d4050). So 22 mana after a Recovery is
  162 - 140, not the mana it was cast with. Nourishment needs any mana above 0 and takes it all. Ending an
  active continuous spell costs nothing. Unit test `costs`.
- Several continuous spells may be on together. A drain the mana doesn't cover ends the active
  continuous spell with the smallest upkeep until it does (ConsumeContinuousSpellMana).
- An instant spell's cooldown starts when it ends, and counts from that same frame.
- Recovery ends every other spell but Overload, runs the cooldowns (not Nourishment's) at twice the
  speed, and ends after at least a second, once no cooldown is left.
- One manager per Corvus tower here; the game has one per player and resets it when its Corvus is gone.
- Blocked while a spell runs (spellRestrictions): Trample blocks Malevolence, Ancestral Might, Recovery,
  Echo; Malevolence blocks Aggression, Frostbound, Ember, Repel, Haste, Echo, Trample; Ancestral Might
  blocks the same and Malevolence; Overload blocks all but Recovery, Soul Barrier and Nourishment.
- A Corvus sold: the game's manager keeps its last mana until the next GetCorvus call resets it to 0
  (@0x1812d6ea0), so gaps_abil/corvus_l20_a0_sold still lists 432 after the sale where we have 0. Nothing
  uses it in between.

## What was checked

- Unit tests `game::corvus::tests` (one per spell, two games in step with every digest value equal, a save
  there and back). They need game_data 79 and return early without it.
- No recording casts a spell. The 879 recordings of the Corvus and hero sets (307 with a Corvus; 2026-12-22,
  Mac set pending/_corvus_hero): nothing newly differs between pubsync 46b6f3d5a with data 75b (690 match)
  and this branch with data 79, so his attacks, Spirit and mana are unchanged.
- Monkey Knowledge changes some spells (tag bonuses on Frostbound, Overload, Repel, Trample; Overload's
  pierce 500 -> 502), so game_mk.json needs its own export, not the normal one's spells.
- Read from the code but not seen in a recording: the order of a frame's effects, which path a trampling
  Spirit takes on maps with several (GetExit/EntryPathWithBloonsFurtherestAlong), the duplicate's body
  timing. The cases to record are in research/dumps/wip/rerecord_58_2.txt.
