use super::*;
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
    assert_eq!(server.code, client.code);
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
    assert_ne!(h.code, links().0.code);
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
fn reject_either_side() {
    for host in [false, true] {
        let (mut h, mut v) = links();
        let a = session(true, &h);
        let b = session(false, &v);
        a.state.lock().unwrap().approved = host;
        b.state.lock().unwrap().approved = !host;
        let x = a.clone();
        let y = b.clone();
        let j = thread::spawn(move || x.pair(&mut h).is_err());
        let k = thread::spawn(move || y.pair(&mut v).is_err());
        thread::sleep(ms(300));
        assert!(!a.state.lock().unwrap().active);
        assert!(!b.state.lock().unwrap().active);
        if host {
            b.end()
        } else {
            a.end()
        }
        assert!(j.join().unwrap() && k.join().unwrap())
    }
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
    a.state.lock().unwrap().approved = true;
    b.state.lock().unwrap().approved = true;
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
    assert!(count > 1);
    assert!(now.elapsed() < ms(1000))
}
#[test]
fn controls_and_release() {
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
    assert_eq!(host.unwrap().code, viewer.unwrap().code)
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
    assert!(explain(ip, &st, Some(&err)).contains("before verification"));
    st.code = link.code;
    assert!(explain(ip, &st, Some(&err)).contains("before both PCs approved"));
    st.active = true;
    assert!(explain(ip, &st, Some(&err)).contains("Disconnected"));
}
#[test]
fn repeated_windows_accept() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    for _ in 0..12 {
        let viewer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        let s = Session::start(Ipv4Addr::LOCALHOST, Some(stream));
        thread::sleep(ms(12));
        let mut v = net::Link::new(viewer, false).unwrap();
        assert_eq!(v.recv().unwrap(), [0]);
        assert_eq!(s.state.lock().unwrap().code, v.code);
        v.send(&[1]).unwrap();
        assert_eq!(v.recv().unwrap(), [0]);
        s.state.lock().unwrap().approved = true;
        v.send(&[1]).unwrap();
        assert_eq!(v.recv().unwrap(), [1]);
        v.send(&[1]).unwrap();
        let start = Instant::now();
        while !s.state.lock().unwrap().active {
            assert!(start.elapsed() < ms(1000));
            thread::sleep(ms(5))
        }
        s.end();
        assert!(v.recv().is_err());
    }
}
