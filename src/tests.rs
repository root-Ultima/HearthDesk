use super::*;
static INPUT_TEST: Mutex<()> = Mutex::new(());
use std::io::Write;
#[test]
fn private_subnet_only() {
    let v = if_addrs::Ifv4Addr {
        ip: "192.168.4.6".parse().unwrap(),
        netmask: "255.255.255.0".parse().unwrap(),
        prefixlen: 24,
        broadcast: Some("192.168.4.255".parse().unwrap()),
    };
    let good = |s: &str| net::allowed(s.parse().unwrap(), std::slice::from_ref(&v));
    assert!(good("192.168.4.5"));
    for ip in [
        "127.0.0.1",
        "192.168.4.6",
        "192.168.4.255",
        "192.168.4.0",
        "192.168.3.1",
        "10.4.0.1",
        "8.8.8.8",
        "169.254.1.5",
    ] {
        assert!(!good(ip))
    }
}
fn links() -> (net::Link, net::Link) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let socket = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let client = thread::spawn(move || {
        thread::sleep(ms(15));
        net::Link::new(socket, false).unwrap()
    });
    let server = net::Link::new(listener.accept().unwrap().0, true).unwrap();
    let client = client.join().unwrap();
    assert_eq!(server.peer, client.peer);
    (server, client)
}
fn session(host: bool, s: &net::Link) -> Arc<Session> {
    let st = State {
        socket: Some(s.socket.try_clone().unwrap()),
        ..Default::default()
    };
    Arc::new(Session {
        host,
        ip: Ipv4Addr::LOCALHOST,
        state: Mutex::new(st),
        stop: AtomicBool::new(false),
    })
}
#[test]
fn encrypted_chunks_and_tampering() {
    let (mut h, mut v) = links();

    let data = vec![123u8; 200001];
    h.send(&(data.len() as u32).to_be_bytes()).unwrap();
    let j = thread::spawn(move || {
        h.send(&data).unwrap();
        h.socket.write_all(&[0, 20]).unwrap();
        h.socket.write_all(&[0; 20]).unwrap();
    });
    assert_eq!(v.frame().unwrap(), vec![123u8; 200001]);
    assert!(v.recv().is_err());
    j.join().unwrap()
}
#[test]
fn trust_is_keyed_and_revocable() {
    let (h, _) = links();
    let dir = access::root().unwrap().join("isolated");
    std::fs::create_dir_all(&dir).unwrap();
    let ip = Ipv4Addr::LOCALHOST;
    assert!(!access::permitted(&dir, &h.peer, true));
    access::grant(&dir, &h.peer, true, ip).unwrap();
    assert!(access::permitted(&dir, &h.peer, true));
    assert!(!access::permitted(&dir, &h.peer, false));
    assert!(!access::permitted(&dir, &[0; 32], true));
    std::fs::remove_file(dir.join(access::id(&h.peer))).unwrap();
    assert!(!access::permitted(&dir, &h.peer, true));
    assert_eq!(access::identity().unwrap(), access::identity().unwrap());
}
#[test]
fn unknown_peer_gets_no_session() {
    let (mut h, mut v) = links();
    h.peer = [77; 32];
    let a = session(true, &h);
    let b = session(false, &v);
    let x = a.clone();
    let j = thread::spawn(move || x.pair(&mut h).is_err());
    assert!(b.pair(&mut v).is_err());
    assert!(j.join().unwrap());
    assert!(b.state.lock().unwrap().denied);
    assert!(!a.state.lock().unwrap().active);
    assert!(!b.state.lock().unwrap().active);
}
fn trust(h: &net::Link) {
    let dir = access::root().unwrap();
    let _ = access::grant(&dir, &h.peer, false, Ipv4Addr::LOCALHOST);
    assert!(access::permitted(&dir, &h.peer, false))
}
#[test]
fn bad_input_rejected() {
    let mut held = win::Held::default();
    for p in [[4, 123, 1, 0, 0], [2, 9, 1, 0, 0], [0; 5]] {
        assert!(held.apply(&p).is_err())
    }
    assert!(decode(&[1, 2, 3]).is_err())
}
#[test]
#[ignore = "Captures the current primary screen in memory on this PC only"]
fn desktop_loopback() {
    let (mut h, mut v) = links();
    let a = session(true, &h);
    let b = session(false, &v);
    trust(&h);

    let x = a.clone();
    let y = b.clone();
    let j = thread::spawn(move || {
        x.pair(&mut h).unwrap();
        x.share(&mut h).unwrap_err().to_string()
    });
    let k = thread::spawn(move || {
        y.pair(&mut v).unwrap();
        y.view(&mut v).unwrap_err().to_string()
    });
    let start = Instant::now();
    let mut count = 0;
    while start.elapsed() < ms(1200) {
        a.state.lock().unwrap().visible = Some(Instant::now());
        if let Some(img) = b.state.lock().unwrap().image.take() {
            if count == 0 {
                println!("Frame size {:?}", img.size)
            }
            count += 1;
        }
        thread::sleep(ms(5));
    }
    let now = Instant::now();
    a.end();
    println!(
        "{count} frames, host {} viewer {} stopped in {:?}",
        j.join().unwrap(),
        k.join().unwrap(),
        now.elapsed()
    );
    assert!(count >= 1);
    assert!(now.elapsed() < ms(1000))
}
#[test]
fn controls_and_release() {
    let _guard = INPUT_TEST.lock().unwrap();
    win::SENT.lock().unwrap().clear();
    let ctx = Context::default();
    let mut d = ui::Desk::new(&ctx);
    let mut i = InputState::default();
    i.focused = true;
    let r = Rect::from_min_max(pos2(10., 20.), pos2(110., 120.));
    i.events = vec![
        Event::PointerButton {
            pos: r.center(),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
        Event::Key {
            key: Key::A,
            physical_key: Some(Key::A),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    ];
    let mut q = vec![];
    d.events(&i, r, &mut q);
    assert_eq!(
        q,
        vec![[1, 127, 255, 127, 255], [2, 0, 1, 0, 0], [4, 65, 1, 0, 0]]
    );
    let (mut h, mut v) = links();
    v.send(&q.concat()).unwrap();
    let mut held = win::Held::default();
    for p in h.recv().unwrap().chunks_exact(5) {
        held.apply(p).unwrap()
    }
    drop(held);
    assert_eq!(
        *win::SENT.lock().unwrap(),
        vec![
            (32769, 32767, 32767),
            (2, 0, 0),
            (0, 65, 0),
            (0, 65, 2),
            (4, 0, 0)
        ]
    );
    q.clear();
    i.focused = false;
    d.events(&i, r, &mut q);
    assert_eq!(q, vec![[5, 0, 0, 0, 0]]);
}
#[test]
fn windows_delayed_client() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let socket = listener.accept().unwrap().0;
    let j = thread::spawn(move || {
        thread::sleep(ms(180));
        net::Link::new(client, false).map_err(|e| e.to_string())
    });
    let host = net::Link::new(socket, true).map_err(|e| e.to_string());
    let viewer = j.join().unwrap();
    println!(
        "Host error {:?}, viewer error {:?}",
        host.as_ref().err(),
        viewer.as_ref().err()
    );
    assert_eq!(host.unwrap().peer, viewer.unwrap().peer)
}

#[test]
fn disconnect_messages() {
    let ip = Ipv4Addr::new(192, 168, 1, 66);
    let err = std::io::Error::new(
        std::io::ErrorKind::UnexpectedEof,
        "failed to fill whole buffer",
    );
    let mut st = State::default();
    assert!(explain(ip, &st, Some(&err)).contains("Could not reach"));
    let (link, _) = links();
    st.socket = Some(link.socket);
    assert!(explain(ip, &st, Some(&err)).contains("during setup"));
    st.denied = true;
    assert!(explain(ip, &st, Some(&err)).contains("Trusted devices"));
    st.active = true;
    assert!(explain(ip, &st, Some(&err)).contains("Disconnected"));
}
#[test]
fn repeated_windows_accept() {
    trust(&links().0);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    for _ in 0..12 {
        let viewer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        let s = Session::start(Ipv4Addr::LOCALHOST, Some(stream));
        thread::sleep(ms(12));
        let mut v = net::Link::new(viewer, false).unwrap();
        v.send(&[1]).unwrap();
        assert_eq!(v.recv().unwrap(), [1]);
        let start = Instant::now();
        while !s.state.lock().unwrap().active {
            assert!(start.elapsed() < ms(1000));
            thread::sleep(ms(5))
        }
        s.end();
        assert!(v.recv().is_err());
    }
}
#[test]
fn tile_roundtrip_and_settle() {
    let mut enc = codec::Encoder::default();
    let mut f = codec::Screen {
        size: [501, 333],
        bgra: (0..501 * 333 * 4)
            .map(|n: usize| (n.wrapping_mul(313).rotate_left(7) ^ n / 417) as u8)
            .collect(),
    };
    let first = enc.encode(Some(&f), 84).unwrap();
    let mut frame = codec::unpack(&first, [0, 0]).unwrap();
    assert_eq!(frame.patches.len(), 12);
    assert_eq!(enc.encode(Some(&f), 84).unwrap().len(), 4);
    thread::sleep(ms(240));
    for _ in 0..2 {
        frame.merge(codec::unpack(&enc.encode(None, 84).unwrap(), f.size).unwrap());
    }
    for (i, tile) in frame.patches {
        let [x, y, w, h] = codec::rect(f.size, i);
        for j in 0..w * h {
            let at = ((y + j / w) * 501 + x + j % w) * 4;
            assert_eq!(
                tile.pixels[j],
                Color32::from_rgb(f.bgra[at + 2], f.bgra[at + 1], f.bgra[at])
            );
        }
    }
    f.bgra[0] ^= 1;
    assert_eq!(
        codec::unpack(&enc.encode(Some(&f), 91).unwrap(), f.size)
            .unwrap()
            .patches
            .len(),
        1
    );
    for bad in [
        vec![],
        vec![0, 1, 0, 1],
        vec![0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 1, 255],
        vec![255; 10],
    ] {
        assert!(codec::unpack(&bad, [0, 0]).is_err())
    }
}
#[test]
fn pacing_hysteresis() {
    let mut rate = codec::Rate::default();
    rate.sample(ms(90));
    rate.sample(ms(10));
    assert_eq!(rate.quality(), 91);
    for _ in 0..8 {
        rate.sample(ms(35))
    }
    assert_eq!(rate.quality(), 74);
    for _ in 0..120 {
        rate.sample(ms(10))
    }
    assert_eq!(rate.quality(), 91);
}
#[test]
#[ignore = "In-memory desktop performance probe"]
fn measure() {
    init_pool();
    let mut capture = win::Capture::new();
    let mut enc = codec::Encoder::default();
    let mut frame = capture.read().unwrap().unwrap();
    let mut t = vec![];
    println!("Source {:?}", frame.size);
    for j in 0..64 {
        let a = Instant::now();
        if let Some(f) = capture.read().unwrap() {
            frame = f;
        }
        let cap = a.elapsed().as_micros();
        let off = j * 4;
        frame.bgra[off] ^= 1;
        let b = Instant::now();
        let data = enc.encode(Some(&frame), 91).unwrap();
        let encode = b.elapsed().as_micros();
        let c = Instant::now();
        let update = codec::unpack(&data, frame.size).unwrap();
        let row = (
            cap,
            encode,
            c.elapsed().as_micros(),
            data.len(),
            update.patches.len(),
        );
        if j == 0 {
            println!("first {:?}", row)
        } else {
            t.push(row)
        }
    }
    t.sort_by_key(|r| r.0 + r.1 + r.2);
    println!(
        "capture/encode/decode us, bytes, tiles median {:?} p95 {:?}",
        t[31], t[59]
    );
}
#[test]
fn mobile_view_only_rejects_input() {
    let (mut h, mut v) = links();
    let a = session(true, &h);
    trust(&h);
    let x = a.clone();
    let j = thread::spawn(move || {
        x.pair(&mut h).unwrap();
        x.share(&mut h).unwrap_err().to_string()
    });
    v.send(&[2]).unwrap();
    assert_eq!(v.recv().unwrap(), [1]);
    v.send(&[9, 0, 4, 65, 1, 0, 0]).unwrap();
    let _ = j.join().unwrap();
    assert!(a.state.lock().unwrap().view_only);
}
#[test]
fn input_does_not_wait_for_video() {
    let (mut h, mut v) = links();
    let b = session(false, &v);
    let y = b.clone();
    let j = thread::spawn(move || y.view(&mut v).unwrap_err().to_string());
    let start = Instant::now();
    while b.state.lock().unwrap().input_worker.is_none() {
        assert!(start.elapsed() < ms(1000));
        thread::sleep(ms(1))
    }
    let mut times = vec![];
    for n in 0..32 {
        let now = Instant::now();
        {
            let mut st = b.state.lock().unwrap();
            st.inputs.push([1, n, 0, 0, 0]);
            st.input_worker.as_ref().unwrap().unpark()
        }
        let packet = h.recv().unwrap();
        assert_eq!(packet, [9, 0, 1, n, 0, 0, 0]);
        times.push(now.elapsed().as_micros())
    }
    times.sort();
    println!(
        "input queue to decrypted host event, no video: median {} us p95 {} us",
        times[16], times[30]
    );
    b.end();
    j.join().unwrap();
}
#[test]
#[ignore = "Synthetic 4K desktop motion over encrypted loopback"]
fn motion_bench() {
    init_pool();
    let (mut h, mut v) = links();
    let b = session(false, &v);
    let y = b.clone();
    let j = thread::spawn(move || y.view(&mut v).unwrap_err().to_string());
    let mut enc = codec::Encoder::default();
    let mut frame = codec::Screen {
        size: [3840, 2160],
        bgra: vec![34; 3840 * 2160 * 4],
    };
    let mut times = vec![];
    let mut bytes = 0;
    let mut start = Instant::now();
    for n in 0..135 {
        if n == 15 {
            start = Instant::now()
        }
        let deadline = Instant::now();
        for row in 0..600 {
            let left = ((row + 400) * 3840 + 600 + n * 5) * 4;
            let shade = if row % 24 < 3 { 220 } else { 55 };
            frame.bgra[left..left + 1000 * 4].fill(shade);
            frame.bgra[left..left + 48].fill(254);
        }
        let mut data = enc.encode(Some(&frame), 91).unwrap();
        data.extend([255u8; 4]);
        h.send(&(data.len() as u32).to_be_bytes()).unwrap();
        h.send(&data).unwrap();
        while h.recv().unwrap()[1] == 0 {}
        let img = b.state.lock().unwrap().image.take().unwrap();
        assert_eq!(img.size, frame.size);
        if n >= 15 {
            times.push(deadline.elapsed().as_micros());
            bytes += data.len()
        }
        thread::sleep(Duration::from_micros(16667).saturating_sub(deadline.elapsed()));
    }
    let secs = start.elapsed().as_secs_f64();
    times.sort();
    println!(
        "4K moving panel: {:.1} updates/s median {} us p95 {} us {:.2} Mbit/s",
        120. / secs,
        times[60],
        times[114],
        bytes as f64 * 0.000008 / secs
    );
    b.end();
    j.join().unwrap();
}

// Use a separate process so each endpoint loads its own profile and private key.
#[test]
fn independent_viewer_identity() {
    const CHILD: &str = "HEARTHDESK_TEST_LOOPBACK_PORT";
    let attempts = [(2, 0), (2, 1), (1, 0), (1, 1), (1, 1), (1, 0)];
    if let Ok(port) = std::env::var(CHILD) {
        let port = port.parse::<u16>().unwrap();
        for (role, expected) in attempts {
            let socket = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            let mut viewer = net::Link::new(socket, false).unwrap();
            viewer.send(&[role]).unwrap();
            assert_eq!(viewer.recv().unwrap(), [expected]);
        }
        return;
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::independent_viewer_identity"])
        .env(CHILD, listener.local_addr().unwrap().port().to_string())
        .spawn()
        .unwrap();
    let dir = access::root().unwrap();
    let mut linked = None;
    for (i, (role, expected)) in attempts.into_iter().enumerate() {
        let start = Instant::now();
        let socket = loop {
            if let Ok((socket, _)) = listener.accept() {
                break socket;
            }
            assert!(start.elapsed() < ms(5000), "Viewer failed to connect");
            thread::sleep(ms(5));
        };
        let mut host = net::Link::new(socket, true).unwrap();
        let peer = host.peer;
        assert_eq!(*linked.get_or_insert(peer), peer);
        let s = session(true, &host);
        assert_eq!(s.pair(&mut host).is_ok(), expected == 1);
        let st = s.state.lock().unwrap();
        assert_eq!(st.active, expected == 1);
        assert_eq!(st.view_only, role == 2);
        let old_ip = Ipv4Addr::new(192, 168, 10, 8);
        if i == 0 {
            access::grant(&dir, &peer, true, old_ip).unwrap();
        }
        if i == 2 || i == 4 {
            std::fs::remove_file(dir.join(access::id(&peer))).unwrap();
        }
        if i == 2 {
            access::grant(&dir, &peer, false, old_ip).unwrap();
        }
    }
    assert!(child.wait().unwrap().success());
}

#[test]
fn short_chord_and_drag_outside_viewer() {
    let mut d = ui::Desk::new(&Context::default());
    let mut i = InputState::default();
    i.focused = true;
    let r = Rect::from_min_size(pos2(10., 10.), vec2(100., 100.));
    i.events = vec![
        Event::Key {
            key: Key::S,
            physical_key: Some(Key::S),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        },
        Event::Key {
            key: Key::S,
            physical_key: Some(Key::S),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::CTRL,
        },
        Event::PointerButton {
            pos: r.center(),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
        Event::PointerButton {
            pos: pos2(300., 300.),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        },
    ];
    let mut q = vec![];
    d.events(&i, r, &mut q);
    assert_eq!(
        &q[..4],
        &[
            [4, 17, 1, 0, 0],
            [4, 83, 1, 0, 0],
            [4, 83, 0, 0, 0],
            [4, 17, 0, 0, 0]
        ]
    );
    assert_eq!(&q[6..], &[[1, 255, 255, 255, 255], [2, 0, 0, 0, 0]]);
}

#[test]
fn blocked_input_retries_release_without_replaying_click() {
    let _guard = INPUT_TEST.lock().unwrap();
    win::SENT.lock().unwrap().clear();
    let mut held = win::Held::default();
    held.apply(&[4, 65, 1, 0, 0]).unwrap();
    win::DENY.with(|v| v.set(true));
    held.apply(&[4, 65, 0, 0, 0]).unwrap();
    held.apply(&[2, 0, 1, 0, 0]).unwrap();
    assert!(held.blocked);
    win::DENY.with(|v| v.set(false));
    held.apply(&[1, 0, 1, 0, 2]).unwrap();
    assert!(!held.blocked);
    drop(held);
    assert_eq!(
        *win::SENT.lock().unwrap(),
        vec![(0, 65, 0), (0, 65, 2), (32769, 1, 2)]
    );
}

#[test]
fn recovery_discards_blind_input_and_resumes_after_refresh() {
    let _guard = INPUT_TEST.lock().unwrap();
    win::SENT.lock().unwrap().clear();
    let (mut h, mut v) = links();
    let a = session(true, &h);
    a.state.lock().unwrap().visible = Some(Instant::now());
    let x = a.clone();
    let j = thread::spawn(move || {
        win::DISPLAY_TEST.with(|v| v.set(true));
        let _ = x.share(&mut h);
    });
    let paused = v.frame().unwrap();
    assert_eq!(&paused[paused.len() - 4..], &CAPTURE_PAUSED);
    let first = codec::unpack(&paused[..paused.len() - 4], [0, 0]).unwrap();
    assert_eq!(first.size, [1, 1]);
    v.send(&[9, 1, 4, 65, 1, 0, 0]).unwrap();
    let restored = v.frame().unwrap();
    assert_eq!(
        codec::unpack(&restored[..restored.len() - 4], first.size)
            .unwrap()
            .size,
        [8, 8]
    );
    v.send(&[9, 1]).unwrap();
    let _ = v.frame().unwrap();
    v.send(&[9, 1, 4, 66, 1, 0, 0, 4, 66, 0, 0, 0]).unwrap();
    let now = Instant::now();
    while win::SENT.lock().unwrap().len() < 2 && now.elapsed() < ms(500) {
        thread::sleep(ms(5))
    }
    a.end();
    j.join().unwrap();
    assert_eq!(*win::SENT.lock().unwrap(), vec![(0, 66, 0), (0, 66, 2)]);
}
