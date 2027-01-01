//! The room and the match over a bad line (bad_network.rs), with 2, 3 and 4 players: every match goes on, with
//! the same frames for everyone. The packets' luck comes from a seed (RRBTD6_TEST_SEED tries another one), so a
//! failure mostly comes back with the same seed; the clocks are real, so not to the packet.
use super::*;
use super::bad_network::*;
use super::tests::{Seat,play,same_frames,ONLINE};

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

/// `started`, with every player able to tell whose network is out (`online`: a relay was reached) or not (LAN).
fn started_as(net:&Net,players:usize,online:bool)->Vec<Seat>{
    let name=|i:usize|format!("{} {i}",if online{ONLINE}else{"Player"});
    let (host,invite)=Seat::host_as(net.options(0,&name(0)));let mut seats=vec![host];
    for i in 1..players{
        seats.push(Seat::new(Client::join(net.options(i,&name(i)),Invite::parse(&invite).unwrap()),false));
        play(&mut seats,99,30,"joining",|s|s[i].slot==i as u8||s[i].ended.is_some());
    }
    let mut settings=seats[0].room().unwrap().settings.clone();settings.map="MonkeyMeadow".into();settings.difficulty=2;
    seats[0].send(Command::Settings(settings));seats[0].send(Command::Ready(true));seats[0].ready();
    play(&mut seats,players,60,"the match",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
    seats
}
/// So many seconds go by; halfway, and a little before the end, each player does something.
fn meanwhile(seats:&mut [Seat],sent:&mut [u64],seconds:u64){
    let n=seats.len();let since=Instant::now();let mut done=0;
    while since.elapsed()<Duration::from_secs(seconds){
        for s in seats.iter_mut(){s.step(n);}
        if done<2&&since.elapsed()>Duration::from_millis([seconds*500,seconds*1000-1500][done]){
            done+=1;for (s,k) in seats.iter_mut().zip(sent.iter_mut()).filter(|(s,_)|s.ended.is_none()){*k+=1;s.send(Command::Input{sequence:*k,action:Action::StartRound});}
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
/// All of them in one match again: one hosts, and what everyone did is in it, once. Whose attempts ran out presses Rejoin.
fn together_again(net:&Net,seats:&mut [Seat],sent:&[u64],online:bool,at:&str)->usize{
    let n=seats.len();
    for i in 0..n{if seats[i].ended.is_some(){
        println!("{at}: player {i} out ({:?}), rejoins",seats[i].ended);
        let ticket=seats[i].ticket.clone().unwrap();seats[i]=Seat::rejoin_as(ticket,net.options(i,if online{ONLINE}else{"Back"}));
    }}
    play(seats,n,90,at,|s|s.iter().filter(|p|p.hosting).count()==1&&s.iter().all(|p|(0..n).all(|i|p.seen.contains(&(i as u8,sent[i])))));
    goes_on(seats,60,at);
    assert_eq!(seats.iter().filter(|s|s.hosting).count(),1,"{at}");
    let host=seats.iter().position(|s|s.hosting).unwrap();println!("{at}: slot {host} hosts, undone {:?}",undone(seats));
    same_frames(seats);host
}
fn undone(seats:&[Seat])->Vec<usize>{seats.iter().map(|s|s.resyncs.len()).collect()}

/// Two players, one's network out. Online, that one waits ("Reconnecting", as in BTD6) and the other plays on: nothing is undone. In a
/// LAN neither can tell whose network it is: both play on after the hold, and the one that got further keeps the match.
#[test]
fn two_players_one_of_them_cut_off(){
    std::thread::scope(|s|for online in [true,false]{for who in 0..2usize{for seconds in [5u64,18,60]{s.spawn(move||{
        let at=format!("online {online}, player {who} out for {seconds} s");
        let net=net(2,ROUGH);let mut seats=started_as(&net,2,online);let mut sent=[1;2];let before=seats[who].frames;
        net.out(who,true);meanwhile(&mut seats,&mut sent,seconds);
        let frames=[seats[0].frames,seats[1].frames];let hosting=[seats[0].hosting,seats[1].hosting];
        println!("{at}: frames {frames:?} from {before}, hosting {hosting:?}");
        if online{assert!(frames[who]<=before+20,"{at}: it played on alone");}
        net.out(who,false);let host=together_again(&net,&mut seats,&sent,online,&at);
        if online{assert_eq!(undone(&seats),[0,0],"{at}");}
        else if hosting==[true,true]&&frames[0].abs_diff(frames[1])>30{
            let keeps=(frames[1]>frames[0]) as usize;assert!(host==keeps&&seats[keeps].resyncs.is_empty(),"{at}: the one further along keeps it");
        }
    });}}});
}

/// Three and four players, one's network out, the host's or a guest's: whatever that one does alone, the others' match goes on.
#[test]
fn one_player_cut_off_never_undoes_the_others_match(){
    std::thread::scope(|s|for online in [true,false]{for n in [3usize,4]{for who in [0,n-1]{for seconds in [5u64,18,60]{s.spawn(move||{
        let at=format!("online {online}, {n} players, player {who} out for {seconds} s");
        let net=net(n,ROUGH);let mut seats=started_as(&net,n,online);let mut sent=vec![1;n];let before=seats[who].frames;
        net.out(who,true);meanwhile(&mut seats,&mut sent,seconds);
        println!("{at}: frames {:?} from {before}, hosting {:?}",seats.iter().map(|s|s.frames).collect::<Vec<_>>(),seats.iter().map(|s|s.hosting).collect::<Vec<_>>());
        if online{assert!(seats[who].frames<=before+20,"{at}: it played on alone");}
        net.out(who,false);together_again(&net,&mut seats,&sent,online,&at);
        for i in (0..n).filter(|i|*i!=who||online){assert!(seats[i].resyncs.is_empty(),"{at}: player {i}'s match was undone");}
    });}}}});
}

/// Four players, two and two of them apart, each pair online: one match in the end.
#[test]
fn two_against_two_end_in_one_match(){
    std::thread::scope(|s|for online in [true,false]{for side in [[0usize,1],[0,3]]{for seconds in [5u64,18,60]{s.spawn(move||{
        let at=format!("online {online}, {side:?} apart from the others for {seconds} s");
        let net=net(4,ROUGH);let mut seats=started_as(&net,4,online);let mut sent=vec![1;4];
        net.split(Some(&side));meanwhile(&mut seats,&mut sent,seconds);
        println!("{at}: frames {:?}, hosting {:?}",seats.iter().map(|s|s.frames).collect::<Vec<_>>(),seats.iter().map(|s|s.hosting).collect::<Vec<_>>());
        net.split(None);together_again(&net,&mut seats,&sent,online,&at);
        let whole=|pair:[usize;2]|pair.iter().all(|&i|seats[i].resyncs.is_empty());
        let others=[1,2,3].into_iter().filter(|i|!side.contains(i)).collect::<Vec<_>>();
        assert!(whole(side)||whole([others[0],others[1]]),"{at}: one pair's match goes on as it was");
    });}}});
}

/// The host's network goes, then that of the one who took over. The last two keep their match, whoever comes back first.
#[test]
fn two_changes_of_host_in_a_row(){
    std::thread::scope(|s|for online in [true,false]{for first in [0usize,1]{for seconds in [18u64,60]{s.spawn(move||{
        let at=format!("online {online}, {seconds} s each, player {first} back first");
        let net=net(4,ROUGH);let mut seats=started_as(&net,4,online);let mut sent=vec![1;4];
        net.out(0,true);meanwhile(&mut seats,&mut sent,seconds);
        net.out(1,true);meanwhile(&mut seats,&mut sent,seconds);
        println!("{at}: frames {:?}, hosting {:?}",seats.iter().map(|s|s.frames).collect::<Vec<_>>(),seats.iter().map(|s|s.hosting).collect::<Vec<_>>());
        net.out(first,false);meanwhile(&mut seats,&mut sent,8);net.out(1-first,false);
        together_again(&net,&mut seats,&sent,online,&at);
        assert!(seats[2].resyncs.is_empty()&&seats[3].resyncs.is_empty(),"{at}: the last two's match was undone");
    });}}});
}

/// The host's game closes while the guest's network is out: the guest goes on alone once it is back, and the host can rejoin.
#[test]
fn the_host_closes_while_the_guest_is_cut_off(){
    std::thread::scope(|s|for online in [true,false]{for seconds in [5u64,18,60]{s.spawn(move||{
        let at=format!("online {online}, out for {seconds} s");
        let net=net(2,ROUGH);let mut seats=started_as(&net,2,online);
        net.out(1,true);meanwhile(&mut seats,&mut [1;2],2);
        let ticket=seats[0].ticket.clone().unwrap();seats[0].client_gone();
        let since=Instant::now();
        play(&mut seats[1..],2,seconds+5,&at,|_|since.elapsed()>Duration::from_secs(seconds));
        net.out(1,false);let frames=seats[1].frames;
        play(&mut seats[1..],2,60,&at,|s|s[0].ended.is_some()||s[0].hosting&&s[0].frames>=frames+20);
        assert!(seats[1].ended.is_none(),"{at}: {:?}",seats[1].ended);
        seats[0]=Seat::rejoin_as(ticket,net.options(0,if online{ONLINE}else{"Back"}));
        goes_on(&mut seats,60,&at);println!("{at}: slot 1 hosts, slot 0 is back");
        assert!(seats[1].hosting&&!seats[0].hosting&&seats[1].resyncs.is_empty(),"{at}");same_frames(&mut seats);
    });}});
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
