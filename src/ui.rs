use super::*;
const PINE: Color32 = Color32::from_rgb(20, 60, 55);
const GREEN: Color32 = Color32::from_rgb(94, 232, 190);
const RED: Color32 = Color32::from_rgb(182, 48, 61);
const ALERT: Color32 = Color32::from_rgb(255, 157, 160);
const PAPER: Color32 = Color32::from_rgb(14, 20, 28);
const CARD: Color32 = Color32::from_rgb(28, 39, 52);
const INK: Color32 = Color32::from_rgb(241, 246, 253);
const MUTED: Color32 = Color32::from_rgb(175, 193, 211);
fn panel(ui: &mut Ui, fill: Color32, f: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(fill)
        .corner_radius(12)
        .inner_margin(15)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            f(ui);
        });
}
fn title(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(22.).strong().color(INK));
}
const GOLD: Color32 = Color32::from_rgb(255, 182, 100);
pub fn icon() -> IconData {
    let mut rgba = vec![];
    for y in 0i32..64 {
        for x in 0i32..64 {
            let a = (x - 32).abs();
            let color = if (a <= 21 && y >= 10 + a * 3 / 4 && y <= 29 + a / 6)
                || (a <= 16 && (28..51).contains(&y) && !(a <= 5 && y >= 37))
            {
                GOLD
            } else {
                PINE
            };
            rgba.extend(color.to_array())
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
fn button(ui: &mut Ui, name: &str, c: Color32) -> bool {
    ui.add(
        Button::new(
            RichText::new(format!("  {name}  "))
                .strong()
                .size(16.)
                .color(if c == GREEN { PAPER } else { INK }),
        )
        .fill(c)
        .corner_radius(8)
        .min_size(vec2(110., 40.)),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
    .clicked()
}
pub struct Desk {
    name: String,
    peers: net::List,
    listen: Option<TcpListener>,
    warn: String,
    notice: String,
    retry: Option<Ipv4Addr>,
    alerted: bool,
    address: String,
    start: bool,
    session: Option<Arc<Session>>,
    texture: Option<TextureHandle>,
    bar: bool,
    compare: bool,
    mods: [bool; 3],
    drag: [bool; 3],
    ips: String,
    next: Instant,
}
impl Desk {
    pub fn new(ctx: &Context) -> Self {
        let mut style = Style {
            visuals: Visuals::dark(),
            ..Default::default()
        };
        ctx.set_theme(Theme::Dark);
        ctx.send_viewport_cmd(ViewportCommand::SetTheme(SystemTheme::Dark));
        style.visuals.override_text_color = Some(INK);
        style.visuals.extreme_bg_color = Color32::from_rgb(23, 33, 46);
        style.visuals.selection.bg_fill = PINE;
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1f32, MUTED);
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1f32, CARD);
        for t in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.insert(t, FontId::proportional(15.));
        }
        style.spacing.item_spacing = vec2(10., 9.);
        style.spacing.interact_size.y = 26.;
        ctx.set_style(style);
        let name = clean(&std::env::var("COMPUTERNAME").unwrap_or("Windows PC".into()));
        let peers = net::List::default();
        let listen = TcpListener::bind((Ipv4Addr::UNSPECIFIED, net::PORT))
            .and_then(|s| {
                s.set_nonblocking(true)?;
                Ok(s)
            })
            .ok();
        let warn = if listen.is_none() {
            "Port 48572 is busy or blocked. Close other copies of HearthDesk and reopen this one."
        } else if net::discover(peers.clone(), name.clone()).is_err() {
            "Discovery unavailable. Use a private IP address."
        } else {
            ""
        }
        .into();
        Self {
            name,
            peers,
            listen,
            warn,
            notice: String::new(),
            retry: None,
            alerted: false,
            address: String::new(),
            start: win::startup(),
            session: None,
            texture: None,
            bar: false,
            compare: false,
            mods: [false; 3],
            drag: [false; 3],
            ips: String::new(),
            next: Instant::now(),
        }
    }
    fn connect(&mut self, ip: Option<Ipv4Addr>) {
        if let Some(a) = ip.filter(|a| net::allowed(*a, &net::interfaces())) {
            self.retry = Some(a);
            self.session = Some(Session::start(a, None));
            self.notice.clear()
        } else {
            self.retry = None;
            self.notice = "Enter another PC’s private IPv4 address on this subnet.".into()
        }
    }
    fn home(&mut self, ui: &mut Ui) {
        if Instant::now() >= self.next {
            self.ips = net::interfaces()
                .iter()
                .map(|v| v.ip.to_string())
                .collect::<Vec<_>>()
                .join("   /   ");
            self.next = Instant::now() + ms(3000)
        }
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
            let p = ui.painter();
            p.line_segment([r.left_center(), r.center_top()], Stroke::new(4f32, GOLD));
            p.line_segment([r.center_top(), r.right_center()], Stroke::new(4f32, GOLD));
            p.rect_filled(
                Rect::from_center_size(r.center() + vec2(0., 6.), vec2(25., 17.)),
                3.,
                GOLD,
            );
            p.rect_filled(
                Rect::from_center_size(r.center() + vec2(0., 10.), vec2(7., 10.)),
                1.,
                PAPER,
            );
            ui.label(RichText::new("HearthDesk").size(26.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.colored_label(MUTED, "v0.3.0");
                ui.colored_label(
                    if self.listen.is_some() && !self.ips.is_empty() {
                        GREEN
                    } else {
                        GOLD
                    },
                    if self.listen.is_none() {
                        "Hosting off"
                    } else if self.ips.is_empty() {
                        "No private network"
                    } else {
                        "Ready on LAN"
                    },
                );
            });
        });
        ui.add_space(4.);
        if !self.warn.is_empty() {
            ui.colored_label(ALERT, &self.warn);
        }
        if !self.notice.is_empty() {
            panel(ui, Color32::from_rgb(62, 37, 43), |ui| {
                ui.colored_label(ALERT, &self.notice);
                ui.horizontal(|ui| {
                    if let Some(ip) = self.retry {
                        if button(ui, "Try again", GREEN) {
                            self.connect(Some(ip))
                        }
                    }
                    if ui.button("Dismiss").clicked() {
                        self.notice.clear();
                        self.retry = None
                    }
                });
            });
        }
        panel(ui, CARD, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(MUTED, "THIS PC");
                ui.label(RichText::new(&self.name).size(19.).strong());
                ui.label(RichText::new(&self.ips).color(GREEN).size(18.).monospace());
            });
            ui.colored_label(
                MUTED,
                if self.listen.is_none() {
                    "You can connect by IP. This window cannot receive requests."
                } else {
                    "To share this screen, leave HearthDesk open and approve a request here."
                },
            );
        });
        ui.add_space(5.);
        title(ui, "Control another PC");
        let peers = self.peers.lock().unwrap().clone();
        if peers.is_empty() && self.warn.is_empty() {
            panel(ui, CARD, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking for nearby PCs…");
                });
                ui.colored_label(
                    MUTED,
                    "Open HearthDesk on the other PC, or enter its IP address below.",
                );
            });
        } else {
            ui.colored_label(
                MUTED,
                "Choose a PC, then compare the code and confirm on both screens.",
            );
            for (ip, (name, _)) in peers {
                panel(ui, CARD, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(40., 44.), Sense::hover());
                        let p = ui.painter();
                        let c = r.center();
                        p.rect_stroke(
                            Rect::from_center_size(c - vec2(0., 3.), vec2(33., 22.)),
                            3.,
                            Stroke::new(2f32, GREEN),
                            StrokeKind::Inside,
                        );
                        p.line_segment(
                            [c + vec2(0., 8.), c + vec2(0., 13.)],
                            Stroke::new(2f32, GREEN),
                        );
                        p.line_segment(
                            [c + vec2(-8., 13.), c + vec2(8., 13.)],
                            Stroke::new(2f32, GREEN),
                        );
                        ui.vertical(|ui| {
                            ui.set_max_width((ui.available_width() - 168.).max(115.));
                            ui.spacing_mut().item_spacing.y = 3.;
                            ui.add(
                                Label::new(
                                    RichText::new(if name.is_empty() {
                                        "Windows PC"
                                    } else {
                                        &name
                                    })
                                    .size(20.)
                                    .strong(),
                                )
                                .truncate(),
                            );
                            ui.label(
                                RichText::new(ip.to_string())
                                    .monospace()
                                    .size(15.)
                                    .color(MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, "Connect", GREEN) {
                                self.connect(Some(ip))
                            }
                        });
                    });
                });
            }
        }
        ui.add_space(4.);
        ui.colored_label(MUTED, "Or connect by private IP address");
        ui.horizontal(|ui| {
            let r = ui.add(
                TextEdit::singleline(&mut self.address)
                    .hint_text("Enter IPv4 address")
                    .desired_width(ui.available_width() - 185.)
                    .margin(vec2(12., 11.))
                    .font(FontId::monospace(16.)),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Connect by IP", CARD)
                    || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                {
                    self.connect(self.address.trim().parse().ok())
                }
            });
        });
        ui.add_space(4.);
        ui.separator();
        if ui
            .checkbox(&mut self.start, "Open HearthDesk at Windows sign-in")
            .changed()
        {
            if let Err(e) = win::change(self.start) {
                self.notice = e.to_string();
                self.start = win::startup();
                self.retry = None
            }
        }
    }
    fn pairing(&mut self, ui: &mut Ui, s: &Session) {
        let mut st = s.state.lock().unwrap();
        ui.colored_label(
            GREEN,
            if s.host {
                "INCOMING REQUEST"
            } else {
                "CONNECTING TO REMOTE PC"
            },
        );
        ui.add_space(4.);
        let name = self
            .peers
            .lock()
            .unwrap()
            .get(&s.ip)
            .map(|x| x.0.clone())
            .unwrap_or_default();
        title(ui, &format!("{}    {}", name, s.ip));
        if st.code.is_empty() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Opening an encrypted connection…");
            });
        } else {
            ui.add_space(6.);
            title(
                ui,
                if s.host {
                    "Share your screen and controls?"
                } else {
                    "Check the code on both PCs"
                },
            );
            ui.colored_label(MUTED,if s.host{"This person will see your primary screen and control your mouse and keyboard. Only allow someone you trust."}else{"On the other PC, open the incoming request. Both people must approve before the desktop appears."});
            panel(ui, CARD, |ui| {
                let left =
                    60u64.saturating_sub(st.paired_at.map(|t| t.elapsed().as_secs()).unwrap_or(0));
                ui.colored_label(
                    MUTED,
                    format!("VERIFICATION CODE     /     {left}s remaining"),
                );
                ui.label(
                    RichText::new(&st.code)
                        .color(GREEN)
                        .monospace()
                        .size((ui.available_width() / 15.).min(32.)),
                );
                ui.label("Compare all five groups. Cancel if any group differs.");
            });
            if st.peer_ready {
                ui.colored_label(GREEN, "The other PC has confirmed.");
            }
            if st.approved {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(if s.host {
                        "Waiting for the viewer to confirm…"
                    } else {
                        "Waiting for the other PC to allow access…"
                    });
                });
            } else {
                ui.checkbox(
                    &mut self.compare,
                    "The codes match and I trust the other person",
                );
                ui.add_enabled_ui(self.compare, |ui| {
                    if button(
                        ui,
                        if s.host {
                            "Allow screen and control"
                        } else {
                            "Confirm and connect"
                        },
                        GREEN,
                    ) {
                        st.approved = true
                    }
                });
            }
        }
        drop(st);
        if button(ui, if s.host { "Decline" } else { "Cancel" }, RED) {
            s.end()
        }
    }
    fn viewer(&mut self, ui: &mut Ui, s: &Session) {
        ui.horizontal(|ui| {
            if button(ui, "Disconnect", RED) {
                s.end()
            }
            ui.strong(format!("Viewing   {}", s.ip));
            ui.label("F12 to stop");
        });
        let mut st = s.state.lock().unwrap();
        st.repaint = Some(ui.ctx().clone());
        if let Some(img) = st.image.take() {
            if self.texture.as_ref().map(|t| t.size()) != Some(img.size) {
                self.texture = Some(ui.ctx().load_texture(
                    "desktop",
                    ColorImage::new(img.size, Color32::BLACK),
                    TextureOptions::LINEAR,
                ));
            }
            if let Some(t) = &mut self.texture {
                for (i, tile) in img.patches {
                    let [x, y, _, _] = codec::rect(img.size, i);
                    t.set_partial([x, y], tile, TextureOptions::LINEAR);
                }
            }
        }
        if let Some(t) = &self.texture {
            let avail = ui.available_rect_before_wrap();
            let ratio = avail.size() / t.size_vec2();
            let r = Rect::from_center_size(avail.center(), t.size_vec2() * ratio.x.min(ratio.y));
            ui.painter().image(
                t.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            if st.cursor != [255; 4] && !ui.rect_contains_pointer(r) {
                let [a, b, c, d] = st.cursor;
                let pos = r.min
                    + r.size()
                        * vec2(
                            u16::from_be_bytes([a, b]) as f32,
                            u16::from_be_bytes([c, d]) as f32,
                        )
                        / 65535.;
                ui.painter()
                    .circle(pos, 4., INK, Stroke::new(1.5f32, PAPER));
            }
            ui.input(|i| self.events(i, r, &mut st.inputs));
            if !st.inputs.is_empty() {
                if let Some(w) = &st.input_worker {
                    w.unpark()
                }
            }
        } else {
            ui.spinner();
        }
    }
}
impl Drop for Desk {
    fn drop(&mut self) {
        if let Some(s) = &self.session {
            s.end();
            // Give the worker time to release any held inputs before process exit.
            for _ in 0..60 {
                if s.state.lock().unwrap().done.is_some() {
                    break;
                }
                thread::sleep(ms(5));
            }
        }
    }
}
impl eframe::App for Desk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        use ViewportCommand as V;
        if let Some(listener) = &self.listen {
            if let Ok((sock, SocketAddr::V4(a))) = listener.accept() {
                if self.session.is_none() && net::allowed(*a.ip(), &net::interfaces()) {
                    self.retry = None;
                    self.session = Some(Session::start(*a.ip(), Some(sock)));
                }
            }
        }
        let mut active = false;
        if let Some(s) = self.session.clone() {
            let st = s.state.lock().unwrap();
            active = st.active;
            if let Some(msg) = &st.done {
                self.alerted = false;
                self.notice = if s.stop.load(SeqCst) {
                    self.retry = None;
                    String::new()
                } else {
                    msg.clone()
                };
                ctx.send_viewport_cmd(V::Title("HearthDesk".into()));
                self.session = None;
                self.texture = None;
                self.compare = false;
                self.mods = [false; 3];
                self.drag = [false; 3];
                active = false;
            } else if s.host && !st.code.is_empty() && !st.active && !self.alerted {
                self.alerted = true;
                ctx.send_viewport_cmd(V::Title("HearthDesk • Incoming request".into()));
                ctx.send_viewport_cmd(V::Minimized(false));
                ctx.send_viewport_cmd(V::RequestUserAttention(UserAttentionType::Critical));
            }
        }
        let bar = active && self.session.as_ref().is_some_and(|s| s.host);
        if bar != self.bar {
            self.bar = bar;
            ctx.send_viewport_cmd(V::Title(
                if bar {
                    "HearthDesk • Sharing • F12 to stop"
                } else {
                    "HearthDesk"
                }
                .into(),
            ));
            ctx.send_viewport_cmd(V::Maximized(false));
            ctx.send_viewport_cmd(V::MinInnerSize(if bar {
                vec2(425., 60.)
            } else {
                vec2(490., 420.)
            }));
            ctx.send_viewport_cmd(V::InnerSize(if bar {
                vec2(460., 68.)
            } else {
                vec2(670., 556.)
            }));
            ctx.send_viewport_cmd(V::WindowLevel(if bar {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            }));
            ctx.send_viewport_cmd(V::EnableButtons {
                close: true,
                minimized: !bar,
                maximize: !bar,
            });
        }
        ctx.request_repaint_after(ms(if active { 12 } else { 140 }));
        let f = Frame::new()
            .fill(PAPER)
            .inner_margin(if active { 10 } else { 22 });
        CentralPanel::default().frame(f).show(ctx, |ui| {
            if let Some(s) = self.session.clone() {
                if ctx.input(|i| i.key_down(Key::F12))
                    || bar && (win::escape() || ctx.input(|i| i.viewport().minimized == Some(true)))
                {
                    s.end()
                }
                if bar {
                    ui.horizontal_centered(|ui| {
                        ui.colored_label(ALERT, RichText::new("SHARING").strong());
                        ui.label(s.ip.to_string());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, "Stop sharing   F12", RED) {
                                s.end()
                            }
                        });
                    });
                    s.state.lock().unwrap().visible = Some(Instant::now());
                } else if active {
                    self.viewer(ui, &s)
                } else {
                    ScrollArea::vertical().show(ui, |ui| self.pairing(ui, &s));
                }
            } else {
                ScrollArea::vertical().show(ui, |ui| self.home(ui));
            }
        });
    }
}

fn vk(k: Key) -> Option<u8> {
    use Key::*;
    let v = k as u8;
    Some(match k {
        ArrowLeft => 37,
        ArrowUp => 38,
        ArrowRight => 39,
        ArrowDown => 40,
        Escape => 27,
        Tab => 9,
        Enter => 13,
        Backspace => 8,
        Space => 32,
        Insert => 45,
        Delete => 46,
        Home => 36,
        End => 35,
        PageUp => 33,
        PageDown => 34,
        Semicolon | Colon => 186,
        Equals | Plus => 187,
        Comma => 188,
        Minus => 189,
        Period => 190,
        Slash | Questionmark => 191,
        Backtick => 192,
        OpenBracket | OpenCurlyBracket => 219,
        Backslash | Pipe => 220,
        CloseBracket | CloseCurlyBracket => 221,
        Quote => 222,
        _ if (A..=Z).contains(&k) => v - A as u8 + 65,
        _ if (Num0..=Num9).contains(&k) => v - Num0 as u8 + 48,
        _ if (F1..=F11).contains(&k) => v - F1 as u8 + 112,
        _ => return None,
    })
}
fn movement(r: Rect, pos: Pos2) -> [u8; 5] {
    let p = ((pos - r.min) / r.size()).clamp(Vec2::ZERO, Vec2::splat(1.)) * 65535.;
    let [a, b] = (p.x as u16).to_be_bytes();
    let [c, d] = (p.y as u16).to_be_bytes();
    [1, a, b, c, d]
}
impl Desk {
    pub(super) fn events(&mut self, i: &InputState, r: Rect, q: &mut Vec<[u8; 5]>) {
        if !i.focused || q.len() > 450 {
            self.drag = [false; 3];
            self.mods = [false; 3];
            q.clear();
            q.push([5, 0, 0, 0, 0]);
            return;
        }
        let m = i.modifiers;
        for (j, on) in [m.shift, m.ctrl, m.alt].into_iter().enumerate() {
            if self.mods[j] != on {
                self.mods[j] = on;
                q.push([4, 16 + j as u8, on as u8, 0, 0])
            }
        }
        for e in &i.events {
            if q.len() > 500 {
                q.clear();
                q.push([5, 0, 0, 0, 0]);
                self.drag = [false; 3];
                self.mods = [false; 3];
                break;
            }
            match *e {
                Event::PointerMoved(p) if r.contains(p) || self.drag.contains(&true) => {
                    if q.last().is_some_and(|p| p[0] == 1) {
                        q.pop();
                    }
                    q.push(movement(r, p))
                }
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } => {
                    let j = button as usize;
                    if j < 3 && ((pressed && r.contains(pos)) || (!pressed && self.drag[j])) {
                        q.push(movement(r, pos));
                        self.drag[j] = pressed;
                        q.push([2, j as u8, pressed as u8, 0, 0])
                    }
                }
                Event::MouseWheel { delta, .. }
                    if delta.y != 0. && i.pointer.hover_pos().is_some_and(|p| r.contains(p)) =>
                {
                    q.push([3, if delta.y > 0. { 1 } else { 255 }, 0, 0, 0])
                }
                Event::Key {
                    physical_key,
                    key,
                    pressed,
                    ..
                } => {
                    if let Some(k) = vk(physical_key.unwrap_or(key)) {
                        q.push([4, k, pressed as u8, 0, 0])
                    }
                }
                Event::Copy | Event::Cut | Event::Paste(_) => {
                    let v = match e {
                        Event::Copy => 67,
                        Event::Cut => 88,
                        _ => 86,
                    };
                    q.extend([
                        [4, 17, 1, 0, 0],
                        [4, v, 1, 0, 0],
                        [4, v, 0, 0, 0],
                        [4, 17, m.ctrl as u8, 0, 0],
                    ]);
                }
                _ => {}
            }
        }
    }
}
