//! Peers that misbehave: any message at any moment, repeated, late, cut off or out of order, and
//! connections lost at every step of joining, loading and playing. The others' match goes on, or
//! ends at once with a reason: no crash, no endless wait, no memory without end.
//! (The wire format and message order: hardening.rs. Players who crash and come back: tests.)
use super::*;
use super::hardening::{every_message,guest_state,room,says,dropped};
use super::tests::{Seat,options,play,table};
use proptest::prelude::*;

/// A guest a real host let in, that says whatever a test wants.
struct Rogue{runtime:tokio::runtime::Runtime,endpoint:Endpoint,conn:Connection,send:SendStream,recv:RecvStream,room:Room}
impl Rogue{
    fn join(invite:&str)->Self{
        let runtime=tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let invite=Invite::parse(invite).unwrap();
        let (endpoint,conn,send,recv,welcome)=runtime.block_on(async{
            let endpoint=endpoint_builder(false).unwrap().bind().await.unwrap();
            let o=options("Rogue");
            let identity=crate::identity::identity("",&o.build,&[]).unwrap();
            let hello=Wire::Hello{version:VERSION,token:invite.token.clone(),identity,name:"Rogue".into(),build:Some(o.build)};
            let (conn,send,recv,welcome)=open(&endpoint,&invite,&hello,10).await.unwrap();
            (endpoint,conn,send,recv,welcome)
        });
        let Wire::Welcome{room,..}=welcome else{panic!("not let in: {welcome:?}")};
        Self{runtime,endpoint,conn,send,recv,room}
    }
    /// Says `message`; false once the host has let go of it.
    fn say(&mut self,message:&Wire)->bool{let send=&mut self.send;self.runtime.block_on(async{write(send,message).await}).is_ok()}
    /// Bytes that needn't be a message.
    fn raw(&mut self,bytes:&[u8])->bool{let send=&mut self.send;self.runtime.block_on(async{tokio::time::timeout(Duration::from_secs(8),send.write_all(bytes)).await}).is_ok_and(|r|r.is_ok())}
    /// What the host said within `wait`, room updates kept.
    fn hear(&mut self,wait:Duration)->Vec<Wire>{
        let recv=&mut self.recv;let mut out=Vec::new();
        self.runtime.block_on(async{let _=tokio::time::timeout(wait,async{while let Ok(m)=read(recv).await{out.push(m);}}).await;});
        for m in &out{if let Wire::Room(r)=m{self.room=r.clone();}}
        out
    }
    fn vanish(self){self.conn.close(0u32.into(),b"");self.runtime.block_on(self.endpoint.close());}
}
fn no_one_out(seats:&[Seat]){assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());}

// ---- Losing a player while the match loads ----

/// Three players, one gone while loading: the match can't start, and the other guest is told why
/// (it only saw the host's connection close).
#[test]
fn a_player_lost_while_loading_ends_it_with_the_reason_for_everyone(){
    let mut seats=table(3);seats[2].slow_load=Some(Duration::from_secs(99));
    play(&mut seats,3,30,"loading",|s|s.iter().all(|p|p.prepared.is_some()));
    // (A game that stops answering: closed, not left.)
    seats[2].client.take().unwrap().suspend();
    play(&mut seats[..2],3,50,"the end of it",|s|s.iter().all(|p|p.ended.is_some()));
    for s in &seats[..2]{assert!(s.ended.as_ref().unwrap().contains("disconnected while loading"),"slot {}: {:?}",s.slot,s.ended);}
}
/// The host's game loads last and differs from the guest's: the guest is told that, not that the host is gone.
#[test]
fn a_host_that_loads_last_and_differs_tells_the_guests_why(){
    let mut seats=table(2);
    seats[0].slow_load=Some(Duration::from_millis(700));seats[0].loaded=[9;32];
    play(&mut seats,2,30,"differing games",|s|s.iter().all(|p|p.ended.is_some()));
    for s in &seats{assert!(s.ended.as_ref().unwrap().contains("Initial simulation states differ"),"slot {}: {:?}",s.slot,s.ended);}
}

/// The host gone, and this player expects the wrong one to host: it asks the others soon enough to be back
/// within the reconnect's time (each try takes up to 5 s, every other one goes to the old host).
#[test]
fn a_player_expecting_the_wrong_host_asks_the_others_in_time(){
    let mut st=guest_state(room(4),3,true);
    st.start=Some(MatchStart{room:room(4),steps_per_frame:STEPS_PER_FRAME,seed:1});
    let asked:Vec<u8>=(1..=4).map(|n|st.host_to_ask(2,n)).collect();
    assert_eq!(asked[0],2,"the expected one first");
    assert!(asked[..2].contains(&1),"{asked:?}");
}

// ---- A guest that says anything ----

/// Every message there is, in every state of a room, from a guest: the room and the other guest stay.
#[test]
fn any_message_from_a_guest_leaves_the_room_and_the_others_alone(){
    let (host,invite)=Seat::host();
    let mut seats=vec![host,Seat::join(&invite,"Honest")];
    let mut rogue=Rogue::join(&invite);
    let mut seed=0x9e37_79b9_7f4a_7c15u64;
    for round in 0..3{
        let mut all=every_message();super::hardening::shuffle(&mut all,&mut seed);
        // (Leaving is its own test, and a ready room would start.)
        for m in all.iter().filter(|m|!matches!(m,Wire::Bye|Wire::Ready(_))){assert!(rogue.say(m),"let go in round {round} after {m:?}");for s in &mut seats{s.step(3);}}
    }
    rogue.hear(Duration::from_millis(300));
    play(&mut seats,3,10,"the room",|s|s.iter().all(|p|p.room.as_ref().is_some_and(|r|r.players.len()==3)));
    no_one_out(&seats);
    // Garbage ends its connection only, whatever comes after it.
    rogue.raw(&[0xff;64]);
    play(&mut seats,99,20,"the rogue gone",|s|s.iter().all(|p|p.room.as_ref().is_some_and(|r|r.players.len()==2)));
    no_one_out(&seats);
    rogue.vanish();
}
/// A guest that floods the room with changes everyone has to be told of: it goes, the others stay.
#[test]
fn a_guest_flooding_the_room_never_gets_the_others_thrown_out(){
    for kind in 0..3{
        let (host,invite)=Seat::host();
        let mut honest=Rogue::join(&invite);let mut rogue=Rogue::join(&invite);
        let mut seats=[host];
        // The honest one's connection is slow: it hears nothing for a while.
        for n in 0..4000u32{
            let message=match kind{
                0=>Wire::Ready(n%2==0),
                1=>Wire::Profile(PlayerProfile{hero:"Quincy".into(),level:n,knowledge:vec!["x".repeat(60);500],..Default::default()}),
                _=>Wire::PublicProfile{slot:0,data:format!("{n}{}","x".repeat(MAX_PUBLIC_PROFILE-10))},
            };
            if !rogue.say(&message){break;}
            if n%64==0{seats[0].step(9);}
        }
        for _ in 0..40{seats[0].step(9);std::thread::sleep(Duration::from_millis(5));}
        assert!(honest.say(&Wire::Ping(1)));
        let heard=honest.hear(Duration::from_secs(2));
        assert!(heard.iter().any(|m|matches!(m,Wire::Pong(1))),"kind {kind}: the honest guest was thrown out after {} messages",heard.len());
        for _ in 0..20{seats[0].step(9);}
        assert!(seats[0].room.as_ref().unwrap().players.iter().any(|p|p.slot==1),"kind {kind}");
        assert!(seats[0].ended.is_none(),"{:?}",seats[0].ended);
        honest.vanish();rogue.vanish();
    }
}
/// The connection lost at each step of joining: the host's room takes the next player as before.
#[test]
fn connections_lost_at_every_step_of_joining_leave_the_room_open(){
    let (host,invite)=Seat::host();let mut seats=vec![host];
    let parsed=Invite::parse(&invite).unwrap();
    let runtime=tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
    let o=options("Gone");
    let hello=encode(&Wire::Hello{version:VERSION,token:parsed.token.clone(),identity:crate::identity::identity("",&o.build,&[]).unwrap(),name:"Gone".into(),build:Some(o.build)}).unwrap();
    // Not even a stream; nothing said; its length cut short; half a request; garbage; a whole one and gone.
    let steps:[Option<Vec<u8>>;7]=[None,Some(vec![]),Some(hello[..2].to_vec()),Some(hello[..hello.len()/2].to_vec()),Some([&[9u8,0,0,0][..],&b"\"garbage\""[..]].concat()),Some(hello.clone()),Some([&hello[..],&hello[..],&hello[..hello.len()/3]].concat())];
    for (n,bytes) in steps.into_iter().enumerate(){
        runtime.block_on(async{
            let endpoint=endpoint_builder(false).unwrap().bind().await.unwrap();
            let conn=tokio::time::timeout(Duration::from_secs(10),endpoint.connect(parsed.endpoint,ALPN)).await.unwrap().unwrap();
            if let Some(bytes)=bytes{let (mut send,_recv)=conn.open_bi().await.unwrap();let _=send.write_all(&bytes).await;tokio::time::sleep(Duration::from_millis(50)).await;}
            conn.close(0u32.into(),b"");endpoint.close().await;
        });
        for _ in 0..10{seats[0].step(9);std::thread::sleep(Duration::from_millis(5));}
        assert!(seats[0].ended.is_none(),"step {n}: {:?}",seats[0].ended);
    }
    seats.push(Seat::join(&invite,"Next"));
    play(&mut seats,2,40,"the match after them",|s|s.iter().all(|p|p.frames>=20));
    no_one_out(&seats);
}

// ---- A host that says anything ----

/// The host's "out of sync, start again" many times over: each made the game a copy of the whole match.
#[tokio::test(start_paused=true)]
async fn a_host_asking_for_a_resync_again_and_again_is_stopped(){
    let mut st=guest_state(room(2),1,true);
    let mut script:Vec<Wire>=(1..=50).map(|n|Wire::Frame(Frame{number:n,actions:Vec::new()})).collect();
    script.extend((0..500).map(|_|Wire::Resync{frame:3}));
    let (_,events)=outcome(&mut st,script).await;
    let copies=events.iter().filter(|e|matches!(e,Event::Resync{..})).count();
    assert!(copies<=8,"{copies} copies of the match");
}
/// `session`, with an error (the match closed with a reason) as an end too.
async fn outcome(st:&mut GuestState,script:Vec<Wire>)->(Result<SessionEnd,String>,Vec<Event>){
    let (guest_end,host_end)=tokio::io::duplex(1<<20);
    let task=tokio::spawn(says(script)(host_end));
    let (mut r,mut w)=tokio::io::split(guest_end);
    let (_tx,mut commands)=channel::channel(8);let (events,rx)=mpsc::sync_channel(1<<12);
    let end=guest_session(None,&mut w,&mut r,st,&mut Fetch::default(),&mut manifests::Gate::new(None),&mut commands,&events).await;
    task.abort();
    (end,rx.try_iter().collect())
}
proptest!{
    #![proptest_config(ProptestConfig{cases:if cfg!(debug_assertions){96}else{512},..Default::default()})]
    /// Any messages in any order from a host, in the room and in the match: the guest's session ends
    /// (this host falls silent after them) with a reason, in time, never a panic.
    #[test]fn any_messages_from_a_host_end_with_a_reason(picks in prop::collection::vec(any::<prop::sample::Index>(),0..80),running in any::<bool>(),number in any::<u64>()){
        let all=every_message();
        let mut script:Vec<Wire>=picks.iter().map(|i|i.get(&all).clone()).collect();
        // (Numbers from nowhere, too.)
        script.push(Wire::Frame(Frame{number,actions:Vec::new()}));script.push(Wire::Resync{frame:number});script.push(Wire::State{frame:number,size:number,offset:number,data:"AAEC".into()});
        script.push(Wire::Pong(number));script.push(Wire::AssetRequest{digest:"00".repeat(32),offset:number});script.push(Wire::AssetChunk{digest:"00".repeat(32),offset:number,data:"AAEC".into()});
        let runtime=tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap();
        runtime.block_on(async{
            let mut st=guest_state(room(2),1,running);
            let started=tokio::time::Instant::now();
            let (end,_)=outcome(&mut st,script).await;
            prop_assert!(started.elapsed()<LOBBY_SILENT+Duration::from_secs(5));
            let why=match end{Ok(end)=>dropped(end),Err(e)=>e};
            prop_assert!(!why.is_empty());
            Ok(())
        })?;
    }
    /// Any messages from any player to a match being hosted, and from a host to a guest: each is taken or
    /// refused, and the host still makes frames that every guest can play.
    #[test]fn any_messages_to_a_match_are_taken_or_refused(picks in prop::collection::vec((prop::option::of(0u8..6),any::<prop::sample::Index>(),any::<u64>(),0u8..4),0..300)){
        let all=every_message();
        play_out(picks.into_iter().map(|(from,which,n,kind)|{
            // (Mostly the match's own kinds, with likely numbers.)
            let n=if n%8==0{n}else{n%40};
            (from,match kind{0=>which.get(&all).clone(),1=>Wire::Input{sequence:n,action:Action::Remove{slot:(n%5) as u8}},2=>Wire::Ack{frame:n,digest:[(n%2) as u8;32]},_=>Wire::Frame(Frame{number:n,actions:Vec::new()})})
        }).collect());
    }
}
