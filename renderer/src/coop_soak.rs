//! Headless co-op soak client (tests only, ignored by default): a real `rrbtd6_coop::Client` and the
//! real simulation (`coop_game::Replica`), with no window. Several of these on different machines
//! (Windows, macOS, Linux) play one long match of random actions, each writing every frame's state
//! digest to `<dir>/digests.log`, so `tools/coop_soak/compare.py` can find the first frame where two
//! platforms' simulations part. The transport's own desync check also runs (a resync is logged).
//!
//! Run: `cargo test --release -p btd6-game coop_soak::soak -- --ignored --nocapture` with
//!   SOAK_ROLE    host | join | rejoin (rejoin: the ticket saved in SOAK_DIR by an earlier run)
//!   SOAK_DIR     this client's folder (invite.txt, ticket.json, digests.log, events.log, result.json)
//!   SOAK_INVITE  join: the invite (else SOAK_DIR/invite.txt, waited for)
//!   SOAK_ROOT    the game data folder (default ../local_extracted)
//!   SOAK_PLAYERS host: players to wait for (2-4)    SOAK_FRAMES  frames to play (default 3000)
//!   SOAK_SEED    this client's action seed           SOAK_RATE    host: frames per second at speed 1 (default 10, the game's)
//!   SOAK_MAP     host: the map's id (default Tutorial) SOAK_CASH   host: starting cash (a room mod; default none)
//!   SOAK_ACTIONS actions per 100 frames (default 20)  SOAK_RELAY  relay-only connections when set
//!   SOAK_PARAGON each player works towards a Paragon of its own kind (any value; default off)
//!   SOAK_INSTAS  as SOAK_POWERS, with Insta Monkeys too (their rule on, and the players place any)
//!   SOAK_POWERS  host: the room's Powers rule on (else off), and every player with it set uses random
//!                Powers      SOAK_KNOWLEDGE  host: the rule on: every item for everyone
//!                (game/game_mk_all.json; build it with tools/assets/build_mk.py)
//!   SOAK_BOSS    a boss event in the match, as single-player starts one: family:rounds, e.g.
//!                Bloonarius:40,80,100 (every client the same; the room itself has no boss mode yet)
//!   SOAK_STILL   frames without a new round before the client fails (default 3000): a standing match
//!                proves nothing      SOAK_MOD  host: a mod.json the room has     SOAK_SLOW   a rejoined player's extra milliseconds per frame
//!   SOAK_HERO    shifts which hero each player takes  SOAK_LIVES  host: starting lives (a room mod)
//!   SOAK_PLATFORM the build's platform for the join check (default "soak-any": every system joins
//!                every other, the cross-platform case the soak exists to test)
//!   SOAK_CHAOS   comma list: drop@F (network drop, rejoin), crash@F (exit 3 with the ticket saved:
//!                rerun as rejoin), quit@F (leave for good), freeze@F:S (stop reading for S seconds)
//! The output folder's files are the only ones written.
use crate::coop_game::Replica;
use crate::coop_play::{pick,Rng,Want};
use crate::game::Game;
use rrbtd6_coop::{Client,Command,Event,Frame,Invite,MatchStart,Options,Settings,Ticket,STEPS_PER_FRAME};
use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path,PathBuf};
use std::time::{Duration,Instant};

fn env(name:&str)->Option<String>{std::env::var(name).ok().filter(|v|!v.is_empty())}
fn env_num<T:std::str::FromStr>(name:&str,default:T)->T{env(name).and_then(|v|v.parse().ok()).unwrap_or(default)}

pub(crate) const HEROES:&[&str]=&["Quincy","Gwendolin","ObynGreenfoot","StrikerJones","CaptainChurchill","Benjamin","Ezili","PatFusty","Adora","AdmiralBrickell","Etienne","Sauda","Psi","Geraldo","Corvus","Rosalia","Silas","DanDMonke"];

#[derive(Clone)]
enum Chaos{Drop(u64),Crash(u64),Quit(u64),Freeze(u64,u64)}
fn chaos()->Vec<Chaos>{
    env("SOAK_CHAOS").unwrap_or_default().split(',').filter_map(|s|{
        let (k,v)=s.trim().split_once('@')?;
        Some(match k{
            "drop"=>Chaos::Drop(v.parse().ok()?),"crash"=>Chaos::Crash(v.parse().ok()?),"quit"=>Chaos::Quit(v.parse().ok()?),
            "freeze"=>{let (f,s)=v.split_once(':')?;Chaos::Freeze(f.parse().ok()?,s.parse().ok()?)},
            _=>return None,
        })
    }).collect()
}

struct Log{events:std::fs::File,digests:std::io::BufWriter<std::fs::File>,start:Instant}
impl Log{
    fn new(dir:&Path,append:bool)->Self{
        let open=|name:&str|std::fs::OpenOptions::new().create(true).append(append).write(true).truncate(!append).open(dir.join(name)).expect("log file");
        Self{events:open("events.log"),digests:std::io::BufWriter::new(open("digests.log")),start:Instant::now()}
    }
    fn event(&mut self,text:&str){
        let line=format!("{:9.3} {text}",self.start.elapsed().as_secs_f64());
        println!("{line}");let _=writeln!(self.events,"{line}");
    }
}

/// The match's game, as main.rs builds a co-op match's (the room's mode, mods and players; no
/// local profile; Monkey Knowledge all or none, as the room's rule says).
pub(crate) fn build_game(root:&Path,setup:&MatchStart,me:u8)->Result<(Game,Replica),String>{
    let file=if setup.room.settings.knowledge==rrbtd6_coop::KNOWLEDGE_ALL{"game_mk_all.json"}else{"game.json"};
    let json=std::fs::read_to_string(root.join("game").join(file)).map_err(|e|format!("{file}: {e}"))?;
    let hero=setup.room.players.iter().find(|p|p.slot==me).map(|p|p.profile.hero.clone()).filter(|h|!h.is_empty());
    let shared=crate::modding::room_json(&json,&setup.room.mods)?;
    let mut data=crate::game_data_with(root,shared.as_deref().unwrap_or(&json),None,&crate::frontend::room_map_key(root,&setup.room.settings.map),false,false);
    let s=&setup.room.settings;
    if let Some(e)=&data.map_error{return Err(format!("map {}: {e}",s.map));}
    data.mode=s.custom_mode.clone().or_else(||crate::frontend::coop_menu::mode_name(s.difficulty,s.mode)).unwrap_or_else(||["Easy","Medium","Hard"][s.difficulty.min(2) as usize].to_owned());
    data.challenge=s.challenge.clone();
    let mut g=Game::new(data);
    // (The room's rules' boss, as main.rs: without it a boss room's recorded match couldn't be played again.)
    if let Some(b)=s.challenge.as_ref().and_then(|c|crate::boss_event::from_rules(root,c)){g.set_boss_game(Some(b));}
    if let Some(h)=&hero{g.coop_local_hero(h);}
    g.apply_fast_track(false,setup.room.players.len());
    g.apply_double_cash(false,[false;4]);
    g.freeplay_seed=setup.seed;
    if let Some(b)=env("SOAK_BOSS"){
        let (family,rounds)=b.split_once(':').ok_or("SOAK_BOSS: family:rounds")?;
        let spawn_rounds:Vec<i32>=rounds.split(',').filter_map(|r|r.parse().ok()).collect();
        let tiers=crate::boss_logic::load(root);
        if spawn_rounds.is_empty()||!tiers.keys().any(|k|k.starts_with(family)){return Err(format!("SOAK_BOSS: no boss {b}"));}
        // (As the event's rules, whose last boss comes at 120 of 140: only the bosses well before the end
        // round count towards the win, and a won boss match has no freeplay: it stands still.)
        g.end_round=g.end_round.max(spawn_rounds.iter().max().map_or(0,|&r|r.max(0) as usize+20));
        g.boss_game=Some(crate::game::BossGame{family:family.into(),spawn_rounds,tiers:std::sync::Arc::new(tiers),
            curves:std::sync::Arc::new(crate::boss_logic::load_curves(root)),minions:std::sync::Arc::new(crate::boss_logic::load_minions(root)),..Default::default()});
    }
    let slots:Vec<u8>=setup.room.players.iter().map(|p|p.slot).collect();
    let mut replica=Replica::new(slots.clone())?;replica.prepare(&mut g)?;
    for p in &setup.room.players{if g.heroes.iter().any(|h|h.id==p.profile.hero){replica.heroes[p.slot as usize]=Some(p.profile.hero.clone());}}
    g.powers_rule=s.powers;
    if s.powers!=rrbtd6_coop::POWERS_OFF{
        let j:std::collections::BTreeMap<String,serde_json::Value>=std::fs::read(root.join("game").join("powers.json")).map_err(|e|e.to_string())
            .and_then(|b|serde_json::from_slice(&b).map_err(|e|format!("powers.json: {e}")))?;
        replica.powers=j.into_iter().map(|(id,v)|(id,v["behaviors"].clone())).collect();
    }
    let division=crate::frontend::coop_menu::division_name(s.division).unwrap_or("FreeForAll");
    if let Ok(j)=std::fs::read(root.join("game").join("coop_areas.json")).map_err(|e|e.to_string()).and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).map_err(|e|e.to_string()))
        && let Ok(a)=crate::game::coop_areas::CoopAreas::load(&j,division,&slots){g.coop_areas=Some(a);}
    replica.start=Some(Box::new(g.clone()));
    Ok((g,replica))
}

#[test]
#[ignore = "a co-op soak client: run by tools/coop_soak (needs game data and other players)"]
fn soak(){
    // SOAK_LOG=iroh=debug: the network's own log, with times.
    if let Some(filter)=env("SOAK_LOG"){tracing_subscriber::fmt().with_env_filter(filter).with_ansi(false).with_writer(std::io::stderr).init();}
    if let Err(e)=run(){panic!("soak failed: {e}");}
}

/// One player of the co-op soak test (host, join or rejoin), set up by the SOAK_ variables.
fn run()->Result<(),String>{
    let role=env("SOAK_ROLE").ok_or("SOAK_ROLE (host / join / rejoin)")?;
    let dir=PathBuf::from(env("SOAK_DIR").ok_or("SOAK_DIR")?);std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let root=env("SOAK_ROOT").map(PathBuf::from).unwrap_or_else(||PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted")));
    let target=env_num("SOAK_FRAMES",3000u64);let players_wanted=env_num("SOAK_PLAYERS",2usize).clamp(2,4);
    // The round and since when it runs; what the frames since the last report cost (steps, digests, count).
    let (mut still,still_limit,slow)=((usize::MAX,0u64),env_num("SOAK_STILL",3000u64),env_num("SOAK_SLOW",0u64));
    let (mut cost,mut came)=((Duration::ZERO,Duration::ZERO,0u32),Instant::now());
    let rate=env_num("SOAK_RATE",10.0f64);let per100=env_num("SOAK_ACTIONS",20usize);
    let mut rng=Rng(env_num("SOAK_SEED",1u64).wrapping_mul(0x9E3779B97F4A7C15)|1);
    let want=Want{paragons:env("SOAK_PARAGON").is_some(),powers:env("SOAK_POWERS").is_some(),instas:env("SOAK_INSTAS").is_some(),knowledge:env("SOAK_KNOWLEDGE").is_some()};
    let mut log=Log::new(&dir,role=="rejoin");
    let chaos=chaos();
    let mut options=Options::new(format!("Soak {role} {}",std::env::consts::OS),"rrbtd6-private-coop-1");
    options.room_codes=false;
    options.force_relay=env("SOAK_RELAY").is_some();
    for name in ["game.json","powers.json","bosses.json","boss_minions.json","anim_curves.json","coop_areas.json"]{options.identity_files.push(root.join("game").join(name));}
    options.build=rrbtd6_coop::Build{app:env!("RRBTD6_VERSION").into(),commit:format!("dev-{}",crate::saved_state::LAYOUT),btd6:"58.2".into(),platform:env("SOAK_PLATFORM").unwrap_or_else(||"soak-any".into())};
    log.event(&format!("START role={role} os={} arch={} relay={} frames={target}",std::env::consts::OS,std::env::consts::ARCH,options.force_relay));
    let client=match role.as_str(){
        "host"=>{let mut s=Settings::default();s.map=env("SOAK_MAP").unwrap_or_else(||"Tutorial".into());s.difficulty=1;
            s.knowledge=if env("SOAK_KNOWLEDGE").is_some(){rrbtd6_coop::KNOWLEDGE_ALL}else{rrbtd6_coop::KNOWLEDGE_OFF};
            s.powers=if env("SOAK_INSTAS").is_some(){rrbtd6_coop::POWERS_INSTAS}else if env("SOAK_POWERS").is_some(){rrbtd6_coop::POWERS_ON}else{rrbtd6_coop::POWERS_OFF};Client::host(options,s)},
        "join"=>{
            let invite=match env("SOAK_INVITE"){Some(i)=>i,None=>{
                let deadline=Instant::now()+Duration::from_secs(120);
                loop{if let Ok(s)=std::fs::read_to_string(dir.join("invite.txt"))&&!s.trim().is_empty(){break s;}if Instant::now()>deadline{return Err("no invite".into());}std::thread::sleep(Duration::from_millis(200));}
            }};
            Client::join(options,Invite::parse(&invite)?)
        },
        "rejoin"=>{
            let ticket:Ticket=serde_json::from_str(&std::fs::read_to_string(dir.join("ticket.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            Client::rejoin(options,ticket)?
        },
        other=>return Err(format!("unknown role {other}")),
    };
    let mut inputs:Option<std::io::BufWriter<std::fs::File>>=None;
    let mut hosting=role=="host";let mut me=0u8;let mut configured=false;let mut started=false;
    let mut game:Option<(Game,Replica)>=None;let mut frames:VecDeque<Frame>=VecDeque::new();
    let mut states=crate::coop_game::States::default();
    let mut running=false;let mut sequence=0u64;let mut players:Vec<u8>=Vec::new();
    let mut advance_acc=0.0f64;let mut last=Instant::now();let mut resyncs=0u32;let mut errors=0u32;
    let mut ticket:Option<Ticket>=None;let mut done_at:Option<Instant>=None;let mut fired=vec![false;chaos.len()];
    let mut max_backlog=0usize;let (mut sent,mut picked_none,mut framed,mut accepted)=(0u64,0u64,0u64,0u64);let mut last_report=Instant::now();let mut away:Vec<u8>=Vec::new();
    let began=Instant::now();let deadline=Duration::from_secs(env_num("SOAK_TIMEOUT",3600u64));
    loop{
        if began.elapsed()>deadline{return Err("soak timed out".into());}
        for event in client.poll(){
            match event{
                Event::Hosting{invite}=>{std::fs::write(dir.join("invite.txt"),&invite).map_err(|e|e.to_string())?;log.event(&format!("INVITE {invite}"));},
                Event::Joined{slot}=>{me=slot;log.event(&format!("JOINED slot={slot}"));
                    let profile=rrbtd6_coop::PlayerProfile{hero:HEROES[(slot as usize*5+3+env_num("SOAK_HERO",0usize))%HEROES.len()].into(),level:1,..Default::default()};
                    client.send(Command::Profile(profile)).map_err(|e|ended(&client,&mut log,e))?;},
                Event::Room(room)=>{
                    players=room.players.iter().map(|p|p.slot).collect();
                    if hosting&&!started{
                        if room.players.len()==players_wanted&&!configured{
                            let set:Vec<String>=[("cash","SOAK_CASH"),("lives","SOAK_LIVES")].iter().filter_map(|(k,e)|env(e).map(|v|format!(r#"{{"op":"set","path":"/modes/Medium/{k}","value":{v}}}"#))).collect();
                            let mut mods=Vec::new();
                            // SOAK_MOD: a built mod.json the room has (a mod without art files).
                            if let Some(path)=env("SOAK_MOD"){let value:serde_json::Value=serde_json::from_slice(&std::fs::read(&path).map_err(|e|format!("{path}: {e}"))?).map_err(|e|e.to_string())?;
                                // (Compact, as the lobby sends it.)
                                mods.push(rrbtd6_coop::ModPackage::new(value.to_string())?);}
                            if !set.is_empty(){
                                let body=format!(r#"{{"api_version":1,"id":"soak-cash","name":"Soak cash","version":"1","content":[{}]}}"#,set.join(","));
                                mods.push(rrbtd6_coop::ModPackage::new(body)?);
                            }
                            if !mods.is_empty(){client.send(Command::Mods(mods)).map_err(|e|ended(&client,&mut log,e))?;}
                            configured=true;
                        }
                        if configured&&room.players.len()==players_wanted&&room.players.iter().filter(|p|p.slot!=me).all(|p|p.ready){
                            if !room.players.iter().any(|p|p.slot==me&&p.ready){client.send(Command::Ready(true)).map_err(|e|ended(&client,&mut log,e))?;}else{client.send(Command::Start).map_err(|e|ended(&client,&mut log,e))?;started=true;log.event("START MATCH");}
                        }
                    }else if !hosting&&!running&&!room.players.iter().any(|p|p.slot==me&&p.ready)&&room.players.len()>1{client.send(Command::Ready(true)).map_err(|e|ended(&client,&mut log,e))?;}
                },
                Event::Prepare(setup)=>{
                    let (g,replica)=build_game(&root,&setup,me)?;
                    let digest=replica.digest(&g);
                    log.event(&format!("PREPARE seed={} players={} digest={}",setup.seed,setup.room.players.len(),hex(&digest)));
                    client.send(Command::Loaded(digest)).map_err(|e|ended(&client,&mut log,e))?;states.ready(&replica);game=Some((g,replica));frames.clear();
                    let _=std::fs::write(dir.join("start.json"),serde_json::json!({"me":me,"setup":&setup}).to_string());
                    inputs=Some(std::io::BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(dir.join("frames.jsonl")).map_err(|e|e.to_string())?));
                },
                Event::Running=>{running=true;log.event("RUNNING");},
                Event::Frame(f)=>frames.push_back(f),
                Event::Resync{frame,history}=>{
                    resyncs+=1;log.event(&format!("RESYNC frame={frame} history={}",history.len()));
                    if let Some((g,r))=game.as_mut(){r.resync(g)?;states.rebuilt();}
                    frames=history.into();
                },
                Event::WantState{slot,known}=>{log.event(&format!("WANTSTATE slot={slot}"));states.want(slot,known);},
                Event::State{frame,bytes}=>{
                    if let Some((g,r))=game.as_mut(){
                        let (from,began)=(r.frame,Instant::now());let loaded=states.load(g,r,frame,&bytes);
                        log.event(&format!("STATE frame={frame} from={from} bytes={} loaded={loaded} ms={:.1}",bytes.len(),began.elapsed().as_secs_f64()*1e3));
                        if loaded{
                            // (The match's own record keeps every frame.)
                            while frames.front().is_some_and(|f|f.number<=frame){if let (Some(f),Some(w))=(frames.pop_front(),inputs.as_mut()){let _=writeln!(w,"{}",serde_json::to_string(&f).unwrap_or_default());}}
                            client.send(Command::Ack{frame,digest:r.digest(g)})?;
                        }
                    }
                },
                Event::Ticket(t)=>{if running{let _=std::fs::write(dir.join("ticket.json"),serde_json::to_string(&t).unwrap_or_default());}ticket=Some(t);},
                Event::Resumed{sequence:s}=>{sequence=s;log.event(&format!("RESUMED sequence={s}"));},
                Event::Host(h)=>{hosting=h;log.event(&format!("HOST {h}"));},
                Event::HostSlot(s)=>log.event(&format!("HOSTSLOT {s}")),
                Event::Away(s)=>{log.event(&format!("AWAY {s:?}"));away=s;},
                Event::Reconnecting(n)=>log.event(&format!("RECONNECTING {n}")),
                Event::Reconnected=>log.event("RECONNECTED"),
                Event::Relay(up)=>log.event(&format!("RELAY {up}")),
                Event::OverRelay(slots)=>log.event(&format!("OVER RELAY {slots:?}")),
                Event::Latency(_)|Event::PublicProfile{..}|Event::Asset{..}|Event::AssetProgress{..}|Event::Picture{..}|Event::RoomCode(_)=>{},
                Event::Error(e)=>{errors+=1;log.event(&format!("ERROR {e}"));if !running{return Err(e);}},
                Event::Disconnected(e)=>{
                    log.event(&format!("DISCONNECTED {e}"));
                    if done_at.is_some(){return finish(&dir,&mut log,&game,resyncs,errors,max_backlog,true);}
                    return Err(format!("disconnected: {e}"));
                },
            }
        }
        if running&&ticket.is_some()&&!dir.join("ticket.json").exists(){let _=std::fs::write(dir.join("ticket.json"),serde_json::to_string(&ticket).unwrap_or_default());}
        let now=Instant::now();let dt=now-last;last=now;
        let Some((g,replica))=game.as_mut()else{std::thread::sleep(Duration::from_millis(5));continue;};
        if !running{std::thread::sleep(Duration::from_millis(5));continue;}
        if hosting&&replica.frame<target{
            advance_acc+=dt.as_secs_f64().min(0.25)*rate*replica.speed.max(1) as f64;
            while advance_acc>=1.0{client.send(Command::Advance).map_err(|e|ended(&client,&mut log,e))?;advance_acc-=1.0;}
        }
        max_backlog=max_backlog.max(frames.len());
        // SOAK_NOSTATE: catch up by replaying only.
        if !hosting&&env("SOAK_NOSTATE").is_none()&&let Some(ask)=states.ask(replica,frames.len()){log.event(&format!("ASKSTATE frame={} backlog={}",replica.frame,frames.len()));client.send(ask)?;}
        macro_rules! serve{()=>{{
            let began=Instant::now();
            for c in states.serve(g,replica){if let Command::State{slot,frame,bytes}=&c{log.event(&format!("SENDSTATE slot={slot} frame={frame} bytes={}",bytes.len()));}client.send(c)?;}
            let ms=began.elapsed().as_secs_f64()*1e3;if ms>1.0{log.event(&format!("SERVE ms={ms:.1}"));}
        }}}
        serve!();
        // Play every frame that has arrived (a frame's six steps at once; the real client spreads them).
        let step_began=Instant::now();
        while step_began.elapsed()<Duration::from_millis(50){
            if !replica.active(){
                let Some(frame)=frames.pop_front()else{break};
                if let Some(w)=inputs.as_mut(){let _=writeln!(w,"{}",serde_json::to_string(&frame).unwrap_or_default());}
                let gap=came.elapsed();came=Instant::now();
                if gap>Duration::from_millis(500)&&replica.frame>0{log.event(&format!("PAUSE {:.1} s before frame {}",gap.as_secs_f64(),frame.number));}
                if role=="rejoin"&&slow>0{std::thread::sleep(Duration::from_millis(slow));}
                let results=replica.begin(g,&frame).map_err(|e|format!("frame {}: {e}",frame.number))?;
                for (input,ok) in frame.actions.iter().zip(results){if input.slot==me{framed+=1;accepted+=ok as u64;}
                    // (A run that must lose and go on says it did.)
                    if ok&&matches!(input.action,rrbtd6_coop::Action::Continue|rrbtd6_coop::Action::Restart){log.event(&format!("{:?} applied frame={} round={}",input.action,frame.number,g.round));}}
            }
            let t=Instant::now();
            for _ in 0..STEPS_PER_FRAME{
                if replica.step(g){
                    cost.0+=t.elapsed();let t=Instant::now();
                    let digest=replica.digest(g);
                    cost.1+=t.elapsed();cost.2+=1;
                    if g.round!=still.0||replica.frame<still.1{still=(g.round,replica.frame);}
                    if replica.frame-still.1>still_limit{
                        let why=format!("STANDSTILL: round {} since frame {} (won {}, lost {})",g.round,still.1,g.won,g.game_over);
                        log.event(&why);let _=log.digests.flush();return Err(why);
                    }
                    client.send(Command::Ack{frame:replica.frame,digest}).map_err(|e|ended(&client,&mut log,e))?;
                    let _=writeln!(log.digests,"{} {} r{} c{:.0} t{} b{}",replica.frame,hex(&digest),g.round,g.cash,g.towers.len(),g.bloons.len());
                    let f=replica.frame;
                    for (i,c) in chaos.iter().enumerate(){
                        if fired[i]{continue;}
                        match c{
                            Chaos::Drop(at) if *at==f=>{fired[i]=true;log.event(&format!("CHAOS drop at {f}"));client.send(Command::DropConnection).map_err(|e|ended(&client,&mut log,e))?;},
                            Chaos::Crash(at) if *at==f=>{
                                log.event(&format!("CHAOS crash at {f}"));let _=log.digests.flush();
                                let t=ticket.clone().ok_or("no ticket to crash with")?;
                                std::fs::write(dir.join("ticket.json"),serde_json::to_string(&t).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
                                std::process::exit(3);
                            },
                            Chaos::Quit(at) if *at==f=>{log.event(&format!("CHAOS quit at {f}"));let _=log.digests.flush();client.send(Command::Leave)?;std::thread::sleep(Duration::from_millis(500));std::process::exit(0);},
                            Chaos::Freeze(at,secs) if *at==f=>{fired[i]=true;log.event(&format!("CHAOS freeze {secs}s at {f}"));std::thread::sleep(Duration::from_secs(*secs));last=Instant::now();},
                            _=>{},
                        }
                    }
                    // This player's actions, from its own view, as a player clicks.
                    if !away.contains(&me)&&replica.frame<target&&rng.below(100)<per100{
                        match pick(&mut rng,g,replica,me,&players,want){
                            Some(action)=>{sequence+=1;sent+=1;client.send(Command::Input{sequence,action}).map_err(|e|ended(&client,&mut log,e))?;},
                            None=>picked_none+=1,
                        }
                    }
                    break;
                }
            }
        }
        if last_report.elapsed()>Duration::from_secs(30){
            last_report=Instant::now();if let Some(w)=inputs.as_mut(){let _=w.flush();}
            log.event(&format!("PROGRESS frame={} round={} towers={} bloons={} backlog={} lives={} paragons={} heroes={} powers={:?} unlocks={} boss={:?} sent={sent} none={picked_none} framed={framed} accepted={accepted} step_ms={:.2} digest_ms={:.2}",replica.frame,g.round,g.towers.len(),g.bloons.len(),frames.len(),g.lives,g.towers.iter().filter(|t|t.paragon.is_some()).count(),
                g.towers.iter().filter(|t|t.sub.is_none()&&g.heroes.iter().any(|h|h.id==g.tower_defs[t.def].0)).count(),replica.powers_count,g.towers.iter().filter(|t|t.unlocked_from.is_some()).count(),g.boss_status(),
                cost.0.as_secs_f64()*1e3/cost.2.max(1) as f64,cost.1.as_secs_f64()*1e3/cost.2.max(1) as f64));
            cost=Default::default();
            let _=log.digests.flush();
        }
        if replica.frame>=target&&done_at.is_none(){done_at=Some(Instant::now());log.event(&format!("DONE frame={} sent={sent} none={picked_none} framed={framed} accepted={accepted}",replica.frame));}
        if done_at.is_some_and(|t|t.elapsed()>Duration::from_secs(if hosting{8}else{2})){
            if !hosting{let _=client.send(Command::Leave);std::thread::sleep(Duration::from_millis(300));}
            return finish(&dir,&mut log,&game,resyncs,errors,max_backlog,true);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Plays a soak client's recorded match again offline (its start.json and frames.jsonl, in
/// SOAK_REPLAY), on this machine, writing every frame's digest to SOAK_OUT/digests.log; at each frame
/// of SOAK_DUMP (comma list) SOAK_OUT/trace_<frame>.txt lists every value the digest hashed, named
/// (two platforms' traces, diffed, name the first field that parts). SOAK_ROOT as for a client.
#[test]
#[ignore = "replays a co-op soak client's recorded match (tools/coop_soak/replay.sh)"]
fn replay(){
    if let Err(e)=replay_run(){panic!("replay failed: {e}");}
}

fn replay_run()->Result<(),String>{
    let src=PathBuf::from(env("SOAK_REPLAY").ok_or("SOAK_REPLAY")?);
    let out=PathBuf::from(env("SOAK_OUT").ok_or("SOAK_OUT")?);std::fs::create_dir_all(&out).map_err(|e|e.to_string())?;
    let root=env("SOAK_ROOT").map(PathBuf::from).unwrap_or_else(||PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted")));
    let dump:Vec<u64>=env("SOAK_DUMP").unwrap_or_default().split(',').filter_map(|v|v.trim().parse().ok()).collect();
    let start:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(src.join("start.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let me=start["me"].as_u64().unwrap_or(0) as u8;
    let setup:MatchStart=serde_json::from_value(start["setup"].clone()).map_err(|e|e.to_string())?;
    let me=env_num("SOAK_ME",me as u64) as u8;
    let (mut g,mut replica)=build_game(&root,&setup,me)?;
    // The proof of a saved state (saved_state.rs): SOAK_SNAP=<frame>,<frame> writes one at each;
    // SOAK_SNAP_LOAD=<file> starts from one, in a process that never played what came before.
    // SOAK_FULL=1: the hash of the whole state after every frame, in whole.log, equal in both.
    let snaps:Vec<u64>=env("SOAK_SNAP").unwrap_or_default().split(',').filter_map(|v|v.trim().parse().ok()).collect();
    let (load,full)=(env("SOAK_SNAP_LOAD"),env("SOAK_FULL").is_some());
    if let Some(other)=env("SOAK_SNAP_COMPARE").and_then(|v|v.parse().ok()){
        // The same start as another player builds it: only fields marked `local` may differ.
        let (og,or)=build_game(&root,&setup,other)?;
        let (a,b)=(crate::saved_state::known(&replica)?,crate::saved_state::known(&or)?);
        println!("PLAYERS {me} and {other}: {} and {} shared parts, same start: {}, differ in {:?}",a.len(),b.len(),a.hash==b.hash,rrbtd6_snap::differences(&g,&og,&a,&b));
    }
    // SOAK_PARTS=1: the start's shared parts, to diff between two processes.
    if env("SOAK_PARTS").is_some(){
        let k=crate::saved_state::known(&replica)?;
        std::fs::write(out.join("parts.txt"),k.parts.iter().enumerate().map(|(i,(n,h))|format!("{i} {n} {h}\n")).collect::<String>()).map_err(|e|e.to_string())?;
        std::fs::write(out.join("start.txt"),{let mut w=rrbtd6_snap::Writer::new(&k);w.marks=Some(Vec::new());rrbtd6_snap::Snap::put(&g,&mut w);
            let m=w.marks.take().unwrap_or_default();(0..m.len()).map(|i|format!("{} {}\n",m[i].0,blake3::hash(&w.out[m[i].1..m.get(i+1).map_or(w.out.len(),|n|n.1)]))).collect::<String>()}).map_err(|e|e.to_string())?;
    }
    let known=if full||load.is_some()||!snaps.is_empty(){
        let t=Instant::now();let k=crate::saved_state::known(&replica)?;
        println!("KNOWN {} shared parts, {:.0} ms, {}",k.len(),t.elapsed().as_secs_f64()*1e3,hex(&k.hash));Some(k)
    }else{None};
    // SOAK_SNAP_DIFF=<file>,<file>: which fields of two saved states differ.
    if let Some(files)=env("SOAK_SNAP_DIFF"){
        let mut two=Vec::new();
        for f in files.split(','){
            let (mut g,mut r)=build_game(&root,&setup,me)?;let known=crate::saved_state::known(&r)?;
            crate::saved_state::load(&std::fs::read(f).map_err(|e|format!("{f}: {e}"))?,&known,&mut g,&mut r)?;two.push((g,r,known));
        }
        if let [(ga,ra,ka),(gb,rb,kb)]=&two[..]{println!("DIFFER game {:?} replica {:?}",rrbtd6_snap::differences(ga,gb,ka,kb),rrbtd6_snap::differences(ra,rb,ka,kb));}
        return Ok(());
    }
    let mut whole=std::io::BufWriter::new(std::fs::File::create(out.join("whole.log")).map_err(|e|e.to_string())?);
    if let (Some(file),Some(known))=(&load,&known){
        let data=std::fs::read(file).map_err(|e|format!("{file}: {e}"))?;
        let t=Instant::now();crate::saved_state::load(&data,known,&mut g,&mut replica)?;
        println!("LOADED frame={} in {:.0} ms",replica.frame,t.elapsed().as_secs_f64()*1e3);
    }
    let mut frames=std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(src.join("frames.jsonl")).map_err(|e|e.to_string())?.lines(){
        if let Ok(f)=serde_json::from_str::<Frame>(line){frames.entry(f.number).or_insert(f);}
    }
    let last=env_num("SOAK_FRAMES",u64::MAX);
    let mut digests=std::io::BufWriter::new(std::fs::File::create(out.join("digests.log")).map_err(|e|e.to_string())?);
    let (mut played,mut hashed)=(Duration::ZERO,Duration::ZERO);
    // (The slowest frame since the last TIME line: its time, number and bloons.)
    let mut worst=(Duration::ZERO,0u64,0usize);
    for (n,frame) in frames{
        if n>last{break;}
        if n<=replica.frame{continue;}
        if n!=replica.frame+1{return Err(format!("frame {n} after {}: a gap in the recording",replica.frame));}
        let t=Instant::now();
        replica.begin(&mut g,&frame)?;
        while replica.active(){replica.step(&mut g);}
        let took=t.elapsed();played+=took;
        if took>worst.0{worst=(took,n,g.bloons.len());}
        if full&&let Some(known)=&known{
            let b=crate::saved_state::bytes(&g,&replica,known)?;
            let _=writeln!(whole,"{} {} {}",replica.frame,b.len(),hex(blake3::hash(&b).as_bytes()));
        }
        if snaps.contains(&replica.frame)&&let Some(known)=&known{
            let t=Instant::now();let copy=g.clone();let cloned=t.elapsed();
            let t=Instant::now();let b=crate::saved_state::bytes(&copy,&replica,known)?;let packed=t.elapsed();
            let t=Instant::now();let file=crate::saved_state::save(&copy,&replica,known)?;let saved=t.elapsed();
            println!("SNAP frame={} round={} towers={} bloons={} projectiles={} cooldowns={} boss={}: clone {:.1} ms, bytes {:.0} ms, with zstd {:.0} ms; {} kB, sent {} kB",replica.frame,g.round,g.towers.len(),g.bloons.len(),g.projectiles.len(),
                g.towers.iter().filter(|t|!t.ability_cd.is_empty()).count(),g.boss_game.is_some(),cloned.as_secs_f64()*1e3,packed.as_secs_f64()*1e3,saved.as_secs_f64()*1e3,b.len()>>10,file.len()>>10);
            std::fs::write(out.join(format!("snap_{}.bin",replica.frame)),file).map_err(|e|e.to_string())?;
            if env("SOAK_SNAP_FIELDS").is_some(){field_sizes(&g,known);}
        }
        let t=Instant::now();let digest=replica.digest(&g);hashed+=t.elapsed();
        if replica.frame.is_multiple_of(1000){
            println!("TIME to {}: a frame's six steps {:.2} ms, its digest {:.2} ms, round {}, {} towers, {} bloons",replica.frame,played.as_secs_f64(),hashed.as_secs_f64(),g.round,g.towers.len(),g.bloons.len());
            println!("WORST {:.2} ms, frame {}, {} bloons",worst.0.as_secs_f64()*1e3,worst.1,worst.2);
            (played,hashed)=Default::default();worst=Default::default();
        }
        let _=writeln!(digests,"{} {} r{} c{:.0} t{} b{}",replica.frame,hex(&digest),g.round,g.cash,g.towers.len(),g.bloons.len());
        if dump.contains(&replica.frame){
            let mut t=String::new();
            for (label,bytes) in g.coop_digest_trace(){t.push_str(label);t.push(' ');for b in bytes{t.push_str(&format!("{b:02x}"));}t.push('\n');}
            std::fs::write(out.join(format!("trace_{}.txt",replica.frame)),t).map_err(|e|e.to_string())?;
        }
    }
    let _=digests.flush();let _=whole.flush();
    println!("replayed to frame {} digest {}",replica.frame,hex(&replica.digest(&g)));
    println!("STATS {:?} players {:?}",g.stats,&g.coop_stats[..setup.room.players.len()]);
    Ok(())
}

/// The state's biggest fields.
fn field_sizes(g:&Game,known:&rrbtd6_snap::Known){
    let mut w=rrbtd6_snap::Writer::new(known);w.marks=Some(Vec::new());rrbtd6_snap::Snap::put(g,&mut w);
    let m=w.marks.take().unwrap_or_default();
    let mut sizes:Vec<_>=(0..m.len()).map(|i|(m.get(i+1).map_or(w.out.len(),|n|n.1)-m[i].1,m[i].0)).collect();
    sizes.sort_unstable_by(|a,b|b.cmp(a));
    for (n,name) in sizes.iter().take(12){println!("  {name} {} kB",n>>10);}
}

/// A send failed: the session's own last words (why its worker ended) are still in the events.
fn ended(client:&Client,log:&mut Log,error:String)->String{
    let since=Instant::now();while !client.is_closed()&&since.elapsed()<Duration::from_secs(4){std::thread::sleep(Duration::from_millis(20));}
    let mut why=error;
    for event in client.poll(){match event{
        Event::Error(e)=>{log.event(&format!("ERROR {e}"));why=e;},
        Event::Disconnected(e)=>{log.event(&format!("DISCONNECTED {e}"));why=e;},
        Event::Host(h)=>log.event(&format!("HOST {h}")),Event::HostSlot(h)=>log.event(&format!("HOSTSLOT {h}")),
        Event::Reconnected=>log.event("RECONNECTED"),Event::Reconnecting(n)=>log.event(&format!("RECONNECTING {n}")),
        Event::Resync{frame,..}=>log.event(&format!("RESYNC frame={frame}")),_=>{},
    }}
    let _=log.digests.flush();why
}

fn finish(dir:&Path,log:&mut Log,game:&Option<(Game,Replica)>,resyncs:u32,errors:u32,max_backlog:usize,ok:bool)->Result<(),String>{
    let _=log.digests.flush();
    let (frame,digest,round)=game.as_ref().map(|(g,r)|(r.frame,hex(&r.digest(g)),g.round)).unwrap_or_default();
    let body=serde_json::json!({"ok":ok,"frame":frame,"digest":digest,"round":round,"resyncs":resyncs,"errors":errors,"max_backlog":max_backlog,"os":std::env::consts::OS,"arch":std::env::consts::ARCH});
    log.event(&format!("RESULT {body}"));
    std::fs::write(dir.join("result.json"),body.to_string()).map_err(|e|e.to_string())
}

fn hex(d:&[u8;32])->String{d.iter().take(12).map(|b|format!("{b:02x}")).collect()}

/// The soak's lists are written by hand: every tower and hero of the game's data belongs on them (four were missing until
/// 2026-12-28, and one had a name the data doesn't know).
#[test]
#[cfg_attr(not(rrbtd6_game_data),ignore="needs local_extracted/game/game.json (run setup)")]
fn every_tower_and_hero_can_come_up(){
    let text=std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted/game/game.json")).expect("game.json");
    let j:serde_json::Value=serde_json::from_str(&text).unwrap();
    let mut data:Vec<&str>=j["tower_tiers"].as_object().unwrap().keys().map(|k|k.as_str()).collect();
    let mut lists:Vec<&str>=crate::coop_play::TOWERS.iter().chain(HEROES).copied().collect();
    data.sort();
    lists.sort();
    assert_eq!(lists,data);
    // The other hand-written lists: hotkeys, Paragons, bosses.
    let sorted=|mut v:Vec<String>|{v.sort();v};
    let own=|v:&[&str]|sorted(v.iter().map(|s|s.to_string()).collect());
    let shop=j["shop"].as_array().unwrap().iter().filter_map(|s|s["id"].as_str()).filter(|id|crate::coop_play::TOWERS.contains(id)||!HEROES.contains(id)).map(str::to_owned).collect();
    assert_eq!(sorted(crate::keybinds::TOWER_DEFAULTS.iter().map(|t|t.0.to_owned()).collect()),sorted(shop),"hotkeys");
    let paragons=j["tower_tiers"].as_object().unwrap().iter().filter(|(_,t)|!t["paragon"].is_null()).map(|(k,_)|k.clone()).collect();
    assert_eq!(own(crate::coop_play::PARAGONS),sorted(paragons),"Paragons");
    // (A boss is the bloon "<family>Elite5"; its parts and the minions with tiers of their own aren't bosses.)
    let families=&crate::boss_event::BOSS_TYPES;
    let bosses=j["bloons"].as_object().unwrap().keys().filter_map(|k|k.strip_suffix("Elite5"))
        .filter(|k|families.iter().all(|b|b==k||!k.starts_with(b))&&!["MiniLych","Tombstone","DreadRockBloon"].contains(k)).map(str::to_owned).collect();
    assert_eq!(own(families),sorted(bosses),"bosses");
}
