#![cfg_attr(not(test), windows_subsystem = "windows")]
use eframe::egui::*;
use std::{
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
mod net;
mod ui;
mod win;
type Res<T> = Result<T, Box<dyn std::error::Error>>;
fn ms(x: u64) -> Duration {
    Duration::from_millis(x)
}
fn clean(s: &str) -> String {
    s.chars()
        .filter(|x| x.is_ascii_alphanumeric() || "-_".contains(*x))
        .take(30)
        .collect()
}
#[derive(Default)]
struct State {
    code: String,
    paired_at: Option<Instant>,
    peer_ready: bool,
    approved: bool,
    active: bool,
    visible: Option<Instant>,
    image: Option<ColorImage>,
    inputs: Vec<[u8; 5]>,
    socket: Option<TcpStream>,
    done: Option<String>,
}
struct Session {
    host: bool,
    ip: Ipv4Addr,
    stop: AtomicBool,
    state: Mutex<State>,
}
impl Session {
    fn end(&self) {
        self.stop.store(true, SeqCst);
        if let Some(s) = &self.state.lock().unwrap().socket {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
    fn check(&self) -> Res<()> {
        if self.stop.load(SeqCst) {
            return Err("Stopped".into());
        }
        Ok(())
    }
    fn start(ip: Ipv4Addr, incoming: Option<TcpStream>) -> Arc<Self> {
        let s = Arc::new(Self {
            ip,
            host: incoming.is_some(),
            stop: AtomicBool::new(false),
            state: Default::default(),
        });
        let t = s.clone();
        thread::spawn(move || {
            let result = t.run(incoming);
            let mut st = t.state.lock().unwrap();
            st.socket = None;
            st.done = Some(if t.stop.load(SeqCst) {
                "Session stopped.".into()
            } else {
                explain(t.ip, &st, result.err().as_deref())
            });
        });
        s
    }
    fn run(&self, incoming: Option<TcpStream>) -> Res<()> {
        let sock = match incoming {
            Some(s) => s,
            None => TcpStream::connect_timeout(&(self.ip, net::PORT).into(), ms(3500))?,
        };
        self.check()?;
        self.state.lock().unwrap().socket = Some(sock.try_clone()?);
        let mut link = net::Link::new(sock, self.host)?;
        {
            let mut st = self.state.lock().unwrap();
            st.code = link.code.clone();
            st.paired_at = Some(Instant::now());
        }
        self.pair(&mut link)?;
        if self.host {
            self.share(&mut link)
        } else {
            self.view(&mut link)
        }
    }
    fn pair(&self, l: &mut net::Link) -> Res<()> {
        let start = Instant::now();
        loop {
            self.check()?;
            if start.elapsed() > ms(60000) {
                return Err("Approval timed out".into());
            }
            let ok = self.state.lock().unwrap().approved;
            l.send(&[ok as u8])?;
            let answer = l.recv()?;
            self.state.lock().unwrap().peer_ready = answer == [1];
            match answer.as_slice() {
                [1] if ok => break,
                [0] | [1] => {}
                _ => return Err("Invalid confirmation".into()),
            }
            thread::sleep(ms(90))
        }
        self.check()?;
        self.state.lock().unwrap().active = true;
        Ok(())
    }
    fn share(&self, l: &mut net::Link) -> Res<()> {
        let mut held = win::Held::default();
        let mut last_check = Instant::now();
        loop {
            self.check()?;
            let visible = self.state.lock().unwrap().visible;
            match visible {
                None if last_check.elapsed() > ms(2500) => {
                    return Err("Sharing bar unavailable".into())
                }
                None => {
                    thread::sleep(ms(10));
                    continue;
                }
                Some(t) if t.elapsed() > ms(1500) => return Err("Sharing bar hidden".into()),
                _ => {}
            }
            if last_check.elapsed() > ms(2000) {
                if !net::allowed(self.ip, &net::interfaces()) {
                    return Err("Network changed".into());
                }
                last_check = Instant::now()
            }
            let start = Instant::now();
            let data = win::capture()?;
            self.check()?;
            l.send(&(data.len() as u32).to_be_bytes())?;
            l.send(&data)?;
            let cmd = l.recv()?;
            if cmd.first() != Some(&9) || cmd.len() > 2561 || (cmd.len() - 1) % 5 != 0 {
                return Err("Invalid controls".into());
            }
            for p in cmd[1..].chunks_exact(5) {
                self.check()?;
                held.apply(p)?
            }
            thread::sleep(ms(33).saturating_sub(start.elapsed()))
        }
    }
    fn view(&self, l: &mut net::Link) -> Res<()> {
        loop {
            self.check()?;
            let data = l.frame()?;
            let mut reply = vec![9];
            for p in self.state.lock().unwrap().inputs.drain(..) {
                reply.extend(p)
            }
            l.send(&reply)?;
            let image = decode(&data)?;
            self.state.lock().unwrap().image = Some(image);
        }
    }
}
fn explain(ip: Ipv4Addr, st: &State, error: Option<&(dyn std::error::Error + 'static)>) -> String {
    let io = error
        .and_then(|e| e.downcast_ref::<std::io::Error>())
        .map(|e| e.kind());
    if st.active {
        return if io.is_some() {
            format!(
                "Disconnected from {ip}. Check that both PCs are awake and on the same network."
            )
        } else {
            format!(
                "Session with {ip} ended. {}",
                error.map(|x| x.to_string()).unwrap_or_default()
            )
        };
    }
    if !st.code.is_empty() {
        if st.paired_at.is_some_and(|t| t.elapsed() >= ms(59000)) {
            return "Approval expired. Try again and confirm on both PCs within 60 seconds.".into();
        }
        return format!("Request to {ip} closed before both PCs approved. Try again and compare the new code on both screens.");
    }
    if st.socket.is_some() {
        format!("{ip} closed the secure connection before verification. Open HearthDesk 0.2.0 on both PCs and end any other session.")
    } else {
        format!("Could not reach {ip}. Open HearthDesk on that PC and check the address, home network and private firewall settings.")
    }
}
fn decode(data: &[u8]) -> Res<ColorImage> {
    use zune_jpeg::{
        zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
        JpegDecoder,
    };
    let mut dec = JpegDecoder::new_with_options(
        ZCursor::new(data),
        DecoderOptions::default()
            .set_max_width(1600)
            .set_max_height(1000)
            .jpeg_set_out_colorspace(ColorSpace::RGB),
    );
    dec.decode_headers()?;
    let info = dec.info().ok_or("Missing dimensions")?;
    let size = [info.width as usize, info.height as usize];
    let pixels = dec.decode()?;
    if pixels.len() != size[0] * size[1] * 3 {
        return Err("Bad image".into());
    }
    Ok(ColorImage::from_rgb(size, &pixels))
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([670., 556.])
            .with_min_inner_size([490., 420.])
            .with_icon(ui::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "HearthDesk",
        options,
        Box::new(|cc| Ok(Box::new(ui::Desk::new(&cc.egui_ctx)))),
    )
}
#[cfg(test)]
mod tests;
