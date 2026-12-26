//! A running co-op match's whole state as bytes (rrbtd6-snap), for a player who comes back late or went
//! out of sync: they load it instead of replaying the match from its first frame. docs/dev/COOP.md.
//!
//! The bytes hold every field of `Game` and `Replica` but the ones marked `#[snap(skip)]` or
//! `#[snap(local)]`. What both sides already have from the match's start (models, maps) goes as numbers;
//! `Known` numbers it, and the hash of it must be the same on both sides.
use crate::{coop_game::Replica, game::Game};
use rrbtd6_snap::{Known, Reader, Snap, Writer};

const MAGIC: &[u8; 8] = b"RR6STATE";
const HEAD: usize = 8 + 32 + 32 + 8;
/// Every saved type's fields, as a hash (build.rs).
pub const LAYOUT: &str = env!("RRBTD6_STATE_LAYOUT");
/// The state's size before compression, at most.
const MAX_SIZE: usize = 256 << 20;

/// What both sides have since the match began.
pub fn known(replica: &Replica) -> Result<Known, String> {
    let mut known = Known::of(&**replica.start.as_ref().ok_or("no match start")?);
    // (With this build's field layout, build.rs: another build's state is refused, not misread.)
    known.hash = *blake3::hash(&[&known.hash[..], LAYOUT.as_bytes()].concat()).as_bytes();
    Ok(known)
}

/// Which part of two players' starts differs (RRBTD6_COOP_DEBUG, `States::ready`): a line per field of
/// the game, and per type of its shared data, each with a hash.
pub fn describe(replica: &Replica, known: &Known) -> String {
    let Some(start) = &replica.start else { return String::new() };
    let mut w = Writer::new(known);
    w.marks = Some(Vec::new());
    start.put(&mut w);
    let marks = w.marks.take().unwrap_or_default();
    let mut out = String::new();
    for (i, (name, from)) in marks.iter().enumerate() {
        let to = marks.get(i + 1).map_or(w.out.len(), |n| n.1);
        out += &format!("co-op start: {name} {}\n", &blake3::hash(&w.out[*from..to]).to_hex()[..12]);
    }
    let mut types: std::collections::BTreeMap<&str, (usize, blake3::Hasher)> = Default::default();
    for (name, hash) in &known.parts {
        let t = types.entry(name).or_default();
        t.0 += 1;
        t.1.update(hash.as_bytes());
    }
    for (name, (n, hash)) in types {
        out += &format!("co-op start: {n} x {name} {}\n", &hash.finalize().to_hex()[..12]);
    }
    out
}

/// Game and replica, between two frames, as plain bytes.
pub fn bytes(g: &Game, r: &Replica, known: &Known) -> Result<Vec<u8>, String> {
    if r.active() {
        return Err("a frame is still running".into());
    }
    let mut w = Writer::new(known);
    r.put(&mut w);
    g.put(&mut w);
    w.finish().map_err(|e| e.0)
}

/// `bytes`, with what a load checks first, compressed.
pub fn save(g: &Game, r: &Replica, known: &Known) -> Result<Vec<u8>, String> {
    pack(&bytes(g, r, known)?, &known.hash)
}

/// `save`'s second half, which needs no game (another thread's work).
pub fn pack(plain: &[u8], known: &[u8; 32]) -> Result<Vec<u8>, String> {
    if plain.len() > MAX_SIZE {
        return Err(format!("a state of {} MB", plain.len() >> 20));
    }
    let mut out = Vec::with_capacity(plain.len() / 4 + HEAD);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(known);
    out.extend_from_slice(blake3::hash(plain).as_bytes());
    out.extend_from_slice(&(plain.len() as u64).to_le_bytes());
    out.extend(zstd::bulk::compress(plain, 3).map_err(|e| e.to_string())?);
    Ok(out)
}

fn read(plain: &[u8], known: &Known) -> Result<(Box<Game>, Replica), String> {
    let mut from = Reader::new(plain, known);
    let replica = Replica::get(&mut from).map_err(|e| e.0)?;
    let game = Box::new(Game::get(&mut from).map_err(|e| e.0)?);
    from.end().map_err(|e| e.0)?;
    Ok((game, replica))
}

/// Loads a `save` over this player's game: all of it, or an error and the game as it was.
#[cfg(test)]
pub fn load(data: &[u8], known: &Known, g: &mut Game, r: &mut Replica) -> Result<(), String> {
    let (mut game, mut replica) = open(data, known)?;
    replica.keep_local(r);
    game.keep_local(g);
    *r = replica;
    *g = *game;
    Ok(())
}

/// Reads a `save`, checked. What is each player's own (`keep_local`) is still to be filled in.
pub fn open(data: &[u8], known: &Known) -> Result<(Box<Game>, Replica), String> {
    let (head, packed) = data.split_at_checked(HEAD).ok_or("saved state: cut short")?;
    if &head[..8] != MAGIC {
        return Err("saved state: not one".into());
    }
    if head[8..40] != known.hash {
        return Err("saved state: this game's data differs from the sender's".into());
    }
    let size = usize::try_from(u64::from_le_bytes(head[72..80].try_into().map_err(|_| "saved state: cut short")?)).unwrap_or(usize::MAX);
    if size > MAX_SIZE {
        return Err("saved state: too big".into());
    }
    let plain = zstd::bulk::decompress(packed, size).map_err(|e| format!("saved state: {e}"))?;
    if blake3::hash(&plain).as_bytes() != &head[40..72] {
        return Err("saved state: damaged".into());
    }
    let (game, replica) = read(&plain, known)?;
    // Written again it must give the same bytes: nothing was lost on the way.
    if bytes(&game, &replica, known)? != plain {
        return Err("saved state: it doesn't write back the same".into());
    }
    Ok((game, replica))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support;

    /// Places `defs` beside the track, each on the next spot that takes it.
    fn place_all(g: &mut Game, defs: impl Iterator<Item = usize>) {
        let spots: Vec<[f32; 2]> = (1..80)
            .map(|k| g.track.pos(k as f32 * 15.0))
            .flat_map(|c| [(30.0, 0.0), (-30.0, 0.0), (0.0, 30.0), (0.0, -30.0)].map(|(x, y)| [c[0] + x, c[1] + y]))
            .collect();
        let before = g.towers.len();
        for def in defs {
            spots.iter().any(|&at| g.place(def, at));
        }
        assert!(g.towers.len() > before + 1, "towers placed");
    }

    /// What a game has since the match began counts the same before and after it played: a host far into
    /// a match took everyone's request for another game's (soak 2026-12-23, `gcrash`).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn playing_leaves_the_start_the_same() {
        let mut g = tests_support::game();
        let mut r = Replica::new(vec![0, 1]).unwrap();
        r.prepare(&mut g).unwrap();
        r.start = Some(Box::new(g.clone()));
        let before = known(&r).unwrap().hash;
        let defs = 0..g.tower_defs.len().min(12);
        place_all(&mut g, defs);
        for t in 0..g.towers.len() {
            g.upgrade(t, 0);
        }
        g.start_round();
        for _ in 0..600 {
            g.step();
        }
        assert_eq!(known(&r).unwrap().hash, before);
    }

    /// A sender's bytes are not to be trusted: cut short, changed anywhere or made up, a load ends in an
    /// error or a state, never in a panic or in the memory a length claims.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_bad_state_is_refused() {
        let mut g = tests_support::game();
        let dart = g.tower_defs.iter().position(|(n, _)| n == "DartMonkey").unwrap();
        place_all(&mut g, [dart; 3].into_iter());
        let mut r = Replica::new(vec![0, 1]).unwrap();
        r.prepare(&mut g).unwrap();
        r.start = Some(Box::new(g.clone()));
        let known = known(&r).unwrap();
        g.start_round();
        for _ in 0..400 {
            g.step();
        }
        let saved = save(&g, &r, &known).unwrap();
        let plain = bytes(&g, &r, &known).unwrap();
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let before = r.digest(&g);
        for _ in 0..200 {
            let mut b = saved.clone();
            let at = next(b.len());
            b[at] ^= 1 << next(8);
            // (A bit of zstd's header that nothing reads leaves the content, and so its hash, as it was.)
            assert!(open(&b, &known).is_err() || zstd::bulk::decompress(&b[HEAD..], plain.len()).is_ok_and(|x| x == plain), "byte {at}");
            assert!(load(&saved[..next(saved.len())], &known, &mut g, &mut r).is_err());
        }
        assert_eq!(r.digest(&g), before, "a refused state changes nothing");
        // Bytes whose hashes are right, as a bad sender would make them.
        let mut read_well = 0;
        for _ in 0..1500 {
            let mut b = plain.clone();
            for _ in 0..1 + next(3) {
                let at = next(b.len());
                b[at] = [0, 1, 0x7f, 0xff, next(256) as u8][next(5)];
            }
            if next(4) == 0 {
                b.truncate(next(plain.len()));
            }
            read_well += read(&b, &known).is_ok() as u32;
        }
        assert!(read_well > 0);
        assert!(load(&saved, &known, &mut g, &mut r).is_ok());
    }
}
