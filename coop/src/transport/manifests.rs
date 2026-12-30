//! Large mod manifests in a room's messages (mods::stripped): the host leaves them out, and a guest
//! holds the message, asks for them by hash in chunks (as for a mod's files) and only then acts on
//! it. Nothing past this module sees a room without its manifests.
use super::*;
use std::path::Path;

/// The download broke off with the connection.
pub(crate) const BROKE_OFF:&str="The connection broke while the host's mods were downloading. Join again.";
/// Messages kept while a room's manifests come: some ten minutes of a match's.
const MOST_HELD:usize=8192;
/// And their size together: most are a few bytes, but one can be 64 KB.
const MOST_HELD_BYTES:usize=32*1024*1024;
/// How long a join waits for the host's next message while downloading.
const SILENT:Duration=Duration::from_secs(45);
/// Manifests kept, a few rooms' (and at most two rooms' size: fill).
const MOST_KEPT:usize=64;

fn room_of(w:&mut Wire)->Option<&mut Room>{
    match w{Wire::Welcome{room,..}|Wire::Room(room)=>Some(room),Wire::Prepare(start)=>Some(&mut start.room),_=>None}
}

/// `message` as it goes on the wire when its room's manifests are too large to go along.
pub(crate) fn left_out(message:&Wire)->Option<Wire>{
    let room=match message{Wire::Welcome{room,..}|Wire::Room(room)=>room,Wire::Prepare(start)=>&start.room,_=>return None};
    let held=mods::stripped(&room.mods)?;
    let mut out=message.clone();
    room_of(&mut out)?.mods=held;
    Some(out)
}

/// Whether a message carries more manifests than it had on the wire: up to 16 MiB for a few hundred bytes.
pub(crate) fn filled_in(message:&Wire)->bool{
    let room=match message{Wire::Welcome{room,..}|Wire::Room(room)=>room,Wire::Prepare(start)=>&start.room,_=>return false};
    room.mods.iter().map(|m|m.manifest.len()).sum::<usize>()>mods::INLINE_MANIFESTS
}

pub(crate) struct Gate{
    /// Manifests this guest has, by hash.
    have:AssetStore,
    mods_dir:Option<PathBuf>,
    fetch:Fetch,
    /// Messages in order, the first one waiting for its manifests.
    held:VecDeque<Wire>,
    /// The size of what came behind the first of `held`.
    held_bytes:usize,
}
impl Gate{
    pub(crate) fn new(mods_dir:Option<PathBuf>)->Self{Self{have:Default::default(),mods_dir,fetch:Default::default(),held:Default::default(),held_bytes:0}}
    /// For a new connection: what was waiting is stale; the manifests downloaded stay.
    pub(crate) fn reset(&mut self){self.held.clear();self.held_bytes=0;self.fetch=Default::default();}
    fn waiting(&self)->bool{self.fetch.active.is_some()||!self.fetch.queue.is_empty()}
    /// The next message from the host. Ready ones come out in order; `ask`: what to send it.
    pub(crate) fn push(&mut self,message:Wire,ask:&mut Vec<Wire>,events:&SyncSender<Event>)->Result<Vec<Wire>,String>{
        match message{
            // (Never behind a download: the connection's own, and a refusal.)
            Wire::Pong(_)|Wire::Reject(_)=>return Ok(vec![message]),
            Wire::AssetChunk{ref digest,offset,ref data} if self.fetch.active.as_ref().is_some_and(|a|a.file.digest==*digest)=>{
                use base64::Engine as _;
                let bytes=base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|_|"Invalid mod file data")?;
                if let Some(done)=self.fetch.chunk(digest,offset,&bytes)?{
                    self.fetch.done+=done.len() as u64;
                    self.have.insert(digest.clone(),Arc::new(done));
                }
                emit(events,Event::AssetProgress{done:self.fetch.received(),total:self.fetch.total});
            },
            other=>{
                // (A host that never sends the manifests can't fill the memory with what waits for them.)
                if self.held.is_empty(){self.held_bytes=0;}else{self.held_bytes+=encode(&other).map_or(MAX_FRAME,|b|b.len());}
                if self.held.len()>=MOST_HELD||self.held_bytes>MOST_HELD_BYTES{return Err(BROKE_OFF.into());}
                self.held.push_back(other)
            },
        }
        self.ready(ask)
    }
    /// The oldest message still held: what the host sent while `complete` was downloading.
    pub(crate) fn take(&mut self)->Option<Wire>{self.held.pop_front()}
    /// The held messages that need nothing more, up to the first with large manifests: whoever takes that one
    /// asks again once it is dealt with (small messages can stand for far more than the memory holds).
    pub(crate) fn ready(&mut self,ask:&mut Vec<Wire>)->Result<Vec<Wire>,String>{
        let mut out=Vec::new();
        while let Some(mut message)=self.held.pop_front(){
            if let Some(room)=room_of(&mut message)&&!self.fill(room)?{self.held.push_front(message);break;}
            let large=filled_in(&message);
            out.push(message);
            if large{break;}
        }
        ask.extend(self.fetch.requests());
        Ok(out)
    }
    /// Puts the room's left-out manifests back. false: some are still to come (queued).
    fn fill(&mut self,room:&mut Room)->Result<bool,String>{
        if room.mods.iter().all(|m|m.size==0){return Ok(true);}
        // (Bounded before anything is asked for or kept.)
        if room.mods.len()>16||room.mods.iter().any(|m|m.size>mods::MAX_MANIFEST as u64)||room.mods.iter().map(|m|m.size).sum::<u64>()>mods::MAX_MANIFESTS as u64{
            return Err("The host's mods are too large for co-op".into());
        }
        let mut complete=true;
        for m in room.mods.iter().filter(|m|m.size>0){
            if self.have.contains_key(&m.digest){continue;}
            if let Some(bytes)=self.mods_dir.as_ref().and_then(|d|local(d,m)){self.have.insert(m.digest.clone(),Arc::new(bytes));continue;}
            complete=false;
            if !self.fetch.queue.iter().any(|q|q.digest==m.digest)&&!self.fetch.active.as_ref().is_some_and(|a|a.file.digest==m.digest){
                self.fetch.total+=m.size;
                self.fetch.queue.push(AssetFile{path:"mod.json".into(),size:m.size,digest:m.digest.clone()});
            }
        }
        if !complete{return Ok(false);}
        for m in room.mods.iter_mut().filter(|m|m.size>0){
            let bytes=&self.have[&m.digest];
            if bytes.len() as u64!=m.size{return Err("A mod file didn't match its listed size".into());}
            m.manifest=String::from_utf8(bytes.to_vec()).map_err(|_|"Invalid room mod JSON")?;
            m.size=0;
        }
        // (Kept for a host that goes back to its last mods, not for one that goes on choosing new ones.)
        if self.have.len()>MOST_KEPT||self.have.values().map(|b|b.len()).sum::<usize>()>2*mods::MAX_MANIFESTS{
            self.have.retain(|digest,_|room.mods.iter().any(|m|m.digest==*digest));
        }
        Ok(true)
    }
    /// Chunks dropped or late: asked again. Also sends what the request window held back.
    pub(crate) fn retry(&mut self)->Result<Vec<Wire>,String>{
        if !self.waiting(){return Ok(Vec::new());}
        self.fetch.window.retain(|t|t.elapsed()<Duration::from_millis(250));
        self.fetch.stalled(tokio::time::Instant::now())?;
        Ok(self.fetch.requests())
    }
    /// A join's first message: its room is completed before anything is done with it. What else
    /// comes meanwhile is held for the session (`ready`).
    pub(crate) async fn complete<W:AsyncWrite+Unpin,R:AsyncRead+Unpin>(&mut self,first:Wire,send:&mut W,recv:&mut R,events:&SyncSender<Event>)->Result<Wire,String>{
        let broke=|_:String|BROKE_OFF.to_owned();
        self.held.push_back(first);
        let mut ask=Vec::new();
        let mut out=self.ready(&mut ask)?;
        let mut tick=tokio::time::interval(Duration::from_millis(250));
        loop{
            if !out.is_empty(){
                let first=out.remove(0);
                for w in out.into_iter().rev(){self.held.push_front(w);}
                return Ok(first);
            }
            for w in ask.drain(..){write(send,&w).await.map_err(broke)?;}
            let next=read(recv);tokio::pin!(next);
            let began=tokio::time::Instant::now();
            let message=loop{tokio::select!{
                m=&mut next=>break m.map_err(broke)?,
                _=tick.tick()=>{
                    if began.elapsed()>SILENT{return Err(BROKE_OFF.into());}
                    for w in self.retry()?{write(send,&w).await.map_err(broke)?;}
                },
            }};
            match message{
                Wire::Reject(why)=>return Ok(Wire::Reject(why)),
                Wire::Pong(_)=>{},
                m=>out=self.push(m,&mut ask,events)?,
            }
        }
    }
}

/// The player's own copy of a room mod's manifest, when it is the very same.
fn local(dir:&Path,m:&ModPackage)->Option<Vec<u8>>{
    // (The id is validated by the room's checks only later: nothing but a plain name is looked up.)
    if m.id.is_empty()||!m.id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b"_-".contains(&b)){return None;}
    let path=dir.join(&m.id).join("mod.json");
    if std::fs::metadata(&path).ok()?.len()!=m.size{return None;}
    let bytes=std::fs::read(path).ok()?;
    (blake3::hash(&bytes).to_hex().as_str()==m.digest).then_some(bytes)
}

#[cfg(test)]
mod tests{
    use super::super::tests::{play,Seat};
    use super::*;
    /// A made-up mod whose mod.json is `size` bytes.
    fn made_up(id:&str,size:usize)->ModPackage{
        let head=format!(r#"{{"api_version":1,"id":"{id}","name":"Made up","version":"1","pad":""#);
        let mut pad=String::new();let mut n=0u32;
        while head.len()+pad.len()+2<size{pad.push_str(&format!("{n:x}"));n+=1;}
        pad.truncate(size-head.len()-2);
        ModPackage::new(format!(r#"{head}{pad}"}}"#)).unwrap()
    }
    fn same(seat:&Seat,mods:&[ModPackage])->bool{seat.room().is_some_and(|r|r.mods==mods)}
    /// The guest has exactly the host's manifests, joining a room that has them and seeing them
    /// chosen later, and the match starts and runs.
    fn delivered(mods:Vec<ModPackage>,what:&str){
        for joins_after in [true,false]{
            let (host,invite)=Seat::host();
            if joins_after{host.send(Command::Mods(mods.clone()));}
            let mut seats=[host,Seat::join(&invite,"Guest")];
            if !joins_after{
                play(&mut seats,3,30,what,|s|s[1].room().is_some()&&s[0].room().is_some_and(|r|r.players.len()==2));
                seats[0].send(Command::Mods(mods.clone()));
            }
            play(&mut seats,2,60,what,|s|same(&s[1],&mods)&&s.iter().all(|p|p.frames()>=20));
        }
    }
    #[test]
    fn a_mod_the_size_of_army_war_is_fetched(){delivered(vec![made_up("army",31_000)],"31 KB");}
    #[test]
    fn a_megabyte_of_mod_json_is_fetched(){delivered(vec![made_up("big",1<<20)],"1 MB");}
    #[test]
    fn the_largest_mod_json_is_fetched(){delivered(vec![made_up("huge",mods::MAX_MANIFEST)],"8 MiB");}
    #[test]
    fn sixteen_mods_are_fetched(){delivered((0..16).map(|i|made_up(&format!("mod-{i}"),50_000+i)).collect(),"16 mods");}
    #[test]
    fn a_mod_over_the_limit_is_refused_in_words(){
        let e=ModPackage::new(format!(r#"{{"api_version":1,"id":"over","name":"Over","version":"1","pad":"{}"}}"#,"x".repeat(mods::MAX_MANIFEST))).unwrap_err();
        assert!(e.contains("too large for co-op")&&e.contains("8 MiB"),"{e}");
    }
    #[test]
    fn a_host_that_never_sends_the_manifests_fills_no_memory(){
        let room=Room{revision:1,settings:Settings::default(),players:Vec::new(),mods:mods::stripped(&[made_up("huge",100_000)]).unwrap()};
        let (events,_heard)=std::sync::mpsc::sync_channel(8);
        let mut gate=Gate::new(None);let mut ask=Vec::new();
        assert!(gate.push(Wire::Room(room),&mut ask,&events).unwrap().is_empty());
        let end=loop{if let Err(e)=gate.push(Wire::Away(Vec::new()),&mut ask,&events){break e;}assert!(gate.held.len()<=MOST_HELD);};
        assert_eq!(end,BROKE_OFF);
    }
    /// The same with the largest messages there are: 8192 of them were 512 MB.
    #[test]
    fn a_host_that_never_sends_the_manifests_fills_no_memory_with_large_messages(){
        let room=Room{revision:1,settings:Settings::default(),players:Vec::new(),mods:mods::stripped(&[made_up("huge",100_000)]).unwrap()};
        let (events,_heard)=std::sync::mpsc::sync_channel(8);
        let mut gate=Gate::new(None);let mut ask=Vec::new();
        gate.push(Wire::Room(room),&mut ask,&events).unwrap();
        let mut kept=0;
        let end=loop{if let Err(e)=gate.push(Wire::Frames("x".repeat(60_000)),&mut ask,&events){break e;}kept+=60_000;};
        assert_eq!(end,BROKE_OFF);
        assert!(kept<=MOST_HELD_BYTES,"{kept}");
    }
    #[test]
    fn a_large_room_stays_a_small_message(){
        let mods=vec![made_up("huge",mods::MAX_MANIFEST)];
        let room=Room{revision:1,settings:Settings::default(),players:Vec::new(),mods};
        let bytes=encode(&Wire::Room(room)).unwrap();
        assert!(bytes.len()<4096,"{}",bytes.len());
    }
    fn room(revision:u64,list:&[ModPackage])->Room{Room{revision,settings:Settings::default(),players:Vec::new(),mods:mods::stripped(list).unwrap()}}
    /// Answers what the gate asks for as a host does, until it has all it wants. What came out.
    fn answered(gate:&mut Gate,ask:&mut Vec<Wire>,events:&SyncSender<Event>,list:&[ModPackage])->Vec<Wire>{
        use base64::Engine as _;
        let mut out=Vec::new();
        while !ask.is_empty(){for w in std::mem::take(ask){
            let Wire::AssetRequest{digest,offset}=w else{panic!()};
            let bytes=list.iter().find(|m|m.digest==digest).unwrap().manifest.as_bytes();
            let part=&bytes[offset as usize..bytes.len().min(offset as usize+mods::ASSET_CHUNK)];
            let data=base64::engine::general_purpose::STANDARD.encode(part);
            out.extend(gate.push(Wire::AssetChunk{digest,offset,data},ask,events).unwrap());
            gate.fetch.window.clear();ask.extend(gate.fetch.requests());
        }}
        out
    }
    fn carried(messages:&[Wire])->usize{messages.iter().map(|w|match w{Wire::Room(r)=>r.mods.iter().map(|m|m.manifest.len()).sum(),_=>0}).sum()}
    /// A changed host that goes on choosing new mods: the guest kept every mod.json it ever got.
    #[test]
    fn a_host_choosing_new_mods_for_ever_fills_no_memory(){
        let (events,_heard)=std::sync::mpsc::sync_channel(1);
        let mut gate=Gate::new(None);let mut ask=Vec::new();
        for n in 0..24{
            let list=[made_up(&format!("mod-{n}"),mods::MAX_MANIFEST)];
            let mut out=gate.push(Wire::Room(room(n,&list)),&mut ask,&events).unwrap();
            out.extend(answered(&mut gate,&mut ask,&events,&list));
            assert!(matches!(&out[..],[Wire::Room(r)] if r.mods==list),"mod {n} arrives");
            let kept=gate.have.values().map(|b|b.len()).sum::<usize>();
            assert!(kept<=2*mods::MAX_MANIFESTS,"{kept} bytes kept after {n} changes");
        }
        // Small ones too, however many.
        for n in 0..500{
            let list=[made_up(&format!("small-{n}"),mods::INLINE_MANIFESTS+1)];
            gate.push(Wire::Room(room(100+n,&list)),&mut ask,&events).unwrap();answered(&mut gate,&mut ask,&events,&list);
            assert!(gate.have.len()<=64,"{} kept",gate.have.len());
        }
    }
    /// A changed host's room messages are small, each stands for up to 16 MiB of mods: those that waited for
    /// one download all came out at once, filled in.
    #[test]
    fn many_rooms_waiting_for_one_download_come_out_one_at_a_time(){
        let (events,_heard)=std::sync::mpsc::sync_channel(1);
        let mut gate=Gate::new(None);let mut ask=Vec::new();
        let list=[made_up("huge",1<<20)];
        for n in 0..100{assert!(gate.push(Wire::Room(room(n,&list)),&mut ask,&events).unwrap().is_empty());}
        let mut out=answered(&mut gate,&mut ask,&events,&list);
        for n in 0..100{
            assert!(carried(&out)<=1<<20,"{} bytes at once",carried(&out));
            assert!(matches!(&out[..],[Wire::Room(r)] if r.revision==n),"in order");
            out=gate.ready(&mut ask).unwrap();
        }
        assert!(out.is_empty()&&gate.held.is_empty());
    }
    /// The same through a guest's session: every room reaches the game, in order, with its mods, and what the
    /// host sent after them too.
    #[tokio::test]
    async fn rooms_that_waited_for_a_download_all_reach_the_game(){
        use super::super::hardening::{dropped,guest_state,session};
        let list=vec![made_up("large",200_000)];
        let mut st=guest_state(super::super::hardening::room(2),1,false);
        let first=st.room.revision;
        let rooms:Vec<Room>=(1..=80).map(|n|{let mut r=st.room.clone();r.revision=first+n;r.mods=list.clone();r}).collect();
        let (sent,manifest)=(rooms.clone(),list[0].manifest.clone());
        let (end,events,_)=session(&mut st,&mut Fetch::default(),move|io|async move{
            use base64::Engine as _;
            let (mut r,mut w)=tokio::io::split(io);
            for room in sent{write(&mut w,&Wire::Room(room)).await.unwrap();}
            let mut left=manifest.len().div_ceil(mods::ASSET_CHUNK);
            while left>0{if let Wire::AssetRequest{digest,offset}=read(&mut r).await.unwrap(){
                let part=&manifest.as_bytes()[offset as usize..manifest.len().min(offset as usize+mods::ASSET_CHUNK)];
                let data=base64::engine::general_purpose::STANDARD.encode(part);
                write(&mut w,&Wire::AssetChunk{digest,offset,data}).await.unwrap();left-=1;
            }}
            write(&mut w,&Wire::Bye).await.unwrap();
            while read(&mut r).await.is_ok(){}
        }).await;
        dropped(end);
        let got:Vec<Room>=events.into_iter().filter_map(|e|if let Event::Room(r)=e{Some(r)}else{None}).collect();
        assert_eq!(got.iter().map(|r|r.revision).collect::<Vec<_>>(),rooms.iter().map(|r|r.revision).collect::<Vec<_>>());
        assert!(got.iter().all(|r|r.mods==list));
    }
    /// An honest host trying things: other mods, more, none, and the first ones again.
    #[test]
    fn a_host_changing_its_mods_several_times_is_followed(){
        let (host,invite)=Seat::host();
        let mut seats=[host,Seat::join(&invite,"Guest")];
        play(&mut seats,3,30,"the room",|s|s[1].room().is_some()&&s[0].room().is_some_and(|r|r.players.len()==2));
        let (a,b,c)=(made_up("first",60_000),made_up("second",900_000),made_up("third",30_000));
        for list in [vec![a.clone()],vec![b.clone()],vec![a.clone(),b,c.clone()],vec![],vec![c]]{
            seats[0].send(Command::Mods(list.clone()));
            play(&mut seats,3,30,"the new mods",|s|same(&s[1],&list));
        }
        // (The seats ready up when the room changes.)
        let last=[a];seats[0].send(Command::Mods(last.to_vec()));
        play(&mut seats,2,60,"the match",|s|same(&s[1],&last)&&s.iter().all(|p|p.frames()>=20));
    }
    #[test]
    fn a_connection_lost_half_way_is_said(){
        let (host,invite)=Seat::host();
        host.send(Command::Mods(vec![made_up("huge",mods::MAX_MANIFEST)]));
        let mut seats=[host,Seat::join(&invite,"Guest")];
        play(&mut seats,3,30,"the download under way",|s|s[1].downloaded>500_000);
        assert!(seats[1].room().is_none(),"half way");
        seats[0].client_gone();
        play(&mut seats[1..],3,90,"the guest told",|s|s[0].ended().is_some());
        assert_eq!(seats[1].ended(),Some(BROKE_OFF));
    }
    /// A game closed and started again has none of the room's mods: the host's Resume comes while
    /// they download, and is read from what was held (2026-12-28, the night soak's Army War).
    #[test]
    fn a_rejoin_that_has_to_download_the_mods_resumes(){
        let mods=vec![made_up("army",300_000)];
        let (host,invite)=Seat::host();
        host.send(Command::Mods(mods.clone()));
        let mut seats=[host,Seat::join(&invite,"Guest")];
        play(&mut seats,2,60,"the match",|s|s.iter().all(|p|p.frames()>=20));
        let ticket=seats[1].ticket.clone().expect("a rejoin ticket");
        // (Its game is gone before it starts again: one identity, one connection.)
        let old=seats[1].client.take().unwrap();let gone=old.finished.clone();old.suspend();
        while !gone.load(std::sync::atomic::Ordering::Acquire){std::thread::sleep(std::time::Duration::from_millis(10));}
        seats[1]=Seat::rejoin(ticket,"Guest");
        let at=seats[0].frames();
        play(&mut seats,2,60,"rejoining",|s|s[1].ended().is_some()||s[1].frames()>=at+10);
        assert_eq!(seats[1].ended(),None);
        assert!(same(&seats[1],&mods));
    }
    #[test]
    fn a_mod_the_guest_already_has_is_not_downloaded(){
        let mods=vec![made_up("kept",200_000)];
        let dir=std::env::temp_dir().join(format!("rrbtd6-kept-{}",std::process::id()));
        std::fs::create_dir_all(dir.join("kept")).unwrap();
        std::fs::write(dir.join("kept").join("mod.json"),&mods[0].manifest).unwrap();
        let (host,invite)=Seat::host();
        host.send(Command::Mods(mods.clone()));
        let mut seats=[host,Seat::join_with(&invite,"Guest",dir.clone())];
        play(&mut seats,2,60,"the room",|s|same(&s[1],&mods));
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(seats[1].downloaded,0);
    }
}
