//! A made-up network for tests: the players' packets go through memory, and what happens to each
//! one (lost, late, doubled, overtaken, cut short, damaged) is decided by a seed, so the nth packet
//! from one player to another always has the same luck. Everything above it is the real thing: the
//! encrypted connections, the host's and the guests' loops, the clocks.
use super::*;
use iroh::{EndpointId,SecretKey,TransportAddr};
use iroh_base::CustomAddr;
use iroh::endpoint::transports::{CustomEndpoint,CustomSender,CustomTransport,RecvInfo,Transmit};
use std::{collections::BinaryHeap,cmp::Reverse,io,sync::{Condvar,Mutex,Weak},task::{Context,Poll}};

const TRANSPORT:u64=0x7274_6436;
/// Packets waiting for one player: more are lost, as in a full router.
const QUEUE:usize=2048;

/// What the network does to packets: chances in a thousand, and the delay each way (at least, and up
/// to so much more: a later packet overtakes an earlier one).
#[derive(Clone,Copy,Default,Debug)]
pub(super) struct Weather{pub lost:u64,pub twice:u64,pub cut_short:u64,pub damaged:u64,pub delay:u64,pub jitter:u64}
/// A line that works.
pub(super) const CALM:Weather=Weather{lost:0,twice:0,cut_short:0,damaged:0,delay:0,jitter:0};
/// Bad Wi-Fi: 40 to 90 ms each way, one packet in thirty lost, some doubled, cut short or damaged.
pub(super) const ROUGH:Weather=Weather{lost:33,twice:30,cut_short:10,damaged:10,delay:20,jitter:50};
/// Barely a connection: one packet in eight lost and up to 300 ms late.
pub(super) const STORM:Weather=Weather{lost:125,twice:60,cut_short:30,damaged:30,delay:50,jitter:250};

struct Packet{from:EndpointId,to:EndpointId,data:Vec<u8>}
struct Inner{seed:u64,weather:Weather,
    /// Who has which address: the player's number (what their packets' luck goes by) and their inbox.
    ends:HashMap<EndpointId,(usize,channel::Sender<Packet>)>,
    /// Packets sent so far from one player to another.
    sent:HashMap<(usize,usize),u64>,
    /// Players whose network is out.
    out:Vec<usize>,
    /// The network in pieces: who is on the first one's side (packets between the sides are lost, each side is online).
    split:Option<Vec<usize>>,
    waiting:BinaryHeap<Reverse<(Instant,u64)>>,packets:HashMap<u64,Packet>,next:u64}
struct Shared{inner:Mutex<Inner>,due:Condvar}
#[derive(Clone)]
pub(super) struct Net(Arc<Shared>);
/// The networks' endpoints by address: a second endpoint of the same game (host_check) joins the same one.
static JOINED:Mutex<Vec<(EndpointId,Weak<Shared>,usize)>>=Mutex::new(Vec::new());

/// A well mixed number from three.
fn mix(a:u64,b:u64,c:u64)->u64{
    let mut x=a^b.wrapping_mul(0x9e37_79b9_7f4a_7c15)^c.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    for _ in 0..2{x^=x>>30;x=x.wrapping_mul(0xbf58_476d_1ce4_e5b9);x^=x>>27;x=x.wrapping_mul(0x94d0_49bb_1331_11eb);x^=x>>31;}
    x
}
impl Net{
    pub(super) fn new(seed:u64,weather:Weather)->Self{
        let shared=Arc::new(Shared{inner:Mutex::new(Inner{seed,weather,ends:HashMap::new(),sent:HashMap::new(),out:Vec::new(),split:None,waiting:BinaryHeap::new(),packets:HashMap::new(),next:0}),due:Condvar::new()});
        let weak=Arc::downgrade(&shared);
        std::thread::spawn(move||deliver(weak));
        Self(shared)
    }
    fn lock(&self)->std::sync::MutexGuard<'_,Inner>{self.0.inner.lock().unwrap_or_else(|e|e.into_inner())}
    pub(super) fn weather(&self,weather:Weather){self.lock().weather=weather;}
    /// Player `n`'s network goes out, or comes back.
    pub(super) fn out(&self,n:usize,out:bool){let mut i=self.lock();i.out.retain(|p|*p!=n);if out{i.out.push(n);}}
    /// Only `side` reach each other, and the others each other; None: all of them again.
    pub(super) fn split(&self,side:Option<&[usize]>){self.lock().split=side.map(<[usize]>::to_vec);}
    /// Options for player `n`, playing over this network.
    pub(super) fn options(&self,n:usize,name:&str)->Options{let mut o=super::tests::options(name);o.net=Some(Plug{net:self.clone(),player:n});o}
}
/// One player's place in a network (Options::net).
#[derive(Clone)]
pub(crate) struct Plug{net:Net,player:usize}
impl Plug{
    /// `builder`'s endpoint reaches others only over this network. `key`: its identity (a rejoin's), or a new one.
    pub(super) fn join(&self,builder:iroh::endpoint::Builder,key:Option<SecretKey>)->iroh::endpoint::Builder{
        let key=key.unwrap_or_else(SecretKey::generate);let id=key.public();
        let (tx,rx)=channel::channel(QUEUE);
        self.net.lock().ends.insert(id,(self.player,tx));
        let mut joined=JOINED.lock().unwrap_or_else(|e|e.into_inner());
        joined.retain(|(i,net,_)|*i!=id&&net.strong_count()>0);joined.push((id,Arc::downgrade(&self.net.0),self.player));
        builder.secret_key(key).clear_ip_transports().add_custom_transport(Arc::new(Socket{id,net:self.net.clone(),inbox:Mutex::new(Some(rx))}))
    }
    fn is_out(&self)->bool{self.net.lock().out.contains(&self.player)}
}
/// The network endpoint `id` is on, if it is on a made-up one.
fn plug_of(id:EndpointId)->Option<Plug>{
    JOINED.lock().unwrap_or_else(|e|e.into_inner()).iter().find(|(i,..)|*i==id).and_then(|(_,net,player)|Some(Plug{net:Net(net.upgrade()?),player:*player}))
}
/// host_check's fresh endpoint, on the same network as the match's own `id`, and whether that network is up
/// (what a relay's answer tells it).
pub(super) fn fresh(id:EndpointId,builder:iroh::endpoint::Builder)->(iroh::endpoint::Builder,bool){
    match plug_of(id){Some(plug)=>(plug.join(builder,None),!plug.is_out()),None=>(builder,true)}
}

/// Whether endpoint `id`'s network is up (own_network_out).
pub(super) fn is_up(id:EndpointId)->bool{plug_of(id).is_none_or(|p|!p.is_out())}

/// Hands packets over when their time comes, until the network is dropped.
fn deliver(shared:Weak<Shared>){
    while let Some(s)=shared.upgrade(){
        let mut i=s.inner.lock().unwrap_or_else(|e|e.into_inner());
        let now=Instant::now();
        while let Some(&Reverse((at,n)))=i.waiting.peek()&&at<=now{
            i.waiting.pop();
            let Some(packet)=i.packets.remove(&n) else{continue};
            // (A network that went out meanwhile loses what was on its way.)
            if [packet.from,packet.to].iter().any(|e|i.ends.get(e).is_some_and(|(p,_)|i.out.contains(p))){continue;}
            if let Some((_,inbox))=i.ends.get(&packet.to){let _=inbox.try_send(packet);}
        }
        let wait=i.waiting.peek().map_or(Duration::from_millis(50),|r|r.0.0.saturating_duration_since(now)).min(Duration::from_millis(50));
        drop(s.due.wait_timeout(i,wait).unwrap_or_else(|e|e.into_inner()));
    }
}
fn address(id:EndpointId)->CustomAddr{CustomAddr::from((TRANSPORT,&id.as_bytes()[..]))}
/// How endpoint `id` is found (tests::LOCAL).
pub(super) fn found_at(id:EndpointId)->Option<iroh::EndpointAddr>{plug_of(id).map(|_|iroh::EndpointAddr::from_parts(id,[TransportAddr::Custom(address(id))]))}

struct Socket{id:EndpointId,net:Net,inbox:Mutex<Option<channel::Receiver<Packet>>>}
struct Bound{id:EndpointId,net:Net,inbox:channel::Receiver<Packet>,addresses:n0_watcher::Watchable<Vec<CustomAddr>>}
struct Out{id:EndpointId,net:Net}
impl std::fmt::Debug for Socket{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("Socket")}}
impl std::fmt::Debug for Bound{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("Bound")}}
impl std::fmt::Debug for Out{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("Out")}}
impl CustomTransport for Socket{
    fn bind(&self)->io::Result<Box<dyn CustomEndpoint>>{
        let inbox=self.inbox.lock().unwrap_or_else(|e|e.into_inner()).take().ok_or_else(||io::Error::other("bound already"))?;
        Ok(Box::new(Bound{id:self.id,net:self.net.clone(),inbox,addresses:n0_watcher::Watchable::new(vec![address(self.id)])}))
    }
}
impl CustomSender for Out{
    fn is_valid_send_addr(&self,addr:&CustomAddr)->bool{addr.id()==TRANSPORT}
    fn poll_send(&self,_cx:&mut Context,dst:&CustomAddr,_src:Option<&CustomAddr>,transmit:&Transmit<'_>)->Poll<io::Result<()>>{
        let to=dst.data().try_into().ok().and_then(|b:&[u8;32]|EndpointId::from_bytes(b).ok()).ok_or_else(||io::Error::other("not an address here"))?;
        let mut guard=self.net.lock();let i=&mut *guard;
        for data in transmit.contents.chunks(transmit.segment_size.unwrap_or(transmit.contents.len()).max(1)){
            let (Some(&(a,_)),Some(&(b,_)))=(i.ends.get(&self.id),i.ends.get(&to)) else{continue};
            if i.out.contains(&a)||i.out.contains(&b)||i.split.as_ref().is_some_and(|s|s.contains(&a)!=s.contains(&b)){continue;}
            let n=i.sent.entry((a,b)).or_default();*n+=1;
            let link=mix(i.seed,a as u64+1,b as u64+1);let n= *n;let w=i.weather;
            // (One roll a question, all from the packet's number.)
            let roll=|question:u64|mix(link,n,question);
            if roll(1)%1000<w.lost{continue;}
            let mut data=data.to_vec();
            if roll(2)%1000<w.cut_short{data.truncate((roll(3)%data.len() as u64) as usize);}
            if roll(4)%1000<w.damaged&&!data.is_empty(){let at=(roll(5)%data.len() as u64) as usize;data[at]^=1<<(roll(6)%8);}
            let copies=if roll(7)%1000<w.twice{2}else{1};
            for copy in 0..copies{
                let late=w.delay+if w.jitter>0{roll(8+copy)%w.jitter}else{0};
                let id=i.next;i.next+=1;
                i.packets.insert(id,Packet{from:self.id,to,data:data.clone()});
                i.waiting.push(Reverse((Instant::now()+Duration::from_millis(late),id)));
            }
        }
        drop(guard);self.net.0.due.notify_one();
        Poll::Ready(Ok(()))
    }
}
impl CustomEndpoint for Bound{
    fn watch_local_addrs(&self)->n0_watcher::Direct<Vec<CustomAddr>>{self.addresses.watch()}
    fn create_sender(&self)->Arc<dyn CustomSender>{Arc::new(Out{id:self.id,net:self.net.clone()})}
    fn poll_recv(&mut self,cx:&mut Context,bufs:&mut [io::IoSliceMut<'_>],metas:&mut [noq_udp::RecvMeta],infos:&mut [RecvInfo])->Poll<io::Result<usize>>{
        let mut n=0;
        while n<bufs.len(){
            match self.inbox.poll_recv(cx){
                Poll::Ready(Some(p))=>{
                    // (Empty after being cut short, or too long for the buffer: nothing arrives.)
                    if p.data.is_empty()||p.data.len()>bufs[n].len(){continue;}
                    bufs[n][..p.data.len()].copy_from_slice(&p.data);
                    metas[n].len=p.data.len();metas[n].stride=p.data.len();
                    infos[n]=RecvInfo::new(address(p.from),Some(address(self.id)));n+=1;
                },
                // (Another endpoint took this address over: this one hears nothing more.)
                Poll::Ready(None)|Poll::Pending=>break,
            }
        }
        if n>0{Poll::Ready(Ok(n))}else{Poll::Pending}
    }
}
