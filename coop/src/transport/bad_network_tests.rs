//! The room and the match over a bad line (bad_network.rs), with 2, 3 and 4 players: every match goes on, with
//! the same frames for everyone. The packets' luck comes from a seed (RRBTD6_TEST_SEED tries another one), so a
//! failure mostly comes back with the same seed; the clocks are real, so not to the packet.
use super::*;
use super::bad_network::*;
use super::tests::{Seat,play,same_frames};

fn net(players:usize,weather:Weather)->Net{
    let seed=std::env::var("RRBTD6_TEST_SEED").ok().and_then(|s|s.parse().ok()).unwrap_or(1u64);
    Net::new(seed.wrapping_mul(10)+players as u64,weather)
}
/// The same story with 2, 3 and 4 players, side by side.
fn each(story:impl Fn(usize)+Sync){let story=&story;std::thread::scope(|s|for n in 2..=4{s.spawn(move||story(n));});}
/// A room with everyone in it. (`play` readies the players once a room has as many as it is told of: 99 is never.)
fn room(net:&Net,players:usize)->Vec<Seat>{
    let (host,invite)=Seat::host_as(net.options(0,"Host"));
    let mut seats=vec![host];
    for i in 1..players{
        seats.push(Seat::new(Client::join(net.options(i,&format!("Guest {i}")),Invite::parse(&invite).unwrap()),false));
        play(&mut seats,99,30,"joining",|s|s[i].slot==i as u8||s[i].ended.is_some());
    }
    play(&mut seats,99,30,"everyone in the room",|s|s.iter().all(|p|p.room().is_some_and(|r|r.players.len()==players)));
    seats
}
/// A match under way.
fn started(net:&Net,players:usize)->Vec<Seat>{
    let mut seats=room(net,players);
    let mut settings=seats[0].room().unwrap().settings.clone();settings.map="MonkeyMeadow".into();settings.difficulty=2;
    seats[0].send(Command::Settings(settings));seats[0].send(Command::Ready(true));seats[0].ready();
    play(&mut seats,players,60,"the match",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
    seats
}
/// The match goes on for all of `seats`, nobody out of it.
fn goes_on(seats:&mut [Seat],seconds:u64,what:&str){
    let players=seats.len();let at=seats.iter().map(|s|s.frames).max().unwrap();
    play(seats,players,seconds,what,|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+20));
    nobody_out(seats);
}
fn nobody_out(seats:&[Seat]){assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|(s.slot,&s.ended)).collect::<Vec<_>>());}
/// The player leaves: it says goodbye.
fn leaves(seat:&mut Seat){seat.client=None;}

#[test]
fn a_match_starts_and_everyone_gets_the_same_frames(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);
    goes_on(&mut seats,30,"the match going on");same_frames(&mut seats);
});}

/// Its game closes twice, and each time it comes back with its ticket.
#[test]
fn a_player_whose_game_crashes_twice_comes_back_twice(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);
    for time in 0..2{
        let ticket=seats[n-1].ticket.clone().unwrap();seats[n-1].client_gone();
        goes_on(&mut seats[..n-1],30,"the others meanwhile");
        seats[n-1]=Seat::rejoin_as(ticket,net.options(n-1,"Back"));
        play(&mut seats,n,60,"its ticket for the next time",|s|s[n-1].ticket.is_some()||s[n-1].ended.is_some());
        goes_on(&mut seats,60,if time==0{"back once"}else{"back twice"});
    }
    same_frames(&mut seats);
});}

/// The others hear that it left, not that its connection dropped (its towers and cash would wait for it to come back).
#[test]
fn a_player_leaving_leaves_the_others_their_match(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);let who=n as u8-1;
    leaves(&mut seats[n-1]);let others=&mut seats[..n-1];
    play(others,n,20,"told that it left",|s|s.iter().all(|p|p.gone==[who]||!p.away.is_empty()));
    assert!(others.iter().all(|p|p.away.is_empty()),"taken for a lost connection: {:?}",others.iter().map(|p|&p.away).collect::<Vec<_>>());
    goes_on(others,30,"the others going on");same_frames(others);
});}

#[test]
fn a_host_leaving_leaves_the_others_their_match(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);
    leaves(&mut seats[0]);
    goes_on(&mut seats[1..],60,"the others going on");same_frames(&mut seats[1..]);
});}

#[test]
fn a_crashed_host_comes_back_to_the_match_the_others_went_on_with(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);
    let ticket=seats[0].ticket.clone().unwrap();seats[0].client_gone();
    goes_on(&mut seats[1..],60,"the others going on");
    seats[0]=Seat::rejoin_as(ticket,net.options(0,"Back"));
    goes_on(&mut seats,60,"the old host back");same_frames(&mut seats);
});}

/// Co-op has no pause: a game that stands still (a window being moved, a slow computer) is one. Its connection is fine.
#[test]
fn a_game_that_stands_still_for_a_while_catches_up(){each(|n|{
    let net=net(n,ROUGH);let mut seats=started(&net,n);
    let pause=Instant::now()+Duration::from_secs(8);
    while Instant::now()<pause{for s in &mut seats[..n-1]{s.step(n);}std::thread::sleep(Duration::from_millis(5));}
    goes_on(&mut seats,60,"all of them again");same_frames(&mut seats);
});}

/// Each player's network goes out for 13 seconds in turn, the host's too: long enough for the others to go on without it.
#[test]
fn a_network_that_goes_out_and_comes_back_splits_no_match(){
    std::thread::scope(|s|for who in 0..3{s.spawn(move||{
        let net=net(3,ROUGH);let mut seats=started(&net,3);
        net.out(who,true);let since=Instant::now();
        play(&mut seats,3,60,"the network out",|_|since.elapsed()>Duration::from_secs(13));
        net.out(who,false);
        goes_on(&mut seats,60,"the network back");same_frames(&mut seats);
    });});
}

#[test]
fn a_match_comes_through_a_storm(){
    let net=net(4,STORM);let mut seats=started(&net,4);let since=Instant::now();
    play(&mut seats,4,60,"the storm",|s|since.elapsed()>Duration::from_secs(20)||s.iter().any(|p|p.ended.is_some()));
    nobody_out(&seats);
    net.weather(CALM);
    goes_on(&mut seats,60,"the calm after");same_frames(&mut seats);
}

/// The host leaves the room before the match: the next player has it, and can start.
#[test]
fn a_room_goes_on_when_its_host_leaves(){each(|n|{
    let net=net(n,ROUGH);let mut seats=room(&net,n);
    leaves(&mut seats[0]);let mut seats=seats.split_off(1);
    if n==2{play(&mut seats,99,60,"the room handed over",|s|s[0].took_over||s[0].ended.is_some());nobody_out(&seats);return;}
    play(&mut seats,n-1,90,"the match",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=20));
    nobody_out(&seats);same_frames(&mut seats);
});}

/// The host leaves the room just as one guest's network is out for a moment, so that guest never hears the goodbye
/// and only notices the silence, 15 to 20 seconds after the others. Still one room for everyone left: the player
/// after the late one used to host a room of its own by then, and a new host had given the late one's seat away.
#[test]
fn a_guest_who_misses_the_hosts_goodbye_ends_up_in_the_same_room(){
    std::thread::scope(|s|for late in 1..=2{s.spawn(move||{
        let net=net(3,CALM);let mut seats=room(&net,3);
        net.out(late,true);leaves(&mut seats[0]);let since=Instant::now();
        let mut seats=seats.split_off(1);
        play(&mut seats,99,10,"the network out",|_|since.elapsed()>Duration::from_millis(1500));
        net.out(late,false);
        play(&mut seats,2,90,"the match",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.took_over)||s.iter().all(|p|p.frames>=20));
        nobody_out(&seats);
        assert_eq!(seats.iter().map(|s|s.took_over).collect::<Vec<_>>(),[true,false],"guest {late} was late: one player hosts, the lowest");
        same_frames(&mut seats);
    });});
}

/// The host's mods reach every guest whole.
#[test]
fn the_hosts_mods_arrive(){each(|n|{
    let net=net(n,ROUGH);let mut seats=room(&net,n);
    let bytes:Vec<u8>=(0..400_000u32).map(|k|(k.wrapping_mul(31)>>3) as u8).collect();
    let digest=blake3::hash(&bytes).to_hex().to_string();
    let files=vec![AssetFile{path:"assets/pictures/a.bin".into(),size:bytes.len() as u64,digest:digest.clone()}];
    let package=ModPackage::with_assets(r#"{"api_version":1,"id":"pictures","name":"Pictures","version":"1"}"#.into(),files.clone()).unwrap();
    seats[0].send(Command::Assets([(digest,Arc::new(bytes))].into_iter().collect()));seats[0].send(Command::Mods(vec![package]));
    play(&mut seats,99,30,"the room with the mods",|s|s.iter().all(|p|p.room().is_some_and(|r|r.mods.len()==1)));
    for guest in &seats[1..]{guest.send(Command::Fetch(files.clone()));}
    // (A file whose bytes aren't the listed ones is refused, and the guest is out: see Fetch.)
    play(&mut seats,99,90,"every guest's download",|s|s[1..].iter().all(|p|p.downloaded>=400_000)||s.iter().any(|p|p.ended.is_some()));
    nobody_out(&seats);
});}

#[test]
fn a_player_on_another_version_is_told_so(){
    let net=net(2,ROUGH);let (mut host,invite)=Seat::host_as(net.options(0,"Host"));
    let mut other=net.options(1,"Other");other.protocol=VERSION+1;
    let mut guest=Seat::new(Client::join(other,Invite::parse(&invite).unwrap()),false);
    let end=Instant::now()+Duration::from_secs(30);
    while guest.ended.is_none()&&Instant::now()<end{host.step(99);guest.step(99);std::thread::sleep(Duration::from_millis(5));}
    assert!(guest.ended.as_ref().is_some_and(|e|e.contains("Both players need the same version")),"{:?}",guest.ended);
    assert!(host.room().is_none_or(|r|r.players.len()==1));
}
