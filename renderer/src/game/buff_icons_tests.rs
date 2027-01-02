//! Every buff icon of the game (GameModel.buffIndicatorModels, `Game::buff_order`) and a case that shows it, so none can go
//! missing: `every_buff_icon_shows` fails for one that has no row here, and for a row whose tower doesn't show it.
use super::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted");

struct Scene {
    g: Game,
    /// The middle of Pat's Pond.
    c: [f32; 2],
    icon: String,
    /// The tutorial map, with room for a Portable Lake Pro.
    land: std::rc::Rc<crate::data::GameData>,
}

fn def(g: &Game, id: &str) -> usize {
    g.tower_defs.iter().position(|d| d.0 == id).unwrap_or_else(|| panic!("no tower {id}"))
}

impl Scene {
    fn at(&self, id: u64) -> usize {
        self.g.towers.iter().position(|t| t.id == id).expect("still there")
    }

    /// A tower on the first free spot round the pond. `key`: "050", a hero's "L7", a Paragon's "P".
    fn add(&mut self, id: &str, key: &str) -> u64 {
        let (d, c) = (def(&self.g, id), self.c);
        let p = (0..300).flat_map(|r| (0..32).map(move |k| {
            let a = k as f32 / 32.0 * std::f32::consts::TAU;
            [c[0] + r as f32 * a.dcos(), c[1] + r as f32 * a.dsin()]
        })).find(|&p| self.g.can_place(d, p)).unwrap_or_else(|| panic!("no spot for {id}"));
        assert!(self.g.place(d, p), "{id} placed");
        let t = self.g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
        let oid = self.g.towers[t].id;
        self.key(oid, key);
        oid
    }

    fn key(&mut self, id: u64, key: &str) {
        let t = self.at(id);
        if key == "P" {
            let tier = self.g.tower_tiers[self.g.towers[t].def].as_ref().unwrap().paragon.as_ref().expect("a Paragon").tier.clone();
            self.g.towers[t].tiers = [5, 0, 0];
            self.g.towers[t].paragon = Some((1, std::sync::Arc::new(self.g.paragon_tier(&tier, 1))));
        } else if let Some(l) = key.strip_prefix('L') {
            self.g.towers[t].tiers = [l.parse().unwrap(), 0, 0];
        } else {
            let k: Vec<u8> = key.bytes().map(|b| b - b'0').collect();
            self.g.towers[t].tiers = [k[0], k[1], k[2]];
        }
        self.steps(3);
    }

    fn steps(&mut self, n: usize) {
        for _ in 0..n {
            self.g.step();
        }
    }

    /// The icon's number on tower `id` (0: none written); None: not shown (or greyed).
    fn shown(&self, id: u64) -> Option<u32> {
        self.g.buff_icons_named(self.at(id)).into_iter().find(|q| self.icon == q.0 && q.3).map(|q| q.2)
    }

    /// Tower `id` moved right beside tower `by`.
    fn beside(&mut self, id: u64, by: u64) {
        let (t, p) = (self.at(id), self.g.towers[self.at(by)].pos);
        self.g.towers[t].pos = [p[0] + 10.0, p[1]];
        self.steps(3);
    }

    /// Tower `at` without the icon, then `src` beside it.
    fn zone(&mut self, src: (&str, &str), at: (&str, &str)) -> u64 {
        let t = self.add(at.0, at.1);
        assert_eq!(self.shown(t), None, "{}: before the {}", self.icon, src.0);
        let s = self.add(src.0, src.1);
        self.beside(s, t);
        t
    }

    fn round(&mut self) {
        self.g.start_round();
        self.steps(2);
    }

    /// `src` uses ability `name` beside tower `at`.
    fn ability(&mut self, src: (&str, &str), name: &str, at: (&str, &str)) -> u64 {
        let t = self.zone(src, at);
        self.round();
        assert_eq!(self.shown(t), None, "{}: before {name}", self.icon);
        self.cast(src.0, name);
        t
    }

    fn cast(&mut self, src: &str, name: &str) {
        let d = def(&self.g, src);
        let s = self.g.towers.iter().rposition(|t| t.def == d && t.sub.is_none()).unwrap();
        self.g.towers[s].ability_cd.clear();
        assert!(self.g.ability_on_tower_plain(s, name), "{name} used");
        self.steps(3);
    }

    fn overclock(&mut self, src: (&str, &str), name: &str) -> u64 {
        let t = self.zone(src, ("DartMonkey", "000"));
        self.round();
        self.g.towers.iter_mut().for_each(|x| x.ability_cd.clear());
        let at = self.at(t);
        assert!(self.g.activate_ability_on(name, at), "{name} used");
        self.steps(3);
        t
    }

    fn item(&mut self, name: &str, at: (&str, &str)) -> u64 {
        self.add("Geraldo", "L20");
        let t = self.add(at.0, at.1);
        let i = self.g.geraldo_items().iter().position(|i| i.name == name).unwrap() as usize;
        let (o, items) = (self.at(t), (i, 5));
        self.g.towers[o].items.push(items);
        t
    }

    /// Geraldo's tower item `name`, out for `rounds`.
    fn item_tower(&mut self, name: &str, rounds: u32) -> u64 {
        let ger = self.add("Geraldo", "L20");
        let mut spec = self.g.geraldo_items().iter().find(|i| i.name == name).unwrap().towers[0].1.clone();
        std::sync::Arc::make_mut(&mut spec).rounds = rounds;
        let p = self.g.towers[self.at(ger)].pos;
        self.g.spawn_sub(spec, [p[0] + 12.0, p[1]], ger, false);
        self.g.towers.last().unwrap().id
    }

    fn power(&mut self, id: &str) -> u64 {
        let d = *self.g.power_tower_defs.get(id).unwrap_or_else(|| panic!("no power {id}"));
        let c = self.c;
        let p = (0..2000).map(|k| { let q = k as f32 * 0.37; let r = (k / 20) as f32; [c[0] + r * q.dcos(), c[1] + r * q.dsin()] })
            .find(|&p| self.g.can_place(d, p)).expect("room");
        assert!(self.g.use_power(id, &serde_json::json!([]), p));
        self.g.towers.iter().rfind(|t| t.def == d).unwrap().id
    }

    fn up(&mut self, id: u64, path: usize, n: usize) {
        for _ in 0..n {
            let t = self.at(id);
            assert!(self.g.upgrade(t, path));
        }
        self.steps(2);
    }

    /// A Banana Farmer Pro and a farm beside it.
    fn farmer(&mut self, path: usize, n: usize, farm: &str) -> (u64, u64) {
        let b = self.power("BananaFarmerPro");
        self.up(b, path, n);
        let f = self.add("BananaFarm", farm);
        let p = self.g.towers[self.at(b)].pos;
        let o = self.at(f);
        self.g.towers[o].pos = [p[0] + 14.0, p[1]];
        (b, f)
    }

    /// `base` on deck `k` of a Portable Lake Pro with `n` upgrades of `path`.
    fn pool(&mut self, path: usize, n: usize, base: &str, k: usize) -> u64 {
        self.g = Game::new((*self.land).clone());
        (self.g.cash, self.g.sandbox, self.c) = (1e9, true, [-40.0, 0.0]);
        let l = self.power("PortableLakePro");
        self.up(l, path, n);
        let (d, l) = (def(&self.g, base), self.at(l));
        let c = self.g.towers[l].pos;
        let p = (0..900).map(|j| { let q = j as f32 * 0.61; let r = (j / 12) as f32 * 0.7; [c[0] + r * q.dcos(), c[1] + r * q.dsin()] })
            .find(|p| self.g.can_place(d, *p) && self.g.deck_hit(d, *p).is_some_and(|x| x.0 == l && x.2 == k && x.3)).expect("room on the pool");
        assert!(self.g.place(d, p));
        let id = self.g.towers.last().unwrap().id;
        self.steps(2);
        id
    }

    fn submerge(&mut self, key: &str, at: (&str, &str)) -> u64 {
        let t = self.zone(("MonkeySub", key), at);
        let d = def(&self.g, "MonkeySub");
        let s = self.g.towers.iter().rposition(|x| x.def == d && x.sub.is_none()).unwrap();
        self.g.towers[s].submerged = true;
        t
    }

    fn brew(&mut self, key: &str, attack: usize) -> u64 {
        self.add("Alchemist", key);
        let t = self.add("DartMonkey", "000");
        let a = self.g.tower_tiers[def(&self.g, "Alchemist")].as_ref().unwrap().tiers[key].clone();
        let brew = a.attacks[attack].brew.clone().expect("a brew");
        let o = self.at(t);
        self.g.towers[o].brews.push(ActiveBrew { brew, shots_left: 9, frames_left: f32::INFINITY, added: 0, added_step: 0, from: 0 });
        t
    }

    fn beast(&mut self, key: &str) -> u64 {
        let h = self.add("BeastHandler", "000");
        let k: Vec<usize> = key.bytes().map(|b| (b - b'0') as usize).collect();
        for path in 0..3 {
            self.up(h, path, k[path]);
        }
        self.round();
        self.steps(5);
        let pet = self.g.towers.iter().find(|o| o.sub.as_ref().is_some_and(|s| s.pet && s.parent == h)).expect("its beast").id;
        assert_eq!(self.shown(pet), Some(0), "{}: on the beast too", self.icon);
        h
    }
}

/// How an icon is shown: the tower to look at, and its number (0: none).
type Case = (&'static str, u32, fn(&mut Scene) -> u64);

const DART: (&str, &str) = ("DartMonkey", "000");
/// A tower with an ability, for the supports that only change those.
const ICE5: (&str, &str) = ("IceMonkey", "050");

fn cases() -> Vec<Case> {
    vec![
        ("BuffIconOverchargeBuffIconOvercharge", 10, |s| { let t = s.add("BoomerangMonkey", "P"); s.round(); s.cast("BoomerangMonkey", "Overcharge"); t }),
        ("BuffIconBoomerangParagonBuffIconBoomerangParagon", 0, |s| s.zone(("BoomerangMonkey", "P"), ("BoomerangMonkey", "000"))),
        ("BuffIconIcex5xAbsoluteZeroBuff", 0, |s| s.ability(("IceMonkey", "050"), "Absolute Zero", ("IceMonkey", "000"))),
        ("BuffIconTakeAimBuffIconTakeAim", 0, |s| s.overclock(("Desperado", "030"), "Take Aim")),
        ("BuffIconTakeAimTier4BuffIconTakeAim", 0, |s| s.overclock(("Desperado", "050"), "TakeAim2")),
        ("BuffIconWandererBuffIconWanderer", ANY, |s| s.add("Desperado", "001")),
        ("BuffIconVigilanteBuffIconVigilante", 0, |s| {
            let t = s.add("Desperado", "004");
            assert_eq!(s.shown(t), None);
            let o = s.at(t);
            s.g.towers[o].vigilante_at = Some(s.g.round_clock);
            t
        }),
        ("BuffIconWandererShotgunBuffIconWandererShotgun", ANY, |s| s.add("Desperado", "003")),
        ("BuffIconWandererRifleBuffIconWandererRifle", ANY, |s| s.add("Desperado", "031")),
        ("BuffIconSniperAmmoBuffIconSniperAmmo", 0, |s| {
            let t = s.add("SniperMonkey", "050");
            let am = s.g.tier(s.at(t)).unwrap().abilities.iter().find_map(|a| a.ammo.clone()).expect("its ammo");
            let o = s.at(t);
            s.g.towers[o].ammo = Some((30.0, 5, am.clone()));
            assert_eq!(s.shown(t), None, "the crate is still falling");
            s.g.towers[o].ammo = Some((0.0, 5, am));
            t
        }),
        ("BuffIconSniperx5xEliteSniperBuff", 0, |s| s.zone(("SniperMonkey", "050"), ("SniperMonkey", "000"))),
        ("BuffIconSubHalf5xxEnergizerBuff", 0, |s| s.submerge("400", ("MonkeyBuccaneer", "040"))),
        ("BuffIconSub5xxEnergizerBuff", 0, |s| s.submerge("500", ICE5)),
        ("BuffIconSubxx5SubCommanderBuff", 0, |s| s.zone(("MonkeySub", "005"), ("MonkeySub", "000"))),
        ("BuffIconMonkeySubParagonBuffIconMonkeySubParagon", 0, |s| s.submerge("P", ("MonkeySub", "000"))),
        ("BuffIconBuccaneer5xxCarrierFlagShipBuff", 0, |s| s.zone(("MonkeyBuccaneer", "500"), ("MonkeyAce", "000"))),
        ("BuffIconBuccaneerxx4BuffIconBuccaneerxx4", 1, |s| s.zone(("MonkeyBuccaneer", "004"), ("MonkeyBuccaneer", "000"))),
        ("BuffIconBuccaneerxx5TradeEmpireBuff", ANY, |s| s.zone(("MonkeyBuccaneer", "005"), ("MonkeyBuccaneer", "003"))),
        ("BuffIconTradeEmpireParagonTradeEmpireParagonBuff", ANY, |s| s.zone(("MonkeyBuccaneer", "P"), ("MonkeyBuccaneer", "003"))),
        ("BuffIconWizardxx5PrinceOfDarknessBuff", 0, |s| s.zone(("WizardMonkey", "005"), ("WizardMonkey", "004"))),
        ("BuffIconNinjax3xShinobiTacticsBuff", 3, |s| {
            let t = s.zone(("NinjaMonkey", "030"), ("NinjaMonkey", "000"));
            assert_eq!(s.shown(t), Some(1));
            for _ in 0..2 {
                let n = s.add("NinjaMonkey", "030");
                s.beside(n, t);
            }
            t
        }),
        ("BuffIconVillagex2xRadarScannerBuff", 0, |s| s.zone(("MonkeyVillage", "020"), DART)),
        ("BuffIconAlchemistxxxAcidicMixtureBuff", 0, |s| s.brew("200", 1)),
        ("BuffIconAlchemist3xxBeserkerBrewBuff", 0, |s| s.brew("300", 2)),
        ("BuffIconAlchemist4xxBeserkerBrewBuff", 0, |s| s.brew("400", 2)),
        ("BuffIconAlchemist5xxBeserkerBrewBuff", 0, |s| s.brew("500", 2)),
        ("BuffIconDruidBananaFarmBuffIconDruidBananaFarm", 1, |s| s.zone(("BananaFarm", "000"), ("Druid", "040"))),
        ("BuffIconDruidxx4PoplustBuff", 1, |s| s.zone(("Druid", "004"), ("Druid", "000"))),
        ("BuffIconRootOfAllNatureBuffIconRootOfAllNature", 0, |s| {
            let t = s.zone(("Druid", "P"), ("ObynGreenfoot", "L20"));
            s.g.primordial_models(true);
            t
        }),
        ("BuffIconRootOfAllNatureBananaFarmBuffIconRootOfAllNatureBananaFarm", 0, |s| {
            let farm = s.add("BananaFarm", "000");
            let dart = s.ability(("Druid", "P"), "Primordial Wrath", DART);
            assert_eq!(s.shown(dart), None, "a Dart Monkey has no income to lose");
            farm
        }),
        ("BuffIconMermonkeyxx1BuffMermonkeyRange", 2, |s| {
            let (small, t) = (s.add("Mermonkey", "001"), s.add("Mermonkey", "002"));
            assert_eq!(s.shown(t), Some(1), "its own");
            s.add("Mermonkey", "002");
            assert_eq!(s.shown(small), None, "only x-x-2+ Mermonkeys");
            t
        }),
        ("BuffIconMermonkeyxx5NaturesClarityBuff", ANY, |s| {
            let t = s.add("WizardMonkey", "000");
            let m = s.add("Mermonkey", "000");
            s.up(m, 2, 5);
            s.round();
            s.steps(5);
            let pet = s.g.towers.iter().position(|o| o.sub.as_ref().is_some_and(|x| x.parent == m)).expect("its pet");
            let p = s.g.towers[pet].pos;
            let o = s.at(t);
            s.g.towers[o].pos = [p[0] + 4.0, p[1]];
            t
        }),
        ("BuffIconSkywardenRangeBuffIconSkywardenRange", ANY, |s| s.zone(("Skywarden", "100"), DART)),
        ("BuffIconBananaFarm5xxBananaCentralBuff", 0, |s| {
            let small = s.add("BananaFarm", "300");
            let t = s.zone(("BananaFarm", "500"), ("BananaFarm", "400"));
            assert_eq!(s.shown(small), None, "only 4-x-x farms");
            t
        }),
        ("BuffIconBananaFarmxx4CentralMarketBuff", 2, |s| {
            let small = s.add("MonkeyBuccaneer", "002");
            let t = s.zone(("BananaFarm", "004"), ("MonkeyBuccaneer", "003"));
            s.add("BananaFarm", "004");
            assert_eq!(s.shown(small), None, "only x-x-3+ ships");
            t
        }),
        ("BuffIconVillage1xxBiggerRadiusBuff", 0, |s| s.zone(("MonkeyVillage", "100"), DART)),
        ("BuffIconVillage2xxJungleDrumsBuff", 0, |s| s.zone(("MonkeyVillage", "200"), DART)),
        ("BuffIconVillage3xxPrimaryTrainingBuff", 0, |s| s.zone(("MonkeyVillage", "300"), DART)),
        ("BuffIconVillage4xxPrimaryTrainingBuff", 0, |s| s.zone(("MonkeyVillage", "400"), DART)),
        ("BuffIconVillage5xxPrimaryTrainingBuff", 0, |s| s.zone(("MonkeyVillage", "500"), DART)),
        ("BuffIconVillagex3xMibBuff", 0, |s| s.zone(("MonkeyVillage", "030"), DART)),
        ("BuffIconVillagex4xCallToArmsBuff", 0, |s| s.ability(("MonkeyVillage", "040"), "Call to Arms", DART)),
        ("BuffIconHomelandDefenseCallToArmsBuff", 0, |s| s.ability(("MonkeyVillage", "050"), "Homeland Defense", DART)),
        ("BuffIconVillagexx1MonkeyBusinessBuff", 0, |s| s.zone(("MonkeyVillage", "001"), DART)),
        ("BuffIconVillagexx2MonkeyCommerceBuff", ANY, |s| s.zone(("MonkeyVillage", "002"), DART)),
        ("BuffIconVillagexx3MonkeyTownBuff", 0, |s| s.zone(("MonkeyVillage", "003"), DART)),
        ("BuffIconVillagexx4MonkeyCityBuff", 0, |s| {
            let dart = s.add("DartMonkey", "000");
            let t = s.zone(("MonkeyVillage", "004"), ("BananaFarm", "000"));
            assert_eq!(s.shown(dart), None, "it changes nothing on a Dart Monkey");
            t
        }),
        ("BuffIconEngineerx4xEngineerMonkeyOverclock", 0, |s| s.overclock(("EngineerMonkey", "040"), "Overclock")),
        ("BuffIconEngineerx5xEngineerMonkeyOverclock", 0, |s| s.overclock(("EngineerMonkey", "050"), "Ultraboost")),
        ("BuffIconEngineerx5xEngineerMonkeyOverclockUltra", 1, |s| {
            let t = s.overclock(("EngineerMonkey", "050"), "Ultraboost");
            let o = s.at(t);
            s.g.towers[o].overclock = None;
            t
        }),
        ("BuffIconEngineerParagonEngineerMonkeyOverclock", 0, |s| s.overclock(("EngineerMonkey", "P"), "Paragon Overclock")),
        ("BuffIconPiranhaBuffIconPiranha", 0, |s| s.beast("100")),
        ("BuffIconMicroraptorBuffIconMicroraptor", 0, |s| s.beast("010")),
        ("BuffIconGyrfalconBuffIconGyrfalcon", 0, |s| s.beast("001")),
        ("BuffIconStrikerJonesArtilleryCommanderBuff", 0, |s| s.zone(("StrikerJones", "L4"), ("BombShooter", "000"))),
        ("BuffIconSacrificialTotemBuffIconSacrificialTotem", ANY, |s| {
            let t = s.add("DartMonkey", "000");
            s.add("Ezili", "L7");
            s.round();
            let p = s.g.towers[s.at(t)].pos;
            s.g.towers.iter_mut().for_each(|x| x.ability_cd.clear());
            assert!(s.g.activate_ability_at("Sacrificial Totem", [p[0] + 8.0, p[1]]) || s.g.activate_ability("Sacrificial Totem"), "Sacrificial Totem used");
            s.steps(90);
            if let Some(q) = s.g.towers.iter().find(|x| x.sub.as_ref().is_some_and(|b| b.spec.id.contains("Totem"))).map(|x| x.pos) {
                let o = s.at(t);
                s.g.towers[o].pos = [q[0] + 5.0, q[1]];
            }
            t
        }),
        ("BuffIconGwendolinHeatItUpBuff", 0, |s| {
            let t = s.add("DartMonkey", "000");
            let o = s.at(t);
            s.g.towers[o].timed_muts.push(("HeatItUp:Damage".into(), "unimmune".into(), 0.0, 60));
            t
        }),
        ("BuffIconGwendolinPyrotechnicsBuffIconGwendolinPyrotechnics", 0, |s| s.zone(("Gwendolin", "L5"), ("TackShooter", "400"))),
        ("BuffIconBiohackBuffIconBiohack", 0, |s| {
            let t = s.zone(("Benjamin", "L7"), DART);
            s.round();
            s.cast("Benjamin", "Biohack");
            assert_eq!(s.shown(t), Some(0));
            let o = s.at(t);
            let left = s.g.towers[o].hack_stun;
            s.g.towers[o].biohacked = left;
            assert_eq!(s.shown(t), None, "shut off after it");
            s.g.towers[o].biohacked = left + 1.0;
            t
        }),
        ("BuffIconBenjaminBuffIconBenjamin", 0, |s| s.zone(("Benjamin", "L5"), ("BananaFarm", "030"))),
        ("BuffIconPatFustyRallyingRoarBuff", 0, |s| s.ability(("PatFusty", "L3"), "Rallying Roar", DART)),
        ("BuffIconObynNaturesWrathBuff", 0, |s| s.zone(("ObynGreenfoot", "L2"), ("Druid", "000"))),
        ("BuffIconObynLevel11NaturesClarityBuff", 0, |s| s.zone(("ObynGreenfoot", "L11"), ("Druid", "000"))),
        ("BuffIconBloodSacrificeBuffIconBloodSacrifice", 0, |s| {
            let t = s.add("Adora", "L7");
            let o = s.at(t);
            s.g.towers[o].blood = Some((0.8, 1.2, 60.0));
            t
        }),
        ("BuffIconNavalTacticsBuffIconNavalTactics", 0, |s| s.ability(("AdmiralBrickell", "L3"), "Naval Tactics", ("MonkeySub", "000"))),
        ("BuffIconBrickellBuffIconBrickell", 0, |s| s.zone(("AdmiralBrickell", "L4"), ("MonkeySub", "000"))),
        ("BuffIconBlastChainBuffIconBlastChain", 0, |s| {
            let t = s.add("AdmiralBrickell", "L16");
            s.round();
            assert_eq!(s.shown(t), None);
            s.cast("AdmiralBrickell", "Blast Chain Ability");
            t
        }),
        ("BuffIconEtienneBiggerRadiusBuff", 0, |s| s.zone(("Etienne", "L2"), DART)),
        ("BuffIconCreepyIdolBuffIconCreepyIdol", 7, |s| s.item_tower("CreepyIdol", 7)),
        ("BuffIconGenieBottleBuffIconGenieBottle", 3, |s| s.item_tower("GenieBottle", 3)),
        ("BuffIconParagonTotemParagonTotemCounterBuff", 2, |s| {
            let t = s.item_tower("ParagonPowerTotem", 0);
            let one = s.g.towers[s.at(t)].clone();
            assert_eq!(s.shown(t), Some(1));
            s.g.spawn_sub(one.sub.as_ref().unwrap().spec.clone(), [one.pos[0] + 9.0, one.pos[1]], one.sub.as_ref().unwrap().parent, false);
            t
        }),
        ("BuffIconRosaliaAircraftEffenciencyBuffIconRosaliaAircraftEffenciency", 0, |s| s.zone(("Rosalia", "L6"), ("MonkeyAce", "000"))),
        ("BuffIconRosaliaFlightBoostBuffIconRosaliaFlightBoost", 0, |s| s.zone(("Rosalia", "L6"), ("MonkeyAce", "000"))),
        ("BuffIconRosaliaBuffIconRosalia", 5, |s| {
            let r = s.add("Rosalia", "L20");
            assert_eq!(s.shown(r), None);
            let t = s.add("TackShooter", "000");
            s.beside(t, r);
            let o = s.at(t);
            s.g.towers[o].invested = 27_000.0;
            s.g.worth_seen.clear();
            s.g.worth_buff_process();
            r
        }),
        ("BuffIconSilasBuffIconSilas", 0, |s| s.zone(("Silas", "L2"), ("IceMonkey", "000"))),
        ("BuffIconSilasLevel5BuffIconSilasLevel5", 0, |s| s.zone(("Silas", "L5"), ("IceMonkey", "000"))),
        ("BuffIconSilasRangeBuffIconSilasRange", 0, |s| s.zone(("Silas", "L8"), ("IceMonkey", "000"))),
        ("BuffIconDanBattleCryBuffIconDanBattleCry", 0, |s| {
            let d = def(&s.g, "DanDMonke");
            let tt = s.g.tower_tiers[d].as_ref().unwrap();
            let (l, name) = (1..=20).find_map(|l| Some((l, tt.tiers.get(&format!("{l}00"))?.abilities.iter()
                .find(|a| a.supports.iter().any(|x| x.icon.as_deref() == Some("BuffIconDanBattleCry")))?.name.clone()))).expect("his Battlecry");
            let key: &'static str = Box::leak(format!("L{l}").into_boxed_str());
            s.ability(("DanDMonke", key), &name, DART)
        }),
        ("BuffIconCamoBananasBuffIconCamoBananas", 0, |s| {
            let (b, f) = s.farmer(1, 1, "000");
            s.g.camo_farms = vec![(b, vec![f])];
            f
        }),
        ("BuffIconRegrowBananasBuffIconRegrowBananas", 0, |s| {
            let (b, f) = s.farmer(1, 2, "000");
            let (b, o) = (s.at(b), s.at(f));
            assert!(s.g.regrow_link(b, o));
            f
        }),
        ("BuffIconAdaptiveWorkersBuffIconAdaptiveWorkers", ANY, |s| s.farmer(2, 1, "000").1),
        ("BuffIconMonkeyBankerBuffIconMonkeyBanker", ANY, |s| s.farmer(2, 3, "030").1),
        ("BuffIconPoolProLandRangeBuffIconPoolProLandRange", 0, |s| s.pool(1, 1, "DartMonkey", 0)),
        ("MapBuffIconRangeHighdiveAreaBuff", 0, |s| s.pool(0, 3, "DartMonkey", 1)),
        ("BuffIconPoolProFootprintBuffIconPoolProFootprint", 0, |s| s.pool(1, 1, "DartMonkey", 0)),
        ("BuffIconPoolProWaterRangeBuffIconPoolProWaterRange", 0, |s| s.pool(1, 1, "MonkeySub", 0)),
        ("BuffPoolProLeadPoppingBuffPoolProLeadPopping", 0, |s| {
            let t = s.pool(2, 1, "DartMonkey", 0);
            s.round();
            t
        }),
        ("BuffIconSwordOfPowerBuffIconSwordOfPower", 0, |s| {
            let t = s.add("Adora", "L1");
            s.g.hero_skin = Some("AdoraSheRa".into());
            s.power("SwordOfPower");
            s.g.steps += 2;
            t
        }),
        ("BuffIconComeOnEverybodyRateBuffIconComeOnEverybodyRate", 0, |s| {
            s.g.come_on_everybody = Some((0.95, 0.05));
            let sub = s.add("MonkeySub", "000");
            let t = s.add("DartMonkey", "020");
            assert_eq!((s.shown(sub), s.shown(t)), (None, Some(0)), "Primary towers");
            let other = s.add("DartMonkey", "030");
            assert_eq!(s.shown(t), None, "one of tier 3");
            s.key(other, "002");
            t
        }),
        ("BuffIconComeOnEverybodyPriceBuffIconComeOnEverybodyPrice", 0, |s| {
            s.g.come_on_everybody = Some((0.95, 0.05));
            let t = s.add("DartMonkey", "030");
            let other = s.add("DartMonkey", "000");
            assert_eq!(s.shown(t), None, "one below tier 3");
            s.key(other, "004");
            t
        }),
        ("BuffIconJarOfPicklesBuffIconJarOfPickles", 0, |s| s.item("JarOfPickles", DART)),
        ("BuffIconVillagex2xBuffIconVillagex2x", 0, |s| s.item("SeeInvisibilityPotion", DART)),
        ("BuffIconSharpeningStoneBuffIconSharpeningStone", 0, |s| s.item("SharpeningStone", DART)),
        ("BuffIconBottleHotSauceBuffIconBottleHotSauce", 0, |s| s.item("BottleHotSauce", DART)),
        ("BuffIconFertilizerBuffIconFertilizer", 0, |s| s.item("Fertilizer", ("BananaFarm", "000"))),
    ]
}

/// A number other tests check (or that follows the tower's surroundings): only that the icon is there.
const ANY: u32 = u32::MAX;

/// Shown by another test, which needs a sacrifice or a Knowledge set.
const ELSEWHERE: [(&str, &str); 3] = [
    ("BuffIconTempleSunGod4xxSuperMonkeyTemple", "temple_icons_in_the_data"),
    ("BuffIconTrueSunGod5xxSuperMonkeyTemple", "temple_icons_in_the_data"),
    ("BuffIconParagonOfPowerBuffIconParagonOfPower", "paragon_of_power_icon"),
];

/// Never on a tower in the game's own code.
const NEVER: [(&str, &str); 3] = [
    ("BuffIconSniperLeakxx5SniperLeakDangerBuff", "LeakDangerAttackSpeed has neither GetBuffs nor a mutator, so nothing hands its indicator to a tower"),
    ("BuffIconPatFustyBuffIconPatFusty", "CanBuffIndicator's: only TestPlacementTowerBuff (@0x181030d50) hands it out, with canCurrentlyBuff off, for the tower \
        being placed; Tower.UpdateBuffs asks no CanBuffIndicator (Rallying Roar's own, the same picture, is above)"),
    ("BuffIconSheriffGiddyUpBuffIconSheriffGiddyUp", "only a Legends item (no part of this game) has it"),
];

fn land_data() -> crate::data::GameData {
    serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/game/game.json")).unwrap()).unwrap()
}

fn data() -> crate::data::GameData {
    let mut d = land_data();
    d.map = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/maps/patspond/map.json")).expect("patspond map exported")).unwrap();
    d
}

fn scene(d: &crate::data::GameData, land: &std::rc::Rc<crate::data::GameData>, icon: &str) -> Scene {
    let pond = d.map.areas.iter().find(|a| a.kind == 1).expect("a water area").points.clone();
    let n = pond.len() as f32;
    let c = [pond.iter().map(|q| q[0]).sum::<f32>() / n, pond.iter().map(|q| q[1]).sum::<f32>() / n];
    let mut g = Game::new(d.clone());
    g.cash = 1e9;
    g.sandbox = true;
    Scene { g, c, icon: icon.to_string(), land: land.clone() }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_buff_icon_shows() {
    let d = data();
    if d.model_icons.is_empty() {
        return eprintln!("the game data has no model_icons (game_data step 217)");
    }
    let (cases, land) = (cases(), std::rc::Rc::new(land_data()));
    let mut bad: Vec<String> = Vec::new();
    let named: Vec<&str> = cases.iter().map(|c| c.0).chain(ELSEWHERE.iter().map(|c| c.0)).chain(NEVER.iter().map(|c| c.0)).collect();
    for f in &d.buff_order {
        if named.iter().filter(|n| *n == f).count() != 1 {
            bad.push(format!("{f}: needs one case here"));
        }
    }
    bad.extend(named.iter().filter(|n| !d.buff_order.iter().any(|f| f == *n)).map(|n| format!("{n}: no such icon")));
    for (full, want, run) in &cases {
        let mut s = scene(&d, &land, full);
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let t = run(&mut s);
            s.g.buffs = s.g.compute_buffs();
            (s.shown(t), s.g.buff_icons_named(s.at(t)))
        }));
        match got {
            Err(e) => bad.push(format!("{full}: {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|x| x.to_string())).unwrap_or_default())),
            Ok((Some(n), _)) if n == *want || *want == ANY => {}
            Ok((n, all)) => bad.push(format!("{full}: {n:?}, not {want}; the tower has {:?}", all.iter().map(|q| (&q.0, q.2, q.3)).collect::<Vec<_>>())),
        }
    }
    assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), d.buff_order.len(), bad.join("\n"));
}

/// The two Temples' icons are on the supports a sacrifice adds.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn temple_icons_in_the_data() {
    let d = data();
    for (key, icon) in [("400", "BuffIconTempleSunGod4xx"), ("500", "BuffIconTrueSunGod5xx")] {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/game/game.json")).unwrap()).unwrap();
        let t = v["tower_tiers"]["SuperMonkey"]["tiers"][key]["temple"].to_string();
        assert!(t.contains(icon), "{key}: {icon}");
        assert!(d.tower_tiers["SuperMonkey"].tiers[key].temple.is_some());
    }
}

/// ParagonOfPower (Monkey Knowledge): on a Paragon while no tower of its base is tier 5.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn paragon_of_power_icon() {
    let d = data();
    if !d.model_icons.contains_key("ParagonOfPowerModModel") {
        return eprintln!("the game data has no model_icons (game_data step 217)");
    }
    let mut s = scene(&d, &std::rc::Rc::new(land_data()), "BuffIconParagonOfPowerBuffIconParagonOfPower");
    let t = s.add("DartMonkey", "P");
    s.g.buffs = s.g.compute_buffs();
    assert_eq!(s.shown(t), None, "without the Knowledge");
    s.g.paragon_of_power = Some(0.95);
    s.g.buffs = s.g.compute_buffs();
    assert_eq!(s.shown(t), Some(0));
    s.add("DartMonkey", "050");
    s.g.buffs = s.g.compute_buffs();
    assert_eq!(s.shown(t), None, "a tier 5 of its base");
}

/// P-SUBWATERCD: a submerged 4-x-x Sub speeds up only the abilities of towers on water; a 5-x-x's map-wide support all of them.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn submerged_sub_cools_water_towers() {
    let d = data();
    for (key, ship, land) in [("400", 1.15, 1.0), ("500", 1.2, 1.2)] {
        let mut s = scene(&d, &std::rc::Rc::new(land_data()), "");
        let boat = s.add("MonkeyBuccaneer", "040");
        let (ice, dart) = (s.add("IceMonkey", "050"), s.add("DartMonkey", "000"));
        let sub = s.add("MonkeySub", key);
        s.beside(boat, sub);
        s.beside(ice, sub);
        s.beside(dart, sub);
        assert!(s.g.placed_on_water(s.at(ice)), "an Ice Monkey in the pond");
        let o = s.at(sub);
        assert_eq!(s.g.submerged_cd(s.at(boat)), 1.0, "not submerged");
        s.g.towers[o].submerged = true;
        assert!((s.g.submerged_cd(s.at(boat)) - ship).abs() < 1e-4, "{key} on the ship");
        assert!((s.g.submerged_cd(s.at(ice)) - ship).abs() < 1e-4, "{key} on the Ice Monkey, on water");
        assert!((s.g.submerged_cd(s.at(dart)) - land).abs() < 1e-4, "{key} on the Dart Monkey, no water tower");
    }
}

/// Real pictures buff_icons_beasts (58.2): a beast's icon has its power beside it without an "x", also on a handler whose beast isn't
/// out (a Piranha's without water); each of a Desperado's guns counts the towers in its own range.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn beast_power_and_desperado_ranges() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    for (key, icon) in [("100", "BuffIconPiranha"), ("010", "BuffIconMicroraptor"), ("001", "BuffIconGyrfalcon")] {
        let mut s = scene(&d, &land, "");
        s.icon = format!("{icon}{icon}");
        let h = s.beast(key);
        let number = |s: &Scene, id| s.g.buff_icons_shown(s.at(id)).into_iter().find(|q| q.0 == icon).map(|q| (q.1, q.3));
        let pet = s.g.towers.iter().find(|o| o.sub.as_ref().is_some_and(|x| x.pet && x.parent == h)).unwrap().id;
        assert_eq!((number(&s, h), number(&s, pet)), (Some((0, 1)), Some((0, 1))), "{icon}");
        s.g.towers.retain(|o| o.id != pet);
        assert_eq!(number(&s, h), Some((0, 1)), "{icon}, its beast not out");
    }
    let mut s = scene(&d, &land, "");
    let des = s.add("Desperado", "004");
    let dart = s.add("DartMonkey", "000");
    let p = s.g.towers[s.at(des)].pos;
    let far = |s: &mut Scene, by: f32| {
        let t = s.at(dart);
        s.g.towers[t].pos = [p[0] + by, p[1]];
        s.steps(3);
        s.g.buff_icons_shown(s.at(des)).into_iter().filter(|q| q.0.starts_with("BuffIconWanderer")).map(|q| (q.0, q.1)).collect::<Vec<_>>()
    };
    let want = |a, b| vec![("BuffIconWanderer".to_string(), a), ("BuffIconWandererShotgun".to_string(), b)];
    assert_eq!(far(&mut s, 55.0), want(4, 5), "within the gun's range alone");
    assert_eq!(far(&mut s, 15.0), want(4, 4), "within both");
}

/// `buffs_in_hand` for a tower of the shop (or an Insta) held at `at`: (icon, number, active, red number).
fn held(s: &Scene, id: &str, tiers: [u8; 3], at: [f32; 2]) -> Vec<(String, u32, bool, u32)> {
    s.g.buffs_in_hand(InHand { def: def(&s.g, id), tiers, moved: None, at }).0.into_iter().map(|q| (q.icon, q.n, q.active, q.full)).collect()
}

fn on(icon: &str, n: u32) -> (String, u32, bool, u32) {
    (icon.into(), n, true, 0)
}

fn grey(icon: &str, n: u32) -> (String, u32, bool, u32) {
    (icon.into(), n, false, 0)
}

/// `src` placed, and a spot `d` from it.
fn beside(s: &mut Scene, src: &str, key: &str) -> (u64, [f32; 2]) {
    let id = s.add(src, key);
    let p = s.g.towers[s.at(id)].pos;
    (id, p)
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn village_icon_over_a_tower_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    let mut s = scene(&d, &land, "");
    let dart = |s: &Scene, at| held(s, "DartMonkey", [0; 3], at);
    assert_eq!(dart(&s, s.c), vec![], "no tower gives one");
    let (_, p) = beside(&mut s, "MonkeyVillage", "000");
    let r = s.g.towers.iter().enumerate().map(|(t, _)| s.g.tier(t).unwrap().range).next().unwrap();
    // (Its own spot refuses a tower; the icon shows all the same.)
    assert_eq!(dart(&s, p), vec![on("BuffIconVillage1xx", 0)]);
    assert_eq!(dart(&s, [p[0] + r - 0.01, p[1]]), vec![on("BuffIconVillage1xx", 0)], "just inside");
    assert_eq!(dart(&s, [p[0] + r + 0.01, p[1]]), vec![], "just outside");
    // No cash is asked for either.
    s.g.sandbox = false;
    s.g.cash = 0.0;
    assert_eq!(dart(&s, p).len(), 1);
    s.g.cash = 1e9;
    // A second Village adds nothing (one mutator of the id).
    beside(&mut s, "MonkeyVillage", "000");
    assert_eq!(dart(&s, p), vec![on("BuffIconVillage1xx", 0)]);
}

/// Filters on the tower's set and base, tiers and what its model has.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn filtered_buffs_over_a_tower_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    let mut s = scene(&d, &land, "");
    let (_, p) = beside(&mut s, "MonkeyVillage", "300");
    let icons = |s: &Scene, id: &str, t| held(s, id, t, p).into_iter().map(|q| q.0).collect::<Vec<_>>();
    assert_eq!(icons(&s, "DartMonkey", [0; 3]), ["BuffIconVillage1xx", "BuffIconVillage2xx", "BuffIconVillage3xx"]);
    assert_eq!(icons(&s, "SniperMonkey", [0; 3]), ["BuffIconVillage1xx", "BuffIconVillage2xx"], "Primary Training is for primary towers");
    // Elite Sniper: every Sniper on the map, no other.
    let mut s = scene(&d, &land, "");
    let (_, p) = beside(&mut s, "SniperMonkey", "050");
    let away = [p[0] + 500.0, p[1]];
    assert_eq!(held(&s, "SniperMonkey", [0; 3], away), vec![on("BuffIconSniperx5x", 0)]);
    assert_eq!(held(&s, "BombShooter", [0; 3], away), vec![]);
    // The Skywarden's range: up to tier 2, an Insta 3-0-0 not.
    let mut s = scene(&d, &land, "");
    let (_, p) = beside(&mut s, "Skywarden", "100");
    assert_eq!(held(&s, "DartMonkey", [2, 0, 0], p), vec![on("BuffIconSkywardenRange", 1)]);
    assert_eq!(held(&s, "DartMonkey", [3, 0, 0], p), vec![]);
}

/// Copies counted, greyed ones too.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn stacked_buffs_over_a_tower_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    let mut s = scene(&d, &land, "");
    let (a, p) = beside(&mut s, "NinjaMonkey", "030");
    assert_eq!(held(&s, "NinjaMonkey", [0; 3], p), vec![on("BuffIconNinjax3x", 1)]);
    let b = s.add("NinjaMonkey", "030");
    s.beside(b, a);
    assert_eq!(held(&s, "NinjaMonkey", [0; 3], p), vec![on("BuffIconNinjax3x", 2)]);
    assert_eq!(held(&s, "DartMonkey", [0; 3], p), vec![]);
    let mut s = scene(&d, &land, "");
    let (_, p) = beside(&mut s, "Mermonkey", "002");
    s.add("Mermonkey", "003");
    assert_eq!(held(&s, "Mermonkey", [0; 3], [p[0] + 500.0, p[1]]), vec![grey("BuffIconMermonkeyxx1", 2)], "map-wide, greyed");
}

/// Trade Empire: the ships with this one; greyed below Merchantman; the most it takes, in red.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn trade_empire_over_a_ship_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    let mut s = scene(&d, &land, "");
    let (t, p) = beside(&mut s, "MonkeyBuccaneer", "005");
    let at = [p[0] + 500.0, p[1]];
    let ships = (0..s.g.towers.len()).filter(|&o| s.g.tier(o).is_some_and(|x| x.merchant)).count() as u32;
    assert_eq!(held(&s, "MonkeyBuccaneer", [0; 3], at), vec![grey("BuffIconBuccaneerxx5", ships + 1)]);
    assert_eq!(held(&s, "MonkeyBuccaneer", [0, 0, 3], at), vec![on("BuffIconBuccaneerxx5", ships + 1)]);
    assert_eq!(held(&s, "MonkeyBuccaneer", [3, 0, 0], at), vec![]);
    let ship = s.at(t);
    let mut m = s.g.towers[ship].clone();
    m.tiers = [0, 0, 3];
    for k in 0..20 {
        m.id = 1_000_000 + k;
        s.g.towers.push(m.clone());
    }
    assert_eq!(held(&s, "MonkeyBuccaneer", [0; 3], at), vec![("BuffIconBuccaneerxx5".into(), 0, false, 20)]);
}

/// CanBuffIndicator: an Alchemist with Acidic Mixture Dip or more, greyed, for any tower in its range; none below it.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn alchemist_icon_over_a_tower_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    for (key, icon) in [("000", None), ("100", None), ("150", None), ("200", Some("BuffIconAlchemistxxx")), ("300", Some("BuffIconAlchemist3xx")),
        ("420", Some("BuffIconAlchemist4xx")), ("500", Some("BuffIconAlchemist5xx"))] {
        let mut s = scene(&d, &land, "");
        let (id, p) = beside(&mut s, "Alchemist", key);
        let want: Vec<_> = icon.map(|i| grey(i, 0)).into_iter().collect();
        // (A Village and a Banana Farm, which no brew is thrown at, too.)
        for held_id in ["DartMonkey", "MonkeyVillage", "BananaFarm"] {
            assert_eq!(held(&s, held_id, [0; 3], p), want, "{key} {held_id}");
        }
        let r = s.g.tier(s.at(id)).unwrap().range;
        assert_eq!(held(&s, "DartMonkey", [0; 3], [p[0] + r + 0.1, p[1]]), vec![], "{key} out of range");
        // The Alchemist lights up, a Village's Support doesn't light the Village.
        let lit = s.g.buffs_in_hand(InHand { def: def(&s.g, "DartMonkey"), tiers: [0; 3], moved: None, at: p }).1;
        assert_eq!(lit.contains(&s.at(id)), icon.is_some(), "{key}");
    }
    // Overclock (an Engineer x-4-x) has no such behaviour.
    let mut s = scene(&d, &land, "");
    let (_, p) = beside(&mut s, "EngineerMonkey", "040");
    assert_eq!(held(&s, "DartMonkey", [0; 3], p), vec![]);
}

/// Every icon one of the tower's own behaviours or Supports gives, at the data's names (one that isn't in `buff_order` wouldn't show), and the
/// simulation untouched.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn other_buffs_over_a_tower_in_hand() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    for (src, key, hand, want) in [
        ("PatFusty", "L1", "DartMonkey", vec![grey("BuffIconPatFusty", 0)]),
        ("SuperMonkey", "300", "DartMonkey", vec![grey("BuffIconTempleSunGod4xx", 0)]),
        ("SuperMonkey", "200", "DartMonkey", vec![]),
        ("MonkeyVillage", "001", "DartMonkey", vec![on("BuffIconVillage1xx", 0), on("BuffIconVillagexx1", 0)]),
        ("MonkeyBuccaneer", "500", "MonkeyAce", vec![on("BuffIconBuccaneer5xx", 0)]),
        ("MonkeyBuccaneer", "500", "DartMonkey", vec![]),
        ("MonkeyBuccaneer", "004", "DartMonkey", vec![on("BuffIconBuccaneerxx4", 1)]),
        ("WizardMonkey", "005", "WizardMonkey", vec![grey("BuffIconWizardxx5", 0)]),
        ("BananaFarm", "500", "BananaFarm", vec![grey("BuffIconBananaFarm5xx", 0)]),
        ("BananaFarm", "004", "MonkeyBuccaneer", vec![grey("BuffIconBananaFarmxx4", 1)]),
        ("Druid", "004", "Druid", vec![on("BuffIconDruidxx4", 1)]),
        ("AdmiralBrickell", "L4", "MonkeySub", vec![on("BuffIconBrickell", 0)]),
        ("AdmiralBrickell", "L4", "DartMonkey", vec![]),
    ] {
        let mut s = scene(&d, &land, "");
        let (_, p) = beside(&mut s, src, key);
        let before = s.g.coop_digest();
        let got: Vec<_> = held(&s, hand, [0; 3], p);
        assert_eq!(got.iter().map(|q| (q.0.clone(), q.1.min(1), q.2, q.3)).collect::<Vec<_>>(), want, "{src} {key} for {hand}");
        assert_eq!(before, s.g.coop_digest());
    }
    // Monkey Banker: "x1" for a tower it does nothing for, no number for a farm with a bank.
    let mut s = scene(&d, &land, "");
    let id = s.power("BananaFarmerPro");
    s.key(id, "002");
    let p = s.g.towers[s.at(id)].pos;
    let bank = |s: &Scene, hand, t| held(s, hand, t, p).into_iter().find(|q| q.0 == "BuffIconMonkeyBanker");
    assert_eq!(bank(&s, "DartMonkey", [0; 3]), Some(on("BuffIconMonkeyBanker", 1)));
    assert_eq!(bank(&s, "BananaFarm", [0, 3, 0]).map(|q| q.2), Some(true));
    // A Village in hand lights the towers in its range.
    let mut s = scene(&d, &land, "");
    let (id, p) = beside(&mut s, "DartMonkey", "000");
    let lit = |s: &Scene, at| s.g.buffs_in_hand(InHand { def: def(&s.g, "MonkeyVillage"), tiers: [0; 3], moved: None, at }).1;
    assert_eq!(lit(&s, p), vec![s.at(id)]);
    assert_eq!(lit(&s, [p[0] + 200.0, p[1]]), Vec::<usize>::new());
}

#[test]
fn icons_move_in_from_the_edges() {
    assert_eq!(icons_at([0.0, 0.0]), [0.0, 0.0]);
    assert_eq!(icons_at([-131.0, -86.0]), [-121.0, -51.0]);
    assert_eq!(icons_at([131.0, 100.0]), [121.0, 100.0]);
    assert_eq!(icons_at([130.0, -85.0]), [130.0, -85.0]);
}

/// P-JONESBURNLIST: a Mortar x-x-2 that stood there as Striker Jones went straight to level 10 keeps its burn's tag filter (his
/// AddBehaviorToTowerSupportModel comes first of the two without an id), unless another buff was on it before.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn jones_levelled_beside_a_mortar() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    for (sky, kept) in [(false, true), (true, false)] {
        let mut s = scene(&d, &land, "");
        let m = s.add("MortarMonkey", "042");
        if sky {
            let w = s.add("Skywarden", "501");
            s.beside(w, m);
        }
        let j = s.add("StrikerJones", "L1");
        s.beside(j, m);
        assert!(!s.g.buffs[s.at(m)].burn_kept, "before level 5");
        s.key(j, "L10");
        let b = &s.g.buffs[s.at(m)];
        assert!(b.unfilter, "his tag filter support reaches it");
        assert_eq!(b.burn_kept, kept, "Skywarden {sky}");
    }
}

/// P-HEROSUPREDO: the same by XP, a level at a time. `sky`: the level after which the Skywarden comes. On the Mortar before level 6, where
/// both of his supports without an id are put on anew, his AddBehaviorToTowerSupportModel's goes ahead of the filter's.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn jones_levels_one_by_one_beside_a_mortar() {
    let (d, land) = (data(), std::rc::Rc::new(land_data()));
    // (`mortar`: placed after that level of his.)
    for (mortar, sky, kept) in [(0, None, false), (0, Some(1), true), (0, Some(4), true), (0, Some(5), true), (0, Some(6), false), (0, Some(9), false), (8, None, false)] {
        let mut s = scene(&d, &land, "");
        let mut m = (mortar == 0).then(|| s.add("MortarMonkey", "042"));
        let j = s.add("StrikerJones", "L1");
        if let Some(m) = m {
            s.beside(j, m);
        }
        for level in 1..=10u8 {
            if level > 1 {
                let (t, step) = (s.at(j), s.g.steps as u64);
                let tw = &mut s.g.towers[t];
                if tw.tier_hist.is_empty() {
                    tw.tier_hist.push((tw.placed_step, tw.tiers));
                }
                tw.tiers[0] = level;
                tw.tier_hist.push((step, tw.tiers));
                s.steps(3);
            }
            if level == mortar {
                let id = s.add("MortarMonkey", "042");
                s.beside(id, j);
                m = Some(id);
            }
            if sky == Some(level) {
                let w = s.add("Skywarden", "501");
                s.beside(w, m.unwrap());
            }
        }
        let b = &s.g.buffs[s.at(m.unwrap())];
        assert!(b.unfilter);
        assert_eq!(b.burn_kept, kept, "Mortar after {mortar}, Skywarden after {sky:?}");
    }
}
