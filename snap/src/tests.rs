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

/// `renamed`: every text but ids and map keys, inside shared parts too; those stay shared.
#[test]
fn looks_are_renamed_and_ids_are_not() {
    #[derive(Snap, PartialEq, Debug)]
    struct Look {
        #[snap(id)]
        id: String,
        fx: Option<String>,
        by: HashMap<String, String>,
    }
    let look = |id: &str, fx: &str| Look { id: id.into(), fx: Some(fx.into()), by: [("Bow".to_string(), fx.to_string())].into() };
    let shared = Arc::new(look("Bow", "Bow"));
    let out = renamed(&vec![shared.clone(), shared], &[("Bow".to_string(), "Laser".to_string())].into()).unwrap();
    assert_eq!(*out[0], look("Bow", "Laser"));
    assert!(Arc::ptr_eq(&out[0], &out[1]));
}
