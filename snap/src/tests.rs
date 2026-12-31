use super::*;

#[derive(Snap, Clone, Debug, PartialEq)]
enum Kind {
    Plain,
    Named { at: [f32; 2], name: String },
    Pair(u8, Option<Box<Kind>>),
}
#[derive(Snap, Clone, Debug, PartialEq)]
struct Model {
    name: String,
    child: Option<Arc<Model>>,
}
#[derive(Snap, Clone, Debug, PartialEq)]
#[snap(marks)]
struct State {
    id: u64,
    kinds: Vec<Kind>,
    models: Vec<Arc<Model>>,
    names: Arc<[String]>,
    map: HashMap<u64, Vec<f64>>,
    label: &'static str,
    #[snap(skip = "drawn only")]
    drawn: Vec<u8>,
    #[snap(local = "each player's own")]
    mine: u8,
}
fn model(name: &str, child: Option<Arc<Model>>) -> Arc<Model> {
    Arc::new(Model { name: name.into(), child })
}
fn state() -> State {
    let leaf = model("leaf", None);
    State {
        id: 7,
        kinds: vec![Kind::Plain, Kind::Named { at: [1.5, -0.0], name: "é".into() }, Kind::Pair(3, Some(Box::new(Kind::Plain)))],
        models: vec![model("dart", Some(leaf.clone())), leaf],
        names: vec!["a".to_owned()].into(),
        map: (0..40).map(|i| (i * 7919 % 97, vec![i as f64])).collect(),
        label: "Place",
        drawn: vec![1, 2, 3],
        mine: 9,
    }
}

/// Two sides that each built the same game: unchanged models go as numbers and come back as the
/// other side's own, changed ones by content, and sharing stays sharing.
#[test]
fn state_goes_over_and_back_exactly() {
    let (host, guest) = (state(), state());
    let (hk, gk) = (Known::of(&host), Known::of(&guest));
    assert_eq!(hk.hash, gk.hash);
    assert_eq!(hk.len(), 3);
    let mut now = host.clone();
    let made = model("upgraded", Some(now.models[1].clone()));
    now.models.extend([made.clone(), made]);
    now.map.insert(1000, vec![f64::NAN]);
    let bytes = pack(&now, &hk).unwrap();
    let got: State = unpack(&bytes, &gk).unwrap();
    assert!(Arc::ptr_eq(&got.models[0], &guest.models[0]));
    assert!(Arc::ptr_eq(&got.models[2], &got.models[3]));
    assert!(Arc::ptr_eq(got.models[2].child.as_ref().unwrap(), &guest.models[1]));
    assert_eq!(pack(&got, &gk).unwrap(), bytes);
    assert!(got.drawn.is_empty());
    assert!(differences(&now, &got, &hk, &gk).is_empty());
    let mut other = now.clone();
    other.map.insert(3, vec![0.0]);
    assert_eq!(differences(&now, &other, &hk, &hk).len(), 1);
    let mut own = guest.clone();
    let mut got = got;
    own.mine = 5;
    assert_eq!(got.mine, 0);
    got.keep_local(&mut own);
    assert_eq!(got.mine, 5);
}

/// Cut short, with any byte changed, or claiming huge lengths: an error or some state, never a
/// panic or the memory it claims.
#[test]
fn bad_bytes_are_an_error() {
    let s = state();
    let known = Known::of(&s);
    let mut other = s.clone();
    other.models.push(model("new", None));
    let bytes = pack(&other, &known).unwrap();
    for n in 0..bytes.len() {
        assert!(unpack::<State>(&bytes[..n], &known).is_err());
        for x in [1u8, 0x80, 0xff] {
            let mut b = bytes.clone();
            b[n] ^= x;
            let _ = unpack::<State>(&b, &known);
        }
    }
    let mut huge = u32::MAX.to_le_bytes().to_vec();
    huge.extend([0; 64]);
    assert!(unpack::<Vec<[u64; 512]>>(&huge, &known).is_err());
    let mut wide = (1u32 << 20).to_le_bytes().to_vec();
    wide.resize((1 << 20) + 4, 0);
    assert_eq!(unpack::<Vec<Option<[u64; 1024]>>>(&wide, &known).unwrap_err().0, "saved state: too much memory at byte 4");
    let deep = vec![1u8; 100_000];
    #[derive(Snap)]
    struct Deep(#[allow(dead_code)] Option<Box<Deep>>);
    assert!(unpack::<Deep>(&deep, &known).is_err());
}

/// Over and back: the same value, and the same bytes again.
fn back<T: Snap + PartialEq + std::fmt::Debug>(v: T) {
    let known = Known::default();
    let bytes = pack(&v, &known).unwrap();
    let got: T = unpack(&bytes, &known).unwrap_or_else(|e| panic!("{v:?}: {e}"));
    assert_eq!(got, v);
    assert_eq!(pack(&got, &known).unwrap(), bytes, "{v:?}");
    for n in 0..bytes.len() {
        assert!(unpack::<T>(&bytes[..n], &known).is_err(), "{v:?} cut to {n} bytes");
    }
    let more = [&bytes[..], &[0]].concat();
    assert!(unpack::<T>(&more, &known).is_err(), "{v:?} and a byte more");
}

#[test]
fn every_kind_of_value_goes_over_and_back() {
    back((u8::MAX, u16::MAX, u32::MAX, u64::MAX, u128::MAX));
    back((i8::MIN, i16::MIN, i32::MIN, i64::MIN, i128::MIN));
    back((usize::MAX, isize::MIN, true, false, ()));
    back(vec!['a', '\0', 'é', '\u{d7ff}', '\u{e000}', char::MAX]);
    back((String::new(), "é\0日本".to_owned(), "Place", Box::<str>::from("box")));
    back(vec![Some(Box::new(1u8)), None]);
    back(vec![Ok::<u8, String>(1), Err("no".into())]);
    back(VecDeque::from([1u16, 2, 3]));
    back([[1u8, 2], [3, 4], [5, 6]]);
    back((Vec::<u64>::new(), HashMap::<u8, u8>::new(), BTreeSet::<String>::new()));
    back((0..300u16).map(|i| (i, i.to_string())).collect::<HashMap<_, _>>());
    back((0..300u16).map(|i| (i.to_string(), i)).collect::<BTreeMap<_, _>>());
    back((0..300u32).collect::<HashSet<_>>());
    back((3u8..9, std::cell::Cell::new(5u8), std::cell::RefCell::new(vec![1u8]), OnceLock::from(2u8), OnceLock::<u8>::new()));
    back((Arc::new(5u8), Arc::<str>::from("text"), Arc::<[u16]>::from([1, 2]), std::path::PathBuf::from("mods/é")));
    back(serde_json::json!({"n": null, "b": [true, false], "u": u64::MAX, "i": i64::MIN, "f": 0.1, "whole": 1.0, "zero": -0.0, "far": 1e300, "o": {"": ""}}));
}

/// Every bit of a float: what a NaN carries, -0 and the smallest ones.
#[test]
fn floats_keep_their_bits() {
    let known = Known::default();
    for bits in [0u32, 1, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0x7f80_0001, 0xffc1_2345] {
        assert_eq!(unpack::<f32>(&pack(&f32::from_bits(bits), &known).unwrap(), &known).unwrap().to_bits(), bits);
    }
    for bits in [1u64, 1 << 63, 0x7ff8_0000_0000_0000, 0x7ff0_0000_0000_0001, 0xfff8_1234_5678_9abc] {
        assert_eq!(unpack::<f64>(&pack(&f64::from_bits(bits), &known).unwrap(), &known).unwrap().to_bits(), bits);
    }
}

/// A map's key may hold a shared part: the numbers of the parts after it still fit.
#[test]
fn shared_parts_in_keys_keep_the_numbers_right() {
    type Shared = (HashMap<Arc<str>, u8>, HashSet<(Arc<str>, u8)>, Vec<Arc<str>>);
    let [a, b, c] = ["a", "b", "c"].map(Arc::<str>::from);
    let make = |turn: usize| -> Shared {
        let mut keys = vec![(a.clone(), 1), (b.clone(), 2)];
        keys.rotate_left(turn);
        (keys.iter().cloned().collect(), keys.into_iter().flat_map(|(k, n)| [(k.clone(), n), (k, n + 5)]).collect(), vec![c.clone(), a.clone(), c.clone(), b.clone()])
    };
    for known in [Known::default(), Known::of(&vec![b.clone()])] {
        let bytes = pack(&make(0), &known).unwrap();
        let got: Shared = unpack(&bytes, &known).unwrap();
        assert_eq!(got, make(0));
        assert!(Arc::ptr_eq(&got.2[0], &got.2[2]));
        assert!(got.0.keys().any(|k| Arc::ptr_eq(k, &got.2[1])));
        for _ in 0..8 {
            assert_eq!(pack(&make(1), &known).unwrap(), bytes, "equal states, equal bytes");
        }
    }
}

/// What a load would refuse as too deep isn't saved in the first place.
#[test]
fn as_deep_as_it_saves_it_loads() {
    let known = Known::default();
    let json = |n: u32| (1..n).fold(serde_json::Value::Null, |v, _| vec![v].into());
    back(json(MAX_DEPTH));
    assert!(pack(&json(MAX_DEPTH + 1), &known).unwrap_err().0.contains("nested too deep"));
    let boxes = |n: u32| (0..n).fold(Kind::Plain, |k, _| Kind::Pair(1, Some(Box::new(k))));
    back(boxes(MAX_DEPTH));
    assert!(pack(&boxes(MAX_DEPTH + 1), &known).is_err());
    let models = |n: u32| (0..n).fold(None, |m, _| Some(model("m", m)));
    back(models(MAX_DEPTH));
    assert!(pack(&models(MAX_DEPTH + 1), &known).is_err());
}

/// A length that its bytes can't hold is refused before anything is made of it, whatever it counts.
#[test]
fn huge_lengths_are_refused() {
    fn refused<T: Snap>(before: &[u8]) {
        let known = Known::default();
        for n in [65u32, 1 << 16, i32::MAX as u32, u32::MAX] {
            let bytes = [before, &n.to_le_bytes(), &[0; 64]].concat();
            let began = std::time::Instant::now();
            assert_eq!(unpack::<T>(&bytes, &known).err().map(|e| e.0.contains("a length past its end")), Some(true), "{} {n}", std::any::type_name::<T>());
            assert!(began.elapsed().as_secs() < 1);
        }
    }
    refused::<String>(&[]);
    refused::<Box<str>>(&[]);
    refused::<&'static str>(&[]);
    refused::<std::path::PathBuf>(&[]);
    refused::<Vec<u8>>(&[]);
    refused::<Vec<()>>(&[]);
    refused::<VecDeque<[u64; 512]>>(&[]);
    refused::<HashMap<u64, String>>(&[]);
    refused::<HashSet<u64>>(&[]);
    refused::<BTreeMap<u64, u8>>(&[]);
    refused::<BTreeSet<u8>>(&[]);
    refused::<Arc<str>>(&[0; 4]);
    refused::<Arc<[u8]>>(&[0; 4]);
    refused::<serde_json::Value>(&[6]);
    refused::<serde_json::Value>(&[7]);
    refused::<serde_json::Value>(&[8]);
}

/// Bytes no save writes: each is an error that says what is wrong.
#[test]
fn values_no_save_writes_are_refused() {
    fn why<T: Snap>(bytes: &[u8]) -> String {
        unpack::<T>(bytes, &Known::default()).err().expect("refused").0
    }
    assert!(why::<bool>(&[2]).contains("not a yes or no"));
    assert!(why::<Option<u8>>(&[2, 0]).contains("not a yes or no"));
    assert!(why::<char>(&0xd800u32.to_le_bytes()).contains("not a character"));
    assert!(why::<String>(&[1, 0, 0, 0, 0xff]).contains("not text"));
    assert!(why::<Kind>(&[3]).contains("Kind has no variant 3"));
    assert!(why::<serde_json::Value>(&[9]).contains("no variant 9"));
    assert!(why::<HashSet<u8>>(&[2, 0, 0, 0, 7, 7]).contains("a key twice"));
    assert!(why::<BTreeSet<u8>>(&[2, 0, 0, 0, 7, 7]).contains("a key twice"));
    assert!(why::<HashMap<u8, u8>>(&[2, 0, 0, 0, 7, 0, 7, 1]).contains("a key twice"));
    assert!(why::<BTreeMap<u8, u8>>(&[2, 0, 0, 0, 7, 0, 7, 1]).contains("a key twice"));
    assert!(why::<serde_json::Value>(&[8, 2, 0, 0, 0, 1, 0, 0, 0, b'a', 0, 1, 0, 0, 0, b'a', 0]).contains("a key twice"));
    // A part that isn't there, or is of another type.
    assert!(why::<Arc<u8>>(&9u32.to_le_bytes()).contains("a shared part that isn't there"));
    assert!(why::<Arc<u8>>(&u32::MAX.to_le_bytes()).contains("a shared part that isn't there"));
    assert!(why::<(Arc<u8>, Arc<u16>)>(&[0, 0, 0, 0, 5, 1, 0, 0, 0]).contains("a shared part that isn't there"));
}

/// 20,000 states with some bytes changed, moved or cut: each loads or is refused, and one that loads can be saved again.
#[test]
fn damaged_states_load_or_are_refused() {
    let s = state();
    let known = Known::of(&s);
    let mut other = s.clone();
    other.models.push(model("new", Some(model("child", None))));
    let good = pack(&other, &known).unwrap();
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move |below: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 8) as usize % below
    };
    let (mut loaded, mut refused) = (0, 0);
    for _ in 0..20_000 {
        let mut b = good.clone();
        for _ in 0..1 + next(4) {
            let at = next(b.len());
            match next(5) {
                0 => b[at] = next(256) as u8,
                1 => b[at] ^= 1 << next(8),
                2 => b.truncate(at.max(1)),
                3 if b.len() > 1 => drop(b.remove(at)),
                _ => b.insert(at, next(256) as u8),
            }
        }
        match unpack::<State>(&b, &known) {
            Ok(got) => {
                pack(&got, &known).unwrap();
                loaded += 1;
            }
            Err(_) => refused += 1,
        }
    }
    assert!(loaded > 1000 && refused > 1000, "{loaded} loaded, {refused} refused");
}
