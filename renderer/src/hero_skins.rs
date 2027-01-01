//! The level models of a hero with a skin on (game/hero_skins.rs has the rest of its looks): the tier index gets every key once more
//! as "<key>#<skin>", so that each place that goes from a tower to its model finds the skin's.
use crate::game::hero_skins::{Skins, Worn};
use std::collections::HashMap;

/// `index`'s and `attacks`' entries for each skin of `hero`.
pub fn add_models(skins: &Skins, hero: &str, index: &mut HashMap<String, String, impl std::hash::BuildHasher>, attacks: &mut crate::AttackIndex) {
    for (skin, swaps) in skins.get(hero).into_iter().flatten() {
        let to = |dir: &String| swaps.models.get(dir).unwrap_or(dir).clone();
        let plain = |k: &&String| !k.contains('#');
        let new: Vec<_> = index.iter().filter(|(k, _)| plain(k)).map(|(k, dir)| (format!("{k}#{skin}"), to(dir))).collect();
        index.extend(new);
        let new: Vec<_> = attacks.iter().filter(|(k, _)| plain(k)).map(|(k, l)| (format!("{k}#{skin}"), l.iter().map(|(dir, at, n)| (to(dir), *at, *n)).collect())).collect();
        attacks.extend(new);
    }
}

/// The particles inside the skins' models (effects/skin_tiers.json: {hero: {model: effect}}).
pub fn add_effects(root: &std::path::Path, hero: &str, fx: &mut HashMap<String, String, impl std::hash::BuildHasher>) {
    static ALL: std::sync::OnceLock<HashMap<String, HashMap<String, String>>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| std::fs::read(root.join("effects/skin_tiers.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default());
    fx.extend(all.get(hero).into_iter().flatten().map(|(a, b)| (a.clone(), b.clone())));
}

/// `key` of `index` in a skin, when it has it.
pub fn key(index: &HashMap<String, String, impl std::hash::BuildHasher>, key: String, worn: Option<&Worn>) -> String {
    worn.map(|w| format!("{key}#{}", w.skin)).filter(|k| index.contains_key(k)).unwrap_or(key)
}

/// Adds the looks each player's Trophy Store items give their towers (`TowerLooks::models`): every key once more as "<key>~<player>".
pub fn add_player_looks(game: &crate::game::Game, root: &std::path::Path, index: &mut [HashMap<String, String, impl std::hash::BuildHasher + Clone>], attacks: &mut [crate::AttackIndex]) {
    for (def, (index, attacks)) in index.iter_mut().zip(attacks).enumerate() {
        index.retain(|k, _| !k.contains('~'));
        attacks.retain(|k, _| !k.contains('~'));
        let (plain, armed) = (index.clone(), attacks.clone());
        for (n, (_, looks)) in game.dress.looks.players.iter().enumerate() {
            let name = game.tower_model(def);
            let models = looks.models(name, &crate::mod_assets::model(root, name).join("tiers"));
            if models.is_empty() {
                continue;
            }
            let to = |dir: &String| models.get(dir).unwrap_or(dir).clone();
            index.extend(plain.iter().map(|(k, dir)| (format!("{k}~{n}"), to(dir))));
            attacks.extend(armed.iter().map(|(k, l)| (format!("{k}~{n}"), l.iter().map(|(dir, at, a)| (to(dir), *at, *a)).collect())));
        }
    }
}

/// `key` of `index` in player `look`'s looks, when it has it.
pub fn look_key(index: &HashMap<String, String, impl std::hash::BuildHasher>, key: String, look: Option<usize>) -> String {
    look.map(|n| format!("{key}~{n}")).filter(|k| index.contains_key(k)).unwrap_or(key)
}
