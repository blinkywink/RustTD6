//! UI-owned connection lifetime. No sockets, hashing or relay lookups on render frames.
use rrbtd6_coop::{Ticket,Client,Command,Event,Invite,Options,Room,Settings,Action,Frame,MatchStart,PlayerProfile};
use std::path::Path;

#[derive(Default)]
pub(super) struct Session{
    offer:RejoinOffer,
    client:Option<Client>,pub room:Option<Room>,pub slot:Option<u8>,pub invite:Option<String>,
    /// The room's short code (rusttd6.com/join/<code>), once listed.
    pub room_code:Option<String>,
    /// The lobby code box: when the code was last copied (its tick shows a second,
    /// CopyLobbyCodeAsync), and the eye toggle's hidden code (saved in settings.json, as the game's
    /// profile flag; read once).
    pub copied_at:Option<f64>,code_hidden:Option<bool>,
    pub status:String,pub error:bool,pub host:bool,pub revision:u64,ready_revision:u64,pub latency:Option<u32>,
    /// When a round trip last took longer than LOW_CONNECTION_MS.
    pub slow_at:Option<std::time::Instant>,
    /// This player is rejoining after a dropped connection.
    pub reconnecting:bool,
    /// Hosting while the relay service hasn't answered (Event::Relay): the room is open, but no one
    /// can find it over the internet yet.
    pub relay_waiting:bool,
    /// The slots whose connection goes through the relay service (Event::OverRelay).
    pub over_relay:Vec<u8>,
    /// A lobby message for the player (an OK popup): the host left the room and another player
    /// hosts it now (an intended difference: the game's lobby closes). Taken by the menu.
    pub notice:Option<String>,
    /// Said in a popup while the room stays open (a mod that can't come along, one still to download).
    pub room_note:Option<String>,
    /// Host: why the mods chosen for the room can't be used (none of them are in it; no start until others are chosen).
    mods_failed:Option<String>,
    mods_since:Option<std::time::Instant>,
    /// The lobby's host before a handover (name, network address, how many room mods), until the
    /// room after it arrives.
    handover:Option<(String,String,usize)>,
    /// Started this session via Rejoin Co-op (cold rejoin into an in-progress match).
    pub rejoining:bool,
    pub prepared:Option<MatchStart>,pub running:bool,pub frames:std::collections::VecDeque<Frame>,sequence:u64,
    start_requested:bool,test_readied:bool,
    mod_job:Option<std::sync::mpsc::Receiver<Result<(Vec<rrbtd6_coop::ModPackage>,rrbtd6_coop::AssetStore),String>>>,
    /// A guest's room mod art still downloading (bytes done, total).
    pub fetching:Option<(u64,u64)>,
    mod_next:Option<(std::path::PathBuf,Vec<String>)>,
    /// The data folder (where the hero and the local profile live) and what was last sent of
    /// this player's profile (PlayerProfile), checked once a second.
    root:Option<std::path::PathBuf>,profile_sent:Option<PlayerProfile>,profile_checked:f64,
    /// Custom profile pictures (rrbtd6_coop::pictures) already handed to the connection to serve,
    /// and when the missing ones were last asked for.
    pics_known:std::collections::HashSet<String>,pics_asked:f64,
    /// The room's public profiles by slot (opened from the lobby's player info), and this
    /// player's as last sent and when it was last made.
    pub public_profiles:std::collections::HashMap<u8,serde_json::Value>,
    /// The hosting player's slot (another after a host takeover).
    pub host_slot:u8,public_sent:Option<String>,public_checked:f64,
    /// Mods picked before creating the room (Create Match (Mods)), sent when it opens.
    pub queued_mods:Vec<String>,
    /// The Custom match's own mod setting values (Challenge::mod_settings): baked into the room's
    /// mods the host sends (room_packages_with), never saved as the player's own.
    pub match_mod_settings:std::collections::BTreeMap<String,std::collections::BTreeMap<String,f64>>,
    /// This room's rejoin ticket (saved to TICKET_FILE once its match runs), and the players away.
    ticket:Option<Ticket>,pub away:Vec<u8>,
    /// Out of sync with the host at this frame: the game is to be rebuilt as the match began
    /// before the next frame is played (taken by `take_resync`); and whether its replay is still
    /// catching up (for the status line).
    resync:Option<u64>,resyncing:bool,
    /// Both this player and another went on with the match, and the other's goes on: said once this game is rebuilt from it.
    follows:bool,pub followed:bool,
    /// Players asking for this game's state, and the host's state for this one (coop_game::States).
    pub states_wanted:Vec<(u8,[u8;32])>,pub state:Option<(u64,Vec<u8>)>,
    /// Players who went out of the match for good, as their frames arrive (slot, removed by the
    /// others rather than left): UiCoopManager.PlayerLeftGame / PlayerRemovedFromGame. Not during a
    /// catch-up replay. And every player's name seen in this room (a player gone from it still has one).
    pub departures:Vec<(u8,bool)>,pub names:std::collections::HashMap<u8,String>,
}
/// The saved way back into the last co-op match (rrbtd6_coop::Ticket), in the data folder.
const TICKET_FILE:&str="coop-rejoin.json";
/// ConnectionConfig.Latency.MaxAllowed 58.2 (.ctor @0x1816ae610): a longer round trip raises LatencyWarningEvent (OnOwnLatencyUpdated @0x1816a9ed0).
const LOW_CONNECTION_MS:u32=2000;
#[derive(Default)]
struct RejoinOffer{
    pending:Option<(Ticket,Client,std::sync::mpsc::Receiver<bool>)>,
    live:Option<(Ticket,std::time::Instant)>,
    next:Option<std::time::Instant>,
    social:bool,
}

impl Session{
    /// A ticket alone says nothing about the host. Check once on Home, on entering
    /// Social and periodically while an offer is visible. Leave offline tickets
    /// intact so a temporary relay outage doesn't cost someone their seat.
    pub fn can_rejoin(&mut self,root:&Path,social:bool)->bool{
        use std::time::{Duration,Instant};
        if self.active(){self.offer=Default::default();return false;}
        let now=Instant::now();
        let offer=&mut self.offer;
        // (The data files a room needs checked are read ahead here: Create Match then shows its code without that wait.)
        if social&&!offer.social{offer.next=None;rrbtd6_coop::identity::warm(Self::identity_files(root));}
        offer.social=social;
        if offer.pending.as_ref().is_some_and(|(_,client,_)|client.is_closed()){
            let (ticket,_,result)=offer.pending.take().unwrap();
            offer.live=(result.try_recv()==Ok(true)&&Self::saved_ticket(root).as_ref()==Some(&ticket)).then_some((ticket,now));
            offer.next=Some(now+Duration::from_secs(if offer.live.is_some(){10}else{60}));
        }
        if offer.live.as_ref().is_some_and(|(_,at)|now.duration_since(*at)>=Duration::from_secs(16)){
            offer.live=None;
        }
        if offer.pending.is_none()&&offer.next.is_none_or(|at|now>=at){
            offer.next=Some(now+Duration::from_secs(60));
            let Some(ticket)=Self::saved_ticket(root) else{offer.live=None;return false};
            if offer.live.as_ref().is_some_and(|(old,_)|old!=&ticket){offer.live=None;}
            if let Ok((worker,result))=Client::check_rejoin(Self::options(root),ticket.clone()){
                offer.pending=Some((ticket,worker,result));
            }
        }
        offer.live.is_some()
    }
    pub fn clear_offer(&mut self){self.offer=Default::default();}

    fn identity_files(root:&Path)->Vec<std::path::PathBuf>{
        ["game.json","powers.json","bosses.json","boss_minions.json","anim_curves.json","coop_areas.json"].iter().map(|name|root.join("game").join(name)).collect()
    }
    fn options(root:&Path)->Options{
        let mut options=Options::new(crate::local_profile::get(root).name,"rrbtd6-private-coop-1");
        options.build=Self::build(root);
        options.mods_dir=Some(crate::modding::directory(root));
        // What the simulation loads (hashed canonically on the worker: rrbtd6_coop::identity).
        options.identity_files=Self::identity_files(root);
        options.force_relay=std::env::var_os("RRBTD6_COOP_RELAY_ONLY").is_some();
        options.port=Self::port(root);options
    }
    /// The fixed port of Settings > Fixed Co-op Port (Advanced) (0: off).
    fn port(root:&Path)->u16{
        let settings:serde_json::Value=std::fs::read(crate::settings_path(&root.to_path_buf())).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default();
        port_setting(&settings)
    }
    /// This copy's versions: RustTD6's, its release build (version.json beside the install, when
    /// it is this version's), the BTD6 version its data was read from, and the system.
    fn build(root:&Path)->rrbtd6_coop::Build{
        let json=|path:std::path::PathBuf|std::fs::read(path).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).unwrap_or_default();
        let app=env!("RRBTD6_VERSION").to_owned();
        let release=json(root.parent().unwrap_or(root).join("version.json"));
        let commit=if release["version"].as_str()==Some(app.as_str()){release["commit"].as_str().unwrap_or_default().to_owned()}
            // (Not a release: two such builds whose states differ don't play together, crate::saved_state.)
            else{format!("dev-{}",crate::saved_state::LAYOUT)};
        // The hosted data pack's BTD6 version when setup applied one (tools/data_pack.py): its data,
        // not the player's own BTD6 build, is what the simulation runs, so two players on different
        // BTD6 builds with the same pack can play together.
        let hosted=json(root.join("hosted_data_applied.json"));
        let btd6=hosted["btd6"].as_str().filter(|v|!v.is_empty()).map(str::to_owned)
            .unwrap_or_else(||json(root.join("game_version.json"))["version"].as_str().unwrap_or_default().to_owned());
        rrbtd6_coop::Build{app,commit,btd6,platform:format!("{}-{}",std::env::consts::OS,std::env::consts::ARCH)}
    }
    pub fn active(&self)->bool{self.client.is_some()}
    pub fn code_hidden(&self)->bool{self.code_hidden.unwrap_or(false)}
    /// The eye toggle (CoopLobbyScreen.OnToggleYourLobbyCodeVisibility): hide or show the code.
    pub fn toggle_code_hidden(&mut self,root:&Path){
        let hidden=!self.code_hidden_saved(root);self.code_hidden=Some(hidden);
        let path=crate::settings_path(&root);
        let mut v:serde_json::Value=std::fs::read(&path).ok().and_then(|b|serde_json::from_slice(&b).ok()).filter(serde_json::Value::is_object).unwrap_or_else(||serde_json::json!({}));
        v["coop_code_hidden"]=serde_json::Value::Bool(hidden);
        // (In one step, as every other settings save: a write cut short keeps the old file.)
        let _=crate::settings_recovery::write(&path,&v);
    }
    fn code_hidden_saved(&mut self,root:&Path)->bool{
        *self.code_hidden.get_or_insert_with(||std::fs::read(crate::settings_path(&root)).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v|v["coop_code_hidden"].as_bool()).unwrap_or(false))
    }
    /// Reads the saved eye toggle once.
    pub fn load_code_hidden(&mut self,root:&Path){let _=self.code_hidden_saved(root);}
    /// The saved rejoin ticket of the last co-op match this player was in, if any.
    pub fn saved_ticket(root:&Path)->Option<Ticket>{
        // (A damaged ticket is moved aside by load_json: no rejoin is offered, the game goes on.)
        crate::save_file::load_json(&root.join(TICKET_FILE))
    }
    /// That match is over for this player (left on purpose, ended, or can't be rejoined).
    /// The running match's ticket, saved.
    pub fn keep_ticket(&self){
        if let (true,Some(root),Some(ticket))=(self.running,&self.root,&self.ticket){
            let _=crate::save_file::write_json(&root.join(TICKET_FILE),ticket);
        }
    }
    pub fn forget_ticket(root:&Path){let _=std::fs::remove_file(root.join(TICKET_FILE));}
    /// Back into the saved match (Rejoin Co-op): it replays from its start, then goes on live.
    pub fn rejoin(&mut self,root:&Path)->bool{
        let Some(ticket)=Self::saved_ticket(root) else{return false};
        if !self.offer.live.as_ref().is_some_and(|(live,_)|live==&ticket){return false;}
        self.leave();self.root=Some(root.to_owned());self.invite=Some(ticket.invite.clone());
        self.rejoining=true;
        self.status="Rejoining...".into();self.error=false;
        match Client::rejoin(Self::options(root),ticket){
            Ok(client)=>{self.client=Some(client);self.revision+=1;true},
            Err(e)=>{self.status=e;self.error=true;Self::forget_ticket(root);false},
        }
    }
    /// Back into this match from its saved ticket at once, without the host check first (the
    /// in-match Disconnected popup's Rejoin, CoopDisconnectedPopup.OnRejoinClicked): the match
    /// stopped by itself, so its ticket stays while this connection goes.
    pub fn rejoin_now(&mut self,root:&Path)->bool{
        let Some(ticket)=Self::saved_ticket(root) else{return false};
        self.running=false;self.leave();self.root=Some(root.to_owned());self.invite=Some(ticket.invite.clone());
        self.rejoining=true;
        self.status="Rejoining...".into();self.error=false;
        match Client::rejoin(Self::options(root),ticket){
            Ok(client)=>{self.client=Some(client);self.revision+=1;true},
            Err(e)=>{self.status=e;self.error=true;false},
        }
    }
    pub fn host_or_update(&mut self,root:&Path,settings:Settings){
        if self.active()&&self.host{self.send(Command::Settings(settings));return;}
        let mut queued=std::mem::take(&mut self.queued_mods);
        // (Local playtesting: RRBTD6_COOP_MODS=a,b puts these installed mods in the new room.)
        if queued.is_empty()&& let Ok(ids)=std::env::var("RRBTD6_COOP_MODS"){queued=ids.split(',').filter(|s|!s.is_empty()).map(str::to_owned).collect();}
        self.leave();self.root=Some(root.to_owned());self.host=true;self.status="Opening private room...".into();self.error=false;
        self.client=Some(Client::host(Self::options(root),settings));self.revision+=1;
        if !queued.is_empty(){self.select_mods(root,queued);}
        // SPIKE debug: RRBTD6_COOP_TEST_MODS=a,b: the playtest host's room mods, from the mods
        // folder with their files (RRBTD6_COOP_TEST_MANIFEST sends none, so no Wasm module).
        if std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()
            && let Ok(ids)=std::env::var("RRBTD6_COOP_TEST_MODS"){self.select_mods(root,ids.split(',').map(str::to_owned).collect());}
        if std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()
            && let Some(path)=std::env::var_os("RRBTD6_COOP_TEST_MANIFEST"){
                let (tx,rx)=std::sync::mpsc::sync_channel(1);self.mod_job=Some(rx);let root=root.to_owned();
                std::thread::spawn(move||{let result=(||{
                    let bytes=std::fs::read(path).map_err(|e|e.to_string())?;
                    let manifest=crate::modding::Manifest::parse(&bytes)?;
                    let package=rrbtd6_coop::ModPackage::new(serde_json::to_string(&manifest).map_err(|e|e.to_string())?)?;
                    let source=std::fs::read_to_string(root.join("game/game.json")).map_err(|e|e.to_string())?;
                    crate::modding::room_json(&source,std::slice::from_ref(&package))?;Ok((vec![package],rrbtd6_coop::AssetStore::new()))
                })();let _=tx.send(result);});
            }

    }
    /// Joins a room by its invite, short code or link.
    pub fn join(&mut self,root:&Path,code:&str)->bool{
        if let Some(short)=rrbtd6_coop::codes::normalize(code){
            self.leave();self.root=Some(root.to_owned());self.room_code=Some(short.clone());self.status="Connecting to private room...".into();self.error=false;
            self.client=Some(Client::join_code(Self::options(root),short));self.revision+=1;return true;
        }
        let invite=match Invite::parse(code){Ok(i)=>i,Err(_)=>{self.status="That isn't a room code. Enter the 8-character code, or paste the host's invite.".into();self.error=true;return false;}};
        self.leave();self.root=Some(root.to_owned());self.invite=Some(invite.encode());self.status="Connecting to private room...".into();self.error=false;
        self.client=Some(Client::join(Self::options(root),invite));self.revision+=1;true
    }
    /// Out of the match without leaving it (a room link joined mid-match): as closing the game, it
    /// can be rejoined from the Co-op screen.
    pub fn suspend(&mut self){
        if let Some(client)=self.client.take(){client.suspend();}
        self.running=false;self.leave();
    }
    /// The lobby's host as the room last showed it (slot 0 before the match): name, network
    /// address, how many room mods.
    fn lobby_host(&self)->Option<(String,String,usize)>{
        let room=self.room.as_ref()?;let host=room.players.iter().find(|p|p.slot==0)?;
        Some((host.name.clone(),host.endpoint.clone(),room.mods.len()))
    }
    pub fn leave(&mut self){
        self.clear_offer();
        // Leaving a running match on purpose ends it for this player (ConfirmQuitCoopMessage: no
        // rejoining it after); a host's match goes on with another player hosting.
        if self.running&& let Some(root)=&self.root{Self::forget_ticket(root);}
        self.ticket=None;self.away.clear();self.departures.clear();self.names.clear();self.public_profiles.clear();self.public_sent=None;self.public_checked=0.0;
        self.client=None;self.room=None;self.slot=None;self.invite=None;self.room_code=None;self.host=false;self.relay_waiting=false;self.over_relay.clear();
        self.error=false;self.status.clear();self.latency=None;self.slow_at=None;self.revision+=1;self.notice=None;self.room_note=None;self.mods_failed=None;self.handover=None;
        self.prepared=None;self.running=false;self.frames.clear();self.sequence=0;self.rejoining=false;
        self.start_requested=false;self.test_readied=false;self.mod_job=None;self.mod_next=None;
        self.profile_sent=None;self.fetching=None;self.pics_known.clear();self.pics_asked=0.0;
    }
    /// Hands the connection these cached pictures to serve (once each).
    fn share_pictures(&mut self,root:&Path,digests:&[&String]){
        let mut files=rrbtd6_coop::AssetStore::new();
        for d in digests.iter().filter(|d|!d.is_empty()&&!self.pics_known.contains(**d)){
            if let Some(bytes)=rrbtd6_coop::pictures::cache_get(root,d){files.insert((*d).clone(),std::sync::Arc::new(bytes));}
        }
        if files.is_empty(){return;}
        self.pics_known.extend(files.keys().cloned());self.send(Command::Pictures(files));
    }
    /// The other players' custom pictures: the cached ones are loaded (and offered to the room, the host
    /// serving them on to the guests), the missing ones asked for every few seconds until they arrive.
    fn sync_pictures(&mut self,now:f64){
        let (Some(root),Some(room)) = (self.root.clone(),self.room.clone()) else{return};
        if now-self.pics_asked<2.0{return;}
        self.pics_asked=now;
        let listed:Vec<(u8,String)>=room.players.iter().flat_map(|p|[&p.profile.avatar_pic,&p.profile.banner_pic].into_iter().filter(|d|!d.is_empty()).map(|d|(p.slot,d.clone()))).collect();
        let mut wanted=Vec::new();
        for (slot,digest) in &listed{
            if rrbtd6_coop::pictures::cache_path(&root,digest).is_some(){crate::custom_picture::register(&root,digest);self.share_pictures(&root,&[digest]);}
            else if Some(*slot)!=self.slot{wanted.push((*slot,digest.clone()));}
        }
        if !wanted.is_empty(){self.send(Command::FetchPictures(wanted));}
        let keep:Vec<String>=listed.into_iter().map(|(_,d)|d).collect();
        rrbtd6_coop::pictures::cache_prune(&root,&keep);
    }
    pub fn send(&mut self,command:Command){
        if let Some(client)=&self.client&& let Err(e)=client.send(command){let why=Self::why_closed(client,e);self.status=why;self.error=true;self.revision+=1;}
    }
    /// A send failed: the connection's last word, a moment after it closed, says why. "Connection is busy or closed" was all an
    /// owner's log had of a match that broke for the other player (2026-12-29).
    fn why_closed(client:&Client,error:String)->String{
        std::thread::sleep(std::time::Duration::from_millis(20));
        client.poll().filter_map(|event|match event{Event::Error(e)|Event::Disconnected(e)=>Some(e),_=>None}).last().unwrap_or(error)
    }
    pub fn select_mods(&mut self,root:&Path,ids:Vec<String>){
        if !self.host||!self.active(){return;}
        self.mod_next=Some((root.to_owned(),ids));self.status="Validating room mods...".into();self.error=false;self.mods_failed=None;self.mods_since=Some(std::time::Instant::now());self.revision+=1;
        self.start_mod_job();
    }
    fn start_mod_job(&mut self){
        if self.mod_job.is_some(){return;}
        if let Some((root,ids))=self.mod_next.take(){
            let (tx,rx)=std::sync::mpsc::sync_channel(1);self.mod_job=Some(rx);
            let per_match=self.match_mod_settings.clone();
            std::thread::spawn(move||{let _=tx.send(crate::modding::room_packages_with(&root,&ids,&crate::modding::match_overrides(&crate::modding::overrides(&root),&per_match)));});
        }
    }
    /// Guest: download the room mods' art this player doesn't have yet.
    pub fn fetch_mods(&mut self){
        let (Some(root),Some(room))=(self.root.clone(),self.room.clone()) else{return};
        match crate::coop_mods_popup::ModsPopup::download(&root,&room.mods){
            Ok(files) if !files.is_empty()=>{self.fetching=Some((0,files.iter().map(|f|f.size).sum()));self.send(Command::Fetch(files));},
            Ok(_)=>{},
            Err(e)=>self.room_note=Some(e),
        }
    }
    /// Host: the room's mods have been worked on for over a second (a big BTD6 mod with others takes a while).
    pub fn preparing_mods(&self)->bool{self.mod_job.is_some()&&self.mods_since.is_some_and(|t|t.elapsed().as_secs_f32()>1.0)}
    pub fn ready(&mut self){
        if self.mod_job.is_some(){return;}
        if self.mods_failed.is_some(){self.room_note=self.mods_failed.clone();return;}
        // A guest plays only with every room mod file in place.
        if !self.host
            && let (Some(root),Some(room))=(&self.root,&self.room)
                && !crate::coop_mods_popup::ModsPopup::missing(root,&room.mods).is_empty(){
                    self.room_note=Some(crate::lang::ours("Download the room's mods first"));return;
                }
        // Ready once, with someone to play with (the game's Ready button: inactive alone, and after
        // it's pressed); the match starts once everyone is (poll).
        if let (Some(slot),Some(room))=(self.slot,&self.room){
            let ready=room.players.iter().find(|p|p.slot==slot).is_some_and(|p|p.ready);
            if !ready&&room.players.len()>1{self.send(Command::Ready(true));}
        }
    }
    /// A guest's part of Ready: in the game only the host presses it (CoopLobbyScreen.UpdateButtonStates @0x180d6f730 takes the
    /// button from the others). Ours tells the host by itself, once this game has the room's mods and map.
    pub fn guest_ready(&mut self,map_here:bool){
        if self.host||self.error||self.running||self.prepared.is_some()||!map_here||self.ready_revision==self.revision{return;}
        let Some((root,room))=self.root.as_ref().zip(self.room.as_ref()) else{return};
        if room.players.len()<2||!crate::coop_mods_popup::ModsPopup::missing(root,&room.mods).is_empty(){return;}
        self.ready_revision=self.revision;self.ready();
    }
    pub fn sequence(&self)->u64{self.sequence}
    pub fn input(&mut self,action:Action){
        if !self.running||self.error{return;}
        // (The host refuses an odd one, and every later press would wait behind its number for good.)
        if !action.valid(){eprintln!("co-op: an action the match doesn't take, left out: {action:?}");return;}
        if let Some(client)=&self.client{
            let sequence=self.sequence+1;
            match client.send(Command::Input{sequence,action}){Ok(())=>self.sequence=sequence,Err(e)=>{
                self.status=Self::why_closed(client,e);self.error=true;self.revision+=1;
            }}
        }
    }
    /// The frame this player went out of sync at, once: the game is rebuilt before frames go on.
    pub fn take_resync(&mut self)->Option<u64>{self.resync.take()}
    /// Takes the co-op client's new messages and the finished mod transfers and acts on them.
    pub fn poll(&mut self){
        if let Some(result)=self.mod_job.as_ref().and_then(|rx|match rx.try_recv(){Ok(v)=>Some(v),Err(std::sync::mpsc::TryRecvError::Disconnected)=>Some(Err("Mod validation worker stopped".into())),Err(_)=>None}) {
            self.mod_job=None;
            if self.mod_next.is_some(){self.start_mod_job();}
            else{match result{Ok((packages,store))=>{self.send(Command::Assets(store));self.send(Command::Mods(packages));},Err(error)=>{
                eprintln!("co-op room mods: {error}");
                let error:String=error.chars().take(300).collect();
                let text=format!("{}\n\n{error}",crate::lang::ours("These mods can't be used in this room. Choose others with the Mods button."));
                // (A room without the mods the host asked for never starts.)
                self.send(Command::Mods(Vec::new()));
                self.status="Connected".into();self.room_note=Some(text.clone());self.mods_failed=Some(text);self.revision+=1;
            }}}
        }
        let events:Vec<_>=self.client.as_ref().map(|c|c.poll().collect()).unwrap_or_default();
        let events=test_lag(events);
        for event in events{
            match event{
                Event::Hosting{invite}=>{
                    if let Some(path)=std::env::var_os("RRBTD6_COOP_INVITE_OUT"){let _=std::fs::write(path,&invite);}
                    self.invite=Some(invite);
                },
                Event::RoomCode(code)=>{self.room_code=Some(code);},
                Event::Relay(up)=>{self.relay_waiting=!up;self.revision+=1;},
                Event::OverRelay(slots)=>{if self.over_relay!=slots{self.over_relay=slots;self.revision+=1;}},
                Event::Joined{slot}=>{self.slot=Some(slot);self.status="Connected".into();self.error=false;},
                Event::Room(room)=>{
                    if let Some((old,endpoint,mods))=self.handover.take(){
                        if let Some(text)=handover_notice(&old,&endpoint,mods,&room,self.host){self.notice=Some(text);}
                    }
                    for p in &room.players{self.names.insert(p.slot,p.name.clone());}
                    if let Some(sound)=self.room.as_ref().filter(|_|!self.running).and_then(|old|lobby_sound(old,&room)){crate::ui_sound::play(sound,1.0,"CoopLobbyScreen.Players");}
                    self.room=Some(room);self.status="Connected".into();self.error=false;
                },
                Event::Error(e)=>{self.status=e;if !self.running{self.error=true;}},
                Event::Disconnected(e)=>{
                    // The host says this slot is gone: nothing left to rejoin.
                    if e.contains("unable to rejoin")&& let Some(root)=&self.root{Self::forget_ticket(root);}
                    self.client=None;self.slot=None;self.room=None;self.invite=None;self.status=e;self.error=true;self.reconnecting=false;self.away.clear();
                },
                Event::Latency(ms)=>{self.latency=Some(ms);if ms>LOW_CONNECTION_MS{self.slow_at=Some(std::time::Instant::now());}continue;},
                // A dropped connection mid-match: rejoining (the match waits), then back.
                // (Before the match: the host left the room and it moves to another player.)
                Event::Reconnecting(n)=>{
                    if !self.running&&self.handover.is_none(){self.handover=self.lobby_host();}
                    self.status=crate::lang::ours_fmt("Reconnecting... ({0})",&[&n]);self.error=false;self.reconnecting=true;
                },
                Event::Reconnected=>{self.status=if self.running{"Private co-op: individual wallets"}else{"Connected"}.into();self.error=false;self.reconnecting=false;},
                Event::Prepare(setup)=>{crate::coop_play::log_input(&setup);self.prepared=Some(setup);self.status="Loading private co-op...".into();},
                Event::Running=>{
                    self.running=true;self.status="Private co-op: individual wallets".into();
                    // From now this match can be rejoined after closing the game.
                    self.keep_ticket();
                },
                Event::HostSlot(slot)=>{self.host_slot=slot;continue;},
                Event::PublicProfile{slot,data}=>{
                    if let Ok(v)=serde_json::from_str::<serde_json::Value>(&data)&& v.is_object(){self.public_profiles.insert(slot,v);}
                    continue;
                },
                Event::Ticket(t)=>{
                    // (Saved again while the match runs: another player may host it now.)
                    if self.running&& let Some(root)=&self.root{let _=crate::save_file::write_json(&root.join(TICKET_FILE),&t);}
                    self.ticket=Some(t);continue;
                },
                // The host left or crashed: this player hosts the match now (host takeover); or this
                // host lost everyone and joined the player who took over.
                Event::Host(hosting)=>{
                    if hosting&&!self.running&&self.handover.is_none(){self.handover=self.lobby_host();}
                    self.host=hosting;self.reconnecting=false;self.status=if self.running{"Private co-op: individual wallets"}else{"Connected"}.into();self.error=false;
                },
                // Rejoined: this player's inputs go on from the last one the host has.
                Event::Resumed{sequence}=>{self.sequence=sequence;continue;},
                Event::Away(slots)=>{self.away=slots;},
                Event::Frame(frame)=>{
                    if !self.resyncing&&self.frames.len()<=2*rrbtd6_coop::IN_FLIGHT{
                        let removed:Vec<u8>=frame.actions.iter().filter_map(|i|match i.action{Action::Remove{slot}=>Some(slot),_=>None}).collect();
                        for input in frame.actions.iter().filter(|i|i.action==Action::Leave){self.departures.push((input.slot,removed.contains(&input.slot)));}
                    }
                    self.frames.push_back(frame);
                },
                // Every frame of the match so far, to replay on a game rebuilt as it began (the
                // frames queued are among them).
                Event::Resync{frame,history}=>{
                    // (Without frames: not out of sync, another player's match instead of this one's. transport.rs `rebase`.)
                    self.follows|=history.is_empty();
                    self.frames=history.into();self.state=None;self.resync=Some(frame);self.resyncing=true;
                    self.status=crate::lang::ours_fmt("Out of sync with the host at frame {0}: catching up",&[&frame]);self.error=false;
                },
                // A player catching up asks for this game's state; the host's state for this one.
                Event::WantState{slot,known}=>{self.states_wanted.push((slot,known));continue;},
                Event::State{frame,bytes}=>{self.state=Some((frame,bytes));continue;},
                Event::Asset{digest,bytes}=>{
                    if let (Some(root),Some(room))=(&self.root,&self.room)
                        && let Err(e)=crate::coop_mods_popup::ModsPopup::save(root,&room.mods,&digest,&bytes){self.room_note=Some(e);}
                },
                // Another player's custom picture (or this one's, came back): kept by hash, then a sprite.
                Event::Picture{digest,bytes}=>{
                    if let Some(root)=&self.root
                        && rrbtd6_coop::pictures::cache_put(root,&bytes).is_ok(){crate::custom_picture::register(root,&digest);self.pics_known.insert(digest);}
                },
                Event::AssetProgress{done,total}=>{
                    self.fetching=(done<total).then_some((done,total));
                    self.status=if done<total{crate::lang::ours_fmt("Downloading mod files... {0}%",&[&(done.saturating_mul(100)/total.max(1))])}else{"Connected".into()};
                },
            }
            self.revision+=1;
        }
        if self.resyncing&&self.resync.is_none()&&self.frames.len()<=2*rrbtd6_coop::IN_FLIGHT{
            self.resyncing=false;self.status="Private co-op: individual wallets".into();self.revision+=1;
            if std::mem::take(&mut self.follows)&&self.slot!=Some(self.host_slot){self.followed=true;}
        }
        // This player's lobby profile: the hero picked (settings.json "hero"), the local profile's
        // avatar, banner and rank.
        let now=macroquad::time::get_time();
        if self.slot.is_some()&&self.room.is_some(){self.sync_pictures(now);}
        if self.slot.is_some()&&self.room.is_some()&&self.prepared.is_none()&&now-self.profile_checked>=1.0{
            self.profile_checked=now;
            if let Some(root)=self.root.clone(){
                let local=crate::local_profile::get(&root);
                let settings=std::fs::read(crate::settings_path(&root)).ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).unwrap_or_default();
                let hero=crate::chosen_hero(&root).unwrap_or_default();
                let adv=crate::advanced::Advanced::load(&settings);
                let (medal,medals)=crate::local_profile::coop_medal(&local);
                let skin=settings["hero_skins"][&hero].as_str().map(str::to_owned).unwrap_or_default();
                let mut profile=PlayerProfile{hero,skin,avatar:local.avatar.clone(),banner:local.banner.clone(),level:crate::local_profile::rank_display(&local,crate::local_profile::ranks_or_empty()).0,medal,medals,
                    trophies:crate::trophy_cosmetics::shared_item_ids(&root),
                    // (PlayerInfo.requestedMods: the acquired knowledge, for the whole match.)
                    knowledge:local.knowledge.iter().cloned().collect(),
                    // (A custom avatar / banner in use: its hash, for the others to fetch.)
                    avatar_pic:own_picture(&local.avatar,&local.custom_avatar),banner_pic:own_picture(&local.banner,&local.custom_banner),
                    double_cash:adv.double_cash_enabled,fast_track:adv.fast_track_enabled};
                let refused=profile.keep_valid();
                if self.profile_sent.as_ref()!=Some(&profile){
                    if !refused.is_empty(){eprintln!("co-op: left out of this player's profile: {refused:?}");}
                    self.share_pictures(&root,&[&profile.avatar_pic,&profile.banner_pic]);
                    self.send(Command::Profile(profile.clone()));self.profile_sent=Some(profile);
                }
                // The public profile: on joining, then every ten seconds if it changed.
                if self.public_sent.is_none()||now-self.public_checked>=10.0{
                    self.public_checked=now;
                    let public=super::account_preview::public_profile(&crate::local_profile::preview(&root)).to_string();
                    if public.len()<=rrbtd6_coop::MAX_PUBLIC_PROFILE&&self.public_sent.as_ref()!=Some(&public){
                        self.send(Command::PublicProfile(public.clone()));self.public_sent=Some(public);
                    }
                }
            }
        }
        if self.client.as_ref().is_some_and(Client::is_closed){
            // Why it stopped (a host's refusal, a lost connection) was sent just before: read it
            // rather than a bare "Connection closed".
            let last:Vec<_>=self.client.as_ref().map(|c|c.poll().collect()).unwrap_or_default();
            for event in last{if let Event::Error(e)|Event::Disconnected(e)=event{self.status=e;self.error=true;}}
            self.client=None;self.room=None;self.slot=None;self.invite=None;
            if !self.error{self.status="Connection closed".into();self.error=true;}
            self.revision+=1;
        }
        if std::env::var_os("RRBTD6_COOP_PLAYTEST").is_some()&&self.mod_job.is_none()&&!self.error&&self.prepared.is_none()&&!self.running{
            let players=std::env::var("RRBTD6_COOP_TEST_PLAYERS").ok().and_then(|s|s.parse::<usize>().ok()).unwrap_or(2).clamp(2,4);
            if self.room.as_ref().is_some_and(|r|r.players.len()==players)
                && !self.test_readied{self.ready();self.test_readied=true;}
        }
        // Everyone ready (two or more): the host starts the match (CoopLobbyScreen.CountdownToGame).
        if self.host&&!self.start_requested&&self.prepared.is_none()&&!self.running&&!self.error
            &&self.room.as_ref().is_some_and(|r|r.players.len()>1&&r.players.iter().all(|p|p.ready)){
            self.send(Command::Start);self.start_requested=true;
        }
    }
}
/// The hash of a custom picture when `name` (the avatar or banner in use) is it, else none.
fn own_picture(name:&str,digest:&str)->String{
    if !digest.is_empty()&&rrbtd6_coop::pictures::sprite_name(digest)==name{digest.to_owned()}else{String::new()}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn the_rejoin_ticket_is_saved_in_one_step_and_a_damaged_one_offers_no_rejoin(){
        use crate::save_file::tests::{folder,DAMAGE};
        let root=folder("ticket");
        let ticket=Ticket{invite:"invite".into(),slot:2,key:"key".into(),secret:String::new(),direct:Vec::new(),hosts:vec!["a".into(),"b".into()]};
        crate::save_file::write_json(&root.join(TICKET_FILE),&ticket).unwrap();
        assert_eq!(Session::saved_ticket(&root),Some(ticket));
        for damage in DAMAGE{
            std::fs::write(root.join(TICKET_FILE),damage).unwrap();
            assert_eq!(Session::saved_ticket(&root),None);
            assert_eq!(Session::saved_ticket(&root),None,"asked again: still nothing, no panic");
        }
        Session::forget_ticket(&root);
        assert_eq!(Session::saved_ticket(&root),None);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_match_that_stops_by_itself_keeps_its_ticket_and_leaving_on_purpose_forgets_it(){
        let root=crate::save_file::tests::folder("ticket-lost");
        let ticket=Ticket{invite:"invite".into(),slot:1,key:"key".into(),secret:String::new(),direct:Vec::new(),hosts:vec!["a".into(),"b".into()]};
        // The match's connection gone (or the match couldn't go on): suspended, the ticket stays.
        crate::save_file::write_json(&root.join(TICKET_FILE),&ticket).unwrap();
        let mut s=Session{running:true,root:Some(root.clone()),..Default::default()};
        s.suspend();
        assert_eq!(Session::saved_ticket(&root),Some(ticket.clone()));
        assert!(!s.running&&!s.active());
        // The match won (its ticket goes), then played on in Freeplay: saved again; not once it stopped.
        Session::forget_ticket(&root);
        let mut s=Session{running:true,root:Some(root.clone()),ticket:Some(ticket.clone()),..Default::default()};
        s.keep_ticket();
        assert_eq!(Session::saved_ticket(&root),Some(ticket.clone()));
        s.running=false;Session::forget_ticket(&root);s.keep_ticket();
        assert_eq!(Session::saved_ticket(&root),None);
        crate::save_file::write_json(&root.join(TICKET_FILE),&ticket).unwrap();
        // Leaving a running match on purpose (ConfirmQuitCoopMessage): no rejoining it after.
        let mut s=Session{running:true,root:Some(root.clone()),..Default::default()};
        s.leave();
        assert_eq!(Session::saved_ticket(&root),None);
        std::fs::remove_dir_all(root).unwrap();
    }
}

/// Someone came into the lobby or left it (VERIFIED-DECOMP CoopLobbyScreen.PlayerJoined 58.2 @0x180d6c510 / PlayerLeft @0x180d6cab0).
fn port_setting(settings:&serde_json::Value)->u16{
    if !crate::advanced::Advanced::load(settings).fixed_coop_port{return 0;}
    settings["coop_port"].as_u64().and_then(|p|u16::try_from(p).ok()).filter(|p|*p>=1024).unwrap_or(crate::advanced::COOP_PORT)
}
/// The lobby's line while someone is connected through a relay: the host's names who, a guest's is about itself.
/// It only says what is so (the fixed port is for those who know routers: Settings, coop/README.md).
pub fn relay_line(room:&rrbtd6_coop::Room,over:&[u8],host:bool)->Option<String>{
    if over.is_empty(){return None;}
    if !host{return Some(crate::lang::ours("Connected through a relay server. This can be a bit slower."));}
    let names:Vec<&str>=room.players.iter().filter(|p|over.contains(&p.slot)).map(|p|p.name.as_str()).collect();
    let line=match names.len(){0=>return None,1=>crate::lang::ours("{0} is connected through a relay server. This can be a bit slower."),_=>crate::lang::ours("{0} are connected through a relay server. This can be a bit slower.")};
    Some(line.replace("{0}",&names.join(", ")))
}
fn lobby_sound(old:&rrbtd6_coop::Room,new:&rrbtd6_coop::Room)->Option<&'static str>{
    let has=|r:&rrbtd6_coop::Room,p:&rrbtd6_coop::Player|r.players.iter().any(|q|q.slot==p.slot&&q.endpoint==p.endpoint);
    if new.players.iter().any(|p|!has(old,p)){Some("CoopLobbyScreen.playerJoinedSound")}
    else if old.players.iter().any(|p|!has(new,p)){Some("CoopLobbyScreen.playerLeftSound")}
    else{None}
}

/// What a player is told when the lobby's host left and another player hosts the room now (none
/// when the same host is still there: a dropped connection that came back). `hosting`: this player.
fn handover_notice(old:&str,old_endpoint:&str,old_mods:usize,room:&rrbtd6_coop::Room,hosting:bool)->Option<String>{
    let host=room.players.iter().find(|p|p.slot==0)?;
    if !hosting&&!old_endpoint.is_empty()&&host.endpoint==old_endpoint{return None;}
    let old=if old.trim().is_empty(){crate::lang::ours("The host")}else{old.to_owned()};
    let mut text=if hosting{crate::lang::ours_fmt("{0} left. You're the host now.",&[&old])}
        else{crate::lang::ours_fmt("{0} left. {1} is the host now.",&[&old,&host.name])};
    if room.mods.len()<old_mods{text.push(' ');text.push_str(&crate::lang::ours("The room's mods were turned off because the host left."));}
    Some(text)
}

/// Test: RRBTD6_AUTOTEST with RRBTD6_COOP_TEST_LAG=<ms>:<lost, %>: everything from the others arrives that much later, and what was
/// lost three times as late with all that follows waiting behind it, as the connection delivers it. Otherwise nothing changes.
fn test_lag(events:Vec<Event>)->Vec<Event>{
    use std::time::{Duration,Instant};
    static LAG:std::sync::LazyLock<Option<(u64,u64)>>=std::sync::LazyLock::new(||{std::env::var_os("RRBTD6_AUTOTEST")?;
        let v=std::env::var("RRBTD6_COOP_TEST_LAG").ok()?;let (ms,lost)=v.split_once(':').unwrap_or((&v,"0"));Some((ms.parse().ok()?,lost.parse().ok()?))});
    thread_local!(static LATE:std::cell::RefCell<(std::collections::VecDeque<(Instant,Event)>,u64)> =const{std::cell::RefCell::new((std::collections::VecDeque::new(),1))});
    let Some((ms,lost))=*LAG else{return events;};
    LATE.with_borrow_mut(|(late,luck)|{
        let now=Instant::now();
        for e in events{
            *luck=luck.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            late.push_back((now+Duration::from_millis(if (*luck>>33)%100<lost{3*ms}else{ms}),e));
        }
        let mut out=Vec::new();
        while late.front().is_some_and(|(due,_)|*due<=now){out.push(late.pop_front().unwrap().1);}
        out
    })
}
#[cfg(test)] mod name_tests{
    /// Every hero, look, profile picture, banner, Trophy Store item and Monkey Knowledge of the game's data goes into a room as it is.
    /// (BTD6's looks have spaces, "Wolfpack Quincy": the room refused that player's whole profile, 2026-12-30.)
    #[test]
    fn every_name_of_the_games_data_is_taken_in_a_profile(){
        let ui=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/ui/runtime");
        let read=|f:&str|->Option<serde_json::Value>{serde_json::from_slice(&std::fs::read(ui.join(f)).ok()?).ok()};
        let Some(heroes)=read("hero_data.json")else{eprintln!("no local_extracted: nothing to check");return;};
        let ids=|v:&serde_json::Value|->Vec<String>{v.as_array().unwrap().iter().map(|i|i["id"].as_str().unwrap().to_owned()).collect()};
        let (cosmetics,trophies,knowledge)=(read("profile_cosmetics.json").unwrap(),ids(&read("trophy_items.json").unwrap()),ids(&read("knowledge_items.json").unwrap()));
        let mut odd=Vec::new();let mut looks=0;
        let mut check=|mut p:rrbtd6_coop::PlayerProfile|odd.extend(p.keep_valid());
        for (hero,h) in heroes.as_object().unwrap(){for skin in ids(&h["skins"]){looks+=1;check(rrbtd6_coop::PlayerProfile{hero:hero.clone(),skin,..Default::default()});}}
        for avatar in ids(&cosmetics["avatars"]){check(rrbtd6_coop::PlayerProfile{avatar,..Default::default()});}
        for banner in ids(&cosmetics["banners"]){check(rrbtd6_coop::PlayerProfile{banner,..Default::default()});}
        for t in trophies.chunks(256){check(rrbtd6_coop::PlayerProfile{trophies:t.to_vec(),..Default::default()});}
        check(rrbtd6_coop::PlayerProfile{knowledge,..Default::default()});
        assert!(looks>=52,"{looks} looks");assert!(odd.is_empty(),"refused: {odd:?}");
    }
}
#[cfg(test)] mod handover_tests{
    use super::*;
    fn room(host:&str,endpoint:&str,mods:usize)->rrbtd6_coop::Room{
        let mut r:rrbtd6_coop::Room=serde_json::from_value(serde_json::json!({"revision":1,"settings":rrbtd6_coop::Settings::default(),"players":[{"slot":0,"name":host,"ready":false,"connected":true,"endpoint":endpoint}]})).unwrap();
        r.mods=Vec::new();let _=mods;r
    }
    #[test]fn the_fixed_port_is_off_until_turned_on(){
        assert_eq!(port_setting(&serde_json::json!({})),0);
        assert_eq!(port_setting(&serde_json::json!({"coop_port":5000})),0);
        assert_eq!(port_setting(&serde_json::json!({"advanced":{"fixed_coop_port":true}})),47777);
        assert_eq!(port_setting(&serde_json::json!({"advanced":{"fixed_coop_port":true},"coop_port":5000})),5000);
        assert_eq!(port_setting(&serde_json::json!({"advanced":{"fixed_coop_port":true},"coop_port":80})),47777);
    }
    #[test]fn the_lobby_sounds_when_someone_comes_or_goes(){
        let one=room("Ann","a",0);let mut two=one.clone();
        two.players.push(rrbtd6_coop::Player{slot:1,endpoint:"b".into(),..one.players[0].clone()});
        assert_eq!(lobby_sound(&one,&two),Some("CoopLobbyScreen.playerJoinedSound"));
        assert_eq!(lobby_sound(&two,&one),Some("CoopLobbyScreen.playerLeftSound"));
        assert_eq!(lobby_sound(&two,&two),None);
    }
    #[test]fn a_new_host_is_named_and_the_same_host_coming_back_says_nothing(){
        assert_eq!(handover_notice("Ann","a",0,&room("Bob","b",0),false).as_deref(),Some("Ann left. Bob is the host now."));
        assert_eq!(handover_notice("Ann","a",0,&room("Me","m",0),true).as_deref(),Some("Ann left. You're the host now."));
        assert_eq!(handover_notice("Ann","a",0,&room("Ann","a",0),false),None);
        assert!(handover_notice("Ann","a",2,&room("Bob","b",0),false).unwrap().ends_with("The room's mods were turned off because the host left."));
    }
}
