use super::*;
use std::ptr::null_mut;
use windows_sys::{
    core::w,
    Win32::{
        Graphics::Gdi::*,
        System::Registry::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APP: *const u16 = w!("HearthDesk");
pub fn startup() -> bool {
    unsafe {
        let mut size = 0;
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            APP,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        ) == 0
    }
}
pub fn change(on: bool) -> Res<()> {
    let path = std::env::current_exe()?;
    let data: Vec<u16> = format!("\"{}\"\0", path.display()).encode_utf16().collect();
    let result = unsafe {
        if on {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                APP,
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, APP)
        }
    };
    if result != 0 {
        return Err(std::io::Error::from_raw_os_error(result as i32).into());
    }
    Ok(())
}
fn fallback() -> Res<codec::Screen> {
    let (pixels, w, h) = unsafe {
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        if sw <= 0 || sh <= 0 {
            return Err("No desktop".into());
        }
        let scale = (2560. / sw as f64).min(1600. / sh as f64).min(1.);
        let (w, h) = ((sw as f64 * scale) as i32, (sh as f64 * scale) as i32);
        let dc = GetDC(null_mut());
        if dc.is_null() {
            return Err("Desktop unavailable".into());
        }
        let mem = CreateCompatibleDC(dc);
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as _,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut bits = null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let old = SelectObject(mem, bmp);
        SetStretchBltMode(mem, HALFTONE);
        SetBrushOrgEx(mem, 0, 0, null_mut());
        let ok = !bits.is_null()
            && !old.is_null()
            && StretchBlt(mem, 0, 0, w, h, dc, 0, 0, sw, sh, SRCCOPY | CAPTUREBLT) != 0;
        GdiFlush();
        let pixels = if ok {
            std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec()
        } else {
            vec![]
        };
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        ReleaseDC(null_mut(), dc);
        (pixels, w, h)
    };
    if pixels.is_empty() {
        return Err("Screen capture failed".into());
    }
    Ok(codec::Screen {
        size: [w as usize, h as usize],
        bgra: pixels,
    })
}
#[cfg(test)]
thread_local! {pub static DISPLAY_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
// GetCursorPos requires our thread's desktop to be the active input desktop.
// A desktop switch can leave the capture backend returning stale pixels.
// Never switch desktops or send input to the secure desktop.
fn interactive_desktop() -> bool {
    #[cfg(test)]
    if NONINTERACTIVE.with(|v| v.get()) {
        return false;
    }
    let mut pt = windows_sys::Win32::Foundation::POINT::default();
    unsafe { GetCursorPos(&mut pt) != 0 }
}
#[cfg(test)]
thread_local! {static NONINTERACTIVE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub struct Capture {
    dx: Option<dx::Capture>,
    first: bool,
    retry_dx: Instant,
}
impl Capture {
    pub fn new() -> Self {
        Self {
            dx: dx::Capture::new().ok(),
            first: true,
            retry_dx: Instant::now() + ms(2500),
        }
    }
    pub fn read(&mut self) -> Res<Option<codec::Screen>> {
        #[cfg(test)]
        if DISPLAY_TEST.with(|v| v.get()) {
            thread_local! {static FAILED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
            if !FAILED.with(|v| v.replace(true)) {
                return Err("Test display change".into());
            }
            return Ok(Some(codec::Screen {
                size: [8, 8],
                bgra: vec![0; 256],
            }));
        }
        if !interactive_desktop() {
            return Err("Windows desktop temporarily unavailable".into());
        }
        if self.dx.is_none() && Instant::now() >= self.retry_dx {
            self.dx = dx::Capture::new().ok();
            self.first = true;
            self.retry_dx = Instant::now() + ms(2500);
        }
        if let Some(dx) = &self.dx {
            if let Ok(frame) = dx.read(self.first) {
                self.first = false;
                return Ok(frame);
            }
            self.retry_dx = Instant::now() + ms(2500);
            self.dx = None
        }
        fallback().map(Some)
    }
}
pub fn cursor() -> [u8; 4] {
    unsafe {
        let mut c = CURSORINFO {
            cbSize: size_of::<CURSORINFO>() as _,
            ..Default::default()
        };
        if GetCursorInfo(&mut c) == 0 || c.flags != CURSOR_SHOWING {
            return [255; 4];
        }
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        let (x, y) = (c.ptScreenPos.x, c.ptScreenPos.y);
        if x < 0 || x >= w || y < 0 || y >= h {
            return [255; 4];
        }
        let [a, b] = ((x * 65535 / w) as u16).to_be_bytes();
        let [c, d] = ((y * 65535 / h) as u16).to_be_bytes();
        [a, b, c, d]
    }
}
pub fn escape() -> bool {
    unsafe { GetAsyncKeyState(VK_F12 as i32) < 0 }
}
#[derive(Default)]
pub struct Held {
    keys: Vec<u16>,
    buttons: [bool; 3],
    pub blocked: bool,
}
fn mouse(flags: u32, x: i32, y: i32, data: u32) -> bool {
    unsafe {
        let mut i = INPUT {
            r#type: INPUT_MOUSE,
            ..Default::default()
        };
        i.Anonymous.mi = MOUSEINPUT {
            dx: x,
            dy: y,
            dwFlags: flags,
            mouseData: data,
            ..Default::default()
        };
        submit(i)
    }
}
fn key(v: u16, on: bool) -> bool {
    unsafe {
        let mut i = INPUT {
            r#type: INPUT_KEYBOARD,
            ..Default::default()
        };
        let ext = if (33..=46).contains(&v) {
            KEYEVENTF_EXTENDEDKEY
        } else {
            0
        };
        i.Anonymous.ki = KEYBDINPUT {
            wVk: v,
            dwFlags: ext | if on { 0 } else { KEYEVENTF_KEYUP },
            ..Default::default()
        };
        submit(i)
    }
}
const DOWN: [u32; 3] = [
    MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_MIDDLEDOWN,
];
impl Held {
    pub fn apply(&mut self, p: &[u8]) -> Res<()> {
        if p.len() != 5 {
            return Err("Bad input".into());
        }
        // A failed key-up must remain tracked. Retry releases only, never replay
        // a rejected press or click into a different foreground window.
        if self.blocked && !self.release() {
            return Ok(());
        }
        let accepted = match p[0] {
            1 => mouse(
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                u16::from_be_bytes([p[1], p[2]]) as _,
                u16::from_be_bytes([p[3], p[4]]) as _,
                0,
            ),
            2 if p[1] < 3 => {
                let b = p[1] as usize;
                let on = p[2] != 0;
                if on == self.buttons[b] {
                    return Ok(());
                }
                let sent = mouse(DOWN[b] << (!on as u32), 0, 0, 0);
                if sent {
                    self.buttons[b] = on
                }
                sent
            }
            3 => mouse(MOUSEEVENTF_WHEEL, 0, 0, (p[1] as i8 as i32 * 120) as _),
            4 if matches!(p[1],8|9|13|16..=18|27|32..=40|45..=46|48..=57|65..=90|112..=122|186..=192|219..=222) =>
            {
                let v = p[1] as u16;
                let on = p[2] != 0;
                if !on && !self.keys.contains(&v) {
                    return Ok(());
                }
                let sent = key(v, on);
                if sent {
                    if on {
                        if !self.keys.contains(&v) {
                            self.keys.push(v)
                        }
                    } else {
                        self.keys.retain(|x| *x != v)
                    }
                }
                sent
            }
            5 => {
                if !self.release() {
                    self.blocked = true;
                }
                return Ok(());
            }
            _ => return Err("Unsupported input".into()),
        };
        self.blocked = !accepted;
        Ok(())
    }
    fn release(&mut self) -> bool {
        self.keys.retain(|v| !key(*v, false));
        for (i, b) in self.buttons.iter_mut().enumerate() {
            if *b && mouse(DOWN[i] << 1, 0, 0, 0) {
                *b = false
            }
        }
        self.keys.is_empty() && !self.buttons.contains(&true)
    }
}
impl Drop for Held {
    fn drop(&mut self) {
        self.release();
    }
}
#[cfg(not(test))]
unsafe fn submit(i: INPUT) -> bool {
    interactive_desktop() && SendInput(1, &i, size_of::<INPUT>() as _) == 1
}
#[cfg(test)]
pub static SENT: Mutex<Vec<(u32, u32, u32)>> = Mutex::new(Vec::new());
#[cfg(test)]
unsafe fn submit(i: INPUT) -> bool {
    if NONINTERACTIVE.with(|v| v.get()) || DENY.with(|v| v.get()) {
        return false;
    }
    SENT.lock().unwrap().push(if i.r#type == INPUT_MOUSE {
        let m = i.Anonymous.mi;
        (m.dwFlags, m.dx as u32, m.dy as u32)
    } else {
        let k = i.Anonymous.ki;
        (0, k.wVk as u32, k.dwFlags)
    });
    true
}
#[cfg(test)]
thread_local! {pub static DENY:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

#[cfg(test)]
#[test]
fn inactive_desktop_stops_capture_and_rejects_input() {
    let mut capture = Capture::new();
    let mut held = Held::default();
    NONINTERACTIVE.with(|v| v.set(true));
    assert!(capture.read().is_err());
    held.apply(&[2, 0, 1, 0, 0]).unwrap();
    assert!(held.blocked);
    assert!(!held.buttons[0]);
    NONINTERACTIVE.with(|v| v.set(false));
}
