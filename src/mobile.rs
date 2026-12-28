//! Single-viewer bridge. Dart calls these functions serially from its UI isolate.
//! Network and decoding stay on the session workers. No input or host APIs.
use super::*;
use std::sync::OnceLock;
#[derive(Default)]
struct Client {
    session: Option<Arc<Session>>,
    rgba: Vec<u8>,
    size: [usize; 2],
    notice: String,
}
fn client() -> std::sync::MutexGuard<'static, Client> {
    static CURRENT: OnceLock<Mutex<Client>> = OnceLock::new();
    CURRENT
        .get_or_init(|| {
            init_pool();
            Mutex::new(Client::default())
        })
        .lock()
        .unwrap()
}
#[no_mangle]
pub extern "C" fn hd_close() {
    let mut c = client();
    if let Some(s) = c.session.take() {
        s.end()
    }
    *c = Client::default();
}
#[no_mangle]
pub extern "C" fn hd_connect(address: u32) -> i32 {
    hd_close();
    let ip = Ipv4Addr::from(address);
    if !net::allowed(ip, &net::interfaces()) {
        return 0;
    }
    client().session = Some(Session::start(ip, None));
    1
}
#[no_mangle]
pub extern "C" fn hd_approve() {
    if let Some(s) = &client().session {
        let mut st = s.state.lock().unwrap();
        if !st.code.is_empty() && st.done.is_none() {
            st.approved = true
        }
    }
}
#[no_mangle]
pub extern "C" fn hd_poll() -> i32 {
    let mut c = client();
    let Some(s) = c.session.clone() else { return 0 };
    let mut st = s.state.lock().unwrap();
    if let Some(msg) = &st.done {
        c.notice = msg.clone();
        return -1;
    }
    if st.code.is_empty() {
        return 1;
    }
    c.notice = st.code.clone();
    if !st.approved {
        return 2;
    }
    if !st.active {
        return 3;
    }
    let Some(img) = st.image.take() else { return 4 };
    drop(st);
    let [w, h] = img.size;
    if c.size != img.size {
        c.size = img.size;
        c.rgba = vec![0; w * h * 4]
    }
    for (i, tile) in img.patches {
        let [x, y, tw, _] = codec::rect(img.size, i);
        for (row, pixels) in tile.pixels.chunks_exact(tw).enumerate() {
            let offset = ((y + row) * w + x) * 4;
            for (dst, px) in c.rgba[offset..offset + tw * 4]
                .chunks_exact_mut(4)
                .zip(pixels)
            {
                dst.copy_from_slice(&px.to_array())
            }
        }
    }
    5
}
#[no_mangle]
pub extern "C" fn hd_text(i: u32) -> i32 {
    client()
        .notice
        .as_bytes()
        .get(i as usize)
        .copied()
        .unwrap_or(0) as i32
}
#[no_mangle]
pub extern "C" fn hd_width() -> i32 {
    client().size[0] as i32
}
#[no_mangle]
pub extern "C" fn hd_height() -> i32 {
    client().size[1] as i32
}
// The pointer is valid until the next poll, close or connect. Dart copies it synchronously.
#[no_mangle]
pub extern "C" fn hd_pixels() -> *const u8 {
    client().rgba.as_ptr()
}
