use super::*;
use iroh::{Endpoint,endpoint::{Connection,RecvStream,SendStream,presets}};
use std::{collections::{HashMap,VecDeque},path::PathBuf,sync::{Arc,atomic::{AtomicBool,AtomicU8,Ordering},mpsc::{self,Receiver,SyncSender}},time::{Duration,Instant}};
use tokio::{io::{AsyncRead,AsyncReadExt,AsyncWrite,AsyncWriteExt},sync::{mpsc as channel,oneshot}};

#[derive(Clone)]
pub struct Options{
    pub name:String,pub identity:String,pub force_relay:bool,
    /// The player's fixed UDP port for matches, to forward on a router (0: the system picks one).
    pub port:u16,
    /// List a hosted room with the room code service for a short code (codes.rs).
    pub room_codes:bool,
    /// The simulation's data files (JSON), hashed canonically into the identity with `build`
    /// (identity.rs) on the worker, never on a render frame. A missing file counts as missing.
    pub identity_files:Vec<PathBuf>,
    /// The player's mods folder: a room's mod.json already there isn't downloaded again.
    pub mods_dir:Option<PathBuf>,
    /// This copy's versions: in the identity, and sent so a host can say what differs.
    pub build:crate::Build,
    /// Tests: the co-op protocol version this client speaks (another than VERSION plays an older
    /// or newer build).
    #[cfg(test)]pub(crate) protocol:u32,
    /// Tests: this player's place in a made-up network (bad_network.rs).
    #[cfg(test)]pub(crate) net:Option<bad_network::Plug>,
}
impl Options{pub fn new(name:impl Into<String>,identity:impl Into<String>)->Self{Self{name:name.into(),identity:identity.into(),mods_dir:None,force_relay:false,port:0,room_codes:true,identity_files:Vec::new(),build:Default::default(),#[cfg(test)]protocol:VERSION,#[cfg(test)]net:None}}
    /// The co-op protocol version this client speaks.
    fn protocol(&self)->u32{
        #[cfg(test)]{self.protocol}
        #[cfg(not(test))]{VERSION}
    }
}
/// The worker's stop signal (Client.stop): running, leaving (a Leave was sent: the worker gets
/// LEAVE_GRACE to say goodbye and finish on its own), or stop now.
/// RRBTD6_COOP_DEBUG: the connection's decisions on stderr (tools/coop_soak runs).
macro_rules! debug{($($t:tt)*)=>{if std::env::var_os("RRBTD6_COOP_DEBUG").is_some(){eprintln!("co-op: {}",format!($($t)*));}}}
const RUNNING:u8=0;const LEAVING:u8=1;const STOP:u8=2;
/// How long a leaving worker may take to tell the others before it is cut off: the host waits
/// 300 ms after its goodbyes so they go out before the connection closes.
const LEAVE_GRACE:Duration=Duration::from_millis(1500);
pub struct Client{tx:channel::Sender<Command>,rx:Receiver<Event>,stop:Arc<AtomicU8>,
    /// The worker is done, its last event (why it stopped) already sent.
    finished:Arc<AtomicBool>,
    /// Closed without leaving the match (suspend).
    quiet:bool,
    /// Suspended: the command channel is kept open here until the worker has stopped. A closed
    /// channel reads as leaving to the worker, which would tell the others this player left.
    parked:Arc<std::sync::Mutex<Option<channel::Sender<Command>>>>,
    /// Commands past a full command channel, sent in order as it frees up (send / poll): a game
    /// replaying a long backlog (a rejoin's catch-up) acknowledges thousands of frames at once.
    overflow:std::sync::Mutex<VecDeque<Command>>}
/// Commands a Client holds past its full command channel before `send` fails.
const CLIENT_OVERFLOW:usize=1<<16;
const BUSY:&str="Connection is busy or closed";
impl Client{
    pub fn host(options:Options,settings:Settings)->Self{Self::spawn(options,Role::Host(settings))}
    pub fn join(options:Options,invite:Invite)->Self{Self::spawn(options,Role::Join(invite))}
    /// Joins by a short room code (codes::normalize), looked up with the room code service.
    pub fn join_code(options:Options,code:String)->Self{Self::spawn(options,Role::Code(code))}
    /// Back into a running match after closing the game (a saved Ticket): the match replays
    /// from its start, then goes on live.
    pub fn rejoin(options:Options,ticket:Ticket)->Result<Self,String>{let invite=Invite::parse(&ticket.invite)?;Ok(Self::spawn(options,Role::Rejoin(invite,ticket)))}
    /// Read-only status check. Wait for is_closed before using the same endpoint to rejoin.
    pub fn check_rejoin(options:Options,ticket:Ticket)->Result<(Self,Receiver<bool>),String>{
        let invite=Invite::parse(&ticket.invite)?;
        let (tx,rx)=mpsc::sync_channel(1);
        Ok((Self::spawn(options,Role::Check(invite,ticket,tx)),rx))
    }
    fn spawn(options:Options,role:Role)->Self{
        raise_open_file_limit();
        let (tx,commands)=channel::channel(256);let (events,rx)=mpsc::sync_channel(65536);
        let stop=Arc::new(AtomicU8::new(RUNNING));let shutdown=stop.clone();let failed=events.clone();
        let finished=Arc::new(AtomicBool::new(false));let done=Finished(finished.clone());let spawn_failed=finished.clone();
        let parked=Arc::new(std::sync::Mutex::new(None));let held=parked.clone();
        if std::thread::Builder::new().name("private-coop".into()).spawn(move||{
            // (Set once the thread ends, even by a panic: after its last event.)
            let _done=done;let _held=held;
            let result=tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build();
            match result{
                Ok(runtime)=>{if let Err(error)=runtime.block_on(run(options,role,commands,&events,shutdown)){emit(&events,Event::Error(error));}},
                Err(_)=>emit(&events,Event::Error("Could not start networking".into())),
            }
        }).is_err(){emit(&failed,Event::Error("Could not start the connection worker".into()));spawn_failed.store(true,Ordering::Release);}
        Self{tx,rx,stop,finished,quiet:false,parked,overflow:Default::default()}
    }
    /// Moves held commands into the channel while it has room: Err once it is closed.
    fn flush(&self,held:&mut VecDeque<Command>)->Result<(),String>{
        while let Some(command)=held.pop_front(){match self.tx.try_send(command){
            Ok(())=>{},
            Err(channel::error::TrySendError::Full(command))=>{held.push_front(command);break},
            Err(channel::error::TrySendError::Closed(_))=>return Err(BUSY.into()),
        }}
        Ok(())
    }
    pub fn send(&self,command:Command)->Result<(),String>{
        let mut held=self.overflow.lock().map_err(|_|BUSY.to_owned())?;
        self.flush(&mut held)?;
        if held.is_empty(){match self.tx.try_send(command){
            Ok(())=>return Ok(()),
            Err(channel::error::TrySendError::Full(command))=>held.push_back(command),
            Err(channel::error::TrySendError::Closed(_))=>return Err(BUSY.into()),
        }}else{held.push_back(command);}
        if held.len()>CLIENT_OVERFLOW{return Err(BUSY.into());}
        Ok(())
    }
    /// The connection worker has stopped. Its last events (why: a refusal, a lost connection)
    /// were sent before this turns true, so poll once more after it does to read them.
    pub fn is_closed(&self)->bool{self.finished.load(Ordering::Acquire)}
    /// Closes the connection without leaving the match: as closing the game, it can be rejoined.
    pub fn suspend(mut self){self.quiet=true;}
    pub fn poll(&self)->impl Iterator<Item=Event>+'_ {
        if let Ok(mut held)=self.overflow.lock()&&!held.is_empty(){let _=self.flush(&mut held);}
        self.rx.try_iter()
    }
}
impl Drop for Client{fn drop(&mut self){
    if self.quiet&&let Ok(mut parked)=self.parked.lock(){*parked=Some(self.tx.clone());}
    // Leaving: the worker says goodbye first (the host tells its guests the room closed) and is
    // only cut off if that takes too long. Cutting it off at once could close the connection
    // before the goodbye went out, and the guests would read it as a lost connection.
    let leaving=!self.quiet&&self.tx.try_send(Command::Leave).is_ok();
    self.stop.store(if leaving{LEAVING}else{STOP},Ordering::Release);
}}
fn emit(events:&SyncSender<Event>,event:Event){let _=events.try_send(event);}
/// Marks the worker finished when dropped (after its last event).
struct Finished(Arc<AtomicBool>);
impl Drop for Finished{fn drop(&mut self){self.0.store(true,Ordering::Release);}}
fn error(e:impl std::fmt::Display)->String{format!("{e}")}
/// The longest wait for the rest of a message once its length has arrived: a peer that sends
/// part of one and stops can't hold a reader forever (waiting for the next message's length has
/// no limit here: each loop has its own silence timeout).
pub(crate) const BODY_TIMEOUT:Duration=Duration::from_secs(10);
/// A message on the wire: its JSON's length (4 bytes, little-endian, 1 to MAX_FRAME), then the JSON.
pub(crate) fn encode(message:&Wire)->Result<Vec<u8>,String>{
    let body=match manifests::left_out(message){Some(m)=>serde_json::to_vec(&m),None=>serde_json::to_vec(message)}.map_err(error)?;
    if body.len()>MAX_FRAME{return Err("Network message too large".into());}
    let mut frame=Vec::with_capacity(body.len()+4);
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());frame.extend_from_slice(&body);
    Ok(frame)
}
/// A message's JSON (after its length): an error for anything that isn't one, never a panic.
pub(crate) fn decode(body:&[u8])->Result<Wire,String>{
    if body.is_empty()||body.len()>MAX_FRAME{return Err("Invalid network frame length".into());}
    serde_json::from_slice(body).map_err(|_|"Invalid network message".into())
}
async fn read<R:AsyncRead+Unpin>(recv:&mut R)->Result<Wire,String>{
    let mut length=[0;4];recv.read_exact(&mut length).await.map_err(error)?;
    let length=u32::from_le_bytes(length) as usize;
    if length==0||length>MAX_FRAME{return Err("Invalid network frame length".into());}
    let mut body=vec![0;length];
    tokio::time::timeout(BODY_TIMEOUT,recv.read_exact(&mut body)).await.map_err(|_|"A network message stopped arriving partway".to_owned())?.map_err(error)?;
    decode(&body)
}
async fn write<W:AsyncWrite+Unpin>(send:&mut W,message:&Wire)->Result<(),String>{
    let frame=encode(message)?;
    tokio::time::timeout(Duration::from_secs(8),send.write_all(&frame)).await.map_err(|_|"Connection timed out".to_owned())?.map_err(error)
}
/// Lets this game have more files and sockets open at once than Linux (1024) and macOS (256)
/// allow a program by default, up to the system's own limit. With the network gone, iroh looks up
/// its relay servers again and again (each lookup a socket of its own, as many as it has tried
/// since the network went, each waiting for its answer) and reached those defaults within a second
/// on Linux: everything else this game opened then failed (a texture, a save, a screenshot).
fn raise_open_file_limit(){
    #[cfg(unix)]
    {
        static ONCE:std::sync::Once=std::sync::Once::new();
        ONCE.call_once(||unsafe{
            let mut limit:libc::rlimit=std::mem::zeroed();
            if libc::getrlimit(libc::RLIMIT_NOFILE,&mut limit)!=0{return;}
            // (macOS refuses more than OPEN_MAX, whatever its hard limit says.)
            let most:libc::rlim_t=if cfg!(target_os="macos"){10240}else{65536};
            let want=limit.rlim_max.min(most);
            if limit.rlim_cur<want{limit.rlim_cur=want;libc::setrlimit(libc::RLIMIT_NOFILE,&limit);}
        });
    }
}
/// What a client does: host a room, join one (by invite or short code), or rejoin a match.
enum Role{Host(Settings),Join(Invite),Code(String),Rejoin(Invite,Ticket),Check(Invite,Ticket,SyncSender<bool>)}
/// Whether to ask the router to forward this game's port (UPnP, PCP, NAT-PMP: iroh's port mapper,
/// so that players connect directly more often). Never in a test or a test tool: they leave the
/// router as it is. RRBTD6_COOP_NO_PORTMAP=1 turns it off by hand.
fn port_mapping()->bool{
    !cfg!(test)&&["RRBTD6_AUTOTEST","RRBTD6_COOP_PLAYTEST","RRBTD6_COOP_NO_PORTMAP","SOAK_ROLE","CARGO_MANIFEST_DIR"].iter().all(|v|std::env::var_os(v).is_none())
}
/// The match's endpoint on the player's fixed port, when it is free (else one the system picks:
/// a second copy on one computer, or another program on that port).
fn fixed_port(mut builder:iroh::endpoint::Builder,port:u16)->Result<iroh::endpoint::Builder,String>{
    if port==0||std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED,port)).is_err(){
        if port!=0{eprintln!("co-op: port {port} is taken; the system picks one this time");}
        return Ok(builder);
    }
    builder=builder.bind_addr((std::net::Ipv4Addr::UNSPECIFIED,port)).map_err(|e|e.to_string())?;
    builder.bind_addr_with_opts((std::net::Ipv6Addr::UNSPECIFIED,port),iroh::endpoint::BindOpts::default().set_is_required(false)).map_err(|e|e.to_string())
}
/// A connection is reported as relayed once it has stayed so this long (each one starts on the
/// relay and usually finds a direct path within a few seconds).
const RELAYED_AFTER:Duration=Duration::from_secs(8);
/// Since when a connection has used the relay, and what was last said of it.
#[derive(Default)]
struct RelayWatch{since:Option<Instant>,said:bool}
impl RelayWatch{
    /// The connection's path in use looks like this now; the new answer, when it changes.
    fn see(&mut self,relay:bool,now:Instant)->Option<bool>{
        let since=if relay{Some(*self.since.get_or_insert(now))}else{self.since=None;None};
        let say=since.is_some_and(|t|now.duration_since(t)>=RELAYED_AFTER);
        (say!=self.said).then(||{self.said=say;say})
    }
}
/// Watches whether `conn` goes through the relay, sending each change. Never returns.
async fn watch_relay<T:Send>(conn:&Connection,out:&channel::Sender<T>,change:impl Fn(bool)->T){
    let mut watch=RelayWatch::default();
    let mut tick=tokio::time::interval(Duration::from_secs(1));
    loop{
        tick.tick().await;
        let relay=conn.paths().iter().any(|p|p.is_selected()&&p.is_relay());
        if let Some(said)=watch.see(relay,Instant::now())&&out.send(change(said)).await.is_err(){break;}
    }
    std::future::pending::<()>().await;
}

#[cfg(test)]
mod relay_tests{
    use super::*;
    #[test]fn a_connection_is_said_to_be_relayed_only_once_it_stays_so(){
        let (start,mut watch)=(Instant::now(),RelayWatch::default());
        let at=|s|start+Duration::from_secs(s);
        assert_eq!(watch.see(true,at(0)),None);
        assert_eq!(watch.see(true,at(5)),None);
        // A direct path found in time: nothing was ever said.
        assert_eq!(watch.see(false,at(6)),None);
        assert_eq!(watch.see(true,at(7)),None);
        assert_eq!(watch.see(true,at(15)),Some(true));
        assert_eq!(watch.see(true,at(16)),None);
        assert_eq!(watch.see(false,at(17)),Some(false));
    }
    #[test]fn tests_never_ask_the_router_for_a_port(){assert!(!port_mapping());}
    #[test]fn a_taken_port_leaves_the_choice_to_the_system(){
        let held=std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED,0)).unwrap();
        let port=held.local_addr().unwrap().port();
        assert!(fixed_port(Endpoint::builder(presets::Minimal),port).is_ok());
    }
}

/// How this game reaches others: iroh's relays and lookup, or a test's.
fn endpoint_builder(force_relay:bool)->Result<iroh::endpoint::Builder,String>{
    #[cfg(not(test))]
    let mut builder=Endpoint::builder(presets::N0).alpns(vec![ALPN.to_vec()]);
    // Tests: no relay or lookup service, only this computer (tests::LOCAL has every test client's address).
    #[cfg(test)]
    let mut builder=Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(iroh::RelayMode::Disabled).address_lookup(tests::LOCAL.clone());
    if !port_mapping(){builder=builder.portmapper_config(iroh::endpoint::PortmapperConfig::Disabled);}
    if force_relay{builder=builder.clear_ip_transports();}
    #[cfg(not(test))]
    if let Some(url)=test_relay()?{builder=builder.relay_mode(iroh::RelayMode::custom([url])).clear_ip_transports();}
    // (Test: RRBTD6_AUTOTEST with RRBTD6_COOP_TEST_NO_RELAY=1: a relay that never answers, direct
    // connections as usual: a network that blocks the relay service. =<seconds> (more than 1): the
    // relay service answers after that long, as after an outage.)
    #[cfg(not(test))]
    if test_no_relay().is_some(){
        builder=builder.relay_mode(iroh::RelayMode::custom([NO_RELAY.parse::<iroh::RelayUrl>().map_err(|e|e.to_string())?]));
    }
    Ok(builder)
}

async fn run(mut options:Options,role:Role,commands:channel::Receiver<Command>,events:&SyncSender<Event>,stop:Arc<AtomicU8>)->Result<(),String>{
    {
        let files:Vec<&std::path::Path>=options.identity_files.iter().map(PathBuf::as_path).collect();
        options.identity=crate::identity::identity(&options.identity,&options.build,&files)?;
    }
    let mut builder=endpoint_builder(options.force_relay)?;
    // Rejoining: the same network identity as before (Ticket::secret).
    if let Role::Rejoin(_,ticket)|Role::Check(_,ticket,_)=&role&&let Some(bytes)=decode_secret(&ticket.secret){builder=builder.secret_key(iroh::SecretKey::from_bytes(&bytes));}
    // (Not for a rejoin check: it would hold the port the match is about to use.)
    if !matches!(role,Role::Check(..)){builder=fixed_port(builder,options.port)?;}
    // (A rejoin: the host's direct addresses from the ticket, besides looking it up.)
    #[cfg(not(test))]
    if let Role::Rejoin(invite,ticket)|Role::Check(invite,ticket,_)=&role&&!ticket.direct.is_empty(){
        let known=iroh::address_lookup::memory::MemoryLookup::default();
        known.add_endpoint_info(iroh::EndpointAddr::from_parts(invite.endpoint,ticket.direct.iter().filter_map(|a|a.parse().ok()).map(iroh::TransportAddr::Ip)));
        builder=builder.address_lookup(known);
    }
    // (Test: two copies on one computer without a relay or lookup, RRBTD6_COOP_TEST_LOCAL=<file>: the host's port.)
    #[cfg(not(test))]
    if let Role::Join(invite)=&role&&let Some(file)=test_local(){
        let port=std::fs::read_to_string(file).ok().and_then(|s|s.trim().parse::<u16>().ok()).ok_or("RRBTD6_COOP_TEST_LOCAL: no port")?;
        let known=iroh::address_lookup::memory::MemoryLookup::default();
        known.add_endpoint_info(iroh::EndpointAddr::from_parts(invite.endpoint,[iroh::TransportAddr::Ip(std::net::SocketAddr::from(([127,0,0,1],port)))]));
        builder=builder.address_lookup(known);
    }
    #[cfg(test)]
    if let Some(net)=&options.net{
        let ticket=if let Role::Rejoin(_,t)|Role::Check(_,t,_)=&role{decode_secret(&t.secret)}else{None};
        builder=net.join(builder,ticket.map(|b|iroh::SecretKey::from_bytes(&b)));
    }
    let endpoint=builder.bind().await.map_err(|_|"Could not open the peer connection".to_owned())?;
    #[cfg(not(test))]
    if matches!(role,Role::Host(_))&&let Some(file)=test_local()&&let Some(at)=endpoint.bound_sockets().iter().find(|a|a.is_ipv4()){let _=std::fs::write(file,at.port().to_string());}
    #[cfg(test)]
    tests::LOCAL.add_endpoint_info(bad_network::found_at(endpoint.id()).unwrap_or_else(||endpoint.addr()));
    // (A rejoin check has no one to say goodbye to: it stops at once.)
    let grace=!matches!(role,Role::Check(..));
    #[cfg(not(test))]
    let hosting=matches!(role,Role::Host(_));
    // Whether this game has reached a relay (host_check can tell a dead network of its own).
    let relayed=AtomicBool::new(false);
    #[cfg(test)]
    relayed.store(options.name.contains(tests::ONLINE),Ordering::Relaxed);
    #[cfg(not(test))]
    if let Some(Some(after))=test_no_relay(){
        let ep=endpoint.clone();
        tokio::spawn(async move{
            tokio::time::sleep(after).await;
            for config in iroh::defaults::prod::default_relay_map().relays::<Vec<_>>(){ep.insert_relay(config.url.clone(),config).await;}
            if let Ok(url)=NO_RELAY.parse::<iroh::RelayUrl>(){ep.remove_relay(&url).await;}
        });
    }
    let online=async{
        #[cfg(not(test))]
        // A host without a relay can't be found yet (its published record is its relay), but its
        // room stays open: the endpoint keeps trying the relay servers in the background (its own
        // growing pauses, no bursts), says so (Event::Relay(false): "Connecting to the relay
        // service..."), and the room can be joined as soon as one answers (its record goes out
        // then). A joiner's own relay only helps it: one that got in plays on, and one that can't
        // reach the host says so when it dials.
        if tokio::time::timeout(Duration::from_secs(if hosting{5}else{25}),endpoint.online()).await.is_err(){
            if hosting{
                eprintln!("co-op: the relay service hasn't answered; the room stays open and keeps trying");
                emit(events,Event::Relay(false));
                endpoint.online().await;
                eprintln!("co-op: the relay service answered");relayed.store(true,Ordering::Relaxed);
                emit(events,Event::Relay(true));
            }else{eprintln!("co-op: the relay service could not be reached");}
        }else{relayed.store(true,Ordering::Relaxed);}
        // (As in a LAN without the internet: neither player can tell whose network went.)
        if test_lan(){relayed.store(false,Ordering::Relaxed);}
        Ok::<(),String>(())
    };
    let work=async{
        let mut next=match role{
            Role::Check(invite,ticket,tx)=>{
                let request=Wire::CheckRejoin{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),slot:ticket.slot,key:ticket.key.clone()};
                let mut checks=tokio::task::JoinSet::new();
                for host in possible_hosts(&endpoint,&invite,Some(&ticket)){
                    let (ep,msg)=(endpoint.clone(),request.clone());
                    checks.spawn(async move{
                        // A successor may still be waiting for the previous host to time out.
                        for attempt in 0..2 {
                            match open(&ep,&host,&msg,5).await {
                                Ok((_,_,_,reply))=>return matches!(reply,Wire::RejoinAvailable(true)),
                                Err(_) if attempt==0=>tokio::time::sleep(TAKEOVER_AFTER).await,
                                Err(_)=>break,
                            }
                        }
                        false
                    });
                }
                while let Some(result)=checks.join_next().await{
                    if matches!(result,Ok(true)){let _=tx.try_send(true);break;}
                }
                return Ok(());
            }
            Role::Host(settings)=>host(&endpoint,&options,settings,commands,events).await?,
            Role::Join(invite)=>guest(&endpoint,&options,invite,None,commands,events).await?,
            Role::Code(code)=>{let invite=Invite::parse(&codes::lookup(&code).await?)?;guest(&endpoint,&options,invite,None,commands,events).await?},
            Role::Rejoin(invite,ticket)=>guest(&endpoint,&options,invite,Some(ticket),commands,events).await?,
        };
        // Hosting and joining hand over to each other: a host takeover, and a host that lost every
        // player joining the one who took over.
        loop{
            next=match next{
                Next::Done=>return Ok(()),
                Next::Host(hosting,commands)=>serve(&endpoint,&options,&relayed,*hosting,commands,events).await?,
                Next::Guest(run)=>guest_loop(&endpoint,&options,*run,&relayed,events).await?,
            };
        }
    };
    let cancelled=async{
        while stop.load(Ordering::Acquire)==RUNNING{tokio::time::sleep(Duration::from_millis(50)).await;}
        if grace&&stop.load(Ordering::Acquire)==LEAVING{
            let end=tokio::time::Instant::now()+LEAVE_GRACE;
            while stop.load(Ordering::Acquire)==LEAVING&&tokio::time::Instant::now()<end{tokio::time::sleep(Duration::from_millis(50)).await;}
        }
    };
    // Nobody waits for its own relay before starting: iroh's first network report waits out its
    // 3 s probe timeout on relays that don't answer. A host's invite holds only its id (joiners
    // look its addresses up), so the room and invite show at once; a joiner dials the host's
    // addresses and the host's relay meanwhile. A host whose relay doesn't answer keeps its room open and keeps trying (above).
    let work=async{
        tokio::pin!(work,online);
        let mut up=false;
        loop{tokio::select!{result=&mut work=>return result,result=&mut online,if !up=>{result?;up=true;}}}
    };
    let mut result=tokio::select!{result=work=>result,_=cancelled=>Ok(())};
    // Why it stopped, before the connection closes (up to 2 s): the game's next command fails
    // meanwhile, and would be all the player is told.
    if let Err(error)=&mut result{emit(events,Event::Error(std::mem::take(error)));result=Ok(());}
    let _=tokio::time::timeout(Duration::from_secs(2),endpoint.close()).await;
    result
}

/// What a client goes on to do.
enum Next{Done,Host(Box<Hosting>,channel::Receiver<Command>),Guest(Box<GuestRun>)}
/// A guest connected to a running room's host.
struct GuestRun{invite:Invite,st:GuestState,conn:Connection,send:SendStream,recv:RecvStream,commands:channel::Receiver<Command>,gate:manifests::Gate}

enum Inbound{
    Check{version:u32,token:String,identity:String,slot:u8,key:String,peer:String,reply:oneshot::Sender<bool>},
    Join{hello:Wire,peer:String,tx:channel::Sender<Wire>,reply:oneshot::Sender<Result<(u8,u64,Room,String),String>>},
    Message(u8,u64,Wire),Left(u8,u64),
    /// A guest's connection goes through the relay now, or no longer.
    Path(u8,u64,bool),
}
/// A connected guest. `cursor`: catching up after a rejoin, the next history frame to send (live
/// frames reach it once it has them all).
struct Peer{slot:u8,generation:u64,tx:channel::Sender<Wire>,cursor:Option<u64>,
    /// When it was last heard from (a dropped connection isn't seen to close for a while).
    heard:Instant,
    /// Its request for this game's state: when, what its game has, and whether this one was asked yet.
    wanted:Option<(Instant,[u8;32],bool)>,
    /// The state on its way: the frame, the bytes and how many are sent.
    state:Option<(u64,Vec<u8>,usize)>}
/// Messages to one player waiting to be written while pieces of a state or old frames are added: few, so
/// the queue never fills (a full one counts as a lost connection).
const QUEUED:usize=32;
/// A player's request for the state is asked of the game again after this long.
const STATE_AGAIN:Duration=Duration::from_secs(8);
/// Frames for `Wire::Frames`: their JSON, compressed, in base64. (At 200 ms ping and 2% loss about 600 a
/// second arrived as plain JSON: a player back at frame 40,000 waited 102 s for the state that comes
/// after them, and lost its connection twice. Co-op soak 2026-12-23, run x5.)
pub(crate) fn pack_frames(frames:&[Frame])->Result<String,String>{
    use base64::Engine as _;
    let json=serde_json::to_vec(frames).map_err(error)?;
    if json.len()>REJOIN_BYTES{return Err("Too many frames at once".into());}
    Ok(base64::engine::general_purpose::STANDARD.encode(zstd::bulk::compress(&json,3).map_err(error)?))
}
/// `pack_frames` back: never more than REJOIN_BYTES, whatever the message says.
pub(crate) fn unpack_frames(packed:&str)->Result<Vec<Frame>,String>{
    use base64::Engine as _;
    let bad=||"Invalid old frames".to_owned();
    let bytes=base64::engine::general_purpose::STANDARD.decode(packed).map_err(|_|bad())?;
    let json=zstd::bulk::decompress(&bytes,REJOIN_BYTES).map_err(|_|bad())?;
    let frames:Vec<Frame>=serde_json::from_slice(&json).map_err(|_|bad())?;
    if frames.len()>REJOIN_BATCH{return Err(bad());}
    Ok(frames)
}
/// The next old frames of `history` (not empty) as one message well under MAX_FRAME, and how many
/// (frames full of long actions: fewer; at least one, which goes as it is).
fn old_frames(history:&[Frame])->(Wire,u64){
    let mut n=history.len().min(REJOIN_BATCH);
    while n>1{
        if let Ok(packed)=pack_frames(&history[..n])&&packed.len()<=MAX_FRAME*3/4{return (Wire::Frames(packed),n as u64);}
        n/=2;
    }
    (Wire::Frame(history[0].clone()),1)
}
fn match_event(events:&SyncSender<Event>,message:&Wire)->Result<(),String>{
    let event=match message{Wire::Prepare(start)=>Event::Prepare(start.clone()),Wire::Running=>Event::Running,Wire::Frame(frame)=>Event::Frame(frame.clone()),_=>return Ok(())};
    match events.try_send(event){
        Err(std::sync::mpsc::TrySendError::Full(_))=>Err("Simulation consumer stopped reading; match closed".into()),
        // (Dropped: the game left, and its Leave is next. Ending here on a frame that came first said no goodbye.)
        _=>Ok(()),
    }
}
/// Sends to every live player; those whose outgoing queue is full (their connection stalled) go
/// in `stalled` (slot, generation), for the host loop to treat as gone rather than ending the room.
/// (Not one whose connection just ended: Inbound::Left is on its way, behind the goodbye it may have said.)
fn send_peers(peers:&[Peer],message:&Wire,stalled:&mut Vec<(u8,u64)>){
    for peer in peers.iter().filter(|p|p.cursor.is_none()){if let Err(channel::error::TrySendError::Full(_))=peer.tx.try_send(message.clone()){stalled.push((peer.slot,peer.generation));}}
}
fn publish_match(peers:&[Peer],events:&SyncSender<Event>,message:Wire,stalled:&mut Vec<(u8,u64)>)->Result<(),String>{
    send_peers(peers,&message,stalled);match_event(events,&message)
}
fn game_message(flow:&mut match_flow::Flow,slot:u8,message:Wire)->Result<Option<Wire>,String>{
    match message{
        Wire::Loaded(digest)=>Ok(flow.loaded(slot,digest)?.then_some(Wire::Running)),
        Wire::Input{sequence,action}=>{flow.input(slot,sequence,action)?;Ok(None)},
        Wire::Ack{frame,digest}=>{flow.ack(slot,frame,digest)?;Ok(None)},
        _=>Err("Invalid match request".into()),
    }
}
/// What a guest taken out after a desync is told (its resyncs used up).
pub(crate) fn desync_message(frame:u64)->String{
    format!("Your game went out of sync with the match at frame {frame} and couldn't be brought back in sync.")
}
/// A fresh random secret (hex), for invites and rejoin keys.
fn secret()->Result<String,String>{
    let mut bytes=[0;16];getrandom::fill(&mut bytes).map_err(|_|"Secure invite generation failed")?;
    Ok(bytes.iter().map(|b|format!("{b:02x}")).collect())
}
/// This endpoint's secret key as hex, for a ticket.
fn endpoint_secret(endpoint:&Endpoint)->String{endpoint.secret_key().to_bytes().iter().map(|b|format!("{b:02x}")).collect()}
pub(crate) fn decode_secret(hex:&str)->Option<[u8;32]>{
    if hex.len()!=64||!hex.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
    let mut out=[0u8;32];
    for (i,b) in out.iter_mut().enumerate(){*b=u8::from_str_radix(hex.get(i*2..i*2+2)?,16).ok()?;}
    Some(out)
}
fn same_token(a:&str,b:&str)->bool{a.len()==b.len()&&a.as_bytes().iter().zip(b.as_bytes()).fold(0u8,|n,(a,b)|n|(a^b))==0}

/// A match being hosted: the room, its invite token, this player's slot and rejoin key, and the
/// match's order with every frame of it.
/// Who played on with this player after someone's connection was lost (`side`): how two hosts of one match settle whose goes on.
#[derive(Clone,Copy,Default,Debug)]
struct Together{
    /// The last frame each player is known to have had with this one, and the last there was when each was lost.
    with:[u64;MAX_PLAYERS],gone:[u64;MAX_PLAYERS]}
impl Together{
    fn played(&mut self,slot:u8,frame:u64){let w=&mut self.with[slot as usize];*w=(*w).max(frame);}
    fn lost(&mut self,slot:u8,frame:u64){self.gone[slot as usize]=frame;}
    /// How many played on here after `other` was lost, `me` included. (Two whose lines go at once are noticed a few frames apart:
    /// so not whoever had only the next few.)
    fn side(&self,me:u8,other:u8)->u8{
        1+(0..MAX_PLAYERS as u8).filter(|&s|s!=me&&s!=other&&self.with[s as usize]>self.gone[other as usize]+IN_FLIGHT as u64).count() as u8
    }
}
struct Hosting{state:State,token:String,key:String,me:u8,flow:match_flow::Flow,history:Vec<Frame>,
    /// The room's short code being listed (taken down when the match starts or the room closes).
    listing:Option<tokio::task::JoinHandle<Option<codes::Listing>>>,
    /// After a host takeover: frames wait until these players are back, or the time is up.
    hold:Option<(Instant,Vec<u8>)>,
    /// Hosting without any player connected since then (lost them all, or just took over): frames
    /// wait a while and it looks for a player who took the match over (`ALONE_HOLD`).
    lost:Option<Instant>,
    /// Hosting a room taken over before the match (the host left it): every player's public
    /// profile so far, and until when the others have to come over (they are in the room as not
    /// connected meanwhile; then their seats are freed).
    public:HashMap<u8,String>,returning:Option<Instant>,
    /// Who played on with it, as it saw it before it hosted.
    together:Together}
/// The players' addresses by slot (a ticket's hosts).
/// A remote's direct (IP) addresses this endpoint knows of.
async fn direct_of(endpoint:&Endpoint,id:iroh::EndpointId)->Vec<String>{
    let Some(info)=endpoint.remote_info(id).await else{return Vec::new()};
    let mut direct:Vec<String>=info.into_addrs().filter_map(|a|match a.into_addr(){iroh::TransportAddr::Ip(ip)=>Some(ip.to_string()),_=>None}).collect();
    direct.sort();direct.dedup();direct.truncate(8);direct
}
/// The ticket's host addresses brought up to date (saved again when they changed).
async fn refresh_direct(endpoint:&Endpoint,st:&mut GuestState,events:&SyncSender<Event>){
    let Ok(invite)=Invite::parse(&st.ticket.invite)else{return};
    let direct=direct_of(endpoint,invite.endpoint).await;
    if !direct.is_empty()&&direct!=st.ticket.direct{st.ticket.direct=direct;emit(events,Event::Ticket(st.ticket.clone()));}
}
fn addresses(room:&Room)->Vec<String>{
    (0..MAX_PLAYERS as u8).map(|s|room.players.iter().find(|p|p.slot==s).map_or(String::new(),|p|p.endpoint.clone())).collect()
}
/// A rejoining player's frames don't match this host's: the match went on without them.
const MOVED_ON:&str="The match went on without you. Rejoin it from the Co-op screen.";

async fn host(endpoint:&Endpoint,options:&Options,settings:Settings,commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let mut state=State::new(settings,&options.name)?;
    let key=secret()?;
    if let Some(p)=state.room.players.first_mut(){p.endpoint=endpoint.id().to_string();p.key_hash=key_hash(&key);}
    let token=secret()?;
    let invite=Invite{endpoint:endpoint.id(),token:token.clone()};
    emit(events,Event::Hosting{invite:invite.encode()});emit(events,Event::Joined{slot:0});emit(events,Event::Room(state.room.clone()));
    // A short code for it (no code without the service: the long one still works).
    let listing=options.room_codes.then(||{
        let (events,invite)=(events.clone(),invite.encode());
        tokio::spawn(async move{let listing=codes::list(&invite).await.ok()?;emit(&events,Event::RoomCode(listing.code.clone()));Some(listing)})
    });
    Ok(Next::Host(Box::new(Hosting{together:Default::default(),state,token,key,me:0,flow:Default::default(),history:Vec::new(),listing,hold:None,lost:None,public:HashMap::new(),returning:None}),commands))
}

fn can_resume(flow:&match_flow::Flow,me:u8,slot:u8,key:&str,peer:&str)->bool{
    flow.running&&slot!=me&&!flow.slots_left(slot)
        &&flow.start.as_ref().and_then(|s|s.room.players.iter().find(|p|p.slot==slot))
            .is_some_and(|p|!p.key_hash.is_empty()&&same_token(&p.key_hash,&key_hash(key))&&!p.endpoint.is_empty()&&p.endpoint==peer)
}

/// The host's loop: the room until the match starts, then the match's frames.
async fn serve(endpoint:&Endpoint,options:&Options,relayed:&AtomicBool,hosting:Hosting,mut commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let Hosting{mut state,token,key:own_key,me,mut flow,mut history,mut listing,mut hold,mut lost,mut public,mut returning,mut together}=hosting;
    // Who was away the last time round (`together`); the host whose match goes on instead of this one, and since when; and
    // whether this player's own network is out (asked again and again while alone; told to its player as a guest's is).
    let mut were_away:[bool;MAX_PLAYERS]=std::array::from_fn(|s|flow.running&&flow.is_away(s as u8));
    let mut conceded:Option<(u8,Instant)>=None;
    let mut own_out:Option<tokio::task::JoinHandle<bool>>=None;let mut asked_own:Option<Instant>=None;let mut out_times=0u32;let mut out_since:Option<Instant>=None;
    emit(events,Event::HostSlot(me));
    // This host's own game gets a frame once another player has it (an acknowledgement, a rejoin
    // past it), so it never plays a frame the others may never see: a host whose network goes
    // can join whoever took over without anything to undo. Alone, frames are its own at once.
    let mut published=history.len();
    macro_rules! flush{($upto:expr)=>{{
        let upto:u64=$upto;
        while published<history.len()&&history[published].number<=upto{match_event(events,&Wire::Frame(history[published].clone()))?;published+=1;}
    }}}
    // Lost every player: looking for one who took the match over (and the test hook's outage).
    let mut was_connected=false;let mut probe:Option<tokio::task::JoinHandle<Result<Option<Found>,String>>>=None;
    let mut probed_at:Option<Instant>=None;let mut deaf_until:Option<Instant>=None;
    // When this host's own game last asked for anything (it does ten times a second while it runs), and
    // whether it has stood still for so long that the others go on without it. Until it moves again and has
    // looked for their match: going on from where it stood would take that one back there.
    let mut moved=Instant::now();let mut standing=false;
    let (incoming,mut inbox)=channel::channel(128);let mut tasks=tokio::task::JoinSet::new();
    let mut peers=Vec::<Peer>::new();let mut generation=0;
    // The guests whose connection goes through the relay (by generation), and what was last said of it.
    let mut relay_paths=Vec::<(u8,u64)>::new();let mut over_relay=Vec::<u8>::new();
    let handshaking=Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // Guests whose frame digest differs from this host's (Flow::take_diverged), at the first frame
    // that differed: resynced (Wire::Resync: they rebuild their game from the match's frames, away
    // meanwhile) while they have resyncs left; then out of the match as a Remove would take them
    // (their Leave in the next frame), told why; the match goes on for the rest. A two-player
    // match then ends (no one else is left), as before.
    macro_rules! settle_diverged{()=>{{
        for d in flow.take_diverged(){
            let s=d.slot;
            let peer=peers.iter().find(|p|p.slot==s);
            if peer.is_some()&&flow.resync(s,d.frame)?{
                if let Some(p)=peer{let _=p.tx.try_send(Wire::Resync{frame:d.frame});}
                continue;
            }
            if let Some(p)=peer{let _=p.tx.try_send(Wire::Reject(desync_message(d.frame)));}
            flow.drop_player(s)?;peers.retain(|p|p.slot!=s);
        }
    }}}
    let mut store=AssetStore::new();
    // Custom profile pictures (pictures.rs): the ones this host holds, and one fetch per guest.
    let mut pics=AssetStore::new();let mut pic_fetch:HashMap<u8,pictures::Fetch>=HashMap::new();
    let mut watchdog=tokio::time::interval(Duration::from_secs(1));let mut waiting_since=None;
    // Rejoining (every frame of the match is kept: a player back after closing the game replays
    // them all; rejoin keys are checked against the room's hashes): players leaving on purpose,
    // and who was last announced away.
    // Each player's public profile, for everyone in the room (and anyone joining later).
    let mut leaving:Vec<u8>=Vec::new();let mut announced_away:Vec<u8>=Vec::new();
    let mut pump=tokio::time::interval(Duration::from_millis(20));
    // Players whose outgoing queue was full (send_peers), and advance ticks deferred while IN_FLIGHT is full.
    let mut stalled:Vec<(u8,u64)>=Vec::new();
    // Since when the match has waited for each player to catch up.
    let mut waited:[Option<Instant>;MAX_PLAYERS]=[None;MAX_PLAYERS];
    // When each player's connection was last lost: again within DROPS_AGAIN, and the match doesn't wait for it.
    let mut dropped:[Option<Instant>;MAX_PLAYERS]=[None;MAX_PLAYERS];
    macro_rules! lost{($slot:expr)=>{{
        let slot:u8=$slot;flow.set_away(slot)?;
        if dropped[slot as usize].replace(Instant::now()).is_some_and(|t|t.elapsed()<DROPS_AGAIN){flow.no_more_waits(slot);}
    }}}
    let mut pending_advances:u8=0;
    // A reason the room can't go on: every player is told it before the room closes (otherwise a
    // guest only sees the connection go).
    macro_rules! fail{($e:expr)=>{{
        let e:String=$e;
        if !peers.is_empty(){for p in &peers{let _=p.tx.try_send(Wire::Reject(e.clone()));}tokio::time::sleep(Duration::from_millis(300)).await;}
        return Err(e);
    }}}
    loop{
        let before=state.room.revision;
        let progress=flow.progress;
        tokio::select!{
            command=async{let command=commands.recv().await;moved=Instant::now();command}=>match command{
                Some(Command::Assets(assets))=>{store=assets;},
                Some(Command::Fetch(_))=>{},
                Some(Command::Pictures(more))=>{for (d,b) in more{if pictures::valid_digest(&d)&&pictures::valid_bytes(&b){pics.insert(d,b);}}},
                Some(Command::FetchPictures(list))=>{
                    for (slot,digest) in list{
                        let listed=state.room.players.iter().any(|p|p.slot==slot&&(p.profile.avatar_pic==digest||p.profile.banner_pic==digest));
                        let Some(peer)=peers.iter().find(|p|p.slot==slot) else{continue};
                        if pics.contains_key(&digest)||!listed||slot==me{continue;}
                        let f=pic_fetch.entry(slot).or_default();if f.stale(){f.cancel();}
                        if f.start(&digest){let _=peer.tx.try_send(Wire::AssetRequest{digest,offset:0});}
                    }
                },
                // Test hook: this host's network goes for a few seconds (every connection drops,
                // none are let in).
                #[cfg(test)] Some(Command::SeesAway(_))=>{},
                Some(Command::DropConnection)=>{
                    if flow.running{
                        for p in std::mem::take(&mut peers){if !flow.is_away(p.slot){flow.set_away(p.slot)?;}}
                        tasks.abort_all();deaf_until=Some(Instant::now()+Duration::from_secs(6));
                    }
                },
                Some(Command::Mods(mods))=>{if flow.start.is_some(){emit(events,Event::Error("Match mods are locked".into()));}else if let Err(e)=state.mods(me,mods){emit(events,Event::Error(e));}},
                Some(Command::Settings(settings))=>{if flow.start.is_some(){emit(events,Event::Error("Match settings are locked".into()));}else if let Err(e)=state.settings(me,settings){emit(events,Event::Error(e));}},
                Some(Command::Ready(ready))=>{if flow.start.is_none(){state.ready(me,ready)?;}},
                Some(Command::Profile(profile))=>{if flow.start.is_none()&&let Err(e)=state.profile(me,profile)&&e==ROOM_TOO_LARGE{emit(events,Event::Error(e));}},
                Some(Command::PublicProfile(data))=>{
                    if data.len()<=MAX_PUBLIC_PROFILE&&public.get(&me)!=Some(&data){
                        for peer in &peers{let _=peer.tx.try_send(Wire::PublicProfile{slot:me,data:data.clone()});}
                        public.insert(me,data);
                    }
                },
                Some(Command::Start)=>{match flow.begin(&state.room){
                    Ok(start)=>{
                        // What rejoining this match needs, with everyone's address (a host takeover).
                        emit(events,Event::Ticket(Ticket{invite:Invite{endpoint:endpoint.id(),token:token.clone()}.encode(),slot:me,key:own_key.clone(),hosts:addresses(&start.room),secret:endpoint_secret(endpoint),direct:Vec::new()}));
                        // No one joins a match under way: its short code goes.
                        unlist(&mut listing,false).await;
                        publish_match(&peers,events,Wire::Prepare(start),&mut stalled)?
                    },
                    Err(e)=>emit(events,Event::Error(e)),
                }},
                // (Held just after a takeover, for the others to come back first, and for a while after
                // losing every player.)
                Some(Command::Advance)=>{if hold.is_none()&&!holding(&lost)&&conceded.is_none()&&!standing{match flow.advance()?{Some(frame)=>{send_peers(&peers,&Wire::Frame(frame.clone()),&mut stalled);history.push(frame);},None if flow.running=>{pending_advances=pending_advances.saturating_add(1).min(2);},_=>{}}}},
                Some(Command::Loaded(digest))=>match game_message(&mut flow,me,Wire::Loaded(digest)){
                    Ok(Some(w))=>publish_match(&peers,events,w,&mut stalled)?,
                    Ok(None)=>{},
                    Err(e)=>fail!(e),
                },
                Some(Command::Input{sequence,action})=>{if let Err(e)=flow.input(me,sequence,action){emit(events,Event::Error(e));}},
                Some(Command::WantState{..})=>{},
                Some(Command::State{slot,frame,bytes})=>{
                    if let Some(peer)=peers.iter_mut().find(|p|p.slot==slot&&p.wanted.is_some_and(|w|w.2)){
                        // (Never one past what it was sent: the frames after it must follow.)
                        if frame>0&&frame<=published as u64&&!bytes.is_empty()&&bytes.len()<=MAX_STATE{flow.load(slot,Some(frame))?;peer.state=Some((frame,bytes,0));}
                    }
                },
                Some(Command::Ack{frame,digest})=>{game_message(&mut flow,me,Wire::Ack{frame,digest})?;settle_diverged!();},
                Some(Command::Leave)|None=>{
                    // Leaving a running match on purpose: the others carry it on (one of them hosts).
                    // Leaving the room before then closes it: the guests are told (not just disconnected).
                    if !peers.is_empty(){for peer in &peers{let _=peer.tx.try_send(Wire::Bye);}tokio::time::sleep(Duration::from_millis(300)).await;}
                    break
                },
            },
            incoming_connection=endpoint.accept()=>{
                let Some(connection)=incoming_connection else{break};
                // (No answer at all: a refusal would tell them that this host is still there.)
                if standing{connection.ignore();continue;}
                // Bound unauthenticated handshake work as well as the room's player count.
                // At most UNAUTHENTICATED connections still handshaking (so a few stalled ones can't
                // keep players from joining or rejoining), and a bound on all of them.
                if handshaking.load(Ordering::Relaxed)>=UNAUTHENTICATED||tasks.len()>=16||deaf_until.is_some_and(|t|Instant::now()<t)||test_cut(endpoint,flow.running){drop(connection);continue;}
                let (incoming,ours)=(incoming.clone(),options.protocol());
                let guard=Handshaking::new(handshaking.clone());
                tasks.spawn(async move{
                    if let Ok(Ok(conn))=tokio::time::timeout(Duration::from_secs(8),connection).await{
                        serve_peer(conn,incoming,guard,ours).await;
                    }
                });
            },
            message=inbox.recv()=>match message{
                Some(Inbound::Check{version,token:provided,identity,slot,key,peer,reply})=>{
                    // No Welcome, player registration, replay or change to the away timer.
                    let live=version==options.protocol()&&same_token(&token,&provided)&&identity==options.identity
                        &&can_resume(&flow,me,slot,&key,&peer);
                    let _=reply.send(live);
                },
                Some(Inbound::Join{hello,peer,tx,reply})=>{
                    let result=match hello{
                        Wire::Hello{version,token:provided,identity,name,build}=>{
                            if let Some(why)=join_refusal(options.protocol(),version,same_token(&token,&provided),identity==options.identity,&options.build,build.as_ref()){
                                // The host is told too (in the room only: an error blocks a running match's inputs).
                                if version!=options.protocol()&&flow.start.is_none(){emit(events,Event::Error(version_notice(options.protocol(),version)));}
                                Err(why)
                            }
                            else if flow.start.is_some(){Err(IN_PROGRESS.into())}
                            else{
                                let key=secret()?;
                                state.join_from(&name,peer,key_hash(&key)).map(|slot|{
                                    generation+=1;
                                    // (After the welcome: the others' public profiles.)
                                    for (&s,data) in &public{let _=tx.try_send(Wire::PublicProfile{slot:s,data:data.clone()});}
                                    peers.push(Peer{slot,generation,tx,cursor:None,heard:Instant::now(),wanted:None,state:None});(slot,generation,state.room.clone(),key)
                                })
                            }
                        },
                        // A player dropped mid-match, back with their key: the frames they missed
                        // follow, after what this player's inputs the host has.
                        Wire::Rejoin{version,token:provided,identity,slot,key,next_frame,acks,ahead,frames,host:probing,side,build}=>'rejoin:{
                            // Keys are checked against the room's hashes (a new host never knew them).
                            // ...and only from that slot's own endpoint (the connection's id, proven by
                            // TLS): a key another player has seen can't take the slot.
                            if let Some(why)=join_refusal(options.protocol(),version,same_token(&token,&provided),identity==options.identity,&options.build,build.as_ref()){break 'rejoin Err(why);}
                            // The room before its match, taken over from a host who left it: the
                            // players who were in it come over with their keys, to their own seats.
                            if flow.start.is_none(){
                                let seat=state.room.players.iter().position(|p|p.slot==slot&&slot!=me&&!p.key_hash.is_empty()&&same_token(&p.key_hash,&key_hash(&key))&&p.endpoint==peer);
                                let Some(seat)=seat else{break 'rejoin Err(ROOM_GONE.into())};
                                // (Already here: it gave up on an answer that came too late, and tries again.)
                                peers.retain(|p|p.slot!=slot);
                                state.room.players[seat].connected=true;state.room.revision+=1;generation+=1;
                                for (&s,data) in &public{let _=tx.try_send(Wire::PublicProfile{slot:s,data:data.clone()});}
                                peers.push(Peer{slot,generation,tx,cursor:None,heard:Instant::now(),wanted:None,state:None});
                                break 'rejoin Ok((slot,generation,state.room.clone(),key));
                            }
                            if !can_resume(&flow,me,slot,&key,&peer){break 'rejoin Err(YOU_WERE_REMOVED.into());}
                            debug!("rejoin from slot {slot}: next_frame {next_frame}, ahead {:?}, probing {probing}, side {side}; here next {} history {} side {}",ahead.first().map(|f|f.number)..ahead.last().map(|f|f.number+1),flow.next_frame(),history.len(),together.side(me,slot));
                            // Two hosts of one match: the one more players played on with keeps it (Together::side), then the one that got
                            // further, then the lower slot. Only the lower slot says which: both go on meanwhile, and asked twice at different
                            // times the answers could differ. `side` 0: the other has been told that this one's match goes on.
                            if probing{
                                if conceded.is_some(){break 'rejoin Err(YIELD.into());}
                                // (It has only frames this one has too, and no more players: nothing to lose, it comes at once.)
                                let ours=together.side(me,slot);
                                let behind=side<=ours&&frames.is_some()&&(next_frame as usize)<=history.len()&&history.get(..(next_frame as usize).saturating_sub(1)).map(frames_hash)==frames;
                                if side>0&&!behind{
                                    if slot<me{break 'rejoin Err(YIELD.into());}
                                    if (side,next_frame)>(ours,history.len() as u64+1){
                                        conceded=Some((slot,Instant::now()));probed_at=None;if let Some(task)=probe.take(){task.abort();}
                                        break 'rejoin Err(YIELD.into());
                                    }
                                }
                            }
                            // Its frames must be this match's, every one: the last few alone say
                            // nothing where nobody did anything in them (soak 2026-12-22: let in on
                            // another game, then out of sync for good).
                            if let Some(frames)=frames&&let Some(mine)=history.get(..(next_frame as usize).saturating_sub(1))&&frames_hash(mine)!=frames{break 'rejoin Err(MOVED_ON.into());}
                            // Just after a takeover: frames the last host sent that this one lacks come
                            // first (only then: a player can't add frames to a match under way).
                            for frame in ahead{
                                if frame.number<flow.next_frame(){
                                    if (frame.number as usize).checked_sub(1).and_then(|i|history.get(i))!=Some(&frame){break 'rejoin Err(MOVED_ON.into());}
                                }else if hold.is_none()||!frame.valid(&state.room)||flow.adopt(&frame).is_err(){break 'rejoin Err(MOVED_ON.into());}
                                else{send_peers(&peers,&Wire::Frame(frame.clone()),&mut stalled);let n=frame.number;history.push(frame);flush!(n);}
                            }
                            // Its old connection may not have been seen to drop yet (a closed game
                            // doesn't say goodbye): the key wins, and that one is let go.
                            // (Also one still catching up, so away: with two connections its frames were
                            // acknowledged twice, and the old one's end made it away again.)
                            // (Told, for when it's a second game with the same ticket: both came back at once, again and
                            // again, each taking the seat from the other. A game's own old connection is closed by then.)
                            for p in peers.iter().filter(|p|p.slot==slot){let _=p.tx.try_send(Wire::Reject(SEAT_TAKEN.into()));}
                            peers.retain(|p|p.slot!=slot);
                            if !flow.is_away(slot){lost!(slot);}
                            generation+=1;
                            let _=tx.try_send(Wire::Resume{sequence:flow.sequence(slot)});
                            // Back after closing the game: the match's start first (the frames follow).
                            if next_frame<=1&&let Some(start)=&flow.start{let _=tx.try_send(Wire::Prepare(start.clone()));let _=tx.try_send(Wire::Running);}
                            // (The frames it has are out there: this host's game may have them.)
                            flush!(acks.iter().map(|a|a.0).max().unwrap_or(0).max(next_frame.saturating_sub(1)));
                            // (A bad one is ignored, not the end of the room; a differing digest marks it.)
                            flow.rejoining(slot);
                            for (frame,digest) in acks{let _=flow.ack(slot,frame,digest);}
                            // (Who is away, itself included until it has caught up: if this host goes now, it isn't the next one.)
                            let _=tx.try_send(Wire::Away((0..MAX_PLAYERS as u8).filter(|&s|s!=me&&(flow.is_away(s)||flow.catching_up(s))).collect()));
                            peers.push(Peer{slot,generation,tx,cursor:Some(next_frame.max(1)),heard:Instant::now(),wanted:None,state:None});
                            Ok((slot,generation,state.room.clone(),key))
                        },_=>Err("Invalid join request".into()),
                    };
                    let _=reply.send(result);
                    settle_diverged!();
                },
                Some(Inbound::Message(slot,id,message))=>{
                    if let Some(peer)=peers.iter_mut().find(|p|p.slot==slot&&p.generation==id){
                        peer.heard=Instant::now();
                        // (Asked of the game once every old frame is on its way, so the state is a fresh one.)
                        if let Wire::WantState{known}=message{
                            if flow.running&&!flow.slots_left(slot)&&peer.state.is_none()&&peer.wanted.is_none_or(|w|w.0.elapsed()>STATE_AGAIN){
                                peer.wanted=Some((Instant::now(),known,false));flow.load(slot,None)?;
                            }
                            continue;
                        }
                    }
                    if let Some(peer)=peers.iter().find(|p|p.slot==slot&&p.generation==id){
                        match message{
                            Wire::Ready(ready)=>{if flow.start.is_none(){let _=state.ready(slot,ready);}},
                            Wire::Profile(profile)=>{if flow.start.is_none()&&let Err(e)=state.profile(slot,profile)&&e==ROOM_TOO_LARGE{let _=peer.tx.try_send(Wire::Reject(e));}},
                            Wire::PublicProfile{data,..}=>{
                                if data.len()<=MAX_PUBLIC_PROFILE&&public.get(&slot)!=Some(&data){
                                    for p in &peers{let _=p.tx.try_send(Wire::PublicProfile{slot,data:data.clone()});}
                                    emit(events,Event::PublicProfile{slot,data:data.clone()});public.insert(slot,data);
                                }
                            },
                            Wire::Ping(n)=>{let _=peer.tx.try_send(Wire::Pong(n));},
                            Wire::Bye=>{leaving.push(slot);},
                            // Only files the room lists, a chunk at a time.
                            Wire::AssetRequest{digest,offset}=>{
                                let listed=state.room.mods.iter().flat_map(|m|m.files()).any(|f|f.digest==digest);
                                let pictured=state.room.players.iter().any(|p|p.profile.avatar_pic==digest||p.profile.banner_pic==digest);
                                let manifest=state.room.mods.iter().find(|m|m.digest==digest).map(|m|m.manifest.as_bytes());
                                if let Some(bytes)=manifest.or_else(||store.get(&digest).filter(|_|listed).or_else(||pics.get(&digest).filter(|_|pictured)).map(|b|b.as_slice())){
                                    let start=(offset as usize).min(bytes.len());let end=(start+mods::ASSET_CHUNK).min(bytes.len());
                                    use base64::Engine as _;
                                    let data=base64::engine::general_purpose::STANDARD.encode(&bytes[start..end]);
                                    let _=peer.tx.try_send(Wire::AssetChunk{digest,offset:start as u64,data});
                                }
                                // A listed picture this host doesn't have yet (its owner's still on the way): empty, ask again later.
                                else if pictured{let _=peer.tx.try_send(Wire::AssetChunk{digest,offset:0,data:String::new()});}
                                else if listed{let _=peer.tx.try_send(Wire::Reject("The host doesn't have one of the room's mod files any more. Ask them to pick the mods again.".into()));}
                                // (Any other was asked for before the host changed the mods: the new room is on its way.)
                            },
                            // A guest's custom picture, answering this host's request.
                            Wire::AssetChunk{digest,offset,data}=>{
                                use base64::Engine as _;
                                if let (Some(f),Ok(bytes))=(pic_fetch.get_mut(&slot),base64::engine::general_purpose::STANDARD.decode(data.as_bytes())){
                                    match f.chunk(&digest,offset,&bytes){
                                        Ok(pictures::Step::Ask(next))=>{let _=peer.tx.try_send(Wire::AssetRequest{digest,offset:next});},
                                        Ok(pictures::Step::Done(bytes))=>{pics.insert(digest.clone(),Arc::new(bytes.clone()));emit(events,Event::Picture{digest,bytes});},
                                        _=>{},
                                    }
                                }
                            },
                            // A guest's input out of order (or from a match it isn't in) is refused, not
                            // the end of the room.
                            Wire::Input{sequence,action}=>{if let Err(e)=flow.input(slot,sequence,action){let _=peer.tx.try_send(Wire::Reject(e));}},
                            // A guest's acknowledgement that doesn't fit (before the match, a frame it
                            // can't have, twice) is refused, not the end of the room.
                            message @ (Wire::Loaded(_)|Wire::Ack{..})=>{
                                let acked=if let Wire::Ack{frame,..}=&message{Some(*frame)}else{None};
                                match game_message(&mut flow,slot,message){
                                    Ok(Some(w))=>publish_match(&peers,events,w,&mut stalled)?,
                                    Ok(None)=>{},
                                    // (Differing loading states: the match can't start; as before.)
                                    Err(e) if e.starts_with("Initial simulation states differ")=>fail!(e),
                                    Err(e)=>{let _=peer.tx.try_send(Wire::Reject(e));},
                                }
                                // Another player has this frame: this host's game may have it too.
                                if let Some(frame)=acked{if frame<=history.len() as u64{together.played(slot,frame);}flush!(frame);}
                            },
                            _=>{let _=peer.tx.try_send(Wire::Reject("Only the host can change room settings".into()));},
                        }
                    }
                    settle_diverged!();
                },
                Some(Inbound::Path(slot,id,on))=>{
                    relay_paths.retain(|p|p.0!=slot);
                    if on{relay_paths.push((slot,id));}
                },
                Some(Inbound::Left(slot,id))=>{
                    if peers.iter().any(|p|p.slot==slot&&p.generation==id){
                        // A running match waits RECONNECT_ATTEMPTS seconds for them to rejoin, then goes
                        // on without them (their towers and cash go to the others).
                        let on_purpose=leaving.contains(&slot);leaving.retain(|s|*s!=slot);
                        if flow.running&&slot!=me&&!on_purpose{peers.retain(|p|!(p.slot==slot&&p.generation==id));lost!(slot);continue;}
                        if flow.start.is_some(){
                            peers.retain(|p|p.slot!=slot);
                            // (While loading, the match can't start: the others are told why.)
                            if let Err(e)=flow.drop_player(slot){fail!(e);}
                            continue;
                        }
                        peers.retain(|p|p.slot!=slot);pic_fetch.remove(&slot);state.leave(slot);
                    }
                },None=>break,
            },
            _=tasks.join_next(),if !tasks.is_empty()=>{},
            _=watchdog.tick()=>{},
            _=pump.tick(),if peers.iter().any(|p|p.cursor.is_some()||p.state.is_some())=>{},
            found=async{match probe.as_mut(){Some(task)=>task.await,None=>std::future::pending().await}},if probe.is_some()=>{
                probe=None;
                match found{
                    // Another player hosts the match: this one joins it, its game carrying on.
                    Ok(Ok(Some(found)))=>{
                        tasks.abort_all();unlist(&mut listing,false).await;
                        return join_host(found,me,own_key,endpoint_secret(endpoint),&flow,history,published,commands,events).await;
                    },
                    // Another host's match went on differently: this one stops (the Co-op screen
                    // rejoins that one, replaying it).
                    // (With others here the match goes on, whatever one of the missing says.)
                    Ok(Err(reason)) if peers.is_empty()=>{tasks.abort_all();unlist(&mut listing,true).await;emit(events,Event::Disconnected(reason));return Ok(Next::Done);},
                    _=>if moved.elapsed()<Duration::from_secs(1){standing=false;},
                }
            },
        }
        relay_paths.retain(|&(slot,id)|peers.iter().any(|p|p.slot==slot&&p.generation==id));
        let mut now:Vec<u8>=relay_paths.iter().map(|p|p.0).collect();now.sort_unstable();
        if now!=over_relay{over_relay=now;emit(events,Event::OverRelay(over_relay.clone()));}
        // A player silent this long is away (a dropped connection isn't seen to close for a while;
        // players ping every second).
        if flow.running{
            let silent:Vec<(u8,u64)>=peers.iter().filter(|p|p.heard.elapsed()>if dropped[p.slot as usize].is_some_and(|t|t.elapsed()<DROPS_AGAIN){SILENT_AGAIN}else{HOST_SILENT}).map(|p|(p.slot,p.generation)).collect();
            for (slot,id) in silent.into_iter().chain(std::mem::take(&mut stalled)){
                peers.retain(|p|!(p.slot==slot&&p.generation==id));
                if slot!=me&&!flow.is_away(slot)&&!flow.slots_left(slot){lost!(slot);}
            }
            for slot in 0..MAX_PLAYERS as u8{
                let since=&mut waited[slot as usize];
                if !flow.catching_up(slot){*since=None;}
                else if since.get_or_insert_with(Instant::now).elapsed()>CATCH_UP_WAIT[flow.second_wait(slot) as usize]{*since=None;flow.set_away(slot)?;}
            }
        }else if !stalled.is_empty(){fail!("A player stopped receiving match data".into());}
        // A room guest silent this long is gone (it pings every second): its seat is freed.
        else if flow.start.is_none(){
            let silent:Vec<u8>=peers.iter().filter(|p|p.heard.elapsed()>LOBBY_SILENT).map(|p|p.slot).collect();
            for slot in silent{peers.retain(|p|p.slot!=slot);pic_fetch.remove(&slot);state.leave(slot);}
            // A room taken over: the players who didn't come over in time are out of it.
            if returning.is_some_and(|t|Instant::now()>=t)||state.room.players.iter().all(|p|p.connected){
                returning=None;
                let gone:Vec<u8>=state.room.players.iter().filter(|p|!p.connected).map(|p|p.slot).collect();
                for slot in gone{public.remove(&slot);state.leave(slot);}
            }
        }
        // This host's own game stands still though its connection works (a frozen window, a computer out of
        // breath): nobody gets frames, and its answers to their pings kept them waiting for good. It lets them
        // go, as a host whose network went: one of them hosts, and this one looks for that match and joins it.
        // (Counted from the match's start: while a player loads, this game has nothing to do. Counted from before it, a
        // player who needed more than GAME_STILL to load had every guest let go as the match began.)
        if !flow.running{moved=Instant::now();}
        if flow.running&&!standing&&!peers.is_empty()&&moved.elapsed()>GAME_STILL{
            debug!("this game stands still: the others go on without it");
            for p in std::mem::take(&mut peers){if !flow.is_away(p.slot)&&!flow.slots_left(p.slot){flow.set_away(p.slot)?;}}
            tasks.abort_all();standing=true;
        }
        for slot in 0..MAX_PLAYERS as u8{
            let away=flow.running&&flow.is_away(slot);
            if away&&!were_away[slot as usize]{together.lost(slot,history.len() as u64);}
            were_away[slot as usize]=away;
        }
        // Alone with players still in the match: frames wait a while (ALONE_HOLD) and it looks for
        // one of them hosting it (they took it over while this host's network was out).
        let alone=flow.running&&peers.is_empty()&&flow.others_in_match();
        if !alone{lost=None;}
        else if was_connected&&lost.is_none(){lost=Some(Instant::now());}
        was_connected = !peers.is_empty();
        // This player's own network is out: nobody plays on alone then, as in BTD6 (its matches run on NK's servers: a
        // player without a line sees "Reconnecting", the others go on). Where no relay was ever reached (LAN) it can't be told.
        if !alone||lost.is_none(){
            if let Some(task)=own_out.take(){task.abort();}
            out_since=None;if std::mem::take(&mut out_times)>0{emit(events,Event::Reconnected);}
        }else if relayed.load(Ordering::Relaxed)&&own_out.is_none()&&asked_own.is_none_or(|t|t.elapsed()>PROBE_EVERY){
            asked_own=Some(Instant::now());own_out=Some(tokio::spawn(own_network_out(endpoint.clone())));
        }
        if own_out.as_ref().is_some_and(|t|t.is_finished())&&let Some(task)=own_out.take(){
            // (For as long as a guest waits, then it goes on alone: there may be nobody left to go back to.)
            if !task.await.unwrap_or(false){out_since=None;}
            else if out_since.get_or_insert_with(Instant::now).elapsed()<OWN_OUT_FOR{lost=Some(Instant::now());out_times+=1;emit(events,Event::Reconnecting(out_times));}
        }
        if out_times>0&&!holding(&lost){out_times=0;emit(events,Event::Reconnected);}
        // (Told that another match goes on instead, and not let in there: that one is gone, and this one goes on after all.)
        if conceded.is_some_and(|(_,since)|since.elapsed()>ALONE_HOLD){conceded=None;if let Some(task)=probe.take(){task.abort();}}
        // With others here too it asks those who are missing: they may have gone on with each other.
        let missing:Vec<u8>=if flow.running{(0..MAX_PLAYERS as u8).filter(|&s|s!=me&&!flow.slots_left(s)&&flow.is_away(s)&&!peers.iter().any(|p|p.slot==s)).collect()}else{Vec::new()};
        if missing.is_empty()&&let Some(task)=probe.take(){task.abort();}
        // (A test cut: a dead network finds nobody.)
        if !missing.is_empty()&&(!alone||lost.is_some())&&probe.is_none()&&!deaf_until.is_some_and(|t|Instant::now()<t)&&probed_at.is_none_or(|t|t.elapsed()>PROBE_EVERY)&&!test_cut(endpoint,true){
            probed_at=Some(Instant::now());
            let start=flow.start.as_ref().ok_or("Match has not started")?;
            let candidates:Vec<(u8,Invite,u8)>=start.room.players.iter().filter(|p|missing.contains(&p.slot)&&conceded.is_none_or(|(s,_)|s==p.slot))
                .filter_map(|p|Some((p.slot,Invite{endpoint:p.endpoint.parse().ok()?,token:token.clone()},if conceded.is_some(){0}else{together.side(me,p.slot)}))).collect();
            let hello=Wire::Rejoin{version:options.protocol(),token:token.clone(),identity:options.identity.clone(),slot:me,key:own_key.clone(),
                next_frame:published as u64+1,acks:Vec::new(),ahead:last_frames(&history[..published]),frames:Some(frames_hash(&history[..published])),host:true,side:0,build:Some(options.build.clone())};
            probe=Some(tokio::spawn(find_host(endpoint.clone(),candidates,hello,me)));
        }
        let holds=holding(&lost)||conceded.is_some();
        // Flush deferred host advances as soon as in-flight acknowledgements free capacity.
        while pending_advances>0&&flow.running&&hold.is_none()&&!holds&&!standing{
            let Some(frame)=flow.advance()? else{break};
            pending_advances-=1;send_peers(&peers,&Wire::Frame(frame.clone()),&mut stalled);history.push(frame);
        }
        // No one else to wait for: this host's game has every frame.
        if !flow.others_awaited()&&!holds{flush!(u64::MAX);}
        // Catching-up players: the history, a batch at a time, then live.
        for peer in peers.iter_mut(){
            while let Some(next)=peer.cursor{
                let from=(next as usize).saturating_sub(1);
                if from>=history.len(){peer.cursor=None;break;}
                if peer.tx.capacity()+QUEUED<peer.tx.max_capacity(){break;}
                let (message,n)=old_frames(&history[from..]);
                if peer.tx.try_send(message).is_err(){break;}
                peer.cursor=Some(next+n);
            }
            if peer.cursor.is_none()&&let Some((_,known,asked @ false))=&mut peer.wanted{*asked=true;emit(events,Event::WantState{slot:peer.slot,known:*known});}
            while peer.cursor.is_none()&&peer.tx.capacity()+QUEUED/4>=peer.tx.max_capacity()&&let Some((frame,bytes,sent))=&mut peer.state{
                use base64::Engine as _;
                let end=(*sent+mods::ASSET_CHUNK).min(bytes.len());
                let data=base64::engine::general_purpose::STANDARD.encode(&bytes[*sent..end]);
                if peer.tx.try_send(Wire::State{frame:*frame,size:bytes.len() as u64,offset:*sent as u64,data}).is_err(){break;}
                *sent=end;
                if end==bytes.len(){peer.state=None;}
            }
        }
        // Who is away, for everyone's screens (NetworkedUnityToSimulation.CoopShowPopUpForOtherPlayers).
        let now_away:Vec<u8>=(0..MAX_PLAYERS as u8).filter(|&s|s!=me&&flow.running&&(flow.is_away(s)||flow.catching_up(s))).collect();
        if now_away!=announced_away{
            for peer in &peers{let _=peer.tx.try_send(Wire::Away(now_away.clone()));}
            emit(events,Event::Away(now_away.clone()));announced_away=now_away;
        }
        // A takeover's hold ends once the players expected back are, or after a while.
        if let Some((until,slots))=&hold&&(Instant::now()>=*until||slots.iter().all(|&s|!flow.is_away(s)||flow.slots_left(s))){hold=None;}
        if flow.waiting()&&!holds{
            if progress!=flow.progress||waiting_since.is_none(){waiting_since=Some(Instant::now());}
            let limit=if flow.running{GAME_STILL}else{LOADING};
            if waiting_since.is_some_and(|t:Instant|t.elapsed()>limit){
                // A player whose game stands still though its connection answers: away, as one that dropped. The
                // match goes on, and it is back once it has played the frames it missed. (Soak 2026-12-26: a
                // computer too busy to play ended the match for its host.)
                let still=flow.unanswered();
                if still.is_empty(){fail!("A player stopped loading or acknowledging simulation frames".into());}
                for slot in still{lost!(slot);}
                waiting_since=None;
            }
        }else{waiting_since=None;}
        if before!=state.room.revision{
            // Pruning changes the room too. Publish that revision to survivors now,
            // rather than leaving them with ghost players until another action.
            loop{
                let mut slow=Vec::new();
                for peer in &peers{if peer.tx.try_send(Wire::Room(state.room.clone())).is_err(){slow.push(peer.slot);}}
                if slow.is_empty(){break;}
                for slot in slow{peers.retain(|p|p.slot!=slot);state.leave(slot);}
            }
            emit(events,Event::Room(state.room.clone()));
        }
    }
    tasks.abort_all();unlist(&mut listing,true).await;emit(events,Event::Disconnected("Room closed".into()));Ok(Next::Done)
}

/// Takes the room's short code down (waiting for that when the room closes).
async fn unlist(listing:&mut Option<tokio::task::JoinHandle<Option<codes::Listing>>>,wait:bool){
    let Some(task)=listing.take() else{return};
    if !task.is_finished(){task.abort();return;}
    if let Ok(Some(l))=task.await{if wait{codes::unlist(&l).await;}else{tokio::spawn(async move{codes::unlist(&l).await});}}
}

/// A host that lost every player: how long frames wait, and how often it looks for a player who
/// took the match over.
const ALONE_HOLD:Duration=Duration::from_secs(10);
const PROBE_EVERY:Duration=Duration::from_secs(2);
fn holding(lost:&Option<Instant>)->bool{lost.is_some_and(|t|t.elapsed()<ALONE_HOLD)}
/// A host-probe refused: the match of the one who asks goes on, or it is the asker's to say (the lower slot's).
const YIELD:&str="Another player hosts this match";
/// A host found by a probe: the connection, its room's invite and its slot.
/// (`fresh`: the matches went different ways, so this player starts again from that one's frame 1.)
struct Found{conn:Connection,send:SendStream,recv:RecvStream,invite:Invite,slot:u8,fresh:bool}

/// What a player's frames so far hash to (Wire::Rejoin): whether it and a host have the same match.
fn frames_hash(frames:&[Frame])->[u8;32]{
    let mut h=blake3::Hasher::new();
    for f in frames{h.update(&serde_json::to_vec(f).unwrap_or_default());}
    *h.finalize().as_bytes()
}

/// The last frames of `history`, for a new host that may lack some (Wire::Rejoin::ahead): IN_FLIGHT of them, or as
/// many as leave room for the rest of the message.
fn last_frames(history:&[Frame])->Vec<Frame>{
    let mut room=MAX_FRAME*3/4;
    let n=history.iter().rev().take(IN_FLIGHT).take_while(|f|{
        let size=serde_json::to_vec(f).map_or(MAX_FRAME,|v|v.len()+1);
        let fits=size<=room;room=room.saturating_sub(size);fits
    }).count();
    history[history.len()-n..].to_vec()
}

/// Tries each player's address for one hosting this match (a host that lost every player).
async fn find_host(endpoint:Endpoint,candidates:Vec<(u8,Invite,u8)>,hello:Wire,me:u8)->Result<Option<Found>,String>{
    let ours=match &hello{Wire::Rejoin{version,..}=>*version,_=>VERSION};
    // Both played on alone and differently (a network cut of 20 s or so): this player comes back as
    // after `rebase`, with none of its own frames. Co-op soak 2026-12-22, runs ll4 and ll5: it was
    // turned away with MOVED_ON, out of the match until the player rejoined by hand.
    let mut again=hello.clone();
    if let Wire::Rejoin{next_frame,ahead,acks,frames,..}=&mut again{*next_frame=1;ahead.clear();acks.clear();*frames=None;}
    for (slot,invite,with_me) in candidates{
        let mut hello=hello.clone();if let Wire::Rejoin{side,..}=&mut hello{*side=with_me;}
        for (hello,fresh) in [(&hello,false),(&again,true)]{
            match open(&endpoint,&invite,hello,3).await{
                Ok((conn,send,recv,Wire::Welcome{version,slot:mine,..})) if version==ours&&mine==me=>return Ok(Some(Found{conn,send,recv,invite,slot,fresh})),
                Ok((_,_,_,Wire::Reject(reason))) if reason==MOVED_ON&&!fresh=>continue,
                Ok((_,_,_,Wire::Reject(reason))) if reason!=YIELD=>return Err(reason),
                _=>{},
            }
            break;
        }
    }
    Ok(None)
}

/// A host that lost every player joins the one who took the match over: its game keeps the frames
/// it has (all of them out there: see `published`), and its inputs not in them go again.
#[allow(clippy::too_many_arguments)]
async fn join_host(found:Found,me:u8,key:String,secret:String,flow:&match_flow::Flow,history:Vec<Frame>,published:usize,commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let Found{conn,mut send,mut recv,invite,slot:host,fresh}=found;
    // (Its frames are dropped and its game rebuilt from the match's start; its own inputs go again.)
    let dropped=published;let published=if fresh{0}else{published};
    let start=flow.start.clone().ok_or("Match has not started")?;
    let mut unconfirmed:VecDeque<(u64,Action)>=history[published..].iter().flat_map(|f|f.actions.iter()).filter(|i|i.slot==me).map(|i|(i.sequence,i.action.clone())).collect();
    unconfirmed.extend(flow.pending_of(me));
    let frames=history[..published].to_vec();
    debug!("joining host slot {host} with {published} frames published of {}",history.len());
    let (mut input_sequences,mut left)=([0;MAX_PLAYERS],[false;MAX_PLAYERS]);
    for i in frames.iter().flat_map(|f|&f.actions){input_sequences[i.slot as usize]=i.sequence;if i.action==Action::Leave{left[i.slot as usize]=true;}}
    let sequence=match tokio::time::timeout(Duration::from_secs(12),read(&mut recv)).await.map_err(|_|"Host did not answer the rejoin".to_owned())??{
        Wire::Resume{sequence}=>sequence,_=>return Err("Invalid rejoin response".into()),
    };
    let ticket=Ticket{invite:invite.encode(),slot:me,key:key.clone(),hosts:addresses(&start.room),secret,direct:Vec::new()};
    emit(events,Event::Host(false));emit(events,Event::HostSlot(host));emit(events,Event::Ticket(ticket.clone()));emit(events,Event::Reconnected);
    if fresh{events.try_send(Event::Resync{frame:(dropped as u64).max(1),history:Vec::new()}).map_err(|_|"Simulation consumer stopped reading; match closed".to_owned())?;}
    let mut st=GuestState{together:Default::default(),room:start.room.clone(),slot:me,key,prepared:true,running:true,next_frame:published as u64+1,input_sequences,rejoined:false,
        acks:VecDeque::new(),unconfirmed,start:Some(start),history:frames,away:Vec::new(),left,host,host_left:false,ticket,early:Default::default(),public:HashMap::new(),host_has:0,input_sent:0,restarting:fresh};
    st.resumed(sequence);
    for w in st.next_inputs(){write(&mut send,&w).await?;}
    let gate=manifests::Gate::new(None);
    Ok(Next::Guest(Box::new(GuestRun{invite,st,conn,send,recv,commands,gate})))
}

/// Seconds the host may be unreachable before the next player takes the match over, and the
/// takeover's wait for the others to come back before frames go on.
const TAKEOVER_AFTER:Duration=Duration::from_secs(3);
/// How long the players after it wait for the next host to take the match over before it is the turn of the one
/// after it: two players can go at the same moment (one house's network), or the new host right after the old.
/// (A host that crashed is noticed after HOST_SILENT, checked and taken over from within this. In the soak of
/// 2026-12-28 the takeover took 11 s and a guest's tries reach the new host only now and then: passing it over
/// while it hosts would make two matches.)
const SUCCESSOR_TIME:Duration=Duration::from_secs(20);
/// How long a player waits with its own network out before "Disconnected" with its Rejoin.
const OWN_OUT_FOR:Duration=Duration::from_secs(if cfg!(test){80}else{300});
/// What a fresh connection finds when the host stopped answering.
#[derive(Debug,PartialEq,Eq)]
enum HostCheck{
    /// No relay answers either: this player's own network is out.
    OwnNetwork,
    /// The host does answer: only this game's old connection is broken.
    Answers,
    /// A relay answers and the host doesn't.
    Gone,
}
/// How long that connection may take to reach a relay, then the host.
const CHECK_RELAY:Duration=Duration::from_secs(5);
const CHECK_HOST:Duration=Duration::from_secs(4);
/// A relay that took longer than this to answer: this player's network may have come back just now, and
/// the way to the host with it (a soak guest took over 4 s after its network returned, 2026-12-22). The
/// host gets a second CHECK_HOST then. When it really is gone the relay answers at once.
const CHECK_SLOW:Duration=Duration::from_millis(1500);
/// Whose network is out: a new endpoint, because the match's own one can believe for up to 20 s that
/// a dead relay connection is up (iroh pings it every 15 s), and take as long to see it is back.
async fn host_check(force_relay:bool,own:Endpoint,host:iroh::EndpointAddr)->HostCheck{
    if test_cut(&own,true){tokio::time::sleep(CHECK_RELAY).await;return HostCheck::OwnNetwork;}
    #[cfg(test)] let id=own.id();
    drop(own);
    let asked=tokio::time::Instant::now();
    // (Before anything heavier: a new endpoint without a network looks up every relay again and again,
    // thousands of sockets within seconds, until the game couldn't open its files; 2026-12-22.)
    #[cfg(not(test))]
    if !relay_answers().await{return HostCheck::OwnNetwork;}
    let Ok(builder)=endpoint_builder(force_relay)else{return HostCheck::OwnNetwork};
    #[cfg(test)] let (builder,online)=bad_network::fresh(id,builder);
    let Ok(fresh)=builder.bind().await else{return HostCheck::OwnNetwork};
    #[cfg(not(test))]
    let online=tokio::time::timeout(CHECK_RELAY,fresh.online()).await.is_ok();
    let within=if asked.elapsed()>CHECK_SLOW{CHECK_HOST*2}else{CHECK_HOST};
    let result=if !online{HostCheck::OwnNetwork}else{match tokio::time::timeout(within,fresh.connect(host,ALPN)).await{
        Ok(Ok(conn))=>{conn.close(0u32.into(),b"check");HostCheck::Answers},
        // (Turned away, as a host with too many half-open connections does, is an answer.)
        Ok(Err(e)) if {let e=format!("{e:?}");e.contains("ConnectionClosed")||e.contains("ApplicationClosed")}=>HostCheck::Answers,
        _=>HostCheck::Gone,
    }};
    tokio::spawn(async move{fresh.close().await});
    result
}
/// Whether nothing at all answers this player: a host that lost everyone.
async fn own_network_out(own:Endpoint)->bool{
    if test_cut(&own,true){return true;}
    #[cfg(test)] return !bad_network::is_up(own.id());
    #[cfg(not(test))] return !relay_answers().await;
}
/// One plain connection to each relay: does any answer within CHECK_RELAY?
#[cfg(not(test))]
async fn relay_answers()->bool{
    let relays:Vec<iroh::RelayUrl>=match test_relay(){Ok(Some(url))=>vec![url],_=>iroh::defaults::prod::default_relay_map().urls()};
    let mut tries=tokio::task::JoinSet::new();
    for url in relays{
        let (Some(host),Some(port))=(url.host_str().map(str::to_owned),url.port_or_known_default())else{continue};
        tries.spawn(async move{tokio::net::TcpStream::connect((host.trim_end_matches('.'),port)).await.is_ok()});
    }
    tokio::time::timeout(CHECK_RELAY,async{while let Some(answered)=tries.join_next().await{if matches!(answered,Ok(true)){return true;}}false}).await.unwrap_or(false)
}
/// A host_check under way beside the reconnect attempts; stopped when dropped.
struct HostCheckTask(tokio::task::JoinHandle<HostCheck>);
impl HostCheckTask{
    async fn start(endpoint:&Endpoint,force_relay:bool,host:iroh::EndpointId)->Self{
        // (With the addresses the match had for it, besides looking it up.)
        let known=endpoint.remote_info(host).await.map(|i|i.into_addrs().map(|a|a.into_addr()).collect::<Vec<_>>()).unwrap_or_default();
        Self(tokio::spawn(host_check(force_relay,endpoint.clone(),iroh::EndpointAddr::from_parts(host,known))))
    }
    /// Its result; never, with none under way.
    async fn done(check:&mut Option<Self>)->HostCheck{
        match check{Some(c)=>(&mut c.0).await.unwrap_or(HostCheck::OwnNetwork),None=>std::future::pending().await}
    }
}
impl Drop for HostCheckTask{fn drop(&mut self){self.0.abort();}}
/// A running match's host heard nothing from this long is taken as gone.
const HOST_SILENT:Duration=Duration::from_secs(5);
/// A player whose connection is lost again within this time is noticed sooner (SILENT_AGAIN) and not waited
/// for when it comes back: the match waits in full once, not every minute (2026-12-23).
const DROPS_AGAIN:Duration=Duration::from_secs(300);
const SILENT_AGAIN:Duration=Duration::from_secs(3);
/// The longest the others wait for a returning player to play the frames it missed, and then, with the match
/// held, for a new state to reach it; after both the match goes on without it, as while it was gone.
/// (An N100 at round 105 plays 5 frames a second: the 160 of a 6 s transfer took it 34 s. Soak heavy4.)
const CATCH_UP_WAIT:[Duration;2]=if cfg!(test){[Duration::from_secs(3);2]}else{[Duration::from_secs(10),Duration::from_secs(20)]};
/// A player whose game stands still this long, though its connection answers, is one whose connection
/// dropped: a guest is away, a host hands the match over.
const GAME_STILL:Duration=Duration::from_secs(30);
/// How long the start waits for the next player to finish loading. Longer than a game waits for its own Monkey Knowledge
/// models (main.rs KNOWLEDGE_WAIT; about 20 s on a fast computer, minutes on a slow or busy one): with 45 s the match
/// ended for everyone while one was still building. A player whose connection goes is noticed long before.
pub const LOADING:Duration=Duration::from_secs(240);
/// The longest a player who leaves waits for its goodbye to arrive (within LEAVE_GRACE).
const GOODBYE:Duration=Duration::from_millis(1000);
/// Messages a guest holds past its full write queue before its connection counts as dropped.
const GUEST_BACKLOG:usize=4096;
/// Before the match: how long either side waits on a silent peer (both ping every second).
pub(crate) const LOBBY_SILENT:Duration=Duration::from_secs(15);
const TAKEOVER_HOLD:Duration=Duration::from_secs(10);

/// A room taken over before its match: how long the others have to come over to the new host, and
/// how long a player waits for each one below it. A player who missed the host's goodbye only notices its
/// silence (LOBBY_SILENT, a ping), asks the old host once more (4 s), and then needs a try that arrives.
/// With 20 s here such a player came too late: the one after it hosted a second room, or its seat was gone.
const LOBBY_RETURN:Duration=Duration::from_secs(LOBBY_SILENT.as_secs()+15);
/// The room this player was in is no longer there to come back to.
const ROOM_GONE:&str="The room closed.";
const ROOM_CLOSED:&str="The host closed the room.";
const LOBBY_HOST_SILENT:&str="The host stopped answering. Their game may have closed or lost its connection.";
const HOST_DISCONNECTED:&str="Host disconnected";

/// The host left the room before the match (or its game closed): the room goes on (BTD6 sends
/// everyone out: docs/DEVIATIONS.md, "Co-op"). The lowest player left hosts it, as slot 0 (the room's host seat),
/// with a new invite; the others keep their seats and come over with their rejoin keys.
fn take_over_room(endpoint:&Endpoint,options:&Options,st:GuestState,token:String,commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let mut room=st.room.clone();
    room.players.retain(|p|p.slot!=st.host);
    for p in &mut room.players{
        if p.slot==st.slot{p.slot=st.host;p.connected=true;}else{p.connected=false;}
        // (A new host: everyone readies again.)
        p.ready=false;
    }
    room.players.sort_by_key(|p|p.slot);
    // (Past any revision the old host may have sent only to some.)
    room.revision+=1000;
    // Mod files came from the old host, and this player can't be sure to have them all to give on.
    if room.mods.iter().any(|m|m.files().next().is_some()){
        room.mods.clear();
        if room.settings.custom_mode.take().is_some(){room.settings.mode=0;}
    }
    if !room.valid(){return Err(ROOM_GONE.into());}
    let mut public=st.public.clone();
    public.remove(&st.host);
    if let Some(mine)=public.remove(&st.slot){public.insert(st.host,mine);}
    let me=st.host;
    let invite=Invite{endpoint:endpoint.id(),token:token.clone()};
    emit(events,Event::Host(true));emit(events,Event::Hosting{invite:invite.encode()});emit(events,Event::Joined{slot:me});emit(events,Event::Room(room.clone()));
    for (&s,data) in &public{emit(events,Event::PublicProfile{slot:s,data:data.clone()});}
    let listing=options.room_codes.then(||{
        let (events,invite)=(events.clone(),invite.encode());
        tokio::spawn(async move{let listing=codes::list(&invite).await.ok()?;emit(&events,Event::RoomCode(listing.code.clone()));Some(listing)})
    });
    let others=room.players.len()>1;
    Ok(Next::Host(Box::new(Hosting{together:Default::default(),state:State{room},token,key:st.key,me,flow:Default::default(),history:Vec::new(),listing,hold:None,lost:None,
        public,returning:others.then(||Instant::now()+LOBBY_RETURN)}),commands))
}

/// Host takeover (the host left the running match or crashed): this player, the lowest still in
/// it, hosts it from the frames it has; the others come here with their rejoin keys.
fn take_over(endpoint:&Endpoint,st:GuestState,token:String,commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let start=st.start.clone().ok_or("No match to host")?;
    let mut flow=match_flow::Flow::resume(start.clone(),&st.history,st.slot)?;
    // Its own inputs not yet in a frame are ordered here now.
    for (n,action) in &st.unconfirmed{flow.input(st.slot,*n,action.clone())?;}
    // A host who said goodbye left the match; a crashed one is away and may rejoin.
    if st.host_left&&!flow.slots_left(st.host){flow.drop_player(st.host)?;}
    let back:Vec<u8>=start.room.players.iter().map(|p|p.slot).filter(|&s|s!=st.slot&&s!=st.host&&!st.left[s as usize]&&!st.away.contains(&s)).collect();
    emit(events,Event::Host(true));
    emit(events,Event::Ticket(Ticket{invite:Invite{endpoint:endpoint.id(),token:token.clone()}.encode(),direct:Vec::new(),..st.ticket.clone()}));
    // Alone until someone comes: frames wait a while, and it looks for another host meanwhile (the
    // old host may only have lost its network, and others may have gone to it).
    let mut together=st.together;let last=st.history.len() as u64;
    for s in 0..MAX_PLAYERS as u8{if s!=st.slot&&!st.away.contains(&s){together.lost(s,last);}}
    let hosting=Hosting{state:State{room:start.room},token,key:st.key,me:st.slot,flow,history:st.history,listing:None,together,
        hold:Some((Instant::now()+TAKEOVER_HOLD,back)),lost:Some(Instant::now()),public:HashMap::new(),returning:None};
    Ok(Next::Host(Box::new(hosting),commands))
}

/// The most changes of its own a guest may make in a second that everyone in the room is sent (ready, profile):
/// a flood of them filled the other guests' queues, which threw those out of the room.
const ROOM_CHANGES:u32=32;
/// Connections still handshaking (not yet a player, nor refused).
const UNAUTHENTICATED:usize=4;
/// One of them, counted until its join request is answered (or it fails).
struct Handshaking(Option<Arc<std::sync::atomic::AtomicUsize>>);
impl Handshaking{
    fn new(count:Arc<std::sync::atomic::AtomicUsize>)->Self{count.fetch_add(1,Ordering::Relaxed);Self(Some(count))}
    fn done(&mut self){if let Some(c)=self.0.take(){c.fetch_sub(1,Ordering::Relaxed);}}
}
impl Drop for Handshaking{fn drop(&mut self){self.done();}}
async fn serve_peer(conn:Connection,incoming:channel::Sender<Inbound>,mut handshaking:Handshaking,ours:u32){
    let result=async{
        let (mut send,mut recv)=tokio::time::timeout(Duration::from_secs(5),conn.accept_bi()).await.map_err(error)?.map_err(error)?;
        let hello=match tokio::time::timeout(Duration::from_secs(5),read(&mut recv)).await.map_err(error)?{
            Ok(hello)=>hello,
            // A join request this version can't read (another protocol): said so, not just closed.
            Err(e)=>{
                if e.starts_with("Invalid network message"){
                    let _=write(&mut send,&Wire::Reject(explain_refusal("Client protocol versions differ".into()))).await;let _=send.finish();
                    let _=tokio::time::timeout(Duration::from_secs(2),send.stopped()).await;
                }
                return Err(e);
            },
        };
        if let Wire::CheckRejoin{version,token,identity,slot,key}=hello{
            let (reply,answer)=oneshot::channel();
            incoming.send(Inbound::Check{version,token,identity,slot,key,peer:conn.remote_id().to_string(),reply}).await.map_err(error)?;
            write(&mut send,&Wire::RejoinAvailable(answer.await.map_err(error)?)).await?;
            send.finish().map_err(error)?;
            let _=tokio::time::timeout(Duration::from_secs(2),send.stopped()).await;
            return Ok(());
        }
        let (tx,mut messages)=channel::channel(256);let (reply,answer)=oneshot::channel();
        incoming.send(Inbound::Join{hello,peer:conn.remote_id().to_string(),tx,reply}).await.map_err(error)?;
        let accepted=answer.await.map_err(error)?;
        handshaking.done();
        let (slot,generation,room,key)=match accepted{
            Ok(v)=>v,Err(e)=>{
                write(&mut send,&Wire::Reject(e)).await?;send.finish().map_err(error)?;
                let _=tokio::time::timeout(Duration::from_secs(2),send.stopped()).await;
                return Ok::<(),String>(());
            },
        };
        if write(&mut send,&Wire::Welcome{version:ours,slot,room,key}).await.is_err(){let _=incoming.send(Inbound::Left(slot,generation)).await;return Ok(());}
        let reader=async{
            let mut window=Instant::now();let (mut count,mut changes)=(0,0);
            loop{
                let message=read(&mut recv).await?;
                if window.elapsed()>Duration::from_secs(1){window=Instant::now();(count,changes)=(0,0);}
                count+=1;
                if matches!(message,Wire::Ready(_)|Wire::Profile(_)|Wire::PublicProfile{..}){changes+=1;}
                if count>512||changes>ROOM_CHANGES{return Err("Too many room requests".into());}
                incoming.send(Inbound::Message(slot,generation,message)).await.map_err(error)?;
            }
            #[allow(unreachable_code)] Ok::<(),String>(())
        };
        // Once the host lets go of this player (taken out, or the room closing), what it last said
        // (a Reject with the reason) is delivered before the connection closes.
        let writer=async{
            while let Some(message)=messages.recv().await{write(&mut send,&message).await?;}
            let _=send.finish();let _=tokio::time::timeout(Duration::from_secs(2),send.stopped()).await;
            Ok::<(),String>(())
        };
        tokio::select!{_=reader=>{},_=writer=>{},_=conn.closed()=>{},_=watch_relay(&conn,&incoming,|on|Inbound::Path(slot,generation,on))=>{}}
        let _=incoming.send(Inbound::Left(slot,generation)).await;
        Ok(())
    }.await;
    let _=result;conn.close(0u32.into(),b"room connection closed");
}

/// A guest's downloads of room mod art: one file at a time, requests paced under the host's
/// 64-messages-a-second limit, chunks put back in order, each file checked against its size and
/// hash. A file that goes wrong fails on its own (the others still come); one the host stops
/// sending is asked for again, then given up.
#[derive(Default)]
struct Fetch{queue:Vec<AssetFile>,active:Option<Download>,total:u64,done:u64,window:Vec<tokio::time::Instant>,
    /// Custom profile pictures (pictures.rs): the ones this guest holds (served to the host) and the one being fetched.
    pics:AssetStore,pic:pictures::Fetch}
/// The file being downloaded: its bytes in order so far, chunks that came early (by offset), how
/// far it has asked, when a chunk last came and how often it was asked again.
struct Download{file:AssetFile,bytes:Vec<u8>,early:std::collections::BTreeMap<u64,Vec<u8>>,asked:u64,since:tokio::time::Instant,retries:u8}
/// A mod file chunk not coming for this long: asked again (at most ASSET_RETRIES times).
pub(crate) const ASSET_STALL:Duration=Duration::from_secs(10);
const ASSET_RETRIES:u8=3;
impl Fetch{
    fn received(&self)->u64{self.done+self.active.as_ref().map_or(0,|a|a.bytes.len() as u64)}
    /// Adds room files to download (each once).
    fn add(&mut self,files:Vec<AssetFile>,room:&Room){
        for f in files{if room.mods.iter().flat_map(|m|m.files()).any(|g|*g==f)&&!self.queue.iter().any(|q|q.digest==f.digest)&&!self.active.as_ref().is_some_and(|a|a.file.digest==f.digest){self.total=self.total.saturating_add(f.size);self.queue.push(f);}}
    }
    /// The host changed the room's mods: files no longer in it aren't waited for.
    fn keep(&mut self,room:&Room){
        let listed=|f:&AssetFile|room.mods.iter().flat_map(|m|m.files()).any(|g|g==f);
        let gone=|f:&AssetFile,total:&mut u64|{let gone=!listed(f);if gone{*total=total.saturating_sub(f.size);}gone};
        let total=&mut self.total;
        self.queue.retain(|f|!gone(f,total));
        if self.active.as_ref().is_some_and(|a|gone(&a.file,total)){self.active=None;}
    }
    /// Builds the next chunk requests (up to four outstanding, at most 8 requests per 250 ms window).
    fn requests(&mut self)->Vec<Wire>{
        // Empty files are written by the player directly; nothing to ask for.
        self.queue.retain(|f|f.size>0);
        if self.active.is_none(){
            if self.queue.is_empty(){return Vec::new();}
            let file=self.queue.remove(0);
            self.active=Some(Download{file,bytes:Vec::new(),early:Default::default(),asked:0,since:tokio::time::Instant::now(),retries:0});
        }
        let Some(d)=&mut self.active else{return Vec::new()};
        let mut out=Vec::new();
        while d.asked<d.file.size&&d.asked.saturating_sub(d.bytes.len() as u64)<4*mods::ASSET_CHUNK as u64&&self.window.len()<8{
            out.push(Wire::AssetRequest{digest:d.file.digest.clone(),offset:d.asked});
            d.asked+=mods::ASSET_CHUNK as u64;self.window.push(tokio::time::Instant::now());
        }
        out
    }
    /// Asks for the next chunk requests over `send` (used directly by unit tests).
    #[cfg(test)]
    async fn pump<W:AsyncWrite+Unpin>(&mut self,send:&mut W)->Result<(),String>{
        for w in self.requests(){write(send,&w).await?;}
        Ok(())
    }
    /// A chunk; the whole file once it is complete and matches its hash. Err: the file can't be
    /// had (the caller drops it with `fail`).
    fn chunk(&mut self,digest:&str,offset:u64,data:&[u8])->Result<Option<Vec<u8>>,String>{
        let Some(d)=&mut self.active else{return Ok(None)};
        if d.file.digest!=digest{return Ok(None);}
        let chunk=mods::ASSET_CHUNK as u64;
        if !offset.is_multiple_of(chunk)||offset>=d.file.size{return Err("A mod file chunk doesn't fit the file".into());}
        let expected=chunk.min(d.file.size-offset) as usize;
        if data.len()<expected{return Err("A mod file is smaller than listed".into());}
        if data.len()>expected{return Err("A mod file is larger than listed".into());}
        // Had already (asked again after a stall): nothing new.
        if offset<d.bytes.len() as u64||d.early.contains_key(&offset){return Ok(None);}
        d.since=tokio::time::Instant::now();d.retries=0;
        d.early.insert(offset,data.to_vec());
        while let Some(next)=d.early.remove(&(d.bytes.len() as u64)){d.bytes.extend_from_slice(&next);}
        if d.bytes.len() as u64==d.file.size{
            let d=self.active.take().unwrap();
            if blake3::hash(&d.bytes).to_hex().as_str()!=d.file.digest{self.total=self.total.saturating_sub(d.file.size);return Err("A mod file didn't match its hash".into());}
            return Ok(Some(d.bytes));
        }
        Ok(None)
    }
    /// Gives up the file being downloaded (the rest of the queue goes on).
    fn fail(&mut self){if let Some(d)=self.active.take(){self.total=self.total.saturating_sub(d.file.size);}}
    /// The file being downloaded got no chunk for ASSET_STALL: asked again from its first missing
    /// chunk (Ok(true)), or given up after ASSET_RETRIES (Err).
    fn stalled(&mut self,now:tokio::time::Instant)->Result<bool,String>{
        let Some(d)=&mut self.active else{return Ok(false)};
        if now.duration_since(d.since)<ASSET_STALL{return Ok(false);}
        if d.retries>=ASSET_RETRIES{self.fail();return Err("The host stopped sending a mod file".into());}
        d.retries+=1;d.since=now;d.asked=d.bytes.len() as u64;
        Ok(true)
    }
}

/// A guest's room and match state, kept across a reconnect.
struct GuestState{
    room:Room,slot:u8,key:String,prepared:bool,running:bool,next_frame:u64,input_sequences:[u64;MAX_PLAYERS],
    /// Rejoined after closing the game: the match start comes from the host, and the host doesn't
    /// want a loading acknowledgement.
    rejoined:bool,
    /// Acknowledgements sent lately (frame, digest): a rejoin sends them again, as some may not
    /// have reached the host.
    acks:VecDeque<(u64,[u8;32])>,
    /// This player's inputs not yet seen in a frame (sequence, action): resent after a rejoin
    /// past what the host says it has.
    unconfirmed:VecDeque<(u64,Action)>,
    /// Host takeover: the match's start and every frame of it, who is away or left, the hosting
    /// player's slot (and whether it left on purpose), and this player's rejoin ticket.
    start:Option<MatchStart>,history:Vec<Frame>,away:Vec<u8>,left:[bool;MAX_PLAYERS],host:u8,host_left:bool,ticket:Ticket,together:Together,
    /// Frames that came ahead of `next_frame` (guest_frame).
    early:std::collections::BTreeMap<u64,Frame>,
    /// Every player's public profile heard so far (this player's own too): a room taken over
    /// before its match keeps them.
    public:HashMap<u8,String>,
    /// The last of this player's inputs the host said it has (Resume), and the last one sent.
    host_has:u64,input_sent:u64,
    /// This player's frames were dropped (rebase, a `fresh` join_host) and its game hasn't started
    /// again yet: acknowledgements still on their way are of the dropped frames.
    restarting:bool,
}
impl GuestState{
    /// The host has this player's inputs up to `sequence` (Resume): the later ones go again.
    fn resumed(&mut self,sequence:u64){self.host_has=sequence;self.input_sent=sequence;self.unconfirmed.retain(|(n,_)|*n>sequence);}
    /// The inputs to send now. The host refuses one more than HELD_INPUTS past those it has, and a
    /// refused one would stop every later one too, so the rest wait until frames bring these back
    /// (a player who did a lot while cut off).
    fn next_inputs(&mut self)->Vec<Wire>{
        let to=self.host_has.max(self.input_sequences[self.slot as usize])+match_flow::HELD_INPUTS as u64;
        let from=self.input_sent;
        let out:Vec<Wire>=self.unconfirmed.iter().filter(|(n,_)|*n>from&&*n<=to).map(|(n,a)|Wire::Input{sequence:*n,action:a.clone()}).collect();
        if let Some(Wire::Input{sequence,..})=out.last(){self.input_sent= *sequence;}
        out
    }
    /// Keeps an acknowledgement; false for one of the frames dropped (`restarting`): not to be sent,
    /// the host would take this player as out of sync. The game starts again at frame 1.
    fn ack(&mut self,frame:u64,digest:[u8;32])->bool{
        if self.restarting&&frame!=1{return false;}
        self.restarting=false;
        self.acks.push_back((frame,digest));while self.acks.len()>4*IN_FLIGHT{self.acks.pop_front();}
        true
    }
    /// Who hosts once the host is gone: the lowest player still in the match and connected. Not this one while
    /// it is still getting the frames it missed: the match would go back to where it is. With nobody else, it is.
    fn successor(&self)->Option<u8>{
        let start=self.start.as_ref()?;
        start.room.players.iter().map(|p|p.slot).filter(|&s|s!=self.host&&!self.left[s as usize]&&!self.away.contains(&s)).min().or(Some(self.slot))
    }
    /// Whom to ask for the match, the `nth` time (from 1): the player expected to host, and every second time another
    /// one, in turn (every third came too late for the RECONNECT_ATTEMPTS when a first try failed at once). Who was away when the host went isn't the same for everyone: a player who had just come back
    /// hosted, and one who still had it as away asked the next one until it was out (2026-12-26).
    fn host_to_ask(&self,expected:u8,nth:u32)->u8{
        let others:Vec<u8>=self.start.iter().flat_map(|s|&s.room.players).map(|p|p.slot).filter(|&s|s!=self.slot&&s!=self.host&&s!=expected&&!self.left[s as usize]).collect();
        if !nth.is_multiple_of(2)||others.is_empty(){expected}else{others[(nth/2-1) as usize%others.len()]}
    }
    /// Player `slot`'s room, as an invite (a new host's address).
    fn invite_of(&self,slot:u8,token:&str)->Option<Invite>{
        let endpoint=self.start.as_ref()?.room.players.iter().find(|p|p.slot==slot)?.endpoint.parse().ok()?;
        Some(Invite{endpoint,token:token.to_owned()})
    }
}
/// How a connection's session ended: the player left, or the connection dropped (why).
enum SessionEnd{Left,Dropped(String)}

/// Couldn't reach the host at all (before any answer).
pub(crate) const UNREACHABLE:&str="Couldn't reach the host. Check that their room is still open (the code changes each time they create one) and that you're both online, then try again.";
/// Test-only relay (autotest runs: RRBTD6_AUTOTEST and RRBTD6_COOP_TEST_RELAY=<url> both set): every
/// message goes through that one, whose own network can be slowed, made to lose packets or cut
/// (tools/coop_soak/relay.sh), so any two systems play over a bad connection.
/// The relay that never answers (RRBTD6_COOP_TEST_NO_RELAY).
#[cfg(not(test))]
const NO_RELAY:&str="https://127.0.0.1:9";
/// RRBTD6_COOP_TEST_NO_RELAY (autotest runs): Some(None) for 1 (no relay ever), Some(Some(t)) for
/// a number of seconds above 1 (the relay service answers after t).
#[cfg(not(test))]
fn test_no_relay()->Option<Option<Duration>>{
    std::env::var_os("RRBTD6_AUTOTEST")?;
    let v:u64=std::env::var("RRBTD6_COOP_TEST_NO_RELAY").ok()?.trim().parse().ok()?;
    match v{0=>None,1=>Some(None),s=>Some(Some(Duration::from_secs(s)))}
}
#[cfg(not(test))]
fn test_local()->Option<std::ffi::OsString>{std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var_os("RRBTD6_COOP_TEST_LOCAL"))}
#[cfg(not(test))]
fn test_relay()->Result<Option<iroh::RelayUrl>,String>{
    let Some(url)=std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var("RRBTD6_COOP_TEST_RELAY").ok()) else{return Ok(None)};
    url.parse().map(Some).map_err(|e|format!("RRBTD6_COOP_TEST_RELAY: {e}"))
}
/// Autotest runs with RRBTD6_COOP_TEST_LAN: whose network went can't be told, as without the internet.
fn test_lan()->bool{std::env::var_os("RRBTD6_AUTOTEST").is_some()&&std::env::var_os("RRBTD6_COOP_TEST_LAN").is_some()}
/// Test-only network cut (autotest runs: RRBTD6_AUTOTEST and RRBTD6_COOP_TEST_CUT=<seconds> both
/// set): this guest's connection goes dead that long after its match started, and every rejoin
/// attempt and host_check fails from then on, as if its network were gone (the Disconnected popup,
/// repeatably, on any platform).
fn test_cut(endpoint:&Endpoint,running:bool)->bool{
    #[cfg(test)]
    if tests::CUT.lock().unwrap().contains(&endpoint.id().to_string()){return true;}
    let _=endpoint;
    static AFTER:std::sync::OnceLock<Option<(Duration,Duration)>>=std::sync::OnceLock::new();
    static START:std::sync::Mutex<Option<std::time::Instant>>=std::sync::Mutex::new(None);
    // (<seconds>[:<how long>]: back after that, else out for good.)
    let Some((after,back))=*AFTER.get_or_init(||{
        let v=std::env::var_os("RRBTD6_AUTOTEST").and(std::env::var("RRBTD6_COOP_TEST_CUT").ok())?;let (a,n)=v.trim().split_once(':').unwrap_or((v.trim(),""));
        let a=Duration::from_secs(a.parse().ok()?);Some((a,n.parse().map_or(Duration::MAX,|n|a+Duration::from_secs(n))))
    })else{return false};
    let Ok(mut start)=START.lock()else{return false};
    if running&&start.is_none(){*start=Some(std::time::Instant::now());}
    start.is_some_and(|t|t.elapsed()>=after&&t.elapsed()<back)
}
/// The host can't be found on the internet: its room isn't reachable yet (its game is still
/// connecting to the relay service) or has closed.
pub(crate) const NOT_LISTED:&str="The host's room can't be reached yet: their game may still be connecting to the relay service. Wait a minute and try again; if it keeps failing, check that their room is still open.";
/// The host's game closed the connection without answering.
pub(crate) const CLOSED_UNANSWERED:&str="The host closed the connection without answering. Their room may have just closed or be busy: try again, and make sure you're both on the same RustTD6 version.";
/// The host's answer isn't one this version knows.
pub(crate) const UNREADABLE:&str="The host's answer couldn't be read. Make sure you're both on the same RustTD6 version.";
async fn open(endpoint:&Endpoint,invite:&Invite,hello:&Wire,timeout:u64)->Result<(Connection,SendStream,RecvStream,Wire),String>{
    let conn=tokio::time::timeout(Duration::from_secs(timeout),endpoint.connect(invite.endpoint,ALPN)).await.map_err(|_|UNREACHABLE.to_owned())?
        .map_err(|e|{
            // (No address for the host: its room isn't listed yet, or not any more.)
            let e=e.to_string();eprintln!("co-op: connecting to the host: {e}");
            if e.contains("No addressing information"){NOT_LISTED.to_owned()}else{UNREACHABLE.to_owned()}
        })?;
    let (mut send,mut recv)=tokio::time::timeout(Duration::from_secs(timeout.max(4)),conn.open_bi()).await.map_err(|_|CLOSED_UNANSWERED.to_owned())?.map_err(|_|CLOSED_UNANSWERED.to_owned())?;
    write(&mut send,hello).await.map_err(|_|CLOSED_UNANSWERED.to_owned())?;
    let welcome=tokio::time::timeout(Duration::from_secs(12),read(&mut recv)).await.map_err(|_|"The host didn't answer the join request. Their game may be busy or their connection poor: try again.".to_owned())?
        .map_err(|e|if e.starts_with("Invalid network"){UNREADABLE.to_owned()}else{CLOSED_UNANSWERED.to_owned()})?;
    Ok((conn,send,recv,welcome))
}

fn possible_hosts(endpoint:&Endpoint,invite:&Invite,ticket:Option<&Ticket>)->Vec<Invite>{
    let hosts=ticket.map(|t|t.hosts.clone()).unwrap_or_default();
    let mut candidates=vec![invite.clone()];
    for (s,e) in hosts.iter().take(MAX_PLAYERS).enumerate(){
        if ticket.is_some_and(|t|t.slot as usize==s){continue;}
        if let Ok(endpoint)=e.parse()&&!candidates.iter().any(|c|c.endpoint==endpoint){candidates.push(Invite{endpoint,token:invite.token.clone()});}
    }
    // Never ourselves: a host back after a crash has its old identity (Ticket::secret), and its
    // ticket's invite is that identity; the room is now with whoever took over.
    candidates.retain(|c|c.endpoint!=endpoint.id());
    candidates
}

async fn guest(endpoint:&Endpoint,options:&Options,invite:Invite,ticket:Option<Ticket>,commands:channel::Receiver<Command>,events:&SyncSender<Event>)->Result<Next,String>{
    let hello=match &ticket{
        Some(t)=>Wire::Rejoin{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),slot:t.slot,key:t.key.clone(),next_frame:1,acks:Vec::new(),ahead:Vec::new(),frames:None,host:false,side:0,build:Some(options.build.clone())},
        None=>Wire::Hello{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),name:name(&options.name),build:Some(options.build.clone())},
    };
    // Back after closing the game: the room's host, or (after a host takeover) another player's.
    let candidates=possible_hosts(endpoint,&invite,ticket.as_ref());
    let mut opened=Err(UNREACHABLE.to_owned());
    // Only a hosting player accepts connections, and after the host is gone the takeover takes a
    // while: a rejoin goes round the possible hosts until one answers (a minute). One candidate
    // too: the one other player may not host yet, and what reached it meanwhile is all let in at
    // once when it does, more than UNAUTHENTICATED, so the rest are refused (2026-12-28, the
    // night soak: "the server refused to accept a new connection").
    let deadline=tokio::time::Instant::now()+Duration::from_secs(if ticket.is_some(){60}else{0});
    'rounds: loop{
        for c in &candidates{
            // (Short tries while going round: a player not hosting never answers, and the new host
            // is up a few seconds after the old one went.)
            match open(endpoint,c,&hello,if candidates.len()>1{4}else{25}).await{Ok(v)=>{opened=Ok((c.clone(),v));break 'rounds;},Err(e)=>opened=Err(e)}
        }
        if tokio::time::Instant::now()>=deadline{break;}
        tokio::time::sleep(Duration::from_millis(if candidates.len()>1{250}else{1000})).await;
    }
    let (invite,(conn,mut send,mut recv,mut welcome))=opened?;
    let mut gate=manifests::Gate::new(options.mods_dir.clone());
    welcome=gate.complete(welcome,&mut send,&mut recv,events).await?;
    let hosts=ticket.as_ref().map(|t|t.hosts.clone()).unwrap_or_default();
    let host=hosts.iter().position(|e|*e==invite.endpoint.to_string()).unwrap_or(0) as u8;
    let mut st={
        let (slot,room,key)=check_welcome(welcome,options.protocol(),host,ticket.as_ref())?;
        {
            emit(events,Event::Joined{slot});emit(events,Event::Room(room.clone()));emit(events,Event::HostSlot(host));
            // What a later rejoin needs (the game saves it while the match runs).
            let ticket=Ticket{invite:invite.encode(),slot,key:key.clone(),hosts,secret:endpoint_secret(endpoint),direct:direct_of(endpoint,invite.endpoint).await};
            emit(events,Event::Ticket(ticket.clone()));
            GuestState{together:Default::default(),room,slot,key,prepared:false,running:false,next_frame:1,input_sequences:[0;MAX_PLAYERS],rejoined:ticket_given(&hello),acks:VecDeque::new(),unconfirmed:VecDeque::new(),
                start:None,history:Vec::new(),away:Vec::new(),left:[false;MAX_PLAYERS],host,host_left:false,ticket,early:Default::default(),public:HashMap::new(),host_has:0,input_sent:0,restarting:false}
        }
    };
    if st.rejoined{
        // (With mods to download, the Resume has come already, behind the Welcome.)
        let next=match gate.take(){Some(message)=>message,None=>tokio::time::timeout(Duration::from_secs(12),read(&mut recv)).await.map_err(|_|"Host did not answer the rejoin".to_owned())??};
        match next{
            // The game's own inputs carry on from the last one the host has.
            Wire::Resume{sequence}=>{st.resumed(sequence);emit(events,Event::Resumed{sequence});},
            _=>return Err("Invalid rejoin response".into()),
        }
    }
    Ok(Next::Guest(Box::new(GuestRun{invite,st,conn,send,recv,commands,gate})))
}

/// A guest's connection to the host until it leaves, rejoining when it drops (and taking the
/// match over when the host is gone).
async fn guest_loop(endpoint:&Endpoint,options:&Options,run:GuestRun,relayed:&AtomicBool,events:&SyncSender<Event>)->Result<Next,String>{
    let GuestRun{mut invite,mut st,mut conn,mut send,mut recv,mut commands,mut gate}=run;
    let mut fetch=Fetch::default();
    // Whether the connection to the host goes through the relay (said as this player's own slot).
    let (path_out,mut path_in)=channel::channel::<bool>(4);
    loop{
        // (A new connection after a drop starts unsaid.)
        emit(events,Event::OverRelay(Vec::new()));
        let end={
            let slot=st.slot;
            let session=guest_session(Some(endpoint),&mut send,&mut recv,&mut st,&mut fetch,&mut gate,&mut commands,events);
            let watch=watch_relay(&conn,&path_out,|on|on);
            tokio::pin!(session,watch);
            loop{tokio::select!{
                r=&mut session=>break r,
                _=&mut watch=>{},
                Some(on)=path_in.recv()=>emit(events,Event::OverRelay(if on{vec![slot]}else{Vec::new()})),
            }}
        };
        match end?{
            SessionEnd::Left=>{
                // (The goodbye has to arrive first: closing throws away what is still on its way, and the host
                // took a player who left for one whose connection dropped.)
                let _=send.finish();let _=tokio::time::timeout(GOODBYE,send.stopped()).await;
                conn.close(0u32.into(),b"left room");return Ok(Next::Done);
            },
            SessionEnd::Dropped(reason)=>{
                debug!("connection to the host dropped: {reason}");
                conn.close(0u32.into(),b"reconnecting");
                // Only a running match is rejoined (ConnectionSettings.reconnect: tries a second apart).
                if !st.running{
                    // The room before its match, its host gone: the lowest player left hosts it
                    // and the others go there (take_over_room).
                    let host_gone=!st.prepared&&(reason==ROOM_CLOSED||reason==LOBBY_HOST_SILENT||reason==HOST_DISCONNECTED);
                    if !host_gone{emit(events,Event::Disconnected(reason));return Ok(Next::Done);}
                    // Not told it closed: it may be this player's own connection that went. A host
                    // that still answers has its room: this player is out of it, as before.
                    if reason!=ROOM_CLOSED{
                        let ask=Wire::Rejoin{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),slot:st.slot,key:st.key.clone(),
                            next_frame:0,acks:Vec::new(),ahead:Vec::new(),frames:None,host:false,side:0,build:Some(options.build.clone())};
                        let Some(asked)=drain_lobby(&mut commands,open(endpoint,&invite,&ask,4)).await else{return Ok(Next::Done);};
                        if asked.is_ok(){emit(events,Event::Disconnected(reason));return Ok(Next::Done);}
                    }
                    let mut candidates:Vec<u8>=st.room.players.iter().map(|p|p.slot).filter(|&s|s!=st.host).collect();
                    candidates.sort_unstable();
                    // Every lower player in turn, over and over: not all have the same list (the last
                    // news of who left reached only some), so one may be waiting for a player this
                    // one knows is gone, or be hosting already while this one tries another. This one
                    // hosts after all those below it have had their time.
                    candidates.retain(|&s|s<st.slot);
                    let since=Instant::now();let mut attempt=0;
                    let wait=if candidates.is_empty(){Duration::ZERO}else{LOBBY_RETURN*(st.slot as u32).saturating_sub(1)};
                    let (c,s,r,target,room)='candidates:loop{
                        if since.elapsed()>=wait{return take_over_room(endpoint,options,st,invite.token.clone(),commands,events);}
                        for &slot in &candidates{
                        let Some(target)=st.room.players.iter().find(|p|p.slot==slot).and_then(|p|p.endpoint.parse().ok()).map(|endpoint|Invite{endpoint,token:invite.token.clone()}) else{continue};
                        let rejoin=Wire::Rejoin{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),slot:st.slot,key:st.key.clone(),
                            next_frame:0,acks:Vec::new(),ahead:Vec::new(),frames:None,host:false,side:0,build:Some(options.build.clone())};
                            attempt+=1;emit(events,Event::Reconnecting(attempt));
                            let Some(opened)=drain_lobby(&mut commands,open(endpoint,&target,&rejoin,4)).await else{return Ok(Next::Done);};
                            match opened{
                                Ok((c,mut s,mut r,welcome@Wire::Welcome{..}))=>{
                                    gate.reset();
                                    let done=drain_lobby(&mut commands,gate.complete(welcome,&mut s,&mut r,events)).await;
                                    if let Some(Ok(Wire::Welcome{version,slot:mine,room,..}))=done&&version==options.protocol()&&mine==st.slot&&room.valid(){break 'candidates (c,s,r,target,room);}
                                },
                                // (It took the room over and this player isn't in it.)
                                Ok((_,_,_,Wire::Reject(why)))=>{emit(events,Event::Disconnected(explain_refusal(why)));return Ok(Next::Done);},
                                _=>{},
                            }
                        }
                        if drain_lobby(&mut commands,tokio::time::sleep(Duration::from_secs(1))).await.is_none(){return Ok(Next::Done);}
                    };
                    (conn,send,recv)=(c,s,r);invite=target;
                    st.public.remove(&st.host);
                    st.ticket.invite=invite.encode();st.room=room.clone();
                    emit(events,Event::Reconnected);emit(events,Event::Room(room));
                    // (Its profiles go again: the new host may have missed the last of them. A
                    // connection that broke again is the session's to notice, here and below.)
                    if let Some(p)=st.room.players.iter().find(|p|p.slot==st.slot){let _=write(&mut send,&Wire::Profile(p.profile.clone())).await;}
                    if let Some(data)=st.public.get(&st.slot){let _=write(&mut send,&Wire::PublicProfile{slot:st.slot,data:data.clone()}).await;}
                    continue;
                }
                let dropped=Instant::now();let mut back=None;let mut attempt=0;let mut acked=0;
                // (Up later than `online` waits for it counts too.)
                if iroh::Watcher::get(&mut endpoint.home_relay_status()).iter().any(|r|r.is_connected())&&!test_lan(){relayed.store(true,Ordering::Relaxed);}
                let mut check:Option<HostCheckTask>=None;let mut gone=false;let mut asked=0;
                // (`found`: the host that has the match, once one has said this player's frames aren't it.)
                // (`expected`: the player who should host, and since when; `passed_over`: how many never did.)
                let window=Duration::from_secs(RECONNECT_ATTEMPTS as u64+10);
                let mut until=dropped+window;let mut found:Option<(Invite,u8)>=None;
                let mut expected:Option<(u8,Instant)>=None;let mut passed_over=0;
                // (Longer while another player's turn to host is open: it is passed over only after its time.)
                while Instant::now()<until+SUCCESSOR_TIME*(passed_over+u32::from(expected.is_some_and(|e|e.0!=st.slot))){
                    attempt+=1;emit(events,Event::Reconnecting(attempt));
                    // Drain any already-queued game inputs/acks before building the rejoin message.
                    while let Ok(command)=commands.try_recv(){
                        if !reconnect_command(&mut st,Some(command)){return Ok(Next::Done);}
                    }
                    // Host takeover: the host is gone (it left the match, or stayed unreachable a
                    // while): the lowest player still in it hosts from here, the rest go there.
                    // Unreachable is not enough to host: with this player's own network gone the
                    // match goes on without it, and hosting here would split it in two. So a fresh
                    // connection says whose it is (host_check). A game that never reached a relay
                    // (LAN, relays blocked) can't tell, and hosts as before: two matches that went
                    // on apart come back together (find_host, rebase).
                    let host_gone=st.host_left||dropped.elapsed()>=TAKEOVER_AFTER;
                    let successor=st.successor();let mine=successor==Some(st.slot);
                    if host_gone&&expected.map(|e|e.0)!=successor{expected=successor.map(|s|(s,Instant::now()));}
                    // (Nobody answers: whose network is it? As when the host just stopped.)
                    let sure=(st.host_left&&passed_over==0)||gone||!relayed.load(Ordering::Relaxed);
                    if host_gone&&mine&&sure&&found.is_none(){return take_over(endpoint,st,invite.token.clone(),commands,events);}
                    if mine&&!sure&&check.is_none(){check=Some(HostCheckTask::start(endpoint,options.force_relay,invite.endpoint).await);}
                    let next=successor.filter(|&s|s!=st.slot&&host_gone&&(st.host_left||attempt%2==0)).map(|s|{asked+=1;if expected.is_some_and(|(e,since)|e==s&&since.elapsed()>=SUCCESSOR_TIME){s}else{st.host_to_ask(s,asked)}}).and_then(|s|st.invite_of(s,&invite.token).map(|i|(i,s)));
                    let (target,target_slot)=found.clone().or(next).unwrap_or_else(||(invite.clone(),st.host));
                    // A new host may lack the last frames the old one sent: this player's go along.
                    let ahead=if target_slot!=st.host{last_frames(&st.history)}else{Vec::new()};
                    acked=st.acks.back().map_or(0,|a|a.0);
                    let rejoin=Wire::Rejoin{version:options.protocol(),token:invite.token.clone(),identity:options.identity.clone(),slot:st.slot,key:st.key.clone(),
                        next_frame:st.next_frame,acks:st.acks.iter().copied().collect(),ahead,frames:(!st.history.is_empty()).then(||frames_hash(&st.history)),host:false,side:0,build:Some(options.build.clone())};
                    // Keep draining commands during reconnect network waits so Client::send never overflows.
                    // (A test cut: nothing gets through, as a dead network.)
                    let attempt_open=async{if test_cut(endpoint,true){tokio::time::sleep(Duration::from_secs(4)).await;Err(UNREACHABLE.to_owned())}else{open(endpoint,&target,&rejoin,4).await}};
                    // (The host found gone ends the attempt: this player hosts at once.)
                    let attempt_open=async{
                        tokio::pin!(attempt_open);
                        loop{tokio::select!{biased;
                            opened=&mut attempt_open=>return Some(opened),
                            result=HostCheckTask::done(&mut check)=>{
                                check=None;debug!("host check: {result:?}");
                                match result{
                                    HostCheck::Gone=>{gone=true;tokio::time::sleep(TAKEOVER_AFTER.saturating_sub(dropped.elapsed())).await;return None;},
                                    // It answers a new connection but not this one's: this endpoint's
                                    // paths are from before the network went; look at it afresh.
                                    HostCheck::Answers=>endpoint.network_change().await,
                                    // (That time doesn't count: back on, it needs a while to find who hosts, or that nobody
                                    // does and it is its turn. The host's game closing meanwhile ended its match.)
                                    HostCheck::OwnNetwork=>until=until.max((Instant::now()+window).min(dropped+OWN_OUT_FOR)),
                                }
                            },
                        }}
                    };
                    let started=Instant::now();
                    let Some(opened)=drain_during(&mut commands,&mut st,attempt_open).await else{return Ok(Next::Done);};
                    let Some(opened)=opened else{continue};
                    match opened{
                        Ok((c,s,r,Wire::Welcome{version,slot,..})) if version==options.protocol()&&slot==st.slot=>{back=Some((c,s,r,target,target_slot));break;},
                        // It has other frames than this player's (this one followed a player who went on
                        // alone, or has a frame a dead host didn't get to the new one): the whole match
                        // from frame 1 again, as after DIVERGED. It goes straight back there, with time
                        // for it: what is left of the window may not be another try (soak 2026-12-28).
                        // Once: with its frames dropped, another such answer is the end.
                        Ok((_,_,_,Wire::Reject(reason))) if reason==MOVED_ON&&!st.history.is_empty()=>{rebase(&mut st,events)?;found=Some((target,target_slot));until=Instant::now()+window;},
                        Ok((_,_,_,Wire::Reject(reason)))=>{emit(events,Event::Disconnected(explain_refusal(reason)));return Ok(Next::Done);},
                        _=>{
                            // (Tried after its time to host was up, and no answer: it went too, at the same time
                            // or just after, and it is the next one's turn. Only after a try: a player back from
                            // its own network outage passed the new host over and started a second match.)
                            if let Some((s,since))=expected&&found.is_none()&&s==target_slot&&s!=st.slot&&started>=since+SUCCESSOR_TIME&&!st.away.contains(&s){
                                debug!("slot {s} doesn't host either");st.away.push(s);passed_over+=1;
                            }
                            if drain_during(&mut commands,&mut st,tokio::time::sleep(Duration::from_secs(1))).await.is_none(){return Ok(Next::Done);}
                        },
                    }
                }
                let Some((c,s,mut r,target,target_slot))=back else{emit(events,Event::Disconnected(reason));return Ok(Next::Done);};
                gate.reset();
                // Resume: the inputs past what the host has go again; the missed frames follow.
                let Some(resumed)=drain_during(&mut commands,&mut st,tokio::time::timeout(Duration::from_secs(12),read(&mut r))).await else{return Ok(Next::Done);};
                let sequence=match resumed{
                    Ok(Ok(Wire::Resume{sequence}))=>sequence,
                    Ok(Ok(_))=>return Err("Invalid rejoin response".into()),
                    // Lost again before the answer: another try, as for any drop.
                    _=>{c.close(0u32.into(),b"reconnecting");(conn,send,recv)=(c,s,r);continue;},
                };
                (conn,send,recv)=(c,s,r);
                st.resumed(sequence);
                for w in st.next_inputs(){let _=write(&mut send,&w).await;}
                // The frames the game got through since the rejoin was sent: the host would wait
                // for them until the match ended.
                for &(frame,digest) in st.acks.iter().filter(|a|a.0>acked){let _=write(&mut send,&Wire::Ack{frame,digest}).await;}
                if target_slot!=st.host{
                    // Another player hosts the match now.
                    st.host=target_slot;st.host_left=false;invite=target;emit(events,Event::HostSlot(target_slot));
                    st.ticket.invite=invite.encode();emit(events,Event::Ticket(st.ticket.clone()));
                }
                emit(events,Event::Reconnected);
            },
        }
    }
}

fn ticket_given(hello:&Wire)->bool{matches!(hello,Wire::Rejoin{..})}

/// The host's answer to a join or rejoin (this client speaking protocol `ours`): the seat, room
/// and rejoin key it gives, or why it can't be used, said for the player.
fn check_welcome(welcome:Wire,ours:u32,host:u8,ticket:Option<&Ticket>)->Result<(u8,Room,String),String>{
    match welcome{
        Wire::Welcome{version,slot,room,key} if version==ours&&(slot>0||ticket.is_some())&&slot<MAX_PLAYERS as u8&&slot!=host&&room.valid()&&room.players.iter().any(|p|p.slot==slot)&&ticket.is_none_or(|t|t.slot==slot)=>Ok((slot,room,key)),
        Wire::Reject(reason)=>Err(explain_refusal(reason)),
        // (A host of another protocol version that let it in anyway.)
        Wire::Welcome{version,..} if version!=ours=>Err(format!("The host is on another RustTD6 version{}. Both players need the same version: {} (the host too).",if version>ours{" (newer)"}else{" (older)"},crate::identity::UPDATE_HINT)),
        _=>Err(UNREADABLE.into()),
    }
}

/// Frames a guest keeps that came ahead of the next one it needs (they are played once the gap fills).
const EARLY_FRAMES:usize=200;

/// A frame from the host, in order: its inputs' sequences checked, this player's own confirmed.
fn guest_frame(st:&mut GuestState,events:&SyncSender<Event>,frame:Frame)->Result<(),String>{
    if !st.running||frame.number==0||!frame.valid(&st.room){return Err("Invalid simulation frame".into());}
    // One it has (sent again across a reconnect): fine when it is the same frame.
    if frame.number<st.next_frame{
        if st.history.get(frame.number as usize-1)!=Some(&frame){debug!("frame {} differs from the one this player has (next {}, history {})",frame.number,st.next_frame,st.history.len());}
        return if st.history.get(frame.number as usize-1)==Some(&frame){Ok(())}else{Err(DIVERGED.into())};
    }
    // Ahead of the next one: kept until the gap fills (within bounds).
    if frame.number>st.next_frame{
        if frame.number-st.next_frame>EARLY_FRAMES as u64||(st.early.len()>=EARLY_FRAMES&&!st.early.contains_key(&frame.number)){return Err("Simulation frames arrived too far out of order".into());}
        st.early.insert(frame.number,frame);return Ok(());
    }
    play_frame(st,events,frame)?;
    while let Some(next)=st.early.remove(&st.next_frame){play_frame(st,events,next)?;}
    Ok(())
}
/// A frame from the host that differs from the one this player has: their matches went different
/// ways (both hosted alone a while after a network split; the lower slot's goes on).
const DIVERGED:&str="This player's frames differ from the host's";
/// After DIVERGED: this player's frames are dropped and its game rebuilt from the match's start
/// (Event::Resync, no frames: they come again from the host, a rejoin from frame 1). Its own inputs
/// in the dropped frames go again where the host lacks them (Resume). Co-op soak 2026-12-21, run
/// pl3 (a 20 s network cut: the guest stuck at its last frame, then out of the match).
fn rebase(st:&mut GuestState,events:&SyncSender<Event>)->Result<(),String>{
    let mut mine:std::collections::BTreeMap<u64,Action>=st.history.iter().flat_map(|f|&f.actions).filter(|i|i.slot==st.slot).map(|i|(i.sequence,i.action.clone())).collect();
    for (n,a) in st.unconfirmed.drain(..){mine.insert(n,a);}
    st.unconfirmed=mine.into_iter().collect();
    let frame=st.next_frame.saturating_sub(1).max(1);
    st.history.clear();st.next_frame=1;st.input_sequences=[0;MAX_PLAYERS];st.left=[false;MAX_PLAYERS];st.early.clear();st.acks.clear();st.restarting=true;st.together=Default::default();
    events.try_send(Event::Resync{frame,history:Vec::new()}).map_err(|_|"Simulation consumer stopped reading; match closed".to_owned())
}
fn play_frame(st:&mut GuestState,events:&SyncSender<Event>,frame:Frame)->Result<(),String>{
    for input in &frame.actions{let seq=&mut st.input_sequences[input.slot as usize];if input.sequence!=*seq+1{return Err("Invalid input sequence".into());}*seq=input.sequence;}
    let mine=st.input_sequences[st.slot as usize];st.unconfirmed.retain(|(n,_)|*n>mine);
    for input in &frame.actions{if input.action==Action::Leave{st.left[input.slot as usize]=true;}}
    for s in 0..MAX_PLAYERS as u8{if s!=st.slot&&!st.left[s as usize]&&!st.away.contains(&s)&&st.room.players.iter().any(|p|p.slot==s){st.together.played(s,frame.number);}}
    st.next_frame+=1;st.history.push(frame.clone());match_event(events,&Wire::Frame(frame))
}

/// Fuzzing: `messages`, each from the player given with it, to a match of four being hosted, and every frame
/// that makes to a guest playing it; `None` is the host itself, saying the message to that guest.
#[cfg(any(test,feature="fuzzing"))]
pub(crate) fn play_out(messages:Vec<(Option<u8>,Wire)>){
    let mut state=State::new(Settings::default(),"Host").expect("a room");
    for i in 1..MAX_PLAYERS{state.join_from(&format!("Guest {i}"),String::new(),String::new()).expect("a seat");}
    for slot in 0..MAX_PLAYERS as u8{state.ready(slot,true).expect("ready");}
    let mut flow=match_flow::Flow::default();let start=flow.begin(&state.room).expect("a match");
    for slot in 0..MAX_PLAYERS as u8{flow.loaded(slot,[7;32]).expect("loaded");}
    let ticket=Ticket{invite:String::new(),slot:1,key:String::new(),secret:String::new(),hosts:Vec::new(),direct:Vec::new()};
    let guest=||GuestState{together:Default::default(),room:state.room.clone(),slot:1,key:String::new(),prepared:true,running:true,next_frame:1,input_sequences:[0;MAX_PLAYERS],rejoined:false,acks:VecDeque::new(),
        unconfirmed:VecDeque::new(),start:Some(start.clone()),history:Vec::new(),away:Vec::new(),left:[false;MAX_PLAYERS],host:0,host_left:false,ticket:ticket.clone(),early:Default::default(),
        public:HashMap::new(),host_has:0,input_sent:0,restarting:false};
    // One guest hears only the match's frames, the other whatever the host says too.
    let (mut honest,mut told)=(guest(),guest());
    let (events,heard)=mpsc::sync_channel(1<<16);
    for (from,message) in messages{
        match from{
            Some(slot)=>{let _=game_message(&mut flow,slot,message);},
            None=>{
                let frames=match message{Wire::Frame(f)=>vec![f],Wire::Frames(packed)=>unpack_frames(&packed).unwrap_or_default(),_=>Vec::new()};
                for f in frames{if guest_frame(&mut told,&events,f).is_err_and(|e|e==DIVERGED){let _=rebase(&mut told,&events);}}
            },
        }
        for d in flow.take_diverged(){if !flow.resync(d.slot,d.frame).unwrap_or(false){let _=flow.drop_player(d.slot);}}
        if let Ok(Some(frame))=flow.advance(){
            let _=flow.ack(0,frame.number,[1;32]);
            guest_frame(&mut honest,&events,frame).expect("a frame the host made is one every guest can play");
        }
        for _ in heard.try_iter(){}
        assert!(honest.early.len()<=EARLY_FRAMES&&told.early.len()<=EARLY_FRAMES);
    }
}

/// Applies one game command while a guest is reconnecting; returns false when leaving the room.
fn reconnect_command(st:&mut GuestState,command:Option<Command>)->bool{
    match command{
        Some(Command::Input{sequence,action})=>{st.unconfirmed.push_back((sequence,action));true},
        Some(Command::Ack{frame,digest})=>{st.ack(frame,digest);true},
        Some(Command::Leave)|None=>false,
        _=>true,
    }
}

/// Awaits `fut` while a room's guest is between hosts (take_over_room): its commands meanwhile are
/// dropped (the room comes again from the new host); None when it leaves.
async fn drain_lobby<F:std::future::Future>(commands:&mut channel::Receiver<Command>,fut:F)->Option<F::Output>{
    tokio::pin!(fut);
    loop{
        tokio::select!{
            out=&mut fut=>return Some(out),
            command=commands.recv()=>{if matches!(command,Some(Command::Leave)|None){return None;}},
        }
    }
}

/// Awaits `fut` while draining `commands` into `st` so `Client::send` cannot fill during reconnect I/O.
async fn drain_during<F:std::future::Future>(commands:&mut channel::Receiver<Command>,st:&mut GuestState,fut:F)->Option<F::Output>{
    tokio::pin!(fut);
    loop{
        tokio::select!{
            out=&mut fut=>return Some(out),
            command=commands.recv()=>{if !reconnect_command(st,command){return None;}},
        }
    }
}

/// One connection's messages until the player leaves or it drops.
#[allow(clippy::too_many_arguments)]
async fn guest_session<W:AsyncWrite+Unpin,R:AsyncRead+Unpin>(endpoint:Option<&Endpoint>,send:&mut W,recv:&mut R,st:&mut GuestState,fetch:&mut Fetch,gate:&mut manifests::Gate,commands:&mut channel::Receiver<Command>,events:&SyncSender<Event>)->Result<SessionEnd,String>{
    let (tx,mut inbox)=channel::channel(64);
    // (A room's large manifests are asked for before the session sees its message: manifests.rs.)
    let (ask_tx,mut asks)=channel::channel::<Wire>(64);
    let receiver=async{
        let mut ask=Vec::new();let mut ready=gate.ready(&mut ask)?;
        let mut tick=tokio::time::interval(Duration::from_millis(250));
        loop{
            while !ready.is_empty(){
                let large=ready.last().is_some_and(manifests::filled_in);
                for w in std::mem::take(&mut ready){tx.send(w).await.map_err(error)?;}
                // (One room with large manifests at a time: the next once this one is taken.)
                if large{drop(tx.reserve_many(tx.max_capacity()).await.map_err(error)?);ready=gate.ready(&mut ask)?;}
            }
            for w in ask.drain(..){ask_tx.send(w).await.map_err(error)?;}
            let next=read(recv);tokio::pin!(next);
            let message=loop{tokio::select!{
                m=&mut next=>break m?,
                _=tick.tick()=>for w in gate.retry()?{ask_tx.send(w).await.map_err(error)?;},
            }};
            ready=gate.push(message,&mut ask,events)?;
        }
        #[allow(unreachable_code)]Ok::<(),String>(())
    };
    tokio::pin!(receiver);
    let (out_tx,mut out_rx)=channel::channel::<Wire>(256);
    let writer=async{while let Some(w)=out_rx.recv().await{write(send,&w).await?;}Ok::<(),String>(())};
    tokio::pin!(writer);
    use tokio::time::Instant;
    let start=Instant::now();let mut ping=tokio::time::interval(Duration::from_secs(1));let mut heard=Instant::now();
    // Before the match: the host's last refusal, the reason given if it then closes the connection.
    let mut refused:Option<String>=None;
    let mut fetch_tick=tokio::time::interval(Duration::from_millis(250));
    // Messages past a full write queue wait here (a rejoin's catch-up acknowledges many frames at
    // once); the connection counts as dropped only past GUEST_BACKLOG of them.
    let mut backlog:VecDeque<Wire>=VecDeque::new();
    // The host's state as far as it has come: its frame, its size and the bytes.
    let mut state:Option<(u64,u64,Vec<u8>)>=None;
    let mut resyncs=0;
    macro_rules! send{($w:expr)=>{{
        let w:Wire=$w;
        if !backlog.is_empty(){
            if backlog.len()>=GUEST_BACKLOG{return Ok(SessionEnd::Dropped("Connection write queue is full".into()));}
            backlog.push_back(w);
        }else if let Err(e)=out_tx.try_send(w){match e{
            channel::error::TrySendError::Full(w)=>backlog.push_back(w),
            channel::error::TrySendError::Closed(_)=>return Ok(SessionEnd::Dropped("Host disconnected".into())),
        }}
    }}}
    loop{tokio::select!{
        permit=out_tx.clone().reserve_owned(),if !backlog.is_empty()=>match permit{
            Ok(permit)=>{if let Some(w)=backlog.pop_front(){permit.send(w);}},
            Err(_)=>return Ok(SessionEnd::Dropped("Host disconnected".into())),
        },
        // (Before the match any broken connection is the host gone, whichever side of it broke first.)
        result=&mut writer=>return Ok(SessionEnd::Dropped(match result{Err(e) if st.running=>e,_=>HOST_DISCONNECTED.into()})),
        result=&mut receiver=>{
            let _=result;
            // What came just before the connection closed still counts: a refusal, a goodbye.
            while let Ok(message)=inbox.try_recv(){match message{
                Wire::Reject(e) if e==SEAT_TAKEN=>{emit(events,Event::Disconnected(e));return Ok(SessionEnd::Left);},
                Wire::Reject(e)=>{if !st.running{refused=Some(e.clone());}emit(events,Event::Error(e));},
                Wire::Bye if st.running=>st.host_left=true,
                Wire::Bye=>refused=Some(ROOM_CLOSED.into()),
                _=>{},
            }}
            return Ok(SessionEnd::Dropped(refused.unwrap_or_else(||HOST_DISCONNECTED.into())));
        },
        Some(w)=asks.recv()=>send!(w),
        command=commands.recv()=>match command{
            Some(Command::Ready(ready))=>send!(Wire::Ready(ready)),
            Some(Command::Profile(profile))=>{if !st.prepared{send!(Wire::Profile(profile));}},
            Some(Command::PublicProfile(data))=>{if data.len()<=MAX_PUBLIC_PROFILE{st.public.insert(st.slot,data.clone());send!(Wire::PublicProfile{slot:st.slot,data});}},
            Some(Command::Pictures(more))=>{for (d,b) in more{if pictures::valid_digest(&d)&&pictures::valid_bytes(&b){fetch.pics.insert(d,b);}}},
            Some(Command::FetchPictures(list))=>{
                for (_,digest) in list{
                    if fetch.pics.contains_key(&digest)||!st.room.players.iter().any(|p|p.profile.avatar_pic==digest||p.profile.banner_pic==digest){continue;}
                    if fetch.pic.stale(){fetch.pic.cancel();}
                    if fetch.pic.start(&digest){send!(Wire::AssetRequest{digest,offset:0});}
                }
            },
            Some(Command::Settings(_)|Command::Mods(_)|Command::Assets(_))=>emit(events,Event::Error("Only the host can change the room".into())),
            Some(Command::Fetch(files))=>{
                fetch.add(files,&st.room);
                for w in fetch.requests(){send!(w);}
            },
            Some(Command::Start)=>emit(events,Event::Error("Only the host can start the match".into())),
            // (The game may still ask for a moment after it stopped hosting.)
            Some(Command::Advance)=>{},
            Some(Command::Loaded(digest))=>{if !st.rejoined{send!(Wire::Loaded(digest));}},
            Some(Command::Input{sequence,action})=>{st.unconfirmed.push_back((sequence,action));for w in st.next_inputs(){send!(w);}},
            // (A frame further back than the host keeps digests for, replayed catching up: the host
            // has no use for its acknowledgement, match_flow::RECENT_DIGESTS.)
            Some(Command::Ack{frame,digest})=>{if st.ack(frame,digest)&&(frame==1||frame+(match_flow::RECENT_DIGESTS as u64)/2>=st.next_frame){send!(Wire::Ack{frame,digest});}},
            Some(Command::WantState{known})=>{if st.running{send!(Wire::WantState{known});}},
            Some(Command::State{..})=>{},
            Some(Command::DropConnection)=>return Ok(SessionEnd::Dropped("Connection dropped (test)".into())),
            #[cfg(test)] Some(Command::SeesAway(slots))=>st.away=slots,
            Some(Command::Leave)|None=>{
                let _=out_tx.try_send(Wire::Bye);
                drop(out_tx);
                let _=tokio::time::timeout(Duration::from_millis(500),writer).await;
                return Ok(SessionEnd::Left);
            },
        },
        message=inbox.recv()=>{heard=Instant::now();match message{
            Some(Wire::Room(room))=>{
                if st.prepared||!room.valid()||room.revision<st.room.revision{return Err("Invalid room update".into());}
                st.room=room.clone();fetch.keep(&room);emit(events,Event::Room(room));
            },
            // (The match's own start again, after a rebase's rejoin from frame 1: nothing new.)
            Some(Wire::Prepare(setup)) if st.prepared&&st.start.as_ref()==Some(&setup)=>{},
            Some(Wire::Running) if st.running=>{},
            Some(message @ Wire::Prepare(_))=>{
                let Wire::Prepare(ref setup)=message else{unreachable!()};
                if st.rejoined&&!st.prepared{st.room=setup.room.clone();}
                // (A rejoining player takes the room from the start it's sent: checked as any room.)
                if st.prepared||!setup.room.valid()||setup.room!=st.room||setup.steps_per_frame!=STEPS_PER_FRAME||setup.seed<=0||setup.seed==i32::MAX||setup.room.players.iter().any(|p|!p.ready)||setup.room.players.len()<2{return Err("Invalid match start".into());}
                // (A rejoin's match start: players may have gone unready since; the room as it began.)
                st.prepared=true;st.start=Some(setup.clone());
                // Everyone's address, for a host takeover.
                st.ticket.hosts=addresses(&setup.room);emit(events,Event::Ticket(st.ticket.clone()));
                match_event(events,&message)?;
            },
            Some(Wire::Running)=>{if !st.prepared||st.running{return Err("Invalid simulation start".into());}st.running=true;match_event(events,&Wire::Running)?;if let Some(endpoint)=endpoint{refresh_direct(endpoint,st,events).await;}},
            // (A test: the host's frames don't reach this player.)
            #[cfg(test)]
            Some(Wire::Frame(_)|Wire::Frames(_)) if endpoint.is_some_and(|e|tests::DEAF.lock().unwrap().contains(&e.id().to_string()))=>{},
            Some(Wire::Frame(frame))=>{
                // (The host's addresses again now and then: they can change during a long match.)
                let refresh=frame.number%600==0;
                if let Err(e)=guest_frame(st,events,frame){if e==DIVERGED{rebase(st,events)?;return Ok(SessionEnd::Dropped(e));}return Err(e);}for w in st.next_inputs(){send!(w);}
                if refresh&&let Some(endpoint)=endpoint{refresh_direct(endpoint,st,events).await;}
            },
            Some(Wire::Frames(packed))=>{for frame in unpack_frames(&packed)?{if let Err(e)=guest_frame(st,events,frame){if e==DIVERGED{rebase(st,events)?;return Ok(SessionEnd::Dropped(e));}return Err(e);}}for w in st.next_inputs(){send!(w);}},
            Some(Wire::Away(slots))=>{
                for &s in slots.iter().filter(|s|!st.away.contains(s)&&**s<MAX_PLAYERS as u8){st.together.lost(s,st.next_frame.saturating_sub(1));}
                st.away=slots.clone();emit(events,Event::Away(slots));},
            // Out of sync with the host: the game rebuilds from every frame so far and acknowledges
            // them again (the acknowledgements kept for a rejoin are stale now).
            Some(Wire::Resync{frame})=>{
                // (Each is a copy of the whole match: no more of them than a host gives, Flow::resync.)
                resyncs+=1;
                if !st.running||frame==0||frame>=st.next_frame||resyncs>MAX_RESYNCS{return Err("Invalid resync".into());}
                st.acks.clear();
                events.try_send(Event::Resync{frame,history:st.history.clone()}).map_err(|_|"Simulation consumer stopped reading; match closed".to_owned())?;
            },
            // The host's game, a piece at a time. One that doesn't fit is dropped: the frames are all here.
            Some(Wire::State{frame,size,offset,data})=>{
                use base64::Engine as _;
                if offset==0{state=Some((frame,size,Vec::new()));}
                let piece=base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).unwrap_or_default();
                state=state.take().filter(|(f,s,b)|st.running&&(*f,*s,b.len() as u64)==(frame,size,offset)&&frame>0&&frame<st.next_frame&&size<=MAX_STATE as u64&&!piece.is_empty()&&offset+piece.len() as u64<=size);
                if let Some((_,_,bytes))=&mut state{bytes.extend(piece);}
                if state.as_ref().is_some_and(|(_,s,b)|b.len() as u64==*s)&&let Some((frame,_,bytes))=state.take(){emit(events,Event::State{frame,bytes});}
            },
            Some(Wire::PublicProfile{slot,data})=>{if data.len()<=MAX_PUBLIC_PROFILE&&slot<MAX_PLAYERS as u8{st.public.insert(slot,data.clone());emit(events,Event::PublicProfile{slot,data});}},
            // The host left the running match on purpose: another player takes it over.
            Some(Wire::Bye) if st.running=>{st.host_left=true;},
            // ...or closed the room before it started.
            Some(Wire::Bye)=>return Ok(SessionEnd::Dropped(ROOM_CLOSED.into())),
            Some(Wire::Pong(n))=>emit(events,Event::Latency((start.elapsed().as_millis() as u64).saturating_sub(n).min(u32::MAX as u64) as u32)),
            // (No reconnecting: that would take the seat back.)
            Some(Wire::Reject(e)) if e==SEAT_TAKEN=>{emit(events,Event::Disconnected(e));return Ok(SessionEnd::Left);},
            Some(Wire::Reject(e))=>{if !st.running{refused=Some(e.clone());}emit(events,Event::Error(e));},
            // The host asking for this guest's own custom picture.
            Some(Wire::AssetRequest{digest,offset})=>{
                use base64::Engine as _;
                let (start,data)=match fetch.pics.get(&digest){
                    Some(b)=>(offset.min(b.len() as u64),base64::engine::general_purpose::STANDARD.encode(pictures::slice(b,offset))),
                    None=>(0,String::new()),
                };
                send!(Wire::AssetChunk{digest,offset:start,data});
            },
            Some(Wire::AssetChunk{digest,offset,data})=>{
                use base64::Engine as _;
                let bytes=base64::engine::general_purpose::STANDARD.decode(data.as_bytes());
                if fetch.pic.active()==Some(digest.as_str()){
                    let Ok(bytes)=bytes else{fetch.pic.cancel();continue};
                    match fetch.pic.chunk(&digest,offset,&bytes){
                        Ok(pictures::Step::Ask(next))=>send!(Wire::AssetRequest{digest,offset:next}),
                        Ok(pictures::Step::Done(bytes))=>{fetch.pics.insert(digest.clone(),Arc::new(bytes.clone()));emit(events,Event::Picture{digest,bytes});},
                        _=>{},
                    }
                }else if fetch.active.as_ref().is_some_and(|a|a.file.digest==digest){
                    // A bad chunk loses that file only (said why), not the connection.
                    match bytes.map_err(|_|"Invalid mod file data".to_owned()).and_then(|b|fetch.chunk(&digest,offset,&b)){
                        Ok(Some(done))=>{fetch.done+=done.len() as u64;emit(events,Event::Asset{digest,bytes:done});},
                        Ok(None)=>{},
                        Err(e)=>{fetch.fail();emit(events,Event::Error(format!("Couldn't download a room mod file: {e}")));},
                    }
                    emit(events,Event::AssetProgress{done:fetch.received(),total:fetch.total});
                    for w in fetch.requests(){send!(w);}
                }
            },
            _=>{},
        }},
        _=fetch_tick.tick()=>{
            fetch.window.clear();
            if let Err(e)=fetch.stalled(Instant::now()){emit(events,Event::Error(format!("Couldn't download a room mod file: {e}")));}
            for w in fetch.requests(){send!(w);}
        },
        _=ping.tick()=>{
            if endpoint.is_some_and(|e|test_cut(e,st.running)){return Ok(SessionEnd::Dropped("Connection lost".into()));}
            // A crashed host's connection isn't seen to close for a while: its silence tells first
            // (it answers pings even when its game is paused). Before the match it has longer.
            if heard.elapsed()>(if st.running{HOST_SILENT}else{LOBBY_SILENT}){return Ok(SessionEnd::Dropped(if st.running{"Host stopped answering".into()}else{LOBBY_HOST_SILENT.into()}));}
            send!(Wire::Ping(start.elapsed().as_millis() as u64))
        },
    }}
}

#[cfg(test)]
mod bad_network;
#[cfg(test)]
mod bad_network_tests;
#[cfg(test)]
mod hardening;
mod manifests;
#[cfg(test)]
mod hostile_tests;

#[cfg(test)]
mod tests{
    use super::*;
    pub(super) static LOCAL:std::sync::LazyLock<iroh::address_lookup::memory::MemoryLookup>=std::sync::LazyLock::new(Default::default);
    /// A client with this in its name counts as having reached a relay (there is none here).
    pub(super) const ONLINE:&str="online";
    /// Clients (by address) whose own network is out: test_cut.
    pub(super) static CUT:std::sync::Mutex<Vec<String>>=std::sync::Mutex::new(Vec::new());
    /// Clients (by address) the host's frames don't reach.
    pub(super) static DEAF:std::sync::Mutex<Vec<String>>=std::sync::Mutex::new(Vec::new());
    fn cut(address:&str,out:bool){let mut cut=CUT.lock().unwrap();cut.retain(|c|c!=address);if out{cut.push(address.to_owned());}}
    pub(super) fn options(name:&str)->Options{let mut o=Options::new(name,"");o.room_codes=false;o.build.app="0.002".into();o.build.btd6="58.0".into();o}
    const MOD:&str=r#"{"api_version":1,"id":"local-test","name":"Local test","version":"1","content":[{"op":"set","path":"/modes/Medium/cash","value":1234}]}"#;

    /// One player's game, as far as the connection knows it: it readies up, loads, sends an
    /// input, hashes every frame in order and acknowledges it (as coop-probe does).
    pub(super) struct Seat{
        /// Bytes of manifests this seat has downloaded.
        pub(super) downloaded:u64,
        pub(super) client:Option<Client>,pub(super) first_host:bool,rejoined:bool,pub(super) hosting:bool,pub(super) slot:u8,pub(super) loaded:[u8;32],pub(super) mods:bool,
        pub(super) frames:u64,pub(super) digest:[u8;32],pub(super) ticket:Option<Ticket>,pub(super) room:Option<Room>,pub(super) prepared:Option<MatchStart>,pub(super) running:bool,
        set:bool,ready:bool,pub(super) started:bool,advance:Instant,
        pub(super) reconnecting:u32,pub(super) reconnected:bool,pub(super) away:Vec<Vec<u8>>,resumed:Option<u64>,pub(super) took_over:bool,pub(super) seen:Vec<(u8,u64)>,pub(super) ended:Option<String>,
        /// Loading takes this long (the match's start, and when it came).
        pub(super) slow_load:Option<Duration>,loading:Option<Instant>,
        /// A game gone out of sync: from frame `.0` its acknowledgements carry a wrong digest, until
        /// it has been resynced `.1` times (a desync that a rebuild fixes, or one that comes back).
        pub(super) lie:Option<(u64,u32)>,lying:bool,pub(super) resyncs:Vec<u64>,
        /// Advances a hosting seat sends each step (1: one every 25 ms, as the game's clock).
        pub(super) burst:u32,
        /// Waits for the host's state instead of playing its frames (true: until it comes), the frames
        /// kept meanwhile, and the frames of the states loaded. A host's answer to the request: how many
        /// bytes its state has, and 1 for one that is another game's.
        waits:bool,kept:Vec<Frame>,states:Vec<u64>,state_size:usize,state_wrong:bool,
        /// The files it has downloaded (their digests).
        fetched:Vec<String>,
        /// The players its frames say have left the match (Action::Leave).
        pub(super) gone:Vec<u8>,
    }
    impl Seat{
        pub(super) fn new(client:Client,first_host:bool)->Self{Self{client:Some(client),first_host,hosting:first_host,..Self::new_empty()}}
        /// A place with no player: it does nothing.
        fn new_empty()->Self{
            let first_host=false;
            Self{client:None,first_host,rejoined:false,hosting:first_host,slot:0,loaded:[7;32],mods:false,frames:0,digest:[7;32],ticket:None,room:None,prepared:None,running:false,
                set:false,ready:false,started:false,advance:Instant::now(),reconnecting:0,reconnected:false,away:Vec::new(),resumed:None,took_over:false,seen:Vec::new(),ended:None,
                lie:None,lying:false,resyncs:Vec::new(),downloaded:0,fetched:Vec::new(),burst:1,waits:false,kept:Vec::new(),states:Vec::new(),state_size:300_000,state_wrong:false,slow_load:None,loading:None,gone:Vec::new()}
        }
        /// The host set the room up and readied by hand.
        pub(super) fn ready(&mut self){self.set=true;self.ready=true;}
        /// The process dies: no goodbye.
        pub(super) fn client_gone(&mut self){self.client.take().unwrap().suspend();}
        pub(super) fn room(&self)->Option<&Room>{self.room.as_ref()}
        pub(super) fn frames(&self)->u64{self.frames}
        pub(super) fn ended(&self)->Option<&str>{self.ended.as_deref()}
        pub(super) fn join_with(invite:&str,name:&str,mods:std::path::PathBuf)->Self{let mut o=options(name);o.mods_dir=Some(mods);Self::new(Client::join(o,Invite::parse(invite).unwrap()),false)}
        pub(super) fn host()->(Self,String){Self::host_as(options("Host"))}
        pub(super) fn host_as(options:Options)->(Self,String){
            let seat=Self::new(Client::host(options,Settings::default()),true);
            let end=Instant::now()+Duration::from_secs(20);
            loop{
                for event in seat.client.as_ref().unwrap().poll().collect::<Vec<_>>(){
                    if let Event::Hosting{invite}=&event{return (seat,invite.clone());}
                    if let Event::Error(e)=&event{panic!("hosting: {e}");}
                }
                assert!(Instant::now()<end,"hosting timed out");std::thread::sleep(Duration::from_millis(5));
            }
        }
        pub(super) fn join(invite:&str,name:&str)->Self{Self::new(Client::join(options(name),Invite::parse(invite).unwrap()),false)}
        pub(super) fn rejoin(ticket:Ticket,name:&str)->Self{Self::rejoin_as(ticket,options(name))}
        pub(super) fn rejoin_as(ticket:Ticket,options:Options)->Self{let mut seat=Self::new(Client::rejoin(options,ticket).unwrap(),false);seat.rejoined=true;seat}
        pub(super) fn send(&self,command:Command){if let Some(c)=&self.client{let _=c.send(command);}}
        /// The digest acknowledged: the real one, or a wrong one while out of sync.
        fn acked(&self)->[u8;32]{let mut d=self.digest;if self.lying{d[0]^=0xff;}d}
        fn frame(&mut self,frame:Frame){
            assert_eq!(frame.number,self.frames+1,"player {} got its frames out of order",self.slot);
            self.seen.extend(frame.actions.iter().map(|i|(i.slot,i.sequence)));
            self.gone.extend(frame.actions.iter().filter(|i|i.action==Action::Leave).map(|i|i.slot));
            let mut hash=blake3::Hasher::new();hash.update(&self.digest);hash.update(&serde_json::to_vec(&frame).unwrap());
            self.digest= *hash.finalize().as_bytes();self.frames=frame.number;
            if let Some((from,times))=self.lie&&frame.number>=from&&self.resyncs.len()<times as usize{self.lying=true;}
            self.send(Command::Ack{frame:self.frames,digest:self.acked()});
        }
        pub(super) fn step(&mut self,players:usize){
            let Some(client)=&self.client else{return};
            for event in client.poll().collect::<Vec<_>>(){match event{
                Event::AssetProgress{done,..}=>self.downloaded=done,
                Event::Asset{digest,..}=>self.fetched.push(digest),
                Event::Joined{slot}=>self.slot=slot,
                Event::Room(room)=>{
                    if self.first_host&&!self.started{
                        if self.mods&&!self.set{self.send(Command::Mods(vec![ModPackage::new(MOD.into()).unwrap()]));}
                        if room.players.len()==players&&!self.set{
                            let mut settings=room.settings.clone();settings.map="MonkeyMeadow".into();settings.difficulty=2;
                            self.send(Command::Settings(settings));self.set=true;
                        }
                        if self.set&&room.players.len()==players&&room.players.iter().filter(|p|p.slot!=0).all(|p|p.ready){
                            if room.players.iter().any(|p|p.slot==0&&p.ready){self.send(Command::Start);self.started=true;}
                            else if !self.ready{self.send(Command::Ready(true));self.ready=true;}
                        }
                    }else if !self.first_host&&!self.ready&&room.settings.map=="MonkeyMeadow"{self.send(Command::Ready(true));self.ready=true;}
                    self.room=Some(room);
                },
                Event::Prepare(start)=>{if self.slow_load.is_some(){self.loading=Some(Instant::now());}else{self.send(Command::Loaded(self.loaded));}self.prepared=Some(start);},
                Event::Running=>{
                    self.running=true;
                    if self.waits{self.send(Command::WantState{known:self.loaded});}
                    if !self.rejoined{self.send(Command::Input{sequence:1,action:if self.first_host{Action::Place{kind:"DartMonkey".into(),at:[12.0,20.0]}}else{Action::StartRound}});}
                },
                Event::Frame(frame) if self.waits=>self.kept.push(frame),
                Event::WantState{slot,known}=>{
                    assert_eq!(known,self.loaded);
                    // (Bytes that don't repeat, so a piece missing or out of place shows.)
                    let mut bytes=self.digest.to_vec();if self.state_wrong{bytes[0]^=0xff;}while bytes.len()<self.state_size{bytes.extend(*blake3::hash(&bytes[bytes.len()-32..]).as_bytes());}
                    self.send(Command::State{slot,frame:self.frames,bytes});
                },
                Event::State{frame,bytes}=>{
                    self.waits=false;self.states.push(frame);
                    assert!(bytes.chunks(32).zip(bytes.chunks(32).skip(1)).all(|(a,b)|blake3::hash(a).as_bytes()==b),"the state's bytes came whole");
                    self.digest=bytes[..32].try_into().unwrap();self.frames=frame;
                    self.send(Command::Ack{frame,digest:self.digest});
                    let kept=std::mem::take(&mut self.kept);
                    assert!(kept.last().is_some_and(|f|f.number>=frame),"every frame up to the state came before it");
                    for f in kept.into_iter().filter(|f|f.number>frame){self.frame(f);}
                },
                Event::Frame(frame)=>self.frame(frame),
                // Rebuilt from the match's frames (the hash chain from the start) and acknowledged again.
                Event::Resync{frame,history}=>{
                    self.resyncs.push(frame);self.lying=false;
                    self.digest=[7;32];self.frames=0;
                    for f in history{self.frame(f);}
                },
                Event::Reconnecting(n)=>self.reconnecting=n,
                // (In the room: a new host took it over, and everyone readies again.)
                Event::Reconnected=>{self.reconnected=true;if self.prepared.is_none(){self.ready=false;}},
                Event::Away(slots)=>self.away.push(slots),
                Event::Ticket(ticket)=>self.ticket=Some(ticket),
                Event::Resumed{sequence}=>self.resumed=Some(sequence),
                Event::Host(now)=>{
                    self.hosting=now;self.took_over|=now;
                    // The room before its match: this player sets it up and starts it from here.
                    if now&&self.prepared.is_none(){self.first_host=true;self.set=false;self.ready=false;}
                },
                Event::Error(e)|Event::Disconnected(e)=>{self.ended.get_or_insert(e);},
                _=>{},
            }}
            if self.loading.zip(self.slow_load).is_some_and(|(at,wait)|at.elapsed()>=wait){self.loading=None;self.send(Command::Loaded(self.loaded));}
            if self.hosting&&self.running&&(self.burst>1||self.advance.elapsed()>Duration::from_millis(25)){for _ in 0..self.burst{self.send(Command::Advance);}self.advance=Instant::now();}
        }
    }
    /// A guest whose game closed comes back far into the match with the host's state, in pieces, in place of
    /// every frame's replay: it is away until then, nobody waits for the frames it skipped, and its
    /// digests agree. A state that isn't the host's game is found by them, and it is resynced.
    #[test]
    fn a_guest_back_in_a_long_match_loads_the_hosts_state(){
        for wrong in [false,true]{
            // (Not faster: a guest that sends more than 512 messages in a second is cut off, as a flood.)
            let mut seats=table(3);seats[0].burst=2;seats[0].state_wrong=wrong;
            play(&mut seats,3,60,"a long match",|s|s.iter().all(|p|p.frames>=1500&&p.ticket.is_some()));
            let ticket=seats[2].ticket.clone().unwrap();seats[2].client.take().unwrap().suspend();
            play(&mut seats[..2],3,30,"the guest away",|s|s[0].away.last().is_some_and(|a|a==&[2]));
            seats[0].burst=1;
            let mut back=Seat::rejoin(ticket,"Guest 2");back.waits=true;seats[2]=back;
            play(&mut seats,3,60,"the state",|s|s[2].states.len()==1&&s[2].frames>=s[2].states[0]+40&&s[0].away.last().is_some_and(Vec::is_empty)&&s[2].resyncs.len()==wrong as usize);
            assert!(seats[2].states[0]>=1500);
            if wrong{assert_eq!(seats[2].resyncs,seats[2].states);}
            assert!(seats.iter().all(|p|p.ended.is_none()),"{:?}",seats.iter().map(|p|&p.ended).collect::<Vec<_>>());
            let to=seats[1].frames+30;
            play(&mut seats,3,30,"everyone playing on",|s|s.iter().all(|p|p.frames>=to));
            seats[0].hosting=false;
            play(&mut seats,3,30,"the last frames",|s|s.iter().all(|p|p.frames==s[0].frames));
            assert!(seats.iter().all(|p|p.digest==seats[0].digest),"everyone's state agrees");
        }
    }
    /// Steps every seat until `done`, or fails after `seconds` with what the seats last saw.
    pub(super) fn play(seats:&mut [Seat],players:usize,seconds:u64,what:&str,mut done:impl FnMut(&[Seat])->bool){
        let end=Instant::now()+Duration::from_secs(seconds);
        loop{
            for seat in seats.iter_mut(){seat.step(players);}
            if done(seats){return;}
            if Instant::now()>=end{
                let state:Vec<String>=seats.iter().map(|s|format!("slot {} frames {} running {} hosting {} ended {:?} sees away {:?}",s.slot,s.frames,s.running,s.hosting,s.ended,s.away.last())).collect();
                panic!("{what}: timed out ({})",state.join("; "));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    pub(super) fn table(players:usize)->Vec<Seat>{table_of(players,"Guest")}
    fn table_of(players:usize,guests:&str)->Vec<Seat>{
        let (host,invite)=Seat::host();
        let mut seats=vec![host];
        for i in 1..players{seats.push(Seat::join(&invite,&format!("{guests} {i}")));}
        // Slots go in the order the host hears the joins: seats[n] is slot n from here on.
        while seats.iter().skip(1).any(|s|s.slot==0){
            for seat in seats.iter_mut().skip(1){for event in seat.client.as_ref().unwrap().poll().collect::<Vec<_>>(){match event{
                Event::Joined{slot}=>seat.slot=slot,Event::Error(e)=>panic!("joining: {e}"),_=>{}}}}
            std::thread::sleep(Duration::from_millis(5));
        }
        seats.sort_by_key(|s|s.slot);
        seats
    }
    fn rejected(mut seat:Seat)->String{
        play(std::slice::from_mut(&mut seat),2,20,"being turned away",|s|s[0].ended.is_some());
        seat.ended.unwrap()
    }

    #[test]
    fn a_guest_is_turned_away_with_the_reason(){
        let (host,invite)=Seat::host();
        let mut other=options("Old");other.build.app="0.001".into();
        let old=rejected(Seat::new(Client::join(other,Invite::parse(&invite).unwrap()),false));
        assert!(old.contains("You're on RustTD6 0.001, the host is on RustTD6 0.002"),"{old}");
        let mut code=invite.clone();let last=code.pop().unwrap();code.push(if last=='0'{'1'}else{'0'});
        let wrong=rejected(Seat::join(&code,"Wrong"));
        assert!(wrong.contains("room code or invite is wrong"),"{wrong}");
        // The room is still open to a matching player afterwards.
        let mut seats=[host,Seat::join(&invite,"Guest")];
        play(&mut seats,2,20,"joining after the rejections",|s|s[0].room.as_ref().is_some_and(|r|r.players.len()==2)&&s[1].slot==1);
    }

    #[test]
    fn players_on_other_protocol_versions_are_both_told_why(){
        for theirs in [VERSION-1,VERSION+1]{
            let (host,invite)=Seat::host();
            let mut other=options("Other");other.protocol=theirs;
            let said=rejected(Seat::new(Client::join(other,Invite::parse(&invite).unwrap()),false));
            assert!(said.contains(if theirs<VERSION{"older than the host's"}else{"the host should"}),"{said}");
            // The host is told too, and its room stays open.
            let mut seats=[host];
            play(&mut seats,2,10,"the host hearing of it",|s|s[0].ended.is_some());
            assert!(seats[0].ended.as_ref().unwrap().contains("tried to join"),"{:?}",seats[0].ended);
        }
    }

    /// The host picks other mods while a guest downloads the first ones: the guest was told "That mod file isn't
    /// in this room", which put it out of the room.
    #[test]
    fn the_host_changing_the_mods_during_a_download_keeps_the_guest_in_the_room(){
        let art=|id:&str,files:u8|{
            let mut store=AssetStore::new();
            let listed=(0..files).map(|n|{
                let bytes:Vec<u8>=(0..400_000u32).map(|k|(k>>(k%3*8)) as u8^n^id.len() as u8).collect();
                let digest=blake3::hash(&bytes).to_hex().to_string();store.insert(digest.clone(),Arc::new(bytes));
                AssetFile{path:format!("assets/a/{n}.bin"),size:400_000,digest}
            }).collect();
            (ModPackage::with_assets(format!(r#"{{"api_version":1,"id":"{id}","name":"Made up","version":"1"}}"#),listed).unwrap(),store)
        };
        let ((first,first_files),(second,second_files))=(art("first",8),art("second",2));
        let (mut host,invite)=Seat::host();host.first_host=false;
        let mut seats=[host,Seat::join(&invite,"Guest")];
        let picks=|seats:&mut [Seat],m:&ModPackage,store:AssetStore|{
            seats[0].send(Command::Assets(store));seats[0].send(Command::Mods(vec![m.clone()]));
            play(seats,9,20,"the mods",|s|s[1].room.as_ref().is_some_and(|r|r.mods.first()==Some(m)));
            seats[1].send(Command::Fetch(m.assets.clone()));
        };
        picks(&mut seats,&first,first_files);
        play(&mut seats,9,20,"some of it",|s|s[1].downloaded>400_000);
        let had=seats[1].downloaded;
        picks(&mut seats,&second,second_files);
        // (Before a file no longer sent is given up, ASSET_STALL.)
        play(&mut seats,9,8,"the other mods",|s|s[1].ended.is_some()||s[1].fetched.iter().filter(|d|second.assets.iter().any(|a|a.digest==**d)).count()==2);
        assert_eq!(seats[1].ended,None);assert!(had<3_200_000,"the first download was under way");
    }

    /// A player one protocol version behind (VERSION 33 here means a 32 peer), on an older release:
    /// joining, rejoining or checking for a rejoin during a running match gets the "update your
    /// game" message, never "in progress" or an out-of-sync stop, and the match goes on untouched.
    #[test]
    fn an_older_protocol_peer_is_told_to_update_not_desynced(){
        let older=VERSION-1;
        let old=||{let mut o=options("Old");o.protocol=older;o.build.app="0.001".into();o};
        let update=|said:&str|{
            assert!(said.contains(crate::identity::UPDATE_HINT),"{said}");
            assert!(!said.contains("out of sync")&&said!=IN_PROGRESS&&said!=YOU_WERE_REMOVED,"{said}");
        };
        let mut seats=table(2);
        play(&mut seats,2,40,"the match running",|s|s.iter().all(|p|p.frames>=5&&p.ticket.is_some()));
        // Seat 1's ticket under a fresh network identity (its own stays with the running seat).
        let ticket=Ticket{secret:String::new(),..seats[1].ticket.clone().unwrap()};
        let invite=Invite::parse(&ticket.invite).unwrap();
        // A fresh join, and a rejoin with a real seat's ticket (the version is checked before the key).
        update(&rejected(Seat::new(Client::join(old(),invite),false)));
        let mut back=Seat::new(Client::rejoin(old(),ticket.clone()).unwrap(),false);back.rejoined=true;
        update(&rejected(back));
        // Checking for a rejoin: not offered (a "Rejoin" button would only fail).
        let (_check,answer)=Client::check_rejoin(old(),ticket).unwrap();
        assert_ne!(answer.recv_timeout(Duration::from_secs(20)),Ok(true));
        // The match goes on for both players.
        let at=seats.iter().map(|s|s.frames).max().unwrap();
        play(&mut seats,2,40,"the match going on",|s|s.iter().all(|p|p.frames>=at+10));
        // (A differing frame digest would have stopped them with "out of sync".)
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
    }

    #[test]
    fn a_player_joining_a_running_match_is_turned_away_and_the_match_goes_on(){
        let (host,invite)=Seat::host();
        let mut seats=[host,Seat::join(&invite,"Guest")];
        play(&mut seats,2,40,"the match running",|s|s.iter().all(|p|p.frames>=5));
        let late=rejected(Seat::join(&invite,"Late"));
        assert_eq!(late,IN_PROGRESS);
        let at=seats[1].frames;
        play(&mut seats,2,40,"the match going on",|s|s.iter().all(|p|p.frames>=at+10));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
    }

    /// The host leaves the room before the match: the room goes on, the lowest player left hosting
    /// it in the host's seat, the rest in their own seats, and their match runs.
    #[test]
    fn a_host_leaving_the_room_before_the_match_hands_it_over(){
        let mut seats=table(3);seats[0].first_host=false;
        play(&mut seats,9,20,"joining",|s|s[0].room.as_ref().is_some_and(|r|r.players.len()==3));
        // Who sits where before the host leaves (on a busy PC "Guest 2" may join first).
        let mut expected:Vec<(u8,String)>=seats[0].room.as_ref().unwrap().players.iter().filter(|p|p.slot!=0).map(|p|(p.slot,p.name.clone())).collect();
        expected.sort();assert_eq!(expected.iter().map(|p|p.0).collect::<Vec<_>>(),vec![1,2]);
        // The lowest guest takes the host's seat; the other keeps its own.
        expected[0].0=0;
        // (table() took the guests' own news of it.)
        std::thread::sleep(Duration::from_millis(500));
        seats[0].client=None;
        let mut seats=seats.split_off(1);
        play(&mut seats,2,60,"the match under the new host",|s|s.iter().all(|p|p.frames>=20));
        assert!(seats[0].took_over&&seats[0].slot==0);
        assert!(!seats[1].took_over&&seats[1].slot==2,"keeps its seat");
        let players=&seats[1].prepared.as_ref().unwrap().room.players;
        assert_eq!(players.iter().map(|p|(p.slot,p.name.clone())).collect::<Vec<_>>(),expected);
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// The last guest has the room to itself, open to new players.
    #[test]
    fn the_only_guest_left_hosts_the_room_and_others_can_join_it(){
        let (mut host,invite)=Seat::host();host.first_host=false;
        let mut seats=vec![host,Seat::join(&invite,"Guest")];
        play(&mut seats,9,20,"joining",|s|s[1].room.as_ref().is_some_and(|r|r.players.len()==2));
        seats[0].client=None;
        play(&mut seats,9,20,"the handover",|s|s[1].took_over&&s[1].room.as_ref().is_some_and(|r|r.players.len()==1));
        assert!(seats[1].ended.is_none(),"{:?}",seats[1].ended);
        let token=Invite::parse(&invite).unwrap().token;
        let endpoint=seats[1].room.as_ref().unwrap().players[0].endpoint.parse().unwrap();
        let mut seats=vec![seats.pop().unwrap(),Seat::join(&Invite{endpoint,token}.encode(),"Late")];
        play(&mut seats,2,40,"a match with the new player",|s|s.iter().all(|p|p.frames>=20));
        same_frames(&mut seats);
    }

    /// The host and the player who would take the room over both go: the next one does.
    #[test]
    fn a_room_whose_next_host_is_gone_too_goes_to_the_one_after(){
        let mut seats=table(4);seats[0].first_host=false;
        play(&mut seats,9,20,"joining",|s|s[0].room.as_ref().is_some_and(|r|r.players.len()==4));
        // (table() took the guests' own news of it.)
        std::thread::sleep(Duration::from_millis(500));
        seats[1].client.take().unwrap().suspend();
        seats[0].client=None;
        let mut seats=seats.split_off(2);
        play(&mut seats,2,90,"the match under the third player",|s|s.iter().all(|p|p.frames>=20));
        assert!(seats[0].took_over&&!seats[1].took_over);
        same_frames(&mut seats);
    }

    /// A network cut long enough for both players to go on alone (about 20 s), their matches going
    /// different ways: the guest comes back by itself, rebuilt from the host's frames, and all it did
    /// alone (more than the host holds for a player at once) goes into the match.
    #[test]
    fn players_who_both_went_on_alone_come_back_together(){
        const ALONE_INPUTS:u64=300;
        let mut seats=table(2);
        play(&mut seats,2,40,"the match running",|s|s.iter().all(|p|p.frames>=5&&p.ticket.is_some()));
        let (mut cut,mut sent)=(Instant::now()-Duration::from_secs(60),0u64);let end=Instant::now()+Duration::from_secs(60);
        loop{
            // (Each one keeps the host cut off for 6 s more.)
            if cut.elapsed()>Duration::from_secs(3){cut=Instant::now();seats[0].send(Command::DropConnection);}
            let at:Vec<u64>=seats.iter().map(|s|s.frames).collect();
            for s in seats.iter_mut(){s.step(2);}
            if seats[1].took_over&&sent<ALONE_INPUTS&&seats[1].frames>at[1]{for _ in 0..10{sent+=1;seats[1].send(Command::Input{sequence:1+sent,action:Action::StartRound});}}
            // Both well past the frames they shared.
            if sent==ALONE_INPUTS&&seats[1].seen.contains(&(1,ALONE_INPUTS+1))&&seats[0].away.last()==Some(&vec![1])&&seats[0].frames>at[0]{break;}
            assert!(Instant::now()<end,"both playing alone: {:?}",seats.iter().map(|s|(s.frames,s.hosting,&s.ended)).collect::<Vec<_>>());
            std::thread::sleep(Duration::from_millis(5));
        }
        play(&mut seats,2,60,"the guest coming back",|s|!s[1].hosting&&s[1].reconnected&&s[1].seen.iter().filter(|i|**i==(1,ALONE_INPUTS+1)).count()>0&&s[0].seen.contains(&(1,ALONE_INPUTS+1)));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
        assert_eq!(seats[1].resyncs.len(),1,"rebuilt once: {:?}",seats[1].resyncs);
        assert!(seats[0].hosting&&seats[0].resyncs.is_empty(),"the host's match goes on");
        for n in 1..=ALONE_INPUTS+1{assert_eq!(seats[0].seen.iter().filter(|i|**i==(1,n)).count(),1,"input {n} in the host's match once");}
        same_frames(&mut seats);
    }

    #[test]
    fn a_match_gives_every_player_the_same_frames_and_the_hosts_mods(){
        let mut seats=table(3);seats[0].mods=true;
        play(&mut seats,3,40,"a three player match",|s|s.iter().all(|p|p.frames>=40));
        for seat in &seats{
            let start=seat.prepared.as_ref().expect("the match start");
            assert_eq!(start.room.mods.len(),1);assert_eq!(start.room.mods[0].id,"local-test");
            assert_eq!(start.room.settings.map,"MonkeyMeadow");
            // Every player's first input is in the frames, once.
            for slot in 0..3{assert_eq!(seat.seen.iter().filter(|i|**i==(slot,1)).count(),1,"player {} saw slot {slot}'s input",seat.slot);}
            assert!(seat.ended.is_none(),"{:?}",seat.ended);
        }
        same_frames(&mut seats);
    }

    #[test]
    fn different_starting_states_stop_the_match_before_it_runs(){
        let mut seats=table(2);seats[1].loaded=[8;32];
        play(&mut seats,2,30,"a desync at the start",|s|s.iter().all(|p|p.ended.is_some()));
        assert!(seats[0].ended.as_ref().unwrap().contains("Initial simulation states differ"),"{:?}",seats[0].ended);
        assert!(seats.iter().all(|s|!s.running&&s.frames==0));
    }

    /// A guest whose game goes out of sync at frame 20 is resynced, not taken out: it is told the
    /// first frame that differed, rebuilds from the match's frames, and plays on with everyone.
    #[test]
    fn a_desynced_guest_is_resynced_and_plays_on(){
        let mut seats=table(3);seats[2].lie=Some((20,1));
        play(&mut seats,3,60,"the desync and the resync",|s|s[2].resyncs.len()==1&&s.iter().all(|p|p.frames>=60));
        assert_eq!(seats[2].resyncs,vec![20],"named at the first frame that differed");
        assert!(seats.iter().all(|p|p.ended.is_none()),"{:?}",seats.iter().map(|p|&p.ended).collect::<Vec<_>>());
        assert!(seats[1].resyncs.is_empty()&&seats[0].resyncs.is_empty(),"only the one out of sync");
        // Away while it rebuilt, then back.
        assert!(seats[0].away.iter().any(|a|a==&[2]),"{:?}",seats[0].away);
        same_frames(&mut seats);
        assert_eq!(seats[0].away.last(),Some(&Vec::new()));
        assert!(seats.iter().all(|p|p.digest==seats[0].digest),"everyone's state agrees again");
    }

    /// A desync that comes back after every rebuild: resynced MAX_RESYNCS times, then taken out
    /// with the frame named; the others play on.
    #[test]
    fn a_guest_that_stays_out_of_sync_is_taken_out_after_its_resyncs(){
        let mut seats=table(3);seats[2].lie=Some((10,u32::MAX));
        play(&mut seats,3,60,"the resyncs running out",|s|s[2].ended.is_some());
        assert_eq!(seats[2].resyncs.len(),MAX_RESYNCS as usize,"{:?}",seats[2].resyncs);
        let why=seats[2].ended.clone().unwrap();
        assert!(why.contains("went out of sync with the match at frame "),"{why}");
        let at=seats[0].frames;
        play(&mut seats[..2],3,60,"the rest playing on",|s|s.iter().all(|p|p.frames>=at+20));
        assert!(seats[0].ended.is_none()&&seats[1].ended.is_none());
    }

    /// Both at once: one guest's connection drops and comes back (lost packets: the frames it
    /// missed are sent again) while the other goes out of sync and is resynced.
    #[test]
    fn a_desync_while_another_guest_reconnects_is_resynced(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        seats[2].lie=Some((seats[2].frames+3,1));
        seats[1].send(Command::DropConnection);
        play(&mut seats,3,60,"the drop and the desync",|s|s[1].reconnected&&s[2].resyncs.len()==1&&s.iter().all(|p|p.frames>=60));
        assert!(seats.iter().all(|p|p.ended.is_none()),"{:?}",seats.iter().map(|p|&p.ended).collect::<Vec<_>>());
        same_frames(&mut seats);
        assert!(seats.iter().all(|p|p.digest==seats[0].digest),"everyone's state agrees again");
    }

    /// A guest goes out of sync and its game closes before the host's own game has got that far: the match
    /// ended for the host ("Invalid player departure"). Now it goes on, and the guest can come back.
    #[test]
    fn a_guest_out_of_sync_whose_game_closes_ends_nobodys_match(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        seats[1].lie=Some((seats[1].frames+3,1));
        // The host's game is busy: only its clock goes on.
        let end=Instant::now()+Duration::from_millis(600);
        while Instant::now()<end{for s in &mut seats[1..]{s.step(3);}seats[0].send(Command::Advance);std::thread::sleep(Duration::from_millis(5));}
        assert!(seats[1].lying);
        let ticket=seats[1].ticket.clone().unwrap();seats[1].client_gone();
        std::thread::sleep(Duration::from_millis(500));
        let at=seats[2].frames;
        play(&mut seats,3,40,"the others playing on",|s|s[0].ended.is_some()||[0,2].iter().all(|&i|s[i].frames>=at+20));
        seats[1]=Seat::rejoin(ticket,"Guest 1");
        play(&mut seats,3,40,"all three",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+60));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// The game's own rates: 20 pointer actions a second while the connection comes back, and the acknowledgements of a resync's replay.
    /// No command may be refused. (0.876 held 64: "Co-op stopped: Connection is busy or closed", the owner's match, 2026-12-30.)
    #[test]
    fn a_reconnect_or_a_replay_never_fills_the_connection(){
        let mut refused=Vec::new();
        for replay in [false,true]{
            let mut seats=table(2);
            play(&mut seats,2,40,"the match running",|s|s.iter().all(|p|p.frames>=5&&p.ticket.is_some()));
            let client=|s:&Seat,c:Command|s.client.as_ref().unwrap().send(c);
            if replay{
                let (frame,digest)=(seats[1].frames,seats[1].digest);
                if let Some(e)=(0..600).find_map(|n|client(&seats[1],Command::Ack{frame,digest}).err().map(|e|(n,e))){refused.push(format!("replaying: \"{}\" after {} acknowledgements",e.1,e.0));}
            }else{
                // (The host unreachable for 6 s.)
                seats[0].send(Command::DropConnection);
                let (since,mut sent)=(Instant::now(),1);
                while since.elapsed()<Duration::from_secs(9){
                    for s in seats.iter_mut(){s.step(2);}
                    if since.elapsed().as_millis() as u64/50>=sent{
                        sent+=1;
                        if let Err(e)=client(&seats[1],Command::Input{sequence:sent,action:Action::Pointer{at:[(sent%200) as f32,10.0]}}){refused.push(format!("reconnecting: \"{e}\" after {:.1} s",since.elapsed().as_secs_f32()));break;}
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
        assert!(refused.is_empty(),"{refused:?}");
    }
    /// While its connection is away the game keeps sending what the player does, 20 pointer moves a second among it. All of it, and
    /// what they do afterwards, reaches the match. (0.876 sent it all at once: the host refused the ones too far ahead, and every
    /// later press waited behind the gap for good. The owner's guest could play while reconnecting but not after it, 2026-12-30.)
    #[test]
    fn a_guest_can_still_play_after_a_busy_reconnect(){
        const MEANWHILE:u64=300;
        let mut seats=table(2);
        play(&mut seats,2,40,"the match running",|s|s.iter().all(|p|p.frames>=5&&p.ticket.is_some()));
        let mut sent=1;
        for time in 1..=3{
            seats[1].send(Command::DropConnection);
            for _ in 0..MEANWHILE{sent+=1;seats[1].send(Command::Input{sequence:sent,action:Action::Pointer{at:[(sent%200) as f32,10.0]}});}
            let at=seats[0].frames;
            play(&mut seats,2,40,"back in the match",|s|s[1].reconnected&&s[1].frames>=at+10);
            sent+=1;seats[1].send(Command::Input{sequence:sent,action:Action::StartRound});
            play(&mut seats,2,20,&format!("a press after reconnect {time}"),|s|s.iter().all(|p|p.seen.contains(&(1,sent))));
            seats[1].reconnected=false;
        }
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
    }
    #[test]
    fn a_guest_whose_connection_drops_reconnects_and_misses_nothing(){
        let mut seats=table(2);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        seats[1].send(Command::DropConnection);
        // An input made while the connection is down still arrives, once.
        play(&mut seats,2,40,"noticing the drop",|s|s[1].reconnecting>0);
        seats[1].send(Command::Input{sequence:2,action:Action::StartRound});
        let at=seats[0].frames;
        play(&mut seats,2,60,"reconnecting",|s|s[1].reconnected&&s.iter().all(|p|p.frames>=at+30));
        assert_eq!(seats[1].seen.iter().filter(|i|**i==(1,2)).count(),1);
        assert_eq!(seats[0].seen.iter().filter(|i|**i==(1,2)).count(),1);
        // The host said the player was away, then back.
        assert!(seats[0].away.iter().any(|a|a==&[1]),"{:?}",seats[0].away);
        assert_eq!(seats[0].away.last(),Some(&Vec::new()));
        assert!(seats.iter().all(|s|s.ended.is_none()));
        same_frames(&mut seats);
    }

    #[test]
    fn a_guest_whose_game_closed_rejoins_with_its_ticket(){
        let mut seats=table(2);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.seen.contains(&(1,1))));
        let ticket=seats[1].ticket.clone().expect("a rejoin ticket");
        assert_eq!(ticket.slot,1);
        seats[1].client.take().unwrap().suspend();
        // The match goes on for the host; the seat is still theirs to take back.
        let at=seats[0].frames;
        play(&mut seats[..1],2,60,"the host going on alone",|s|s[0].frames>=at+10);
        let (check,free)=Client::check_rejoin(options("Guest 1"),ticket.clone()).unwrap();
        let end=Instant::now()+Duration::from_secs(30);
        while !check.is_closed(){assert!(Instant::now()<end,"the rejoin check timed out");seats[0].step(2);std::thread::sleep(Duration::from_millis(5));}
        assert_eq!(free.try_recv(),Ok(true));
        // Someone else with the ticket's key but another network identity doesn't get the seat.
        let mut stolen=ticket.clone();stolen.secret=String::new();
        let mut thief=[Seat::rejoin(stolen,"Thief")];
        let end=Instant::now()+Duration::from_secs(60);
        while thief[0].ended.is_none(){assert!(Instant::now()<end,"the stolen ticket was never refused");seats[0].step(2);thief[0].step(2);std::thread::sleep(Duration::from_millis(5));}
        assert!(!thief[0].running);
        seats[1]=Seat::rejoin(ticket,"Guest 1");
        let at=seats[0].frames;
        play(&mut seats,2,60,"rejoining",|s|s[1].running&&s[1].frames>=at+10&&s[0].frames>=at+10);
        // It has every frame from the first, and the host knows its last input.
        assert_eq!(seats[1].resumed,Some(1));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// The same player's ticket used by two games at once (RustTD6 opened twice): they took the seat from each
    /// other a hundred times a second for as long as both ran. The last one has it, the other is told and stops.
    #[test]
    fn two_games_with_one_ticket_do_not_fight_over_the_seat(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let ticket=seats[2].ticket.clone().unwrap();seats[2].client_gone();
        play(&mut seats,3,30,"playing on without it",|s|s[0].away.last().is_some_and(|a|a==&[2]));
        seats[2]=Seat::rejoin(ticket.clone(),"One");seats.push(Seat::rejoin(ticket,"Two"));
        play(&mut seats,3,40,"one of them out",|s|s[2..].iter().any(|p|p.ended.is_some()));
        let out=if seats[2].ended.is_some(){2}else{3};let first=seats.remove(out);
        assert_eq!(first.ended.as_deref(),Some(SEAT_TAKEN));
        let at=seats[0].frames;
        play(&mut seats,3,40,"the three playing on",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+60));
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.reconnecting==0),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// Co-op soak (tools/coop_soak, 2026-12-21, run pp7): a game replaying a long backlog (a rejoin
    /// 25000 frames in) acknowledges frames faster than the worker takes commands: past 256 queued,
    /// `send` failed ("Connection is busy or closed"), which the game takes as the session failing.
    /// Commands past a full channel now wait in the client, in order.
    #[test]
    fn a_burst_of_commands_past_the_channel_waits_instead_of_failing(){
        let (seat,_)=Seat::host();
        let client=seat.client.as_ref().unwrap();
        for n in 0..20_000u32{client.send(Command::PublicProfile(format!("p{}",n%251))).unwrap_or_else(|e|panic!("command {n}: {e}"));}
        let end=Instant::now()+Duration::from_secs(30);
        while !client.overflow.lock().unwrap().is_empty(){assert!(Instant::now()<end,"the held commands never went out");let _=client.poll().count();std::thread::sleep(Duration::from_millis(2));}
        assert!(!client.is_closed());
    }

    /// Co-op soak (tools/coop_soak, 2026-12-21): a guest back after closing its game, thousands of
    /// frames in, replays them all and acknowledged each; its write queue filled, which counted as
    /// a dropped connection: it reconnected over and over, and the host, waiting on frames it never
    /// heard about, ended the match. Now the replay's acknowledgements past the host's kept
    /// digests aren't sent, the rest wait past a full queue, and the host goes on meanwhile.
    /// (This seat acknowledges too slowly to fill the queue itself: the reproduction is the soak's
    /// `pc2.SOAK_CHAOS=crash@2500`, run pp3 before the fix, pp4 after. This covers the catch-up.)
    #[test]
    fn a_guest_rejoining_far_into_a_match_catches_up_while_the_host_goes_on(){
        let mut seats=table(2);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        let ticket=seats[1].ticket.clone().expect("a rejoin ticket");
        seats[1].client.take().unwrap().suspend();
        seats[0].burst=20;
        play(&mut seats[..1],2,60,"the host going on alone",|s|s[0].frames>=3000);
        seats[0].burst=2;
        seats[1]=Seat::rejoin(ticket,"Guest 1");
        play(&mut seats,2,90,"catching up",|s|s[1].running&&s[1].frames+20>=s[0].frames&&s[0].away.last().is_some_and(|a|a.is_empty()));
        let at=seats[0].frames;
        play(&mut seats,2,60,"playing on together",|s|s.iter().all(|p|p.frames>=at+50));
        assert_eq!(seats[1].reconnecting,0,"no reconnects while catching up");
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// Co-op soak 2026-12-26: one player's computer too busy to play, its connection still up. After 30 s the
    /// host ended the match for itself; now the others go on without it, and it catches up.
    #[test]
    fn a_player_whose_game_stands_still_is_away_and_comes_back(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        let at=seats[0].frames;
        play(&mut seats[..2],3,60,"the others going on",|s|s.iter().all(|p|p.frames>=at+200));
        assert!(seats[0].away.last().is_some_and(|a|!a.is_empty()),"the others see it is away");
        play(&mut seats,3,90,"all three again",|s|s[2].frames+20>=s[0].frames&&s[0].away.last().is_some_and(|a|a.is_empty()));
        let at=seats[0].frames;
        play(&mut seats,3,60,"playing on together",|s|s.iter().all(|p|p.frames>=at+50));
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.reconnecting==0),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// The host's game freezes while its connection goes on answering: the others waited for its frames for good.
    /// After as long as a guest gets (GAME_STILL) one of them hosts, and the old host comes back as a guest.
    fn the_hosts_game_stands_still(players:usize,guests:&str){
        let mut seats=table_of(players,guests);
        play(&mut seats,players,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let at=seats.iter().map(|s|s.frames).max().unwrap();
        play(&mut seats[1..],players,70,"the others going on",|s|s.iter().all(|p|p.frames>=at+40));
        let resyncs=seats[1..].iter().map(|s|s.resyncs.len()).sum::<usize>();
        assert_eq!(resyncs,0,"their match didn't go back");
        assert_eq!(seats[1..].iter().filter(|s|s.hosting).count(),1);
        // Awake again.
        let at=seats[1].frames;
        play(&mut seats,players,40,"all of them together",|s|!s[0].hosting&&s.iter().all(|p|p.frames>=at+60));
        assert!(seats.iter().all(|s|s.resyncs.is_empty()),"nobody's match went back");
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
        same_frames(&mut seats);
    }
    #[test]
    fn a_host_whose_game_stands_still_hands_the_match_over(){
        std::thread::scope(|s|for players in [2,3,4]{for guests in ["Guest",ONLINE]{s.spawn(move||the_hosts_game_stands_still(players,guests));}});
    }
    /// A guest loads for longer than GAME_STILL: the match starts for all of them, and nobody is let go.
    #[test]
    fn a_match_starts_after_a_player_loaded_for_long(){
        std::thread::scope(|s|for players in [2,4]{s.spawn(move||{
            let mut seats=table(players);
            seats[1].slow_load=Some(GAME_STILL+Duration::from_secs(10));
            play(&mut seats,players,120,"the match after the long load",|s|s.iter().all(|p|p.frames>=60));
            assert!(seats[0].hosting&&seats.iter().all(|s|s.ended.is_none()&&s.reconnecting==0&&s.away.iter().all(Vec::is_empty)),"{:?}",seats.iter().map(|s|(&s.ended,&s.away)).collect::<Vec<_>>());
            same_frames(&mut seats);
        });});
    }
    /// A pause shorter than that changes nothing.
    #[test]
    fn a_host_whose_game_pauses_for_a_while_goes_on_hosting(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        let still=Instant::now();play(&mut seats[1..],3,40,"the pause",|_|still.elapsed()>Duration::from_secs(20));
        let at=seats[0].frames;
        play(&mut seats,3,20,"playing on",|s|s.iter().all(|p|p.frames>=at+40));
        assert!(seats[0].hosting&&seats.iter().all(|s|s.ended.is_none()&&s.reconnecting==0));
        same_frames(&mut seats);
    }

    /// The host's game closes while one player still has the next host as away (it had just come back): that player
    /// finds the match all the same (it asked only the one it expected, and was out after a while).
    #[test]
    fn a_player_who_expects_another_host_still_finds_the_match(){
        let mut seats=table(4);
        play(&mut seats,4,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        seats[3].send(Command::SeesAway(vec![1]));
        std::thread::sleep(Duration::from_millis(300));
        seats[0].client.take().unwrap().suspend();
        let at=seats.iter().map(|s|s.frames).max().unwrap();
        play(&mut seats[1..],4,60,"the takeover",|s|s[0].hosting&&s.iter().all(|p|p.frames>=at+10));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats[1..]);
    }

    /// One guest's game crashes and rejoins while another player is behind, then another guest's,
    /// then the host's (coop-flow's `xprobe.sh ... --crash`, 2026-12-22: with 3 players the
    /// rejoining guest was out with "Duplicate frame acknowledgement").
    fn everyone_crashes_and_rejoins_in_turn(players:usize){
        let fine=|s:&[Seat],what:&str|assert!(s.iter().all(|p|p.ended.is_none()),"{what}: {:?}",s.iter().map(|p|p.ended.clone()).collect::<Vec<_>>());
        let mut seats=table(players);
        play(&mut seats,players,60,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        for (crashed,behind) in [(1,players-1),(players-1,1)]{
            // One game stands still: the host keeps the frames it hasn't acknowledged, which the
            // others have.
            let stopped=std::mem::replace(&mut seats[behind],Seat::new_empty());
            let at=stopped.frames;
            play(&mut seats,players,40,"the others going ahead",|s|s.iter().enumerate().all(|(i,p)|i==behind||p.frames>=at+10));
            let ticket=seats[crashed].ticket.clone().expect("a rejoin ticket");
            seats[crashed].client.take().unwrap().suspend();
            seats[crashed]=Seat::rejoin(ticket,"Back");
            play(&mut seats,players,60,"rejoining",|s|s[crashed].ended.is_some()||s[crashed].running&&s[crashed].frames>=at+10);
            // (Its acknowledgements reach the host, and a refusal would come back.)
            let end=Instant::now()+Duration::from_secs(1);
            while Instant::now()<end{for s in seats.iter_mut(){s.step(players);}std::thread::sleep(Duration::from_millis(5));}
            fine(&seats,"rejoining");
            seats[behind]=stopped;
            let at=seats[0].frames;
            play(&mut seats,players,60,"playing on together",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+20));
            fine(&seats,"playing on");
        }
        let ticket=seats[0].ticket.clone().expect("the host's rejoin ticket");
        seats[0].client.take().unwrap().suspend();
        let at=seats.iter().map(|s|s.frames).max().unwrap();
        // (One of them, the same for all. Not always player 1: on a busy computer it may be away just then.)
        play(&mut seats[1..],players,90,"the takeover",|s|s.iter().filter(|p|p.hosting).count()==1&&s.iter().all(|p|p.frames>=at+10));
        seats[0]=Seat::rejoin(ticket,"Host");
        let at=seats[1].frames;
        play(&mut seats,players,90,"the old host rejoining",|s|s[0].running&&s.iter().all(|p|p.frames>=at+10));
        fine(&seats,"the host's crash");
        same_frames(&mut seats);
    }
    #[test]
    fn three_players_each_crash_and_rejoin(){everyone_crashes_and_rejoins_in_turn(3);}
    #[test]
    fn four_players_each_crash_and_rejoin(){everyone_crashes_and_rejoins_in_turn(4);}

    #[test]
    fn when_the_hosts_game_closes_a_guest_takes_over_and_the_host_can_rejoin(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        let ticket=seats[0].ticket.clone().expect("the host's rejoin ticket");
        assert_eq!(ticket.hosts.iter().filter(|h|!h.is_empty()).count(),3);
        seats[0].client.take().unwrap().suspend();
        let at=seats[1].frames.max(seats[2].frames);
        play(&mut seats[1..],3,90,"the takeover",|s|s[0].took_over&&s[0].hosting&&s.iter().all(|p|p.frames>=at+10));
        assert!(!seats[2].took_over,"only the lowest slot takes over");
        seats[0]=Seat::rejoin(ticket,"Host");
        let at=seats[1].frames;
        play(&mut seats,3,90,"the old host rejoining",|s|s[0].running&&s.iter().all(|p|p.frames>=at+10));
        assert!(!seats[0].hosting);
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// The first two players go one way or the other, the second at once or once it hosts: the rest play on together.
    fn the_first_two_go(players:usize,leave:bool,once_it_hosts:bool){
        let mut seats=table(players);
        play(&mut seats,players,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let go=|s:&mut Seat|if leave{s.client=None}else{s.client_gone()};
        go(&mut seats[0]);
        if once_it_hosts{play(&mut seats[1..],players,40,"the first takeover",|s|s[0].hosting);}
        go(&mut seats[1]);
        let rest=&mut seats[2..];let at=rest.iter().map(|s|s.frames).max().unwrap();
        play(rest,players,60,"the rest playing on",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+20));
        assert!(rest.iter().all(|s|s.ended.is_none()),"{:?}",rest.iter().map(|s|&s.ended).collect::<Vec<_>>());
        assert_eq!(rest.iter().filter(|s|s.hosting).count(),1);
        same_frames(rest);
    }
    /// The host leaves and the player who would host next leaves with it: the others asked only that one to host,
    /// and were out of the match after 30 s.
    #[test]
    fn two_players_leaving_at_once_leave_the_others_their_match(){
        std::thread::scope(|s|for players in [3,4]{for leave in [true,false]{s.spawn(move||the_first_two_go(players,leave,false));}});
    }
    /// The new host leaves as soon as it hosts, before the others have come over to it.
    #[test]
    fn a_new_host_that_leaves_too_leaves_the_others_their_match(){
        std::thread::scope(|s|for players in [3,4]{for leave in [true,false]{s.spawn(move||the_first_two_go(players,leave,true));}});
    }
    /// A player back in the match whose game still has frames to play doesn't host when the host leaves: with a
    /// lower number than the others it did, from where it was, and the match went back there for everyone.
    #[test]
    fn a_player_still_catching_up_does_not_take_the_match_over(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let ticket=seats[1].ticket.clone().unwrap();seats[1].client_gone();
        play(&mut seats,3,30,"playing on without it",|s|s[0].away.last().is_some_and(|a|a==&[1])&&s[2].frames>=200);
        // Back, and its game stands still at the first frames.
        seats[1]=Seat::rejoin(ticket,"Guest 1");
        play(&mut seats,3,30,"coming back",|s|s[1].running);
        let mut back=std::mem::replace(&mut seats[1],Seat::new_empty());
        seats[0].client=None;
        let at=seats[2].frames;
        play(&mut seats[2..],3,40,"the takeover",|s|s[0].hosting&&s[0].frames>=at+20);
        assert_eq!(seats[2].ended,None);assert!(seats[2].resyncs.is_empty(),"the match didn't go back");
        back.step(3);assert!(!back.took_over);
        seats[1]=back;
        play(&mut seats[1..],3,40,"both playing on",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+60));
        assert!(seats[1..].iter().all(|s|s.ended.is_none()));
        same_frames(&mut seats[1..]);
    }

    /// The host's game crashes and is back before the guest has taken over (2026-12-28, the night
    /// soak): there is one other player to ask, who doesn't host yet.
    #[test]
    fn a_crashed_host_back_before_the_takeover_still_rejoins(){
        for players in ["Guest",ONLINE]{
            let mut seats=table_of(2,players);
            play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
            let ticket=seats[0].ticket.clone().expect("the host's rejoin ticket");
            seats[0].client.take().unwrap().suspend();
            seats[0]=Seat::rejoin(ticket,"Host");
            let at=seats[1].frames;
            play(&mut seats,2,90,"the old host rejoining",|s|s[0].ended.is_some()||s[0].running&&s.iter().all(|p|p.frames>=at+10));
            assert!(seats.iter().all(|s|s.ended.is_none()),"{players}: {:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
            same_frames(&mut seats);
        }
    }

    /// Connections that reached the guest while it didn't host are let in all at once when it
    /// takes over, and a rejoin behind them is refused: it tries again (2026-12-28, night soak).
    #[test]
    fn a_rejoin_refused_by_a_new_host_tries_again(){
        let mut seats=table(2);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
        let ticket=seats[0].ticket.clone().expect("the host's rejoin ticket");
        let guest:iroh::EndpointId=ticket.hosts[1].parse().expect("the guest's id");
        let strays=std::thread::spawn(move||{
            let runtime=tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
            runtime.block_on(async{
                let mut tasks=tokio::task::JoinSet::new();
                for _ in 0..3*UNAUTHENTICATED{
                    let endpoint=Endpoint::builder(presets::Minimal).relay_mode(iroh::RelayMode::Disabled).address_lookup(LOCAL.clone()).bind().await.unwrap();
                    // Connected, and then silent: each holds its place until the host gives up on it.
                    tasks.spawn(async move{let conn=endpoint.connect(guest,ALPN).await;tokio::time::sleep(Duration::from_secs(40)).await;drop(conn);});
                }
                tokio::time::sleep(Duration::from_secs(45)).await;
            });
        });
        std::thread::sleep(Duration::from_secs(1));
        seats[0].client.take().unwrap().suspend();
        seats[0]=Seat::rejoin(ticket,"Host");
        let at=seats[1].frames;
        play(&mut seats,2,90,"the old host rejoining",|s|s[0].ended.is_some()||s[0].running&&s.iter().all(|p|p.frames>=at+10));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
        drop(strays);
    }

    #[test]
    fn guest_commands_never_overflow_during_reconnect(){
        let mut seats=table(2);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=2));
        seats[1].send(Command::DropConnection);
        play(&mut seats,2,40,"noticing the drop",|s|s[1].reconnecting>0);
        // >256 commands sent across the 1s reconnect sleep: worker keeps draining them without blocking.
        let c=seats[1].client.as_ref().unwrap();
        for _batch in 0..5{
            for _ in 0..100{c.send(Command::Advance).expect("command channel stayed drained during reconnect");}
            std::thread::sleep(Duration::from_millis(10));
        }
        seats[1].send(Command::Input{sequence:2,action:Action::StartRound});
        let at=seats[0].frames;
        play(&mut seats,2,60,"reconnecting after burst",|s|s[1].reconnected&&s.iter().all(|p|p.frames>=at+30));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// What a mod sends for a player at its busiest, in every frame: the frames reach everyone, and when the host
    /// goes, so does the message a player comes to the next host with.
    #[test]
    fn a_match_full_of_mod_messages_plays_on_and_changes_hosts(){
        let mut seats=table(3);
        play(&mut seats,3,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let messages=|n:u64|(0..ModMessage::MAX_BATCH as u64).map(|k|{
            // (Bytes that don't compress.)
            let bytes=(0..8u64).flat_map(|i|*blake3::hash(&(n*1000+k*10+i).to_le_bytes()).as_bytes()).collect();ModMessage{to:"mod:script".into(),bytes}
        }).collect();
        let mut sent=1;
        let mut burst=|seats:&mut [Seat],n:u64|for _ in 0..n{sent+=1;
            for s in seats.iter(){s.send(Command::Input{sequence:sent,action:Action::ModInput{events:Vec::new(),dropped:0,look:None,messages:messages(sent*4+s.slot as u64)}});}};
        burst(&mut seats,40);
        let at=seats[0].frames;
        play(&mut seats,3,40,"all of it played",|s|s.iter().any(|p|p.ended.is_some()||p.reconnecting>0)||s.iter().all(|p|p.frames>=at+60&&(0..3).all(|slot|p.seen.contains(&(slot,41)))));
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.reconnecting==0),"{:?}",seats.iter().map(|s|(s.reconnecting,&s.ended)).collect::<Vec<_>>());
        burst(&mut seats,20);
        play(&mut seats,3,20,"in the middle of more",|s|s.iter().all(|p|p.seen.contains(&(0,46))));
        seats[0].client=None;
        let at=seats[1..].iter().map(|s|s.frames).max().unwrap();
        play(&mut seats[1..],3,50,"the next host's match",|s|s.iter().any(|p|p.ended.is_some())||s.iter().all(|p|p.frames>=at+20));
        assert!(seats[1..].iter().all(|s|s.ended.is_none()),"{:?}",seats[1..].iter().map(|s|&s.ended).collect::<Vec<_>>());
        same_frames(&mut seats[1..]);
    }
    /// Lobby profiles as long as a profile may be: the room's message no longer fitted, and everyone was thrown out
    /// of it. The one that doesn't fit is out, with the reason.
    #[test]
    fn a_profile_too_long_for_the_room_costs_only_its_own_player_the_seat(){
        let mut seats=table(4);seats[0].first_host=false;
        play(&mut seats,9,20,"everyone in",|s|s.iter().skip(1).all(|p|p.slot>0)&&s[0].room.as_ref().is_some_and(|r|r.players.len()==4));
        let long=|c:&str|PlayerProfile{hero:"Quincy".into(),knowledge:vec![c.repeat(64);512],..Default::default()};
        seats[1].send(Command::Profile(long("a")));
        play(&mut seats,9,20,"the first of them",|s|s[3].room.as_ref().is_some_and(|r|r.players.iter().any(|p|!p.profile.knowledge.is_empty())));
        seats[2].send(Command::Profile(long("b")));
        play(&mut seats,9,20,"the second",|s|s.iter().any(|p|p.ended.is_some()));
        assert_eq!(seats[2].ended.as_deref(),Some(ROOM_TOO_LARGE));
        std::thread::sleep(Duration::from_millis(300));
        play(&mut seats,9,5,"the others still there",|s|s[0].room.as_ref().is_some_and(|r|r.players.len()>=3));
        assert!([0,1,3].iter().all(|&i|seats[i].ended.is_none()),"{:?}",seats.iter().map(|s|&s.ended).collect::<Vec<_>>());
    }

    #[test]
    fn a_guest_sending_startup_and_ack_bursts_never_disconnects(){
        let mut seats=table(2);
        play(&mut seats,2,40,"initial frame",|s|s.iter().all(|p|p.frames>=1));
        // Burst 80 inputs immediately (simulating Named Monkeys + cursor + 3x speed Acks in <1s).
        for seq in 2..=81u64{
            seats[1].send(Command::Input{sequence:seq,action:Action::Pointer{at:[seq as f32,10.0]}});
        }
        let target=seats[0].frames+40;
        play(&mut seats,2,60,"burst frames",|s|s.iter().all(|p|p.frames>=target)&&s[1].seen.contains(&(1,81)));
        assert!(seats.iter().all(|s|s.ended.is_none()),"{:?}",seats.iter().map(|s|s.ended.clone()).collect::<Vec<_>>());
        same_frames(&mut seats);
    }

    /// Co-op soak (tools/coop_soak, 2026-12-21, run pl3: a 20 s network cut): the guest took over
    /// and played on alone while the host did too; back with the host, the host's frames differed
    /// from its own and it was out of the match. Now it drops its frames, rebuilds from the start
    /// (Resync with no frames: the host's come again from frame 1) and its own inputs go again.
    #[test]
    fn a_guest_whose_frames_went_another_way_rebuilds_from_the_hosts(){
        let mut s=State::new(Settings::default(),"Host").unwrap();s.join("Guest").unwrap();
        let room=s.room;
        let ticket=Ticket{invite:String::new(),slot:1,key:String::new(),secret:String::new(),hosts:Vec::new(),direct:Vec::new()};
        let mut st=GuestState{together:Default::default(),room:room.clone(),slot:1,key:String::new(),prepared:true,running:true,next_frame:1,input_sequences:[0;MAX_PLAYERS],rejoined:false,acks:VecDeque::new(),unconfirmed:VecDeque::new(),
            start:None,history:Vec::new(),away:Vec::new(),left:[false;MAX_PLAYERS],host:0,host_left:false,ticket,early:Default::default(),public:HashMap::new(),host_has:0,input_sent:0,restarting:false};
        let (tx,rx)=mpsc::sync_channel(64);
        let input=|slot,sequence|Input{slot,sequence,action:Action::StartRound};
        let frames=|ours:bool|(1..=5u64).map(|n|Frame{number:n,actions:match n{
            2=>vec![input(1,1)],3 if ours=>vec![input(1,2)],3=>vec![input(0,1)],4 if ours=>vec![input(1,3)],_=>Vec::new()}}).collect::<Vec<_>>();
        // Frames 1-5 as this player played them alone (its inputs 1-3), and input 4 not yet in one.
        for f in frames(true){guest_frame(&mut st,&tx,f).unwrap();}
        st.unconfirmed.push_back((4,Action::StartRound));
        while rx.try_recv().is_ok(){}
        // The host's frame 3 is another one.
        let host=frames(false);
        assert_eq!(guest_frame(&mut st,&tx,host[1].clone()),Ok(()),"the same frame 2 is fine");
        assert_eq!(guest_frame(&mut st,&tx,host[2].clone()),Err(DIVERGED.into()));
        rebase(&mut st,&tx).unwrap();
        assert!(matches!(rx.try_recv(),Ok(Event::Resync{frame:5,ref history}) if history.is_empty()));
        assert_eq!(st.unconfirmed.iter().map(|(n,_)|*n).collect::<Vec<_>>(),vec![1,2,3,4],"every input of its own goes again");
        // The host's frames from the first play; the inputs the host has are confirmed.
        for f in host{guest_frame(&mut st,&tx,f).unwrap();}
        assert_eq!(st.next_frame,6);
        assert_eq!(st.unconfirmed.iter().map(|(n,_)|*n).collect::<Vec<_>>(),vec![2,3,4]);
    }

    /// Stops the frames and checks every seat hashed the same ones (the digests chain every frame
    /// from the first, so equal digests at the same frame mean the same match so far).
    /// Two players in a running match, both online, and the guest's address.
    fn online_pair()->(Vec<Seat>,String){
        let mut seats=table_of(2,ONLINE);
        play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15&&p.ticket.is_some()));
        let guest=seats[1].ticket.as_ref().unwrap().hosts[1].clone();
        (seats,guest)
    }

    /// A guest whose own network went used to take the match over after TAKEOVER_AFTER and play it
    /// alone, while the host did too: two matches.
    #[test]
    fn a_guest_whose_own_network_is_out_waits_for_the_host(){
        let (mut seats,guest)=online_pair();
        cut(&guest,true);
        // (Longer than the host waits before it goes on alone, ALONE_HOLD.)
        let out=Instant::now();
        play(&mut seats,2,40,"the cut",|_|out.elapsed()>Duration::from_secs(15));
        assert!(seats[1].reconnecting>0&&!seats[1].took_over&&!seats[1].hosting);
        seats[1].send(Command::Input{sequence:2,action:Action::StartRound});
        cut(&guest,false);
        let at=seats[0].frames;
        play(&mut seats,2,30,"coming back",|s|s[1].reconnected&&s.iter().all(|p|p.frames>=at+30&&p.seen.contains(&(1,2))));
        assert!(!seats[1].took_over&&seats[0].hosting);
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.resyncs.is_empty()));
        same_frames(&mut seats);
    }

    #[test]
    fn a_cut_shorter_than_the_takeover_changes_nothing(){
        let (mut seats,guest)=online_pair();
        cut(&guest,true);
        play(&mut seats,2,20,"noticing the cut",|s|s[1].reconnecting>0);
        cut(&guest,false);
        let at=seats[0].frames;
        play(&mut seats,2,30,"coming back",|s|s[1].reconnected&&s.iter().all(|p|p.frames>=at+30));
        assert!(!seats[1].took_over&&seats[0].hosting);
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.resyncs.is_empty()));
        same_frames(&mut seats);
    }

    /// The network stays out: the Disconnected popup, whose Rejoin finds the host's match.
    #[test]
    fn a_guest_whose_network_stays_out_is_disconnected_and_can_rejoin(){
        let (mut seats,guest)=online_pair();
        let ticket=seats[1].ticket.clone().unwrap();
        cut(&guest,true);
        play(&mut seats,2,130,"the attempts running out",|s|s[1].ended.is_some());
        assert!(!seats[1].took_over&&seats[0].ended.is_none());
        cut(&guest,false);
        seats[1]=Seat::rejoin(ticket,"online 1");
        let at=seats[0].frames;
        play(&mut seats,2,60,"rejoining",|s|s[1].running&&s.iter().all(|p|p.frames>=at+30));
        assert!(seats[0].hosting&&!seats[1].hosting);
        assert!(seats.iter().all(|s|s.ended.is_none()&&s.resyncs.is_empty()));
        same_frames(&mut seats);
    }

    /// The host's game closes: the guest, still online, takes over as quickly as one that can't tell
    /// whose network went (no relay: `lan`).
    #[test]
    fn a_guest_takes_over_from_a_crashed_host_with_and_without_a_relay(){
        for lan in [false,true]{
            let mut seats=table_of(2,if lan{"Guest"}else{ONLINE});
            play(&mut seats,2,40,"the first frames",|s|s.iter().all(|p|p.frames>=15));
            seats[0].client.take().unwrap().suspend();
            let at=Instant::now();
            // (HOST_SILENT, then the attempt or the check.)
            play(&mut seats[1..],2,14,if lan{"taking over (LAN)"}else{"taking over"},|s|s[0].took_over);
            println!("lan {lan}: took over after {:.1} s",at.elapsed().as_secs_f32());
            let frames=seats[1].frames;
            play(&mut seats[1..],2,30,"playing on",|s|s[0].frames>=frames+10);
            assert!(seats[1].ended.is_none());
        }
    }

    /// The host is gone and the guest's network is out as well: the guest hosts once it is back.
    #[test]
    fn a_guest_whose_network_returns_takes_over_from_a_host_gone_meanwhile(){
        let (mut seats,guest)=online_pair();
        cut(&guest,true);
        seats[0].client.take().unwrap().suspend();
        let out=Instant::now();
        play(&mut seats[1..],2,40,"both out",|_|out.elapsed()>Duration::from_secs(12));
        assert!(!seats[1].took_over);
        cut(&guest,false);
        play(&mut seats[1..],2,25,"taking over",|s|s[0].took_over);
        assert!(seats[1].ended.is_none());
    }

    /// Four players; the host's last frames reach only the guests in `reached` (slots 1 to 3), and
    /// its game dies. `late`: guests 2 and 3 get to the new host only after its wait for them ended.
    fn crash_after_frames_reach(reached:[bool;3],late:bool){
        let mut seats=table(4);
        play(&mut seats,4,60,"the first frames",|s|s.iter().all(|p|p.frames>=30&&p.ticket.is_some()));
        let ids:Vec<String>=(0..4u8).map(|slot|seats[0].room().unwrap().players.iter().find(|p|p.slot==slot).unwrap().endpoint.clone()).collect();
        let deaf:Vec<String>=(1..4).filter(|&i|!reached[i-1]).map(|i|ids[i].clone()).collect();
        let at=seats[0].frames;
        DEAF.lock().unwrap().extend(deaf.iter().cloned());
        // (An input in them, or the new host's frames of the same numbers are the same.)
        seats[0].send(Command::Input{sequence:2,action:Action::StartRound});
        let mut last=(0,Instant::now());
        play(&mut seats,4,30,"the last frames",|s|{
            if s[0].frames!=last.0{last=(s[0].frames,Instant::now());}
            (reached==[false;3]||s[0].frames>at&&s[0].seen.contains(&(0,2)))&&last.1.elapsed()>Duration::from_millis(500)
        });
        // (Frames nobody has got aren't shown by the host either.)
        for i in 1..4{if reached!=[false;3]{assert_eq!(seats[i].frames>=seats[0].frames,reached[i-1],"guest {i} at {} of {}",seats[i].frames,seats[0].frames);}}
        if late{cut(&ids[2],true);cut(&ids[3],true);}
        seats[0].client_gone();
        for seat in &mut seats[1..4]{seat.step(4);}
        DEAF.lock().unwrap().retain(|d|!deaf.contains(d));
        let crashed=Instant::now();
        if late{
            play(&mut seats,4,40,"the new host's wait",|_|crashed.elapsed()>Duration::from_secs(23));
            assert!(seats[1].hosting);
            cut(&ids[2],false);cut(&ids[3],false);
        }
        play(&mut seats,4,60,"going on without the host",|s|s[1].hosting&&s[1..].iter().all(|p|p.ended.is_none()&&p.frames>=at+120));
        same_frames(&mut seats[1..]);
        // (Only a player with frames the new host never had rebuilds its game.)
        for i in 1..4{assert_eq!(!seats[i].resyncs.is_empty(),late&&i>1&&reached[i-1]&&!reached[0],"guest {i} resyncs {:?}",seats[i].resyncs);}
    }
    /// Co-op soak 2026-12-28 (run nightb3): the dead host's last frame reached two guests and not the
    /// one that took over; they came after it had gone on, and were dropped from the match.
    #[test]
    fn frames_the_new_host_lacks_are_dropped_by_players_who_come_late(){crash_after_frames_reach([false,true,true],true);}
    #[test]
    fn frames_the_new_host_lacks_are_taken_from_players_who_come_in_time(){crash_after_frames_reach([false,true,true],false);}
    #[test]
    fn frames_only_the_new_host_got_reach_the_others(){crash_after_frames_reach([true,false,false],true);}
    #[test]
    fn frames_nobody_got_are_missed_by_nobody(){crash_after_frames_reach([false,false,false],true);}

    pub(super) fn same_frames(seats:&mut [Seat]){
        for seat in seats.iter_mut(){seat.hosting=false;}
        let players=seats.len();
        let mut last=(0,Instant::now());
        play(seats,players,30,"the frames settling",|s|{
            let top=s.iter().map(|p|p.frames).max().unwrap();
            if top!=last.0{last=(top,Instant::now());}
            s.iter().all(|p|p.frames==top)&&last.1.elapsed()>Duration::from_millis(400)
        });
        for seat in seats.iter(){assert_eq!(seat.digest,seats[0].digest,"player {} has other frames",seat.slot);}
    }
}
