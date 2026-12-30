// Independent, deliberately narrow relay using Cloudflare BoringTun (BSD-3-Clause).
// Only the owner's same-device developer connection; never a general IP router.
use boringtun::{noise::{Tunn,TunnResult}, x25519::{PublicKey,StaticSecret}};
use std::{net::{Ipv4Addr,SocketAddr,UdpSocket},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread::{self,JoinHandle},time::{Duration,Instant}};

const DEVICE:[u8;4]=[10,7,0,1];
const TUNNEL:[u8;4]=[10,7,1,1];
const PORT:u16=49152;
const UDP_PORT:u16=51821;
const MTU:usize=1280;
const NEGOTIATION_TIMEOUT:Duration=Duration::from_secs(30);
const ACTIVE_IDLE_TIMEOUT:Duration=Duration::from_secs(300);
struct Lease { port:u16, token:u64, client_port:Option<u16>, expires:Instant }
struct PortGate { active:bool, lease:Option<Lease> }
static PORT_GATE:Mutex<PortGate>=Mutex::new(PortGate{active:false,lease:None});
impl PortGate {
 fn expire(&mut self,now:Instant){if self.lease.as_ref().is_some_and(|l| now>=l.expires){self.lease=None;}}
 fn authorize(&mut self,port:u16,token:u64,open:bool,now:Instant)->bool{
  self.expire(now);
  if !open {if self.lease.as_ref().is_some_and(|l| l.port==port && l.token==token){self.lease=None;return true;}return false}
  if !self.active || token==0 || port<1024 || port==PORT || self.lease.is_some(){return false}
  self.lease=Some(Lease{port,token,client_port:None,expires:now+NEGOTIATION_TIMEOUT});true
 }
 fn permits(&mut self,source:u16,dest:u16,flags:u8,now:Instant)->bool{
  if source==PORT || dest==PORT{return true}
  self.expire(now);
  if !self.active{return false}
  let Some(l)=self.lease.as_mut() else{return false};
  if l.client_port.is_none() && dest==l.port && source!=l.port && source>=1024 && flags&0x12==0x02 {
   l.client_port=Some(source);
  }
  let allowed=l.client_port.is_some_and(|client|(source==client && dest==l.port)||(source==l.port && dest==client));
  if allowed {l.expires=now+ACTIVE_IDLE_TIMEOUT;}
  allowed
 }
}
/// Called by the app's authenticated DeviceHub native callback, never a network request.
/// One exact negotiated TCP flow, no range or additional destination.
#[unsafe(no_mangle)]
pub extern "C" fn skydive_wg_tunnel_port_guard(port:u16,token:u64,open:bool)->bool {
 PORT_GATE.lock().map(|mut gate|gate.authorize(port,token,open,Instant::now())).unwrap_or(false)
}
fn sum16(bytes:&[u8])->u16 {
 let mut n:u32=0;
 for chunk in bytes.chunks(2) {n+=u16::from_be_bytes([chunk[0],*chunk.get(1).unwrap_or(&0)]) as u32;}
 while n>>16!=0 {n=(n&0xffff)+(n>>16);}
 n as u16
}
fn tcp_checksum(packet:&[u8])->u16 {
 let tcp=&packet[20..];let mut pseudo=Vec::with_capacity(12+tcp.len());
 pseudo.extend_from_slice(&packet[12..20]);pseudo.extend_from_slice(&[0,6]);pseudo.extend_from_slice(&(tcp.len() as u16).to_be_bytes());pseudo.extend_from_slice(tcp);
 sum16(&pseudo)
}
/// Accept only complete, unfragmented IPv4 TCP packets for the exact phone peer.
/// Swapping the IPv4 addresses preserves both IP and TCP checksum sums.
fn reflect(packet:&[u8])->Option<Vec<u8>> {
 let mut gate=PORT_GATE.lock().ok()?;
 reflect_with_gate(packet,&mut gate,Instant::now())
}
fn reflect_with_gate(packet:&[u8],gate:&mut PortGate,now:Instant)->Option<Vec<u8>> {
 if packet.len()<40 || packet.len()>MTU || packet[0]!=0x45 || packet[9]!=6 {return None}
 if u16::from_be_bytes([packet[2],packet[3]]) as usize!=packet.len() || u16::from_be_bytes([packet[6],packet[7]])&0xbfff!=0 {return None}
 if packet[12..16]!=TUNNEL || packet[16..20]!=DEVICE {return None}
 let source=u16::from_be_bytes([packet[20],packet[21]]);let target=u16::from_be_bytes([packet[22],packet[23]]);
 if source==0||target==0{return None}
 let tcp_header=(packet[32]>>4) as usize*4;
 if tcp_header<20||20+tcp_header>packet.len()||sum16(&packet[..20])!=0xffff||tcp_checksum(packet)!=0xffff{return None}
 if !gate.permits(source,target,packet[33],now){return None}
 let mut out=packet.to_vec();out[12..16].copy_from_slice(&DEVICE);out[16..20].copy_from_slice(&TUNNEL);Some(out)
}
struct Relay { stop:Arc<AtomicBool>, alive:Arc<AtomicBool>, worker:Option<JoinHandle<()>> }
impl Drop for Relay {fn drop(&mut self){self.stop.store(true,Ordering::Release);if let Some(worker)=self.worker.take(){let _=worker.join();}}}
fn send_result(socket:&UdpSocket,addr:SocketAddr,result:TunnResult<'_>){
 if let TunnResult::WriteToNetwork(bytes)=result {let _=socket.send_to(bytes,addr);}
}
fn run(socket:UdpSocket,mut wg:Tunn,stop:Arc<AtomicBool>,alive:Arc<AtomicBool>){
 let mut input=[0u8;4096];let mut output=[0u8;4096];let mut output2=[0u8;4096];let mut peer=None;let mut last_activity=Instant::now();
 while !stop.load(Ordering::Acquire) && last_activity.elapsed()<Duration::from_secs(300){
  match socket.recv_from(&mut input) {
   Ok((n,addr)) if addr.ip()==Ipv4Addr::LOCALHOST && n>0 && n<=2048=>{
    // Every encrypted datagram is processed only by the authenticated WireGuard library.
    match wg.decapsulate(Some(addr.ip()),&input[..n],&mut output){
     TunnResult::WriteToNetwork(packet)=>{let _=socket.send_to(packet,addr);},
     TunnResult::WriteToTunnelV4(packet,_)=>{if let Some(response)=reflect(packet){last_activity=Instant::now();peer=Some(addr);send_result(&socket,addr,wg.encapsulate(&response,&mut output2));}},
     _=>{}
    }
    for _ in 0..4{match wg.decapsulate(None,&[],&mut output){TunnResult::WriteToNetwork(bytes)=>{let _=socket.send_to(bytes,addr);},_=>break}}
   }
   _=>{}
  }
  if let Some(addr)=peer{send_result(&socket,addr,wg.update_timers(&mut output));}
 }
 if let Ok(mut g)=PORT_GATE.lock(){g.active=false;g.lease=None;}
 alive.store(false,Ordering::Release);
}
fn start(server_private:[u8;32], client_public:[u8;32], port:u16)->std::io::Result<Relay>{
 let socket=UdpSocket::bind((Ipv4Addr::LOCALHOST,port))?;
 socket.set_read_timeout(Some(Duration::from_millis(100)))?;
 let stop=Arc::new(AtomicBool::new(false));let signal=stop.clone();let alive=Arc::new(AtomicBool::new(true));let running=alive.clone();
 let wg=Tunn::new(StaticSecret::from(server_private),PublicKey::from(client_public),None,None,1,None);
 {let mut g=PORT_GATE.lock().map_err(|_|std::io::Error::other("relay gate unavailable"))?;
  if g.active{return Err(std::io::Error::new(std::io::ErrorKind::AddrInUse,"relay already active"))}g.active=true;g.lease=None;}
 let worker=match thread::Builder::new().name("skydive-local-wg".into()).spawn(move||run(socket,wg,signal,running)){
  Ok(w)=>w,Err(e)=>{if let Ok(mut g)=PORT_GATE.lock(){g.active=false;g.lease=None;}return Err(e)}
 };
 Ok(Relay{stop,alive,worker:Some(worker)})
}
/// SAFETY: caller supplies two readable 32-byte key buffers; return owns a handle.
/// Keys never written to disk or logged by this crate.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skydive_wg_start(server_private:*const u8,client_public:*const u8)->*mut std::ffi::c_void {
 if server_private.is_null()||client_public.is_null(){return std::ptr::null_mut()}
 let mut a=[0u8;32];let mut b=[0u8;32];
 unsafe {std::ptr::copy_nonoverlapping(server_private,a.as_mut_ptr(),32);std::ptr::copy_nonoverlapping(client_public,b.as_mut_ptr(),32);}
 if a==[0;32]||b==[0;32]{return std::ptr::null_mut()}
 match start(a,b,UDP_PORT){Ok(relay)=>Box::into_raw(Box::new(relay)).cast(),Err(_)=>std::ptr::null_mut()}
}
/// SAFETY: handle is a live pointer returned by start; caller serializes access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skydive_wg_running(handle:*const std::ffi::c_void)->bool{!handle.is_null()&&unsafe{(*handle.cast::<Relay>()).alive.load(Ordering::Acquire)}}
/// SAFETY: handle is one unique live pointer returned by start. NULL is ignored.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skydive_wg_stop(handle:*mut std::ffi::c_void){if !handle.is_null(){unsafe{drop(Box::from_raw(handle.cast::<Relay>()));}}}

#[cfg(test)]
mod tests {
 use super::*;
 fn packet(source:u16,dest:u16)->Vec<u8>{
  let mut p=vec![0u8;40];p[0]=0x45;p[2..4].copy_from_slice(&40u16.to_be_bytes());p[8]=64;p[9]=6;p[12..16].copy_from_slice(&TUNNEL);p[16..20].copy_from_slice(&DEVICE);
  p[20..22].copy_from_slice(&source.to_be_bytes());p[22..24].copy_from_slice(&dest.to_be_bytes());p[32]=0x50;p[33]=2;p[34..36].copy_from_slice(&1024u16.to_be_bytes());
  let checksum=!sum16(&p[..20]);p[10..12].copy_from_slice(&checksum.to_be_bytes());let checksum=!tcp_checksum(&p);p[36..38].copy_from_slice(&checksum.to_be_bytes());p
 }
 #[test]fn only_fixed_pair_and_developer_port(){
  for p in [packet(50000,PORT),packet(PORT,50000)]{let result=reflect(&p).unwrap();assert_eq!(result[12..16],DEVICE);assert_eq!(result[16..20],TUNNEL);assert_eq!(sum16(&result[..20]),0xffff);assert_eq!(tcp_checksum(&result),0xffff);}
  assert!(reflect(&packet(50000,443)).is_none());let mut p=packet(50000,PORT);p[16]=8;assert!(reflect(&p).is_none());p=packet(50000,PORT);p[9]=17;assert!(reflect(&p).is_none());p=packet(50000,PORT);p[6]=0x20;assert!(reflect(&p).is_none());p=packet(50000,PORT);p[36]^=1;assert!(reflect(&p).is_none());assert!(reflect(&[0x60;40]).is_none());
 }
 #[test]fn negotiated_port_is_one_authenticated_expiring_flow(){
  let now=Instant::now();let mut gate=PortGate{active:true,lease:None};let p=55123;let c=55555;
  assert!(reflect_with_gate(&packet(c,p),&mut gate,now).is_none());
  assert!(!gate.authorize(443,1,true,now));assert!(!gate.authorize(PORT,1,true,now));assert!(!gate.authorize(p,0,true,now));
  assert!(gate.authorize(p,1,true,now));assert!(!gate.authorize(p+1,2,true,now));
  assert!(reflect_with_gate(&packet(p,443),&mut gate,now).is_none());
  assert!(reflect_with_gate(&packet(c,p),&mut gate,now).is_some());
  assert!(reflect_with_gate(&packet(p,c),&mut gate,now).is_some());
  assert!(reflect_with_gate(&packet(c+1,p),&mut gate,now).is_none());
  assert!(reflect_with_gate(&packet(p,c+1),&mut gate,now).is_none());
  assert!(reflect_with_gate(&packet(c,p+1),&mut gate,now).is_none());
  assert!(!gate.authorize(p,2,false,now));assert!(gate.authorize(p,1,false,now));
  assert!(reflect_with_gate(&packet(c,p),&mut gate,now).is_none());
  assert!(gate.authorize(p,2,true,now));assert!(reflect_with_gate(&packet(c,p),&mut gate,now+NEGOTIATION_TIMEOUT).is_none());
  assert!(gate.authorize(p,3,true,now+NEGOTIATION_TIMEOUT));
  let later=now+NEGOTIATION_TIMEOUT;assert!(reflect_with_gate(&packet(c,p),&mut gate,later).is_some());
  assert!(reflect_with_gate(&packet(c,p),&mut gate,later+ACTIVE_IDLE_TIMEOUT).is_none());
  gate.active=false;assert!(!gate.authorize(p,4,true,later+ACTIVE_IDLE_TIMEOUT));
 }
 #[test]fn authenticated_real_wireguard_peer_reflects_over_local_udp(){
  // Synthetic test keys only, never shipped as configuration.
  let a=StaticSecret::from([17;32]);let b=StaticSecret::from([31;32]);let ap=PublicKey::from(&a);let bp=PublicKey::from(&b);
  let probe=UdpSocket::bind((Ipv4Addr::LOCALHOST,0)).unwrap();let port=probe.local_addr().unwrap().port();drop(probe);
  let relay=start(a.to_bytes(),bp.to_bytes(),port).unwrap();
  let socket=UdpSocket::bind((Ipv4Addr::LOCALHOST,0)).unwrap();socket.connect((Ipv4Addr::LOCALHOST,port)).unwrap();socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
  let mut client=Tunn::new(b,ap,None,None,2,None);let mut buf=[0u8;4096];let mut incoming=[0u8;4096];let mut encrypted=Vec::new();
  let original=packet(50000,PORT);
  if let TunnResult::WriteToNetwork(p)=client.encapsulate(&original,&mut buf){socket.send(p).unwrap();}else{panic!("handshake not initiated")}
  let mut reflected=false;
  for _ in 0..8{
   let n=socket.recv(&mut incoming).unwrap();
   match client.decapsulate(Some(Ipv4Addr::LOCALHOST.into()),&incoming[..n],&mut buf){
    TunnResult::WriteToNetwork(p)=>{socket.send(p).unwrap();},
    TunnResult::WriteToTunnelV4(p,_)=>{assert_eq!(p,reflect(&original).unwrap());reflected=true;break;},
    _=>{}
   }
   for _ in 0..4 {match client.decapsulate(None,&[],&mut buf){TunnResult::WriteToNetwork(p)=>{encrypted.clear();encrypted.extend_from_slice(p);socket.send(&encrypted).unwrap();},_=>break}}
  }
  assert!(reflected);
  // A correctly encrypted packet outside the fixed developer port must be dropped.
  socket.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
  if let TunnResult::WriteToNetwork(p)=client.encapsulate(&packet(50000,443),&mut buf){socket.send(p).unwrap();}else{panic!("traffic not encrypted")}
  match socket.recv(&mut incoming) {
   Err(e)=>assert!(matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut)),
   Ok(n)=>assert!(!matches!(client.decapsulate(Some(Ipv4Addr::LOCALHOST.into()),&incoming[..n],&mut buf),TunnResult::WriteToTunnelV4(..)|TunnResult::WriteToTunnelV6(..)))
  }
  // The exact dynamically negotiated port is usable only with a live in-process lease.
  let dynamic=55123;let client_port=55555;let token=91;
  assert!(skydive_wg_tunnel_port_guard(dynamic,token,true));
  let data=packet(client_port,dynamic);
  if let TunnResult::WriteToNetwork(p)=client.encapsulate(&data,&mut buf){socket.send(p).unwrap();}else{panic!("dynamic traffic not encrypted")}
  let n=socket.recv(&mut incoming).unwrap();
  match client.decapsulate(Some(Ipv4Addr::LOCALHOST.into()),&incoming[..n],&mut buf){
   TunnResult::WriteToTunnelV4(p,_)=>{assert_eq!(p,reflect(&data).unwrap());},_=>panic!("authorized dynamic traffic not reflected")
  }
  assert!(skydive_wg_tunnel_port_guard(dynamic,token,false));
  assert!(reflect(&data).is_none());
  // A different private key must not get an authenticated response/session.
  let mut outsider=Tunn::new(StaticSecret::from([59;32]),ap,None,None,3,None);
  if let TunnResult::WriteToNetwork(p)=outsider.encapsulate(&original,&mut buf){socket.send(p).unwrap();}else{panic!("outsider handshake not initiated")}
  match socket.recv(&mut incoming) {
   Err(e)=>assert!(matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut)),
   Ok(n)=>assert!(!matches!(outsider.decapsulate(Some(Ipv4Addr::LOCALHOST.into()),&incoming[..n],&mut buf),TunnResult::WriteToTunnelV4(..)|TunnResult::WriteToTunnelV6(..)|TunnResult::WriteToNetwork(..)))
  }
  assert!(start(a.to_bytes(),bp.to_bytes(),port).is_err()); // one listener only
  drop(relay);
  assert!(UdpSocket::bind((Ipv4Addr::LOCALHOST,port)).is_ok());
 }
}
