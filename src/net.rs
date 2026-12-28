use super::*;
use if_addrs::{IfAddr, Ifv4Addr};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::*,
};
pub const PORT: u16 = 48572;
pub fn interfaces() -> Vec<Ifv4Addr> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.addr {
            IfAddr::V4(v) if v.ip.is_private() => Some(v),
            _ => None,
        })
        .collect()
}
pub fn allowed(ip: Ipv4Addr, ls: &[Ifv4Addr]) -> bool {
    ip.is_private()
        && !ls.iter().any(|v| v.ip == ip)
        && ls.iter().any(|v| {
            let mask = u32::from(v.netmask);
            mask != 0
                && (u32::from(v.ip) ^ u32::from(ip)) & mask == 0
                && Some(ip) != v.broadcast
                && u32::from(ip) & !mask != 0
        })
}
pub type List = Arc<Mutex<BTreeMap<Ipv4Addr, (String, Instant)>>>;
pub fn discover(list: List, name: String) -> std::io::Result<()> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT))?;
    s.set_broadcast(true)?;
    s.set_ttl(1)?;
    s.set_read_timeout(Some(ms(400)))?;
    thread::spawn(move || {
        let mut next = Instant::now();
        let mut ls = vec![];
        let mut b = [0; 128];
        loop {
            if Instant::now() >= next {
                ls = interfaces();
                for v in &ls {
                    if let Some(dst) = v.broadcast {
                        if dst.is_private() {
                            let _ =
                                s.send_to(format!("HearthDesk3 {name}").as_bytes(), (dst, PORT));
                        }
                    }
                }
                list.lock()
                    .unwrap()
                    .retain(|_, (_, t)| t.elapsed() < ms(7500));
                next = Instant::now() + ms(2000);
            }
            if let Ok((n, SocketAddr::V4(a))) = s.recv_from(&mut b) {
                if allowed(*a.ip(), &ls) {
                    if let Some(label) = std::str::from_utf8(&b[..n])
                        .ok()
                        .and_then(|x| x.strip_prefix("HearthDesk3 "))
                    {
                        let mut l = list.lock().unwrap();
                        if l.len() < 128 {
                            l.insert(*a.ip(), (clean(label), Instant::now()));
                        }
                    }
                }
            }
        }
    });
    Ok(())
}
fn send_raw(s: &mut TcpStream, b: &[u8]) -> Res<()> {
    s.write_all(&(b.len() as u16).to_be_bytes())?;
    s.write_all(b)?;
    Ok(())
}
fn read_raw(s: &mut TcpStream) -> Res<Vec<u8>> {
    let mut h = [0; 2];
    s.read_exact(&mut h)?;
    let mut b = vec![0; u16::from_be_bytes(h) as usize];
    s.read_exact(&mut b)?;
    Ok(b)
}
pub struct Link {
    pub socket: TcpStream,
    state: Arc<Mutex<snow::TransportState>>,
    pub code: String,
}
impl Link {
    pub fn new(mut socket: TcpStream, host: bool) -> Res<Self> {
        // A Windows accept can inherit FIONBIO from the polling listener.
        // Exact frame reads must wait for the entire record, including delayed segments.
        socket.set_nonblocking(false)?;
        socket.set_nodelay(true)?;
        socket.set_read_timeout(Some(ms(4000)))?;
        socket.set_write_timeout(Some(ms(3000)))?;
        let b = snow::Builder::new("Noise_XX_25519_ChaChaPoly_BLAKE2s".parse()?);
        let k = b.generate_keypair()?;
        let b = b.local_private_key(&k.private)?.prologue(b"HearthDesk 3")?;
        let mut h = if host {
            b.build_responder()?
        } else {
            b.build_initiator()?
        };
        let mut buf = [0; 65535];
        while !h.is_handshake_finished() {
            if h.is_my_turn() {
                let n = h.write_message(&[], &mut buf)?;
                send_raw(&mut socket, &buf[..n])?
            } else if h.read_message(&read_raw(&mut socket)?, &mut buf)? != 0 {
                return Err("Unexpected handshake data".into());
            }
        }
        let code = h.get_handshake_hash()[..10]
            .chunks(2)
            .map(|p| format!("{:02X}{:02X}", p[0], p[1]))
            .collect::<Vec<_>>()
            .join(" ");
        Ok(Self {
            socket,
            state: Arc::new(Mutex::new(h.into_transport_mode()?)),
            code,
        })
    }
    pub fn fork(&self) -> Res<Self> {
        Ok(Self {
            socket: self.socket.try_clone()?,
            code: self.code.clone(),
            state: self.state.clone(),
        })
    }
    pub fn send(&mut self, b: &[u8]) -> Res<()> {
        let mut out = [0; 65537];
        for part in b.chunks(60000) {
            let n = self
                .state
                .lock()
                .unwrap()
                .write_message(part, &mut out[2..])?;
            out[..2].copy_from_slice(&(n as u16).to_be_bytes());
            self.socket.write_all(&out[..2 + n])?
        }
        Ok(())
    }
    pub fn recv(&mut self) -> Res<Vec<u8>> {
        let b = read_raw(&mut self.socket)?;
        let mut out = vec![0; b.len()];
        let n = self.state.lock().unwrap().read_message(&b, &mut out)?;
        out.truncate(n);
        Ok(out)
    }
    pub fn frame(&mut self) -> Res<Vec<u8>> {
        let n =
            u32::from_be_bytes(self.recv()?.try_into().map_err(|_| "Bad frame length")?) as usize;
        if !(1..=40000000).contains(&n) {
            return Err("Invalid image size".into());
        }
        let mut data = Vec::with_capacity(n);
        while data.len() < n {
            let p = self.recv()?;
            if p.len() != (n - data.len()).min(60000) {
                return Err("Incomplete image".into());
            }
            data.extend(p)
        }
        Ok(data)
    }
}
