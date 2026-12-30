//! The whole state of a running match as bytes, and back: for a co-op player who comes back late or
//! went out of sync (docs/dev/COOP.md). Both sides run the same build on the same data, so the
//! format has no versions; it is exact, bit for bit.
//!
//! - `#[derive(Snap)]` (snap/derive) writes every field. A field that can't be saved doesn't compile.
//! - Model data behind an `Arc` that both sides already have (`Known`: found by walking the game as
//!   the match began) goes as a number; any other `Arc` goes once, then as a number.
//! - Maps and sets go sorted by their key's bytes, so equal states give equal bytes.
//! - A `Reader`'s bytes come over the network: every length and number is checked, the memory a load
//!   may take is limited, and a bad one is an `Error`, never a panic.
use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hash};
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(test)]
extern crate self as rrbtd6_snap;

pub use rrbtd6_snap_derive::Snap;

/// What a load may allocate, whatever its bytes claim.
pub const MAX_MEMORY: usize = 2 << 30;
/// How deep `Arc`s, `Box`es and JSON may nest.
pub const MAX_DEPTH: u32 = 96;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}

pub trait Snap: Sized {
    fn put(&self, w: &mut Writer);
    fn get(r: &mut Reader) -> Result<Self, Error>;
    /// Several at once: numbers go as one block.
    fn put_all(all: &[Self], w: &mut Writer) {
        for v in all {
            v.put(w);
        }
    }
}

type Shared = Box<dyn Any + Send + Sync>;

/// The `Arc`s both sides have before a snapshot, by number.
#[derive(Default)]
pub struct Known {
    index: HashMap<(TypeId, usize), u32>,
    arcs: Vec<Shared>,
    /// Each one's type and hash, for a test's "which part differs".
    pub parts: Vec<(&'static str, blake3::Hash)>,
    /// The hash of everything walked: two sides whose hashes differ don't number alike.
    pub hash: [u8; 32],
}
impl Known {
    /// Walks `base` (the game as the match began), numbering its `Arc`s. They are kept, so their
    /// addresses stay taken.
    pub fn of<T: Snap>(base: &T) -> Self {
        let mut w = Writer { keep: Some(Vec::new()), ..Writer::default() };
        base.put(&mut w);
        w.flush_hash();
        let hash = *w.hash.finalize().as_bytes();
        Self { index: w.new, arcs: w.keep.unwrap_or_default(), parts: w.parts, hash }
    }
    pub fn len(&self) -> usize {
        self.arcs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.arcs.is_empty()
    }
}

#[derive(Default)]
pub struct Writer<'a> {
    pub out: Vec<u8>,
    known: Option<&'a Known>,
    new: HashMap<(TypeId, usize), u32>,
    /// `Known::of`: the `Arc`s themselves; `out` is hashed and thrown away as it grows.
    keep: Option<Vec<Shared>>,
    parts: Vec<(&'static str, blake3::Hash)>,
    nested: u32,
    /// As `Reader::depth`: what is nested deeper than a load takes is refused here.
    depth: u32,
    hash: blake3::Hasher,
    /// Where each field of a `#[snap(marks)]` type began.
    pub marks: Option<Vec<(&'static str, usize)>>,
    refused: Option<&'static str>,
}
impl<'a> Writer<'a> {
    pub fn new(known: &'a Known) -> Self {
        Self { known: Some(known), ..Self::default() }
    }
    pub fn tag(&mut self, t: u8) {
        self.out.push(t);
    }
    /// This state holds something that can't be saved: `pack` says so.
    pub fn refuse(&mut self, why: &'static str) {
        self.refused.get_or_insert(why);
    }
    pub fn finish(self) -> Result<Vec<u8>, Error> {
        match self.refused {
            Some(why) => Err(Error(format!("this match can't be saved: {why}"))),
            None => Ok(self.out),
        }
    }
    /// `Reader::deeper`'s other side.
    fn deeper(&mut self, content: impl FnOnce(&mut Self)) {
        if self.depth >= MAX_DEPTH {
            return self.refuse("it is nested too deep");
        }
        self.depth += 1;
        content(self);
        self.depth -= 1;
    }
    pub fn mark(&mut self, name: &'static str) {
        if let Some(m) = &mut self.marks {
            m.push((name, self.out.len()));
        }
    }
    fn len(&mut self, n: usize) {
        (n as u32).put(self);
    }
    fn flush_hash(&mut self) {
        self.hash.update(&self.out);
        self.out.clear();
    }
    /// An `Arc`: its number, or (0 and) its content the first time.
    fn shared<T: ?Sized + 'static>(&mut self, a: &Arc<T>, content: impl FnOnce(&mut Self), keep: impl FnOnce() -> Shared) {
        let key = (TypeId::of::<T>(), Arc::as_ptr(a) as *const () as usize);
        let known = self.known.and_then(|k| k.index.get(&key));
        if let Some(n) = known.or_else(|| self.new.get(&key)) {
            (n + 1).put(self);
            return;
        }
        0u32.put(self);
        let from = self.out.len();
        self.nested += 1;
        self.deeper(content);
        self.nested -= 1;
        let n = self.known.map_or(0, |k| k.arcs.len()) + self.new.len();
        self.new.insert(key, n as u32);
        if let Some(k) = &mut self.keep {
            k.push(keep());
            self.parts.push((std::any::type_name::<T>(), blake3::hash(&self.out[from..])));
            if self.nested == 0 && self.out.len() > 1 << 20 {
                self.flush_hash();
            }
        }
    }
    /// Entries sorted by their first part's bytes.
    fn sorted<'t, K: Snap + 't, V: 't>(&mut self, n: usize, it: impl Iterator<Item = (&'t K, V)>, mut put: impl FnMut(&mut Self, V)) {
        let mut keys = Writer::default();
        let mut all: Vec<(std::ops::Range<usize>, &K, V)> = Vec::with_capacity(n);
        let mut shared = false;
        for (k, v) in it {
            let from = keys.out.len();
            k.put(&mut keys);
            // (Each key by itself: its bytes don't depend on the ones before it.)
            shared |= !keys.new.is_empty();
            keys.new.clear();
            all.push((from..keys.out.len(), k, v));
        }
        all.sort_by(|a, b| keys.out[a.0.clone()].cmp(&keys.out[b.0.clone()]));
        self.len(all.len());
        for (bytes, k, v) in all {
            // A key with an `Arc` is written again here, in the order it is read, so that both sides number alike.
            if shared { k.put(self) } else { self.out.extend_from_slice(&keys.out[bytes]) }
            put(self, v);
        }
        if let Some(why) = keys.refused {
            self.refuse(why);
        }
    }
}

pub struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    known: &'a Known,
    new: Vec<Shared>,
    memory: usize,
    depth: u32,
}
impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8], known: &'a Known) -> Self {
        Self { data, at: 0, known, new: Vec::new(), memory: MAX_MEMORY, depth: 0 }
    }
    fn err<T>(&self, what: &str) -> Result<T, Error> {
        Err(Error(format!("saved state: {what} at byte {}", self.at)))
    }
    pub fn bad_tag(&self, name: &str, tag: u8) -> Error {
        Error(format!("saved state: {name} has no variant {tag} (byte {})", self.at))
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let Some(b) = self.at.checked_add(n).and_then(|end| self.data.get(self.at..end)) else { return self.err("cut short") };
        self.at += n;
        Ok(b)
    }
    pub fn tag(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    /// A length of things that take at least a byte each and `size` bytes of memory.
    fn len(&mut self, size: usize) -> Result<usize, Error> {
        let n = u32::get(self)? as usize;
        if n > self.data.len() - self.at {
            return self.err("a length past its end");
        }
        self.charge(n.saturating_mul(size))?;
        Ok(n)
    }
    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        match self.memory.checked_sub(bytes) {
            Some(left) => self.memory = left,
            None => return self.err("too much memory"),
        }
        Ok(())
    }
    fn deeper<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        if self.depth >= MAX_DEPTH {
            return self.err("nested too deep");
        }
        self.depth += 1;
        let v = f(self);
        self.depth -= 1;
        v
    }
    fn shared<A: Any + Clone + Send + Sync>(&mut self, content: impl FnOnce(&mut Self) -> Result<A, Error>) -> Result<A, Error> {
        let n = u32::get(self)? as usize;
        if n == 0 {
            let a = self.deeper(content)?;
            self.new.push(Box::new(a.clone()));
            return Ok(a);
        }
        let n = n - 1;
        let found = match n.checked_sub(self.known.arcs.len()) {
            None => self.known.arcs.get(n),
            Some(i) => self.new.get(i),
        };
        match found.and_then(|a| a.downcast_ref::<A>()) {
            Some(a) => Ok(a.clone()),
            None => self.err("a shared part that isn't there"),
        }
    }
    /// Everything was read.
    pub fn end(&self) -> Result<(), Error> {
        if self.at == self.data.len() { Ok(()) } else { self.err("more than expected") }
    }
}

macro_rules! numbers {($($t:ty),*) => {$(impl Snap for $t {
    fn put(&self, w: &mut Writer) { w.out.extend_from_slice(&self.to_le_bytes()); }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let mut b = [0u8; size_of::<$t>()];
        b.copy_from_slice(r.take(size_of::<$t>())?);
        Ok(<$t>::from_le_bytes(b))
    }
    fn put_all(all: &[Self], w: &mut Writer) {
        w.out.reserve(size_of_val(all));
        for v in all { w.out.extend_from_slice(&v.to_le_bytes()); }
    }
})*};}
numbers!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);
// Bits, so a NaN's payload and -0 stay.
impl Snap for f32 {
    fn put(&self, w: &mut Writer) {
        self.to_bits().put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(f32::from_bits(u32::get(r)?))
    }
}
impl Snap for f64 {
    fn put(&self, w: &mut Writer) {
        self.to_bits().put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(f64::from_bits(u64::get(r)?))
    }
}
impl Snap for usize {
    fn put(&self, w: &mut Writer) {
        (*self as u64).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        usize::try_from(u64::get(r)?).or_else(|_| r.err("a number too big for this system"))
    }
}
impl Snap for isize {
    fn put(&self, w: &mut Writer) {
        (*self as i64).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        isize::try_from(i64::get(r)?).or_else(|_| r.err("a number too big for this system"))
    }
}
impl Snap for bool {
    fn put(&self, w: &mut Writer) {
        w.tag(*self as u8);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        match r.tag()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => r.err("not a yes or no"),
        }
    }
}
impl Snap for char {
    fn put(&self, w: &mut Writer) {
        (*self as u32).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let c = u32::get(r)?;
        char::from_u32(c).map_or_else(|| r.err("not a character"), Ok)
    }
}
impl Snap for () {
    // A byte, so that a length can be checked against what is left.
    fn put(&self, w: &mut Writer) {
        w.tag(0);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        r.tag().map(|_| ())
    }
}

fn put_str(s: &str, w: &mut Writer) {
    w.len(s.len());
    w.out.extend_from_slice(s.as_bytes());
}
fn get_str<'a>(r: &mut Reader<'a>) -> Result<&'a str, Error> {
    let n = r.len(1)?;
    let b = r.take(n)?;
    std::str::from_utf8(b).or_else(|_| r.err("not text"))
}
impl Snap for String {
    fn put(&self, w: &mut Writer) {
        put_str(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(get_str(r)?.to_owned())
    }
}
/// A name from the program's own text: kept for good once read, each once, and not many.
impl Snap for &'static str {
    fn put(&self, w: &mut Writer) {
        put_str(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
        let s = get_str(r)?;
        let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = names.get(s) {
            return Ok(n);
        }
        if s.len() > 256 || names.len() >= 4096 {
            return r.err("too many names");
        }
        let n: &'static str = Box::leak(s.to_owned().into_boxed_str());
        names.insert(n);
        Ok(n)
    }
}
impl Snap for std::path::PathBuf {
    fn put(&self, w: &mut Writer) {
        put_str(&self.to_string_lossy(), w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(get_str(r)?.into())
    }
}
// (Not as text: parsing a number's text may round it differently.)
impl Snap for serde_json::Value {
    fn put(&self, w: &mut Writer) {
        use serde_json::Value as V;
        w.deeper(|w| match self {
            V::Null => w.tag(0),
            V::Bool(b) => w.tag(1 + *b as u8),
            V::Number(n) => match (n.as_u64(), n.as_i64()) {
                (Some(v), _) => {
                    w.tag(3);
                    v.put(w);
                }
                (_, Some(v)) => {
                    w.tag(4);
                    v.put(w);
                }
                _ => {
                    w.tag(5);
                    n.as_f64().unwrap_or(0.0).put(w);
                }
            },
            V::String(s) => {
                w.tag(6);
                put_str(s, w);
            }
            V::Array(a) => {
                w.tag(7);
                a.put(w);
            }
            V::Object(o) => {
                w.tag(8);
                o.put(w);
            }
        })
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        use serde_json::Value as V;
        r.deeper(|r| {
            Ok(match r.tag()? {
                0 => V::Null,
                1 => V::Bool(false),
                2 => V::Bool(true),
                3 => u64::get(r)?.into(),
                4 => i64::get(r)?.into(),
                5 => f64::get(r)?.into(),
                6 => V::String(String::get(r)?),
                7 => V::Array(Snap::get(r)?),
                8 => V::Object(Snap::get(r)?),
                t => return Err(r.bad_tag("Value", t)),
            })
        })
    }
}
impl Snap for serde_json::Map<String, serde_json::Value> {
    fn put(&self, w: &mut Writer) {
        w.len(self.len());
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let n = r.len(size_of::<(String, serde_json::Value)>() * 2)?;
        let mut m = Self::new();
        for _ in 0..n {
            let k = String::get(r)?;
            if m.insert(k, Snap::get(r)?).is_some() {
                return r.err("a key twice");
            }
        }
        Ok(m)
    }
}

impl<T: Snap> Snap for Option<T> {
    fn put(&self, w: &mut Writer) {
        w.tag(self.is_some() as u8);
        if let Some(v) = self {
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(if bool::get(r)? { Some(T::get(r)?) } else { None })
    }
}
impl<T: Snap, E: Snap> Snap for Result<T, E> {
    fn put(&self, w: &mut Writer) {
        w.tag(self.is_ok() as u8);
        match self {
            Ok(v) => v.put(w),
            Err(e) => e.put(w),
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(if bool::get(r)? { Ok(T::get(r)?) } else { Err(E::get(r)?) })
    }
}
fn put_list<T: Snap>(all: &[T], w: &mut Writer) {
    w.len(all.len());
    T::put_all(all, w);
}
fn get_list<T: Snap>(r: &mut Reader) -> Result<Vec<T>, Error> {
    let n = r.len(size_of::<T>())?;
    // Grown as it is filled: a length alone doesn't take the memory.
    let mut all = Vec::with_capacity(n.min(1024));
    for _ in 0..n {
        all.push(T::get(r)?);
    }
    Ok(all)
}
impl<T: Snap> Snap for Vec<T> {
    fn put(&self, w: &mut Writer) {
        put_list(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        get_list(r)
    }
}
impl<T: Snap> Snap for VecDeque<T> {
    fn put(&self, w: &mut Writer) {
        w.len(self.len());
        for v in self {
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(get_list(r)?.into())
    }
}
impl<T: Snap> Snap for Box<T> {
    fn put(&self, w: &mut Writer) {
        w.deeper(|w| (**self).put(w));
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        r.charge(size_of::<T>())?;
        r.deeper(|r| Ok(Box::new(T::get(r)?)))
    }
}
impl Snap for Box<str> {
    fn put(&self, w: &mut Writer) {
        put_str(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(get_str(r)?.into())
    }
}
impl<T: Snap, const N: usize> Snap for [T; N] {
    fn put(&self, w: &mut Writer) {
        T::put_all(self, w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let mut bad = None;
        let all: [Option<T>; N] = std::array::from_fn(|_| if bad.is_some() { None } else { T::get(r).map_err(|e| bad = Some(e)).ok() });
        match bad {
            Some(e) => Err(e),
            None => Ok(all.map(|v| v.expect("read above"))),
        }
    }
}
macro_rules! tuples {($(($($t:ident $i:tt),+))*) => {$(impl<$($t: Snap),+> Snap for ($($t,)+) {
    fn put(&self, w: &mut Writer) { $(self.$i.put(w);)+ }
    fn get(r: &mut Reader) -> Result<Self, Error> { Ok(($($t::get(r)?,)+)) }
})*};}
tuples! {(A 0) (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) (A 0, B 1, C 2, D 3, E 4, F 5)
(A 0, B 1, C 2, D 3, E 4, F 5, G 6) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8)
(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10)
(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11)}

impl<K: Snap + Eq + Hash, V: Snap, S: BuildHasher + Default> Snap for HashMap<K, V, S> {
    fn put(&self, w: &mut Writer) {
        w.sorted(self.len(), self.iter(), |w, v| v.put(w));
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let n = r.len(size_of::<(K, V)>() * 2)?;
        let mut m = Self::default();
        for _ in 0..n {
            let k = K::get(r)?;
            if m.insert(k, V::get(r)?).is_some() {
                return r.err("a key twice");
            }
        }
        Ok(m)
    }
}
impl<K: Snap + Eq + Hash, S: BuildHasher + Default> Snap for HashSet<K, S> {
    fn put(&self, w: &mut Writer) {
        w.sorted(self.len(), self.iter().map(|k| (k, ())), |_, ()| {});
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let n = r.len(size_of::<K>() * 2)?;
        let mut m = Self::default();
        for _ in 0..n {
            if !m.insert(K::get(r)?) {
                return r.err("a key twice");
            }
        }
        Ok(m)
    }
}
impl<K: Snap + Ord, V: Snap> Snap for BTreeMap<K, V> {
    fn put(&self, w: &mut Writer) {
        w.len(self.len());
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let n = r.len(size_of::<(K, V)>() * 2)?;
        let mut m = Self::new();
        for _ in 0..n {
            let k = K::get(r)?;
            if m.insert(k, V::get(r)?).is_some() {
                return r.err("a key twice");
            }
        }
        Ok(m)
    }
}
impl<K: Snap + Ord> Snap for BTreeSet<K> {
    fn put(&self, w: &mut Writer) {
        w.len(self.len());
        for k in self {
            k.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        let n = r.len(size_of::<K>() * 2)?;
        let mut m = Self::new();
        for _ in 0..n {
            if !m.insert(K::get(r)?) {
                return r.err("a key twice");
            }
        }
        Ok(m)
    }
}

impl<T: Snap + Send + Sync + 'static> Snap for Arc<T> {
    fn put(&self, w: &mut Writer) {
        w.shared(self, |w| (**self).put(w), || Box::new(self.clone()));
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        r.shared(|r| {
            r.charge(size_of::<T>())?;
            Ok(Arc::new(T::get(r)?))
        })
    }
}
impl<T: Snap + Send + Sync + 'static> Snap for Arc<[T]> {
    fn put(&self, w: &mut Writer) {
        w.shared(self, |w| put_list(self, w), || Box::new(self.clone()));
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        r.shared(|r| Ok(get_list(r)?.into()))
    }
}
impl Snap for Arc<str> {
    fn put(&self, w: &mut Writer) {
        w.shared(self, |w| put_str(self, w), || Box::new(self.clone()));
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        r.shared(|r| Ok(get_str(r)?.into()))
    }
}
impl<T: Snap + Copy> Snap for std::cell::Cell<T> {
    fn put(&self, w: &mut Writer) {
        self.get().put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(Self::new(T::get(r)?))
    }
}
impl<T: Snap> Snap for std::cell::RefCell<T> {
    fn put(&self, w: &mut Writer) {
        self.borrow().put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(Self::new(T::get(r)?))
    }
}
impl<T: Snap> Snap for Mutex<T> {
    fn put(&self, w: &mut Writer) {
        self.lock().unwrap_or_else(|e| e.into_inner()).put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(Self::new(T::get(r)?))
    }
}
impl<T: Snap> Snap for OnceLock<T> {
    fn put(&self, w: &mut Writer) {
        w.tag(self.get().is_some() as u8);
        if let Some(v) = self.get() {
            v.put(w);
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(Option::<T>::get(r)?.map_or_else(Self::new, Self::from))
    }
}
impl<T: Snap> Snap for std::ops::Range<T> {
    fn put(&self, w: &mut Writer) {
        self.start.put(w);
        self.end.put(w);
    }
    fn get(r: &mut Reader) -> Result<Self, Error> {
        Ok(T::get(r)?..T::get(r)?)
    }
}

/// `v`'s bytes, given what the other side has.
pub fn pack<T: Snap>(v: &T, known: &Known) -> Result<Vec<u8>, Error> {
    let mut w = Writer::new(known);
    v.put(&mut w);
    w.finish()
}
pub fn unpack<T: Snap>(data: &[u8], known: &Known) -> Result<T, Error> {
    let mut r = Reader::new(data, known);
    let v = T::get(&mut r)?;
    r.end()?;
    Ok(v)
}
/// Tests: the fields of a `#[snap(marks)]` type whose bytes differ, with both sizes.
pub fn differences<T: Snap>(a: &T, b: &T, ka: &Known, kb: &Known) -> Vec<String> {
    let run = |v: &T, known| {
        let mut w = Writer::new(known);
        w.marks = Some(Vec::new());
        v.put(&mut w);
        (w.out, w.marks.unwrap_or_default())
    };
    let ((a, ma), (b, mb)) = (run(a, ka), run(b, kb));
    let part = |all: &[u8], m: &[(&str, usize)], i: usize| all[m[i].1..m.get(i + 1).map_or(all.len(), |n| n.1)].to_vec();
    (0..ma.len().min(mb.len())).map(|i| (ma[i].0, part(&a, &ma, i), part(&b, &mb, i))).filter(|(_, x, y)| x != y).map(|(n, x, y)| format!("{n} ({} / {} bytes)", x.len(), y.len())).collect()
}

#[cfg(test)]
mod tests;
