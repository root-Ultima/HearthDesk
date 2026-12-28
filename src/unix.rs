use super::*;
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key as K, Keyboard, Mouse, Settings};
pub fn escape() -> bool {
    false
}
pub fn startup() -> bool {
    false
}
pub fn change(_: bool) -> Res<()> {
    Err("Startup is available on Windows only".into())
}
static CURSOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
pub fn cursor() -> [u8; 4] {
    CURSOR.load(SeqCst).to_be_bytes()
}
fn position(x: i32, y: i32, w: i32, h: i32) {
    if x >= 0 && x < w && y >= 0 && y < h {
        CURSOR.store(
            ((x as u32 * 65535 / w as u32) << 16) | (y as u32 * 65535 / h as u32),
            SeqCst,
        )
    } else {
        CURSOR.store(u32::MAX, SeqCst)
    }
}
#[cfg(target_os = "macos")]
pub struct Capture;
#[cfg(target_os = "macos")]
impl Capture {
    pub fn new() -> Self {
        Self
    }
    pub fn read(&mut self) -> Res<Option<codec::Screen>> {
        use core_graphics::{
            display::CGDisplay,
            event::CGEvent,
            event_source::{CGEventSource, CGEventSourceStateID},
        };
        let display = CGDisplay::main();
        let img = display
            .image()
            .ok_or("Allow Screen Recording in System Settings, then restart HearthDesk.")?;
        let [w, h] = [img.width(), img.height()];
        if img.bits_per_pixel() != 32 || !codec::valid([w, h]) {
            return Err("Use a 32-bit display up to 4096 × 2160".into());
        }
        let mut bgra = Vec::with_capacity(w * h * 4);
        let data = img.data();
        for row in data.bytes().chunks_exact(img.bytes_per_row()).take(h) {
            bgra.extend_from_slice(row.get(..w * 4).ok_or("Unsupported pixel format")?);
        }
        if let Ok(ev) =
            CGEventSource::new(CGEventSourceStateID::CombinedSessionState).and_then(CGEvent::new)
        {
            let p = ev.location();
            let d = display.bounds();
            position(
                p.x as i32,
                p.y as i32,
                d.size.width as i32,
                d.size.height as i32,
            )
        }
        Ok(Some(codec::Screen { size: [w, h], bgra }))
    }
}
#[cfg(target_os = "linux")]
pub struct Capture(Option<(x11rb::rust_connection::RustConnection, usize)>);
#[cfg(target_os = "linux")]
impl Capture {
    pub fn new() -> Self {
        Self(x11rb::connect(None).ok())
    }
    pub fn read(&mut self) -> Res<Option<codec::Screen>> {
        use x11rb::{
            connection::Connection,
            protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder},
        };
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return Err("Hosting requires an X11 session".into());
        }
        let (conn, n) = self.0.as_ref().ok_or("X11 unavailable")?;
        let root = &conn.setup().roots[*n];
        let g = conn.get_geometry(root.root)?.reply()?;
        use x11rb::protocol::randr::ConnectionExt as _;
        let monitors = conn.randr_get_monitors(root.root, true)?.reply()?.monitors;
        if monitors.len() != 1 || monitors[0].width != g.width || monitors[0].height != g.height {
            return Err("Share a single X11 monitor only".into());
        }
        let size = [g.width as usize, g.height as usize];
        if !codec::valid(size)
            || conn.setup().image_byte_order != ImageOrder::LSB_FIRST
            || ![24, 32].contains(&g.depth)
        {
            return Err("Use a single X11 screen up to 4096 × 2160".into());
        }
        let q = conn.query_pointer(root.root)?;
        let bgra = conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                root.root,
                0,
                0,
                g.width,
                g.height,
                u32::MAX,
            )?
            .reply()?
            .data;
        if let Ok(p) = q.reply() {
            position(
                p.root_x.into(),
                p.root_y.into(),
                g.width.into(),
                g.height.into(),
            )
        }
        Ok(Some(codec::Screen { size, bgra }))
    }
}
fn key(v: u8) -> Option<K> {
    Some(match v {
        8 => K::Backspace,
        9 => K::Tab,
        13 => K::Return,
        16 => K::Shift,
        17 => K::Control,
        18 => K::Alt,
        27 => K::Escape,
        32 => K::Space,
        33 => K::PageUp,
        34 => K::PageDown,
        35 => K::End,
        36 => K::Home,
        37 => K::LeftArrow,
        38 => K::UpArrow,
        39 => K::RightArrow,
        40 => K::DownArrow,
        46 => K::Delete,
        #[cfg(target_os = "linux")]
        45 => K::Insert,
        48..=57 | 65..=90 => K::Unicode((v as char).to_ascii_lowercase()),
        112..=122 => [
            K::F1,
            K::F2,
            K::F3,
            K::F4,
            K::F5,
            K::F6,
            K::F7,
            K::F8,
            K::F9,
            K::F10,
            K::F11,
        ][v as usize - 112],
        186..=192 => K::Unicode([';', '=', ',', '-', '.', '/', '`'][v as usize - 186]),
        219..=222 => K::Unicode(['[', '\\', ']', '\''][v as usize - 219]),
        _ => return None,
    })
}
#[derive(Default)]
pub struct Held {
    device: Option<Enigo>,
    keys: Vec<K>,
    buttons: Vec<Button>,
}
impl Held {
    pub fn apply(&mut self, p: &[u8]) -> Res<()> {
        if p.len() != 5 {
            return Err("Bad input".into());
        }
        if p[0] == 5 {
            self.release();
            return Ok(());
        }
        if self.device.is_none() {
            self.device = Some(
                Enigo::new(&Settings {
                    #[cfg(target_os = "linux")]
                    linux_delay: 0,
                    ..Default::default()
                })
                .map_err(|_| "Allow Accessibility permissions for control")?,
            )
        }
        let d = self.device.as_mut().unwrap();
        let on = p[2] != 0;
        let dir = if on {
            Direction::Press
        } else {
            Direction::Release
        };
        match p[0] {
            1 => {
                let (w, h) = d.main_display()?;
                d.move_mouse(
                    u16::from_be_bytes([p[1], p[2]]) as i32 * (w - 1) / 65535,
                    u16::from_be_bytes([p[3], p[4]]) as i32 * (h - 1) / 65535,
                    Coordinate::Abs,
                )?
            }
            2 if p[1] < 3 => {
                let b = [Button::Left, Button::Right, Button::Middle][p[1] as usize];
                if on != self.buttons.contains(&b) {
                    d.button(b, dir)?;
                    if on {
                        self.buttons.push(b)
                    } else {
                        self.buttons.retain(|i| *i != b)
                    }
                }
            }
            3 => d.scroll(-(p[1] as i8 as i32), Axis::Vertical)?,
            4 => {
                if let Some(k) = key(p[1]) {
                    if on || self.keys.contains(&k) {
                        d.key(k, dir)?;
                        if on && !self.keys.contains(&k) {
                            self.keys.push(k)
                        } else if !on {
                            self.keys.retain(|i| *i != k)
                        }
                    }
                }
            }
            _ => return Err("Bad input".into()),
        }
        Ok(())
    }
    fn release(&mut self) {
        if let Some(d) = &mut self.device {
            for k in self.keys.drain(..) {
                let _ = d.key(k, Direction::Release);
            }
            for b in self.buttons.drain(..) {
                let _ = d.button(b, Direction::Release);
            }
        }
    }
}
impl Drop for Held {
    fn drop(&mut self) {
        self.release()
    }
}
