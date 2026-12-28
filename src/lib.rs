use egui::*;
use std::{
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
mod access;
mod codec;
// Real cursor coordinates are strictly below 65535 on both axes.
// Older 0.4 viewers render these status markers at the edge of the screen.
const CAPTURE_PAUSED: [u8; 4] = [255, 255, 255, 253];
const INPUT_BLOCKED: [u8; 4] = [255, 255, 255, 254];
#[cfg(windows)]
mod dx;
#[cfg(any(target_os = "ios", target_os = "android"))]
mod mobile;
mod net;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
mod ui;
#[cfg(windows)]
mod win;
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[path = "unix.rs"]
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
    untrusted: Option<access::Key>,
    denied: bool,
    view_only: bool,
    active: bool,
    visible: Option<Instant>,
    image: Option<codec::Updates>,
    cursor: [u8; 4],
    stats: String,
    input_worker: Option<thread::Thread>,
    repaint: Option<Context>,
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
            st.done = Some(if t.stop.load(SeqCst) {
                "Session stopped.".into()
            } else {
                explain(t.ip, &st, result.err().as_deref())
            });
            st.socket = None;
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
        self.pair(&mut link)?;
        if self.host {
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            return self.share(&mut link);
            #[cfg(any(target_os = "ios", target_os = "android"))]
            return Err("Viewer only".into());
        } else {
            self.view(&mut link)
        }
    }
    fn pair(&self, l: &mut net::Link) -> Res<()> {
        self.check()?;
        if self.host {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            return Err("Viewer only".into());
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                let only = match l.recv()?.as_slice() {
                    [1] => false,
                    [2] => true,
                    _ => return Err("Invalid device role".into()),
                };
                let allowed = access::permitted(&access::root()?, &l.peer, only);
                {
                    let mut st = self.state.lock().unwrap();
                    st.view_only = only;
                    if !allowed {
                        st.untrusted = Some(l.peer);
                    }
                }
                l.send(&[allowed as u8])?;
                if !allowed {
                    return Err("Unlinked device".into());
                }
            }
        } else {
            l.send(&[if cfg!(any(target_os = "ios", target_os = "android")) {
                2
            } else {
                1
            }])?;
            if l.recv()?.as_slice() != [1] {
                self.state.lock().unwrap().denied = true;
                return Err("Device not linked".into());
            }
        }
        self.check()?;
        self.state.lock().unwrap().active = true;
        Ok(())
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    #[allow(deprecated)]
    fn share(&self, l: &mut net::Link) -> Res<()> {
        let view_only = self.state.lock().unwrap().view_only;
        let mut rx = l.fork()?;
        let pending = std::sync::atomic::AtomicUsize::new(0);
        let closed = AtomicBool::new(false);
        let wake = thread::current();
        let recovering = AtomicBool::new(false);
        let blocked = AtomicBool::new(false);
        let mut control = || -> Res<()> {
            let mut held = win::Held::default();
            loop {
                let cmd = rx.recv()?;
                self.check()?;
                if cmd.first() != Some(&9)
                    || cmd.len() < 2
                    || cmd.len() > 2562
                    || (cmd.len() - 2) % 5 != 0
                {
                    return Err("Invalid controls".into());
                }
                let suspended = recovering.load(SeqCst);
                if suspended {
                    held.apply(&[5, 0, 0, 0, 0])?;
                }
                if cmd[1] > 0 {
                    pending
                        .fetch_update(SeqCst, SeqCst, |n| n.checked_sub(cmd[1] as usize))
                        .map_err(|_| "Invalid frame acknowledgement")?;
                    wake.unpark();
                }
                if cmd.len() > 2 {
                    if view_only {
                        return Err("View-only session".into());
                    }
                    if !self
                        .state
                        .lock()
                        .unwrap()
                        .visible
                        .is_some_and(|t| t.elapsed() < ms(1500))
                    {
                        return Err("Sharing bar unavailable".into());
                    }
                    for p in cmd[2..].chunks_exact(5) {
                        self.check()?;
                        if suspended || recovering.load(SeqCst) {
                            break;
                        }
                        held.apply(p)?;
                        #[cfg(windows)]
                        blocked.store(held.blocked, SeqCst);
                    }
                }
            }
        };
        let abort = l.socket.try_clone()?;
        thread::scope(|scope| {
            scope.spawn(|| {
                let _ = control();
                closed.store(true, SeqCst);
                let _ = abort.shutdown(Shutdown::Both);
                wake.unpark();
            });
            let result = (|| -> Res<()> {
                let mut last_check = Instant::now();
                let mut enc = codec::Encoder::default();
                let mut capture = None;
                let mut rate = codec::Rate::default();
                let mut next = Instant::now();
                let mut last = Instant::now();
                let mut cursor = None;
                let mut waiting_since = None;
                let mut interrupted = None;
                let mut wait_for_refresh = false;
                loop {
                    self.check()?;
                    if closed.load(SeqCst) {
                        return Err("Viewer disconnected".into());
                    }
                    let visible = self.state.lock().unwrap().visible;
                    match visible {
                        None if last_check.elapsed() > ms(3500) => {
                            return Err("Sharing bar unavailable".into())
                        }
                        None => {
                            thread::sleep(ms(8));
                            continue;
                        }
                        Some(t) if t.elapsed() > ms(1500) => {
                            return Err("Sharing bar hidden".into())
                        }
                        _ => (),
                    }
                    if last_check.elapsed() > ms(2000) {
                        if !net::allowed(self.ip, &net::interfaces()) {
                            return Err("Network changed".into());
                        }
                        last_check = Instant::now()
                    }
                    if Instant::now() < next {
                        thread::park_timeout(next.saturating_duration_since(Instant::now()));
                        continue;
                    }
                    if wait_for_refresh && pending.load(SeqCst) == 0 {
                        recovering.store(false, SeqCst);
                        wait_for_refresh = false;
                    }
                    if wait_for_refresh || pending.load(SeqCst) >= 2 {
                        let wait = waiting_since.get_or_insert_with(Instant::now);
                        if wait.elapsed() > ms(4000) {
                            return Err("Viewer stopped acknowledging frames".into());
                        }
                        thread::park_timeout(ms(8));
                        continue;
                    }
                    let now = Instant::now();
                    let budget_start = waiting_since.take().unwrap_or(now);
                    next = (next + Duration::from_micros(16667)).max(now + ms(1));
                    let read = capture.get_or_insert_with(win::Capture::new).read();
                    let (frame, pos) = match read {
                        Err(e) if cfg!(windows) => {
                            if interrupted.get_or_insert(now).elapsed() > ms(45000) {
                                return Err(e);
                            }
                            recovering.store(true, SeqCst);
                            capture = None;
                            next = Instant::now() + ms(250);
                            (
                                Some(codec::Screen {
                                    size: [1, 1],
                                    bgra: vec![0, 0, 0, 255],
                                }),
                                CAPTURE_PAUSED,
                            )
                        }
                        Err(e) => return Err(e),
                        Ok(frame) => {
                            if interrupted.is_some() {
                                if frame.is_none() {
                                    continue;
                                }
                                interrupted = None;
                                wait_for_refresh = true;
                                enc = codec::Encoder::default();
                            }
                            (
                                frame,
                                if blocked.load(SeqCst) {
                                    INPUT_BLOCKED
                                } else {
                                    win::cursor()
                                },
                            )
                        }
                    };
                    let mut data = enc.encode(frame.as_ref(), rate.quality())?;
                    if data.len() == 4 && cursor == Some(pos) && last.elapsed() < ms(400) {
                        continue;
                    }
                    cursor = Some(pos);
                    data.extend(pos);
                    self.check()?;
                    pending.fetch_add(1, SeqCst);
                    l.send(&(data.len() as u32).to_be_bytes())?;
                    l.send(&data)?;
                    last = Instant::now();
                    if data.len() > 8 {
                        rate.sample(budget_start.elapsed())
                    }
                }
            })();
            let _ = l.socket.shutdown(Shutdown::Both);
            result
        })
    }
    fn view(&self, l: &mut net::Link) -> Res<()> {
        let mut tx = l.fork()?;
        let closed = AtomicBool::new(false);
        let acks = std::sync::atomic::AtomicU8::new(0);
        let abort = l.socket.try_clone()?;
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let mut last = Instant::now();
                while !closed.load(SeqCst) && !self.stop.load(SeqCst) {
                    let mut events = vec![9, acks.swap(0, SeqCst)];
                    for p in self.state.lock().unwrap().inputs.drain(..) {
                        events.extend(p)
                    }
                    if events.len() > 2 || events[1] > 0 || last.elapsed() >= ms(350) {
                        if tx.send(&events).is_err() {
                            break;
                        }
                        last = Instant::now()
                    }
                    thread::park_timeout(ms(100));
                }
                let _ = abort.shutdown(Shutdown::Both);
            });
            self.state.lock().unwrap().input_worker = Some(worker.thread().clone());
            let result = (|| -> Res<()> {
                let mut size = [0, 0];
                let mut frames = 0;
                let mut bytes = 0;
                let mut start = Instant::now();
                loop {
                    self.check()?;
                    let data = l.frame()?;
                    if data.len() < 8 {
                        return Err("Incomplete frame".into());
                    }
                    let (packet, cursor) = data.split_at(data.len() - 4);
                    let update = codec::unpack(packet, size)?;
                    size = update.size;
                    if !update.patches.is_empty() {
                        frames += 1
                    }
                    bytes += data.len();
                    let mut st = self.state.lock().unwrap();
                    st.cursor = cursor.try_into()?;
                    if st.cursor == CAPTURE_PAUSED {
                        st.inputs.clear();
                    }
                    if !update.patches.is_empty() {
                        st.image.get_or_insert_with(Default::default).merge(update)
                    }
                    if start.elapsed() >= ms(1000) {
                        let secs = start.elapsed().as_secs_f32();
                        st.stats = format!(
                            "{:.0} fps  ·  {:.1} Mb/s",
                            frames as f32 / secs,
                            bytes as f32 * 0.000008 / secs
                        );
                        frames = 0;
                        bytes = 0;
                        start = Instant::now()
                    }
                    let repaint = st.repaint.clone();
                    drop(st);
                    acks.fetch_add(1, SeqCst);
                    worker.thread().unpark();
                    if let Some(c) = repaint {
                        c.request_repaint()
                    }
                }
            })();
            closed.store(true, SeqCst);
            worker.thread().unpark();
            let _ = l.socket.shutdown(Shutdown::Both);
            result
        })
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
    if st.untrusted.is_some() {
        return String::new();
    }
    if st.denied {
        return format!("First connection to {ip}. On that computer, open Trusted devices and link this device. Then connect again.");
    }
    if st.socket.is_some() {
        format!("{ip} closed the secure connection during setup. Open HearthDesk 0.4.x on both PCs and end any other session.")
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
            .set_max_width(codec::TILE)
            .set_max_height(codec::TILE)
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
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn desktop() -> eframe::Result {
    init_pool();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([720., 564.])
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
fn init_pool() {
    let _ = rayon::ThreadPoolBuilder::new()
        .num_threads(
            thread::available_parallelism()
                .map_or(2, usize::from)
                .min(8),
        )
        .build_global();
}
#[cfg(all(test, windows))]
mod tests;
