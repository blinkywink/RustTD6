//! Random co-op players for tests: what the headless soak client (coop_soak.rs) and the drawn game's
//! automatic player do. The drawn one (tools/coop_soak/menu_match.py) runs only in an automatic co-op
//! run (RRBTD6_AUTOTEST and RRBTD6_COOP_PLAYTEST):
//!   RRBTD6_COOP_PLAY=<seed>      actions like the soak client's, and the menus between them through
//!                                their own buttons and hotkeys: pause, hotkeys, advanced settings,
//!                                upgrades, tower panels, Powers, the players' panel
//!   RRBTD6_COOP_PLAY_TOWERS=<n>  each player's most towers (default 16)
//!   RRBTD6_COOP_PLAY_KINDS=<n>   only the first n kinds of TOWERS, heroes and Paragon kinds (default all)
//!   RRBTD6_COOP_PLAY_CAST=A,B    this player's hero to level 20 and a Paragon of each of these kinds, their
//!                                abilities used as they are ready; the first use of each in the log and in a picture
//!   RRBTD6_COOP_PLAY_WRATH=druid+temple   a Druid Paragon with its Primordial Wrath on, and Sun Temples and True Sun Gods
//!                                upgraded meanwhile (either part alone, too); both in the log
//!   RRBTD6_COOP_PLAY_CHAOS=...   drop@F (the connection drops), crash@F (exit 3): the first time a menu
//!                                is open from match frame F on
//!   RRBTD6_COOP_PLAY_LOSE=1      the end screens' own buttons instead of actions (Continue, Restart)
//!   RRBTD6_COOP_TOUR=F:step,...  nothing at random: these at match frame F (20 a second), one a drawn frame. shot:name (a picture),
//!                                click:Name, key:name, place:Kind, up:n (this player's last tower, path n), mine:n / theirs:n (select
//!                                the nth of this player's or another's towers), none (select nothing), start, speed:n, drop, crash
//!   RRBTD6_COOP_DIGESTS=<file>   every frame's state digest, for tools/coop_soak/compare.py
use crate::coop_game::Replica;
use crate::game::Game;
use rrbtd6_coop::{Action,Command};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Write;

pub struct Rng(pub u64);
impl Rng{
    pub fn next(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}
    pub fn below(&mut self,n:usize)->usize{(self.next()%n.max(1) as u64) as usize}
    pub fn unit(&mut self)->f32{(self.next()>>40) as f32/(1u64<<24) as f32}
}

pub(crate) const TOWERS:&[&str]=&["DartMonkey","BoomerangMonkey","BombShooter","TackShooter","IceMonkey","GlueGunner","SniperMonkey",
    "MonkeySub","MonkeyBuccaneer","MonkeyAce","HeliPilot","MortarMonkey","DartlingGunner","WizardMonkey","SuperMonkey",
    "NinjaMonkey","Alchemist","Druid","Mermonkey","BananaFarm","SpikeFactory","MonkeyVillage","EngineerMonkey","BeastHandler","Desperado","Skywarden","Bloonscrapper"];

/// Every tower with a Paragon. A player makes one kind of them in a match (a tier 5 is one per path): by its slot and the match's seed.
pub(crate) const PARAGONS:&[&str]=&["DartMonkey","BoomerangMonkey","NinjaMonkey","MonkeyBuccaneer","BombShooter","Druid","EngineerMonkey","IceMonkey",
    "MonkeyAce","MonkeySub","SniperMonkey","SpikeFactory","TackShooter","WizardMonkey"];
fn paragon_kind(g:&Game,me:u8)->&'static str{PARAGONS[(g.freeplay_seed.unsigned_abs() as usize+me as usize)%PARAGONS.len()]}
/// A step towards player `me`'s Paragon: three towers of its kind, one per path up to tier 5, then
/// the Paragon. None once it has one, or when this step can't be done now.
fn paragon_step(r:&mut Rng,g:&Game,own:&[usize],me:u8)->Option<Action>{
    paragon_of(r,g,own,paragon_kind(g,me))
}
fn paragon_of(r:&mut Rng,g:&Game,own:&[usize],kind:&str)->Option<Action>{
    let def=g.tower_defs.iter().position(|(id,_)|id==kind)?;
    let mine:Vec<usize>=own.iter().copied().filter(|&t|g.towers[t].def==def).collect();
    if mine.iter().any(|&t|g.towers[t].paragon.is_some()){return None;}
    if let Some(&t)=mine.iter().find(|&&t|g.paragon_ready(t)){return Some(Action::Paragon{tower:g.towers[t].id,extra:0.0});}
    // The tower for path p: the p-th of them.
    let p=(0..3).find(|&p|mine.get(p).is_none_or(|&t|g.towers[t].tiers[p]<5))?;
    if let Some(&t)=mine.get(p){return Some(Action::Upgrade{tower:g.towers[t].id,path:p as u8});}
    place_near_track(r,g,def,kind)
}
pub(crate) fn place_near_track(r:&mut Rng,g:&Game,def:usize,kind:&str)->Option<Action>{
    let len=g.track.length();
    // (Admiral Brickell, the Sub: the water may be far from the track.)
    let (tries,far)=if g.tower_defs[def].1.areas==[1]{(60,250.0)}else{(12,50.0)};
    for _ in 0..tries{
        let c=g.track.pos(r.unit()*len);let a=r.unit()*std::f32::consts::TAU;let d=12.0+r.unit()*far;
        let p=[c[0]+d*libm::cosf(a),c[1]+d*libm::sinf(a)];
        if g.can_place_now(def,p,0.0,0,false){return Some(Action::Place{kind:kind.into(),at:p});}
    }
    None
}

/// The kinds of RRBTD6_COOP_PLAY_CAST; None without it.
fn cast()->Option<&'static [String]>{
    static CAST:std::sync::LazyLock<Option<Vec<String>>>=std::sync::LazyLock::new(||env("RRBTD6_COOP_PLAY_CAST").map(|v|v.split(',').map(str::to_owned).collect()));
    CAST.as_deref()
}
/// Player `me`'s hero and Paragons, and the towers on their way to one.
fn in_cast(g:&Game,replica:&Replica,me:u8,kinds:&[String],t:usize)->bool{
    let kind=&g.tower_defs[g.towers[t].def].0;
    kinds.contains(kind)||replica.heroes[me as usize].as_ref()==Some(kind)
}
/// The next step for them: the hero placed and levelled, an ability that is ready, the next Paragon.
fn cast_step(r:&mut Rng,g:&Game,replica:&Replica,me:u8,own:&[usize],kinds:&[String])->Option<Action>{
    let hero=replica.heroes[me as usize].clone();
    if let Some(h)=&hero{
        let def=g.tower_defs.iter().position(|(id,_)|id==h)?;
        match own.iter().find(|&&t|g.towers[t].def==def){
            None=>if let Some(a)=place_near_track(r,g,def,h){return Some(a);},
            Some(&t)=>if g.towers[t].tiers[0]<20&&r.below(2)==0{return Some(Action::Upgrade{tower:g.towers[t].id,path:0});},
        }
        if h=="Geraldo"&&r.below(6)==0&&!g.geraldo_items().is_empty(){
            let i=r.below(g.geraldo_items().len());let c=g.track.pos(r.unit()*g.track.length());
            let near=if r.below(2)==0{c}else{g.towers[own[r.below(own.len())]].pos};
            return Some(Action::Item{index:i as u16,at:g.item_needs_target(i).then_some(near)});
        }
    }
    if r.below(3)==0{
        let ready:Vec<(usize,usize)>=own.iter().copied().filter(|&t|hero.as_ref()==Some(&g.tower_defs[g.towers[t].def].0)||g.towers[t].paragon.is_some())
            .flat_map(|t|g.tier(t).map_or(0..0,|x|0..x.abilities.len()).map(move |k|(t,k)))
            .filter(|&(t,k)|{let a=&g.tier(t).unwrap().abilities[k];!a.hidden&&!a.pre_leak&&!a.on_leak&&!a.on_lives_lost&&!a.round_end&&!g.ability_cooling(t,&a.name)}).collect();
        if !ready.is_empty(){
            let (t,k)=ready[r.below(ready.len())];let (tower,index)=(g.towers[t].id,k as u16);let name=g.tier(t).unwrap().abilities[k].name.clone();
            let c=g.track.pos(r.unit()*g.track.length());
            if let Some(len)=g.ability_line_min(&name){let a=r.unit()*std::f32::consts::TAU;let d=len+20.0;return Some(Action::AbilityLine{tower,index,from:c,to:[c[0]+d*libm::cosf(a),c[1]+d*libm::sinf(a)]});}
            if g.ability_targets_tower(&name){
                let to:Vec<u64>=(0..g.towers.len()).filter(|&o|o!=t&&g.ability_target_valid(&name,o)).map(|o|g.towers[o].id).collect();
                return (!to.is_empty()).then(||Action::Ability{tower,index,any:true,at:None,target:Some(to[r.below(to.len())])});
            }
            // (A spot in the tower's range, off the track.)
            let (a,d)=(r.unit()*std::f32::consts::TAU,15.0+r.unit()*40.0);let from=g.towers[t].pos;
            let at=g.ability_targets_point(&name).then(||[from[0]+d*libm::cosf(a),from[1]+d*libm::sinf(a)]);
            return Some(Action::Ability{tower,index,any:false,at,target:None});
        }
    }
    kinds.iter().find_map(|k|paragon_of(r,g,own,k))
}

/// RRBTD6_COOP_PLAY_WRATH: this player's part in it, "druid", "temple" or "druid+temple". The druid makes a Druid Paragon and keeps its
/// Primordial Wrath on; the temple, while anybody's is on, takes a Super Monkey to Sun Temple (one crosspath) and True Sun God (the
/// second), sells it and starts again.
fn wrath()->&'static str{
    static PART:std::sync::LazyLock<String>=std::sync::LazyLock::new(||env("RRBTD6_COOP_PLAY_WRATH").unwrap_or_default());
    &PART
}
/// Whether that part has the towers of `kind` to itself.
fn wrath_kind(kind:&str)->bool{kind=="Druid"&&wrath().contains("druid")||kind=="SuperMonkey"&&wrath().contains("temple")}
fn wrath_step(r:&mut Rng,g:&Game,replica:&Replica,own:&[usize])->Option<Action>{
    if wrath().contains("druid")&&r.below(4)==0{
        let dp=own.iter().find(|&&t|g.towers[t].paragon.is_some()&&g.tower_defs[g.towers[t].def].0=="Druid");
        let Some(&t)=dp else{return paragon_of(r,g,own,"Druid");};
        if g.towers[t].pab.primordial.is_none()&&let Some(k)=g.tier(t)?.abilities.iter().position(|a|a.primordial.is_some()&&!g.ability_cooling(t,&a.name)){
            eprintln!("co-op play: WRATH asked for, frame {}",replica.frame);
            return Some(Action::Ability{tower:g.towers[t].id,index:k as u16,any:false,at:None,target:None});
        }
    }
    if wrath().contains("temple")&&r.below(40)==0{
        let def=g.tower_defs.iter().position(|(id,_)|id=="SuperMonkey")?;
        let Some(&t)=own.iter().find(|&&t|g.towers[t].def==def)else{return place_near_track(r,g,def,"SuperMonkey");};
        let (id,tiers)=(g.towers[t].id,g.towers[t].tiers);let on=g.towers.iter().any(|w|w.pab.primordial.is_some());
        if tiers[0]>=3&&!on{return None;}
        let other=1+id as usize%2;
        let path=match (tiers[0],tiers[other]){(0..=3,_)=>0,(4,0)=>other,(4,_)=>0,(_,0|1)=>other,_=>return Some(Action::Sell{tower:id})};
        if tiers[0]>=4{eprintln!("co-op play: TEMPLE {id} {tiers:?} path {path} with the Wrath on, frame {}",replica.frame);}
        return Some(Action::Upgrade{tower:id,path:path as u8});
    }
    None
}

/// One random action for player `me` from its own view of the game (invalid ones are fine: every
/// peer rejects them the same way).
pub fn pick(r:&mut Rng,g:&mut Game,replica:&Replica,me:u8,players:&[u8],want:Want)->Option<Action>{
    g.coop_project_cash(me);
    let own:Vec<usize>=g.towers.iter().enumerate().filter(|(_,t)|t.sub.is_none()&&replica.owns(me,t.id)).map(|(i,_)|i).collect();
    let roll=r.below(100);
    if g.game_over{
        return Some(if g.continue_enabled()&&r.below(4)!=0{Action::Continue}else{Action::Restart});
    }
    if g.won&&!replica.freeplay_confirmed[me as usize]{return Some(Action::Freeplay);}
    let paragons=want.paragons;
    if paragons&&r.below(3)==0&&let Some(a)=paragon_step(r,g,&own,me){return Some(a);}
    if want.powers&&!replica.powers.is_empty()&&r.below(12)==0{
        // On the track (spikes, traps) or beside it (towers); one that can't go there is refused alike.
        let id=replica.powers.keys().nth(r.below(replica.powers.len()))?.clone();
        let c=g.track.pos(r.unit()*g.track.length());let (a,d)=(r.unit()*std::f32::consts::TAU,if r.below(2)==0{0.0}else{15.0+r.unit()*45.0});
        return Some(Action::Power{id,at:[c[0]+d*libm::cosf(a),c[1]+d*libm::sinf(a)]});
    }
    if want.instas&&r.below(8)==0{
        // Any Insta Monkey, whatever its rules say of it: every peer refuses the same ones.
        let kind=TOWERS[r.below(TOWERS.len())].to_owned();
        let def=g.tower_defs.iter().position(|(id,_)|*id==kind)?;
        let mut tiers=[0u8;3];let main=r.below(3);
        tiers[main]=r.below(6) as u8;tiers[(main+1+r.below(2))%3]=r.below(3) as u8;
        if let Some(Action::Place{kind,at})=place_near_track(r,g,def,&kind){return Some(Action::Insta{kind,tiers,at});}
        return None;
    }
    if roll<40||own.is_empty(){
        // Placement: a hero sometimes, else a tower, near the track.
        // (With a squads mod on, mostly its squads: the Lucky Dip and the city among them.)
        // (So with a mod's own towers.)
        let mut squads=g.squad_names();
        squads.extend(g.shop.iter().filter(|s|s.modded&&!s.hero).map(|s|s.id.clone()));
        let kind=if r.below(10)==0{replica.heroes[me as usize].clone()?}else if !squads.is_empty()&&r.below(5)!=0{squads[r.below(squads.len())].clone()}else{TOWERS[r.below(TOWERS.len())].to_owned()};
        let def=g.tower_defs.iter().position(|(id,_)|*id==kind)?;
        return place_near_track(r,g,def,&kind);
    }
    let t=own[r.below(own.len())];let id=g.towers[t].id;
    // (Its Paragon's towers are left to paragon_step.)
    if paragons&&(40..=75).contains(&roll)&&g.tower_defs[g.towers[t].def].0==paragon_kind(g,me){return None;}
    Some(match roll{
        40..=74=>Action::Upgrade{tower:id,path:r.below(3) as u8},
        75=>Action::Sell{tower:id},
        76..=84=>Action::Target{tower:id,mode:r.below(4) as u8},
        // (Corvus: one of his spells, CorvusSpellType; the ones he can't cast now are rejected alike.)
        85..=90 if g.is_corvus(t)=>Action::Spell{tower:id,spell:r.below(16) as u8},
        85..=90=>{
            let n=g.tier(t).map_or(0,|x|x.abilities.len());if n==0{return None;}
            Action::Ability{tower:id,index:r.below(n) as u16,any:false,at:None,target:None}
        },
        91..=92=>Action::Speed{value:[1,3][r.below(2)]},
        93..=94=>{let others:Vec<u8>=players.iter().copied().filter(|s|*s!=me).collect();if others.is_empty(){return None;}Action::Donate{to:others[r.below(others.len())],amount:(1+r.below(200)) as f64}},
        95=>Action::RequestCash,
        96=>Action::CollectBanks,
        // (A Dartling Gunner locked on a spot, for Emergency Unlock.)
        97 if want.knowledge&&let Some(&d)=own.iter().find(|&&o|g.tower_defs[g.towers[o].def].0=="DartlingGunner")=>{
            let tower=g.towers[d].id;
            if g.towers[d].target==crate::game::TargetMode::Point{Action::Point{tower,at:g.towers[t].pos}}
            else{Action::Target{tower,mode:crate::coop_game::target_code(crate::game::TargetMode::Point)}}
        },
        97=>Action::Pointer{at:g.towers[t].pos},
        _=>Action::StartRound,
    })
}

/// What the players of this match go for besides plain towers.
#[derive(Clone,Copy)]
pub struct Want{pub paragons:bool,pub powers:bool,pub instas:bool,pub knowledge:bool}

fn env(name:&str)->Option<String>{std::env::var(name).ok().filter(|v|!v.is_empty())}
pub fn on()->bool{
    static ON:std::sync::LazyLock<bool>=std::sync::LazyLock::new(||env("RRBTD6_COOP_PLAY").is_some()&&env("RRBTD6_AUTOTEST").is_some()&&env("RRBTD6_COOP_PLAYTEST").is_some());
    *ON
}

/// One frame's digest, as coop_soak.rs writes them.
pub fn log_digest(replica:&Replica,g:&Game,digest:&[u8]){
    thread_local!(static OUT:RefCell<Option<std::fs::File>> =RefCell::new(env("RRBTD6_COOP_DIGESTS").and_then(|p|std::fs::OpenOptions::new().create(true).append(true).open(p).ok())));
    OUT.with(|o|if let Some(f)=o.borrow_mut().as_mut(){
        let hex:String=digest.iter().map(|b|format!("{b:02x}")).collect();
        let _=write!(f,"{} {hex} r{} c{:.0} t{} b{}",replica.frame,g.round,g.cash,g.towers.len(),g.bloons.len());
        // (RRBTD6_COOP_TRACE=1: a short hash of each part of the game's state after it, to name what differs.)
        if env("RRBTD6_COOP_TRACE").is_some(){
            let mut parts:Vec<(&str,blake3::Hasher)>=Vec::new();let mut at=std::collections::HashMap::new();
            for (label,bytes) in g.coop_digest_trace(){
                let i=*at.entry(label).or_insert_with(||{parts.push((label,blake3::Hasher::new()));parts.len()-1});
                parts[i].1.update(&bytes);
            }
            for (label,hash) in parts{let _=write!(f," {}={}",label.split_whitespace().collect::<String>(),&hash.finalize().to_hex()[..6]);}
        }
        let _=writeln!(f);
    });
}

/// RRBTD6_COOP_FRAMES=<file>: what a match is made of, as it comes: its start (a MatchStart) and every frame applied, one
/// JSON value a line, so a difference can be played again (a rejoin or a resync writes its frames again, in order).
pub fn log_input<T:serde::Serialize>(value:&T){
    thread_local!(static OUT:RefCell<Option<std::fs::File>> =RefCell::new(env("RRBTD6_COOP_FRAMES").and_then(|p|std::fs::OpenOptions::new().create(true).append(true).open(p).ok())));
    OUT.with(|o|if let Some(f)=o.borrow_mut().as_mut()&&let Ok(text)=serde_json::to_string(value){let _=writeln!(f,"{text}");});
}

#[derive(Clone)]
enum Step{Key(&'static str),Click(&'static str),Select,Shot(&'static str)}
use Step::{Click,Key,Select,Shot};
/// The menus' visits, each step with the seconds before it.
const SCENES:&[&[(f64,Step)]]=&[
    &[(0.2,Key("pause")),(1.5,Shot("pause")),(0.5,Click("ContinuousPlayHitBox")),(1.0,Click("ContinuousPlayHitBox")),(2.0,Click("ContinueBtn"))],
    &[(0.2,Key("pause")),(1.5,Click("ButtonGroup/Hotkeys")),(2.0,Shot("hotkeys")),(3.0,Click("Back/Back")),(1.5,Click("ContinueBtn"))],
    &[(0.2,Key("pause")),(1.5,Click("ButtonGroup/Accessibility")),(2.0,Shot("advanced")),(3.0,Click("Back/Back")),(1.5,Click("ContinueBtn"))],
    &[(0.2,Click("UpgradeTreeButton")),(2.0,Shot("upgrades")),(0.5,Click("NextTower/Button")),(1.0,Click("Upgrade4/UpgradeButton")),(2.0,Click("Back/Back"))],
    &[(0.2,Select),(0.8,Shot("panel")),(0.2,Key("upgrade1")),(0.3,Key("upgrade2")),(0.3,Key("upgrade3")),(0.3,Key("targeting")),(0.5,Click("InfoToggleButton")),(0.8,Shot("panelinfo")),(0.8,Click("InfoToggleButton")),(0.5,Select),(0.5,Key("upgrade1")),(0.5,Click("CloseButton"))],
    &[(0.2,Select),(0.3,Key("upgrade2")),(0.2,Key("pause")),(1.5,Shot("pauseoverpanel")),(1.0,Click("ContinueBtn")),(0.5,Key("upgrade2")),(0.5,Key("reverse_targeting")),(1.0,Click("CloseButton"))],
    &[(0.2,Select),(0.8,Shot("abilities")),(0.2,Click("AbilityButtons/Ability 1")),(0.6,Shot("abilityused")),(0.3,Select),(0.5,Click("AbilityButtons/Ability 1")),(0.3,Click("AbilityButtons/Ability 2")),(0.5,Click("CloseButton"))],
    &[(0.2,Click("CoopButton/Button")),(1.2,Shot("players")),(0.3,Click("RequestActionButton/Button")),(0.8,Click("GoldGiveBtn")),(1.0,Click("SliderPanel/CoopButton/Button"))],
    &[(0.2,Key("quick_restart")),(1.2,Shot("quickrestart")),(1.0,Click("ContinueBtn"))],
];
struct Player{tour:Option<VecDeque<(u64,String,String)>>,drawn:f64,was_behind:bool,drawn_shots:u32,rng:Rng,steps:VecDeque<(f64,Step)>,next:f64,scene:usize,view:String,frame:u64,idle:u64,select:bool,shots:u32,seen:Vec<&'static str>,chaos:Vec<(String,u64)>,stuck:f64,won:Option<f64>,towers:usize,used:std::collections::BTreeSet<String>,snaps:VecDeque<(f64,String)>}
thread_local!(static PLAYER:RefCell<Player> =RefCell::new(Player{
    tour:env("RRBTD6_COOP_TOUR").map(|v|v.split(',').filter_map(|s|{let (f,w)=s.trim().split_once(':')?;let (w,a)=w.split_once(':').unwrap_or((w,""));Some((tour_time(f)?,w.to_owned(),a.to_owned()))}).collect()),
    drawn:0.0,was_behind:false,drawn_shots:0,
    rng:Rng(env("RRBTD6_COOP_PLAY").and_then(|v|v.parse::<u64>().ok()).unwrap_or(1).wrapping_mul(0x9E37_79B9_7F4A_7C15)|1),
    steps:VecDeque::new(),next:0.0,scene:0,view:String::new(),frame:0,idle:0,select:false,shots:0,seen:Vec::new(),stuck:0.0,won:None,used:Default::default(),snaps:VecDeque::new(),
    chaos:env("RRBTD6_COOP_PLAY_CHAOS").unwrap_or_default().split(',').filter_map(|s|{let (k,f)=s.split_once('@')?;Some((k.trim().to_owned(),f.trim().parse().ok()?))}).collect(),
    towers:env("RRBTD6_COOP_PLAY_TOWERS").and_then(|v|v.parse().ok()).unwrap_or(16)}));

/// A tour step's time: a match frame, or "+<seconds>" after the step before (an end screen or a lost connection stops the frames).
const TOUR_CLOCK:u64=1<<40;
fn tour_time(s:&str)->Option<u64>{match s.strip_prefix('+'){Some(s)=>Some(TOUR_CLOCK+(s.parse::<f64>().ok()?*1000.0) as u64),None=>s.parse().ok()}}
fn tour_due(at:u64,frame:u64,since:f64)->bool{if at>=TOUR_CLOCK{since*1000.0>=(at-TOUR_CLOCK) as f64}else{at<=frame}}

/// After each drawn frame: the button and hotkey pressed in the next one. `view`: what is on screen,
/// "game" or a menu. Only once the match runs (`drive` has been called).
pub fn press(view:&str)->(Option<String>,Option<String>){
    if !on(){return (None,None);}
    PLAYER.with(|p|{
        let p=&mut *p.borrow_mut();let now=macroquad::prelude::get_time();
        if p.view.is_empty(){eprintln!("co-op play: code {}",option_env!("RRBTD6_CODE").unwrap_or("unknown"));}
        if p.view!=view{eprintln!("co-op play: {view} on screen, frame {}",p.frame);p.view=view.to_owned();p.stuck=now;}
        if p.frame==0{return (None,None);}
        if let Some(tour)=&mut p.tour{
            // (Actions wait for `drive`; the rest is done here, on any screen.)
            if !tour.front().is_some_and(|s|tour_due(s.0,p.frame,now-p.next)&&["shot","click","key"].contains(&s.1.as_str())){return (None,None);}
            let (_,what,arg)=tour.pop_front().unwrap();eprintln!("co-op tour: {what} {arg}, frame {}, {view}",p.frame);p.next=now;
            return match what.as_str(){
                "click"=>(Some(arg),None),"key"=>(None,Some(arg)),
                _=>{if let Some(path)=env("RRBTD6_AUTOTEST"){macroquad::prelude::get_screen_data().export_png(&format!("{path}.tour-{arg}.png"));}(None,None)}
            };
        }
        if view=="game"&&p.snaps.front().is_some_and(|s|s.0<=now)&&let Some((_,n))=p.snaps.pop_front()&&let Some(path)=env("RRBTD6_AUTOTEST"){
            macroquad::prelude::get_screen_data().export_png(&format!("{path}.used-{n}.png"));
        }
        if p.steps.is_empty(){
            let losing=env("RRBTD6_COOP_PLAY_LOSE").is_some();
            if view=="game"{
                if now<p.next{return (None,None);}
                // Each kind of visit in turn, then at random.
                let scene=if p.scene<SCENES.len(){p.scene}else{p.rng.below(SCENES.len())};p.scene+=1;
                p.steps=SCENES[scene].iter().cloned().collect();
            }else if view.starts_with("Coop")&&!losing{return (None,None);} // (`pick` answers those.)
            else if now-p.stuck>6.0{
                // A menu nobody closes (the end screens): its buttons, one after the other.
                p.steps=[Shot("stuck"),Click("NextButton/NextButton"),Click("Buttons/NextButton"),Click("FreeplayButton"),Click("ContinueBtn"),Click("ContinueButton"),Click("RetryButton"),Click("Buttons/ConfirmButton"),Click("Back/Back"),Click("AnimatedObject/Cancel")].into_iter().map(|s|(1.5,s)).collect();
            }else{return (None,None);}
            p.next=now+p.steps[0].0;
        }
        if now<p.next{return (None,None);}
        let Some((_,step))=p.steps.pop_front()else{return (None,None)};
        p.next=now+p.steps.front().map_or(1.0+3.0*p.rng.unit() as f64,|s|s.0);
        if p.steps.is_empty(){p.stuck=now;}
        match step{
            Key(k)=>{return (None,Some(k.to_owned()));}
            Click(n)=>{return (Some(n.to_owned()),None);}
            Select=>p.select=true,
            Shot(n)=>if p.seen.iter().filter(|s|**s==n).count()<3{
                p.seen.push(n);p.shots+=1;
                if let Some(path)=env("RRBTD6_AUTOTEST"){macroquad::prelude::get_screen_data().export_png(&format!("{path}.play{:02}-{n}.png",p.shots));}
            },
        }
        (None,None)
    })
}

/// Each drawn frame of a running match: what this player sends now, and the tower selected.
pub fn drive(g:&mut Game,replica:&Replica,me:u8,players:&[u8],behind:bool,selected:&mut Option<usize>)->(Vec<Action>,Option<Command>){
    PLAYER.with(|p|{
        let p=&mut *p.borrow_mut();let mut out=Vec::new();
        // (What tools/coop_soak/roster.py fails a match on: a picture that stood still, and a shop price that isn't the one charged,
        // away from any Monkey Village.)
        let now=macroquad::prelude::get_time();
        if p.drawn>0.0&&now-p.drawn>2.0&&!p.was_behind&&p.shots==p.drawn_shots{eprintln!("co-op play: HANG {:.1} s before frame {}",now-p.drawn,replica.frame);}
        (p.drawn,p.drawn_shots,p.was_behind)=(now,p.shots,behind); // (Behind before it: one that hung is behind after it.)
        let own:Vec<usize>=g.towers.iter().enumerate().filter(|(_,t)|t.sub.is_none()&&replica.owns(me,t.id)).map(|(i,_)|i).collect();
        if std::mem::take(&mut p.select)&&!own.is_empty(){*selected=Some(own[p.rng.below(own.len())]);}
        if replica.frame==p.frame{return (out,None);}
        p.idle=if g.round_active{0}else{p.idle+replica.frame.saturating_sub(p.frame)};p.frame=replica.frame;
        // (roster.py: a player's presses still count after a reconnect.)
        if replica.frame%50==0{eprintln!("co-op play: TAKEN {} by frame {}",replica.taken(me),replica.frame);}
        if behind{return (out,None);}
        if let Some(tour)=&mut p.tour{
            while tour.front().is_some_and(|s|tour_due(s.0,replica.frame,macroquad::prelude::get_time()-p.next)&&!["shot","click","key"].contains(&s.1.as_str())){
                let (_,what,arg)=tour.pop_front().unwrap();let n=arg.parse::<usize>().unwrap_or(0);eprintln!("co-op tour: {what} {arg}, frame {}",replica.frame);p.next=macroquad::prelude::get_time();
                match what.as_str(){
                    "place"=>if let Some(def)=g.tower_defs.iter().position(|d|d.0==arg)&&let Some(a)=place_near_track(&mut p.rng,g,def,&arg){out.push(a);},
                    "up"=>if let Some(&t)=own.last(){out.push(Action::Upgrade{tower:g.towers[t].id,path:n as u8});},
                    "mine"=>*selected=own.get(n).copied(),
                    "theirs"=>*selected=g.towers.iter().enumerate().filter(|(_,t)|t.sub.is_none()&&!replica.owns(me,t.id)).map(|(i,_)|i).nth(n),
                    "none"=>*selected=None,
                    "start"=>out.push(Action::StartRound),"speed"=>out.push(Action::Speed{value:n as u8}),
                    "crash"=>std::process::exit(3),
                    "drop"=>return (out,Some(Command::DropConnection)),
                    _=>eprintln!("co-op tour: no such step {what}"),
                }
            }
            return (out,None);
        }
        if replica.frame%100==1{
            for i in 0..g.shop.len(){
                let Some(def)=g.tower_defs.iter().position(|d|d.0==g.shop[i].id)else{continue};
                let (shown,charged)=(g.shop_cost(def),g.place_cost_after(def,[-4000.0,-4000.0],0));
                if shown!=charged{eprintln!("co-op play: PRICE {} shows {shown}, costs {charged}, frame {}",g.shop[i].id,replica.frame);}
            }
        }
        if p.view!="game"&&let Some(i)=p.chaos.iter().position(|c|c.1<=replica.frame){
            let (what,_)=p.chaos.remove(i);
            eprintln!("co-op play: {what} at frame {}, round {}, with {} open",replica.frame,g.round+1,p.view);
            if what=="crash"{std::process::exit(3);}
            return (out,Some(Command::DropConnection));
        }
        if replica.frame%1000==0{eprintln!("co-op play: frame {} round {} towers {} bloons {} lives {:.0} paragons {}",replica.frame,g.round+1,g.towers.len(),g.bloons.len(),g.lives,g.towers.iter().filter(|t|t.paragon.is_some()).count());}
        if let Some(kinds)=cast(){
            // (What went off or was reached for the first time: the log, and a picture half a second later.)
            let mut news=Vec::new();
            for &t in own.iter().filter(|&&t|in_cast(g,replica,me,kinds,t)){
                let tw=&g.towers[t];let kind=&g.tower_defs[tw.def].0;
                if tw.paragon.is_some(){news.push(format!("{kind}-paragon"));}
                if tw.tiers[0]>=10&&!kinds.contains(kind){news.push(format!("{kind}-level{}",if tw.tiers[0]>=20{20}else{10}));}
                let level=if tw.paragon.is_some(){"paragon"}else if tw.tiers[0]>=20{"20"}else if tw.tiers[0]>=10{"10"}else{""};
                if !level.is_empty()&&(tw.paragon.is_some()||!kinds.contains(kind)){for (name,cd) in &tw.ability_cd{if *cd>0.0{news.push(format!("{kind}-{level}-{name}"));}}}
            }
            for n in news{if p.used.insert(n.clone()){
                eprintln!("co-op play: first {n}, frame {}, round {}",replica.frame,g.round+1);
                p.snaps.push_back((macroquad::prelude::get_time()+0.5,n.replace(|c:char|!c.is_ascii_alphanumeric()&&c!='-',"_")));
            }}
        }
        if env("RRBTD6_COOP_PLAY_LOSE").is_some()&&(g.game_over||g.won){return (out,None);}
        if g.won&&!replica.freeplay_confirmed.get(me as usize).copied().unwrap_or(false){
            // (The end screen: both its pages get a picture before this player goes on.)
            let now=macroquad::prelude::get_time();
            if p.won.is_none(){
                eprintln!("co-op play: won, frame {}, round {}",replica.frame,g.round+1);
                p.won=Some(now);p.next=now+1.0;
                // (The pause screen, if up, holds the end screen back.)
                p.steps=[(1.0,Click("ContinueBtn")),(9.0,Shot("won")),(2.0,Click("NextButton/NextButton")),(4.0,Shot("won-next"))].into_iter().collect();
            }
            if p.won.is_some_and(|t|now<t+25.0){return (out,None);}
        }
        if me==players.iter().copied().min().unwrap_or(0){
            if p.idle>40&&!g.won&&!g.game_over{p.idle=0;out.push(Action::StartRound);}
            if replica.frame%200==0&&replica.speed!=3{out.push(Action::Speed{value:3});}
        }
        if !wrath().is_empty()&&!g.game_over{
            g.coop_project_cash(me);
            if let Some(a)=wrath_step(&mut p.rng,g,replica,&own){out.push(a);return (out,None);}
        }
        if let Some(kinds)=cast()&&!g.game_over&&p.rng.below(100)<25{
            g.coop_project_cash(me);
            if let Some(a)=cast_step(&mut p.rng,g,replica,me,&own,kinds){out.push(a);return (out,None);}
        }
        if p.rng.below(100)<20&&let Some(a)=pick(&mut p.rng,g,replica,me,players,Want{paragons:cast().is_none(),powers:g.powers_rule!=rrbtd6_coop::POWERS_OFF,instas:g.powers_rule==rrbtd6_coop::POWERS_INSTAS||env("RRBTD6_COOP_PLAY_INSTAS").is_some(),knowledge:true}){
            let kinds=env("RRBTD6_COOP_PLAY_KINDS").and_then(|v|v.parse().ok()).unwrap_or(TOWERS.len());
            let skip=matches!(&a,Action::Place{kind,..} if own.len()>=p.towers||TOWERS.iter().skip(kinds).any(|k|k==kind)&&!PARAGONS.contains(&kind.as_str()));
            // (The cast's own towers are cast_step's.)
            let kept=match &a{Action::Sell{tower}|Action::Upgrade{tower,..}|Action::Paragon{tower,..}=>cast().is_some_and(|k|g.towers.iter().position(|t|t.id==*tower).is_some_and(|t|in_cast(g,replica,me,k,t)))
                    ||!wrath().is_empty()&&g.towers.iter().find(|t|t.id==*tower).is_some_and(|t|wrath_kind(&g.tower_defs[t.def].0)),
                Action::Place{kind,..}=>cast().is_some_and(|k|k.contains(kind))||wrath_kind(kind),_=>false};
            if !skip&&!kept{out.push(a);}
        }
        (out,None)
    })
}
