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
fn reduced(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<bool>(Id::new("reduce")).unwrap_or(false))
}
fn button(ui: &mut Ui, name: &str, c: Color32) -> bool {
    let font = FontId::proportional(16.);
    let text = ui
        .painter()
        .layout_no_wrap(name.into(), font, if c == GREEN { PAPER } else { INK });
    let (r, response) =
        ui.allocate_exact_size(vec2((text.size().x + 34.).max(112.), 40.), Sense::click());
    let enabled = ui.is_enabled();
    let focused = enabled && (response.hovered() || response.has_focus());
    let duration = if reduced(ui) { 0. } else { 0.14 };
    let hot = ui
        .ctx()
        .animate_bool_with_time(response.id.with("over"), focused, duration);
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        duration * 0.55,
    );
    let boxr = Rect::from_center_size(r.center(), r.size() * (1. - 0.04 * press));
    let color = c.lerp_to_gamma(Color32::WHITE, 0.13 * hot);
    let paint = ui.painter();
    if hot > 0. {
        paint.rect_filled(boxr.expand(3. * hot), 12., c.gamma_multiply(0.19 * hot));
    }
    paint.rect_filled(boxr, 9., color);
    if response.has_focus() || c == CARD {
        paint.rect_stroke(
            boxr,
            9.,
            Stroke::new(1f32, if response.has_focus() { INK } else { MUTED }),
            StrokeKind::Inside,
        );
    }
    paint.galley(boxr.center() - text.size() * 0.5, text, INK);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
fn signal(ui: &mut Ui, active: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(28., 26.), Sense::hover());
    let dot = r.center();
    let color = if active { GREEN } else { GOLD };
    if !reduced(ui) {
        let t = ui.input(|i| (i.time / 2.).fract() as f32);
        ui.painter().circle_stroke(
            dot,
            5. + 8. * t,
            Stroke::new(1.6f32, color.gamma_multiply(0.72 * (1. - t))),
        );
        ui.ctx().request_repaint_after(ms(32));
    }
    ui.painter().circle_filled(dot, 4f32, color);
}
fn landscape(ui: &mut Ui, r: Rect) {
    let p = ui.painter_at(r);
    let at = |x: f32, y: f32| pos2(r.right() - x, r.bottom() - y);
    let moon = at(65., 76.);
    for (size, a) in [(32., 0.04), (24., 0.09), (15., 1.)] {
        p.circle_filled(moon, size, GOLD.gamma_multiply(a));
    }
    for (x, y) in [
        (37., 59.),
        (105., 85.),
        (125., 72.),
        (151., 90.),
        (23., 87.),
    ] {
        p.circle_filled(at(x, y), 1.2, INK);
    }
    for (x, h, w, c) in [
        (110., 68., 77., Color32::from_rgb(41, 86, 100)),
        (44., 58., 74., Color32::from_rgb(34, 75, 88)),
        (90., 45., 98., Color32::from_rgb(18, 49, 58)),
    ] {
        p.add(Shape::convex_polygon(
            vec![at(x + w, 0.), at(x, h), at(x - w, 0.)],
            c,
            Stroke::NONE,
        ));
    }
    for (x, h) in [
        (27., 67.),
        (43., 50.),
        (131., 46.),
        (155., 28.),
        (116., 34.),
    ] {
        for j in 0..3 {
            let y = h - j as f32 * h * 0.25;
            let w = h * 0.16 + j as f32 * 2.;
            p.add(Shape::convex_polygon(
                vec![at(x, y), at(x - w, y - h * 0.53), at(x + w, y - h * 0.53)],
                PAPER,
                Stroke::NONE,
            ));
        }
    }
    p.rect_filled(Rect::from_two_pos(at(99., 26.), at(60., 0.)), 1., PAPER);
    p.add(Shape::convex_polygon(
        vec![at(105., 24.), at(79., 45.), at(54., 24.)],
        PAPER,
        Stroke::NONE,
    ));
    for x in [70., 85.] {
        p.rect_filled(Rect::from_two_pos(at(x, 17.), at(x - 6., 9.)), 1., GOLD);
    }
    p.line_segment([at(105., 24.), at(79., 45.)], Stroke::new(2f32, GREEN));
    p.line_segment([at(79., 45.), at(54., 24.)], Stroke::new(2f32, GREEN));
}
pub struct Desk {
    reduce: bool,
    full: bool,
    entered: Instant,
    phase: u8,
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
    candidate: Option<(access::Key, Ipv4Addr, bool, Instant)>,
    paused: bool,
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
        let name = clean(
            &std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .unwrap_or_else(|_| std::env::consts::OS.into()),
        );
        let peers = net::List::default();
        let wayland = cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some();
        let listen = if wayland {
            None
        } else {
            TcpListener::bind((Ipv4Addr::UNSPECIFIED, net::PORT))
                .and_then(|s| {
                    s.set_nonblocking(true)?;
                    Ok(s)
                })
                .ok()
        };
        let warn = if wayland {
            "Viewer only on Wayland. Sign in with X11 to share your screen."
        } else if listen.is_none() {
            "Port 48572 is busy or blocked. Close other copies of HearthDesk and reopen this one."
        } else if net::discover(peers.clone(), name.clone()).is_err() {
            "Discovery unavailable. Use a private IP address."
        } else {
            ""
        }
        .into();
        Self {
            reduce: false,
            full: false,
            entered: Instant::now(),
            phase: 0,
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
            candidate: None,
            paused: false,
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
                ui.colored_label(MUTED, "v0.4.2");
                ui.colored_label(
                    if !self.paused && self.listen.is_some() && !self.ips.is_empty() {
                        GREEN
                    } else {
                        GOLD
                    },
                    if self.listen.is_none() || self.paused {
                        "Hosting off"
                    } else if self.ips.is_empty() {
                        "No private network"
                    } else {
                        "Ready on LAN"
                    },
                );
                signal(
                    ui,
                    !self.paused && self.listen.is_some() && !self.ips.is_empty(),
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
        let area = Frame::new()
            .fill(Color32::from_rgb(22, 48, 59))
            .corner_radius(14)
            .inner_margin(17)
            .show(ui, |ui| {
                let width = ui.available_width();
                ui.set_min_width(width);
                ui.set_min_height(76.);
                ui.allocate_ui(vec2(width - 174., 76.), |ui| {
                    ui.spacing_mut().item_spacing.y = 4.;
                    ui.label(
                        RichText::new(format!("THIS COMPUTER    /    {}", self.name))
                            .size(13.)
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(if self.ips.is_empty() {
                            "Offline"
                        } else {
                            &self.ips
                        })
                        .size(23.)
                        .monospace()
                        .color(GREEN),
                    );
                    ui.label(if self.listen.is_none() {
                        "Viewer only · Enter a host IP below."
                    } else {
                        if self.paused {
                            "Hosting paused."
                        } else {
                            "Hosting stays on between sessions."
                        }
                    });
                });
            })
            .response
            .rect;
        landscape(ui, area.shrink(2.));
        ui.add_space(5.);
        if self.listen.is_some() {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if self.paused {
                        "Resume hosting"
                    } else {
                        "Pause hosting"
                    })
                    .clicked()
                {
                    self.paused = !self.paused;
                }
                if self.paused {
                    ui.colored_label(GOLD, "Incoming connections paused");
                }
            });
            if self.candidate.is_some_and(|c| c.3.elapsed() > ms(60000)) {
                self.candidate = None;
            }
            if self.candidate.is_some() {
                ui.colored_label(GOLD, "New device available under Trusted devices");
            }
            egui::CollapsingHeader::new("Trusted devices").show(ui,|ui|{
         ui.label("Link only a device you just connected from on your private network. Check its IP directly. Linked devices can reconnect while hosting is on.");
         let Ok(dir)=access::root() else{ui.label("Profile unavailable");return};
         if let Some((key,ip,only,_))=self.candidate{
          ui.push_id(key,|ui|{
           ui.colored_label(GOLD,format!("New device   {ip}"));
           ui.horizontal_wrapped(|ui|{
            if ui.button(if only{"Link for viewing only"}else{"Link for screen and control"}).clicked(){
             match access::grant(&dir,&key,only,ip){Ok(())=>self.candidate=None,Err(_)=>self.notice="Could not link device. Remove any previous grant first.".into()}
            }
            if ui.button("Dismiss").clicked(){self.candidate=None}
           });
          });
         }
         let list=access::grants(&dir);
         if list.is_empty(){ui.label("No linked devices. Select Connect on the viewer first.");}
         for (id,label) in list{
          ui.push_id(&id,|ui|{ui.horizontal_wrapped(|ui|{
           ui.label(format!("{}   ·   linked at {}",if label.starts_with("view "){"View only"}else{"Control"},label.split_whitespace().nth(1).unwrap_or("?")));
           if ui.button("Remove access").clicked() && std::fs::remove_file(dir.join(&id)).is_err(){self.notice="Could not remove device access.".into();}
          });});
         }
        });
        }
        title(ui, "Control another PC");
        let peers = self.peers.lock().unwrap().clone();
        if peers.is_empty() && self.warn.is_empty() {
            panel(ui, CARD, |ui| {
                ui.horizontal(|ui| {
                    signal(ui, true);
                    ui.label("Looking for nearby PCs…");
                });
                ui.colored_label(
                    MUTED,
                    "Open HearthDesk on the other PC, or enter its IP address below.",
                );
            });
        } else {
            ui.colored_label(MUTED, "Choose a linked computer to connect instantly.");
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
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.reduce, "Reduce motion");
            #[cfg(windows)]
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
        });
    }
    fn pairing(&mut self, ui: &mut Ui, s: &Session) {
        title(ui, &format!("Connecting to {}", s.ip));
        ui.horizontal(|ui| {
            signal(ui, true);
            ui.label("Checking encrypted device access…");
        });
        if button(ui, "Cancel", RED) {
            s.end()
        }
    }
    fn viewer(&mut self, ui: &mut Ui, s: &Session) {
        let mut toggle = ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Key {
                        key: Key::F11,
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            })
        });
        if !self.full {
            ui.horizontal_wrapped(|ui| {
                if button(ui, "Disconnect", RED) && ui.input(|i| i.pointer.primary_clicked()) {
                    s.end()
                }
                ui.colored_label(GREEN, s.ip.to_string());
                if let Some(t) = &self.texture {
                    let [w, h] = t.size();
                    ui.label(format!("{w} × {h}"));
                }
                let stats = s.state.lock().unwrap().stats.clone();
                ui.colored_label(
                    MUTED,
                    if stats == "0 fps  ·  0.0 Mb/s" {
                        "Still"
                    } else {
                        &stats
                    },
                );
                if ui
                    .button("Full screen   F11")
                    .on_hover_text("F11 to return · F12 to disconnect")
                    .clicked_by(PointerButton::Primary)
                    && ui.input(|i| i.pointer.primary_clicked())
                {
                    toggle = true
                }
                ui.small("F12 stops");
            });
        }
        if toggle {
            self.full = !self.full;
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(self.full))
        }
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
            if st.cursor == CAPTURE_PAUSED {
                self.drag = [false; 3];
                self.mods = [false; 3];
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    "Waiting for the host display to return…",
                    FontId::proportional(17.),
                    GOLD,
                );
                return;
            }
            if st.cursor == INPUT_BLOCKED {
                let toast = Rect::from_center_size(
                    r.center_top() + vec2(0., 23.),
                    vec2(r.width().min(430.), 36.),
                );
                ui.painter().rect_filled(toast, 7., CARD);
                ui.painter().text(
                    toast.center(),
                    Align2::CENTER_CENTER,
                    "Windows blocked input. Return to a standard window.",
                    FontId::proportional(14.),
                    GOLD,
                );
            } else if st.cursor != [255; 4] && !ui.rect_contains_pointer(r) {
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
            signal(ui, true);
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
        self.tick(ctx)
    }
}
impl Desk {
    fn tick(&mut self, ctx: &Context) {
        use ViewportCommand as V;
        ctx.data_mut(|d| d.insert_temp(Id::new("reduce"), self.reduce));
        if let Some(listener) = &self.listen {
            if let Ok((sock, SocketAddr::V4(a))) = listener.accept() {
                if !self.paused
                    && self.session.is_none()
                    && net::allowed(*a.ip(), &net::interfaces())
                {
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
                if self.full {
                    self.full = false;
                    ctx.send_viewport_cmd(V::Fullscreen(false))
                }
                if let Some(key) = st.untrusted {
                    if self
                        .candidate
                        .is_none_or(|c| c.3.elapsed() > ms(60000) || c.0 == key)
                    {
                        self.candidate = Some((key, s.ip, st.view_only, Instant::now()));
                    }
                }
                self.mods = [false; 3];
                self.drag = [false; 3];
                active = false;
            } else if s.host && st.active && !self.alerted {
                self.alerted = true;
                ctx.send_viewport_cmd(V::Title("HearthDesk • Sharing".into()));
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
                vec2(720., 564.)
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
        let phase = if active {
            3
        } else if self.session.is_some() {
            1
        } else {
            0
        };
        if phase != self.phase {
            self.entered = Instant::now();
            self.phase = phase;
        }
        let f = Frame::new().fill(PAPER).inner_margin(if self.full {
            0
        } else if active {
            10
        } else {
            22
        });
        CentralPanel::default().frame(f).show(ctx, |ui| {
            if !self.reduce && !active && phase > 0 {
                let t = (self.entered.elapsed().as_secs_f32() / 0.22).min(1.);
                if t < 1. {
                    let v = (1. - t).powi(3);
                    ui.set_opacity(1. - 0.65 * v);
                    ui.add_space(9. * v);
                    ctx.request_repaint();
                }
            }
            if let Some(s) = self.session.clone() {
                if ctx.input(|i| i.key_down(Key::F12)) || (bar && win::escape()) {
                    s.end();
                    return;
                }
                if bar && ctx.input(|i| i.viewport().minimized == Some(true)) {
                    // Before the first visible bar, allow the window manager time to restore.
                    // Never signal capture readiness from a minimized viewport.
                    if s.state.lock().unwrap().visible.is_some() {
                        s.end();
                    } else {
                        ctx.send_viewport_cmd(V::Minimized(false));
                    }
                    return;
                }
                if bar {
                    ui.horizontal_centered(|ui| {
                        let only = s.state.lock().unwrap().view_only;
                        ui.colored_label(
                            ALERT,
                            RichText::new(if only { "VIEW ONLY" } else { "SHARING" }).strong(),
                        );
                        ui.label(s.ip.to_string());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, "End session   F12", RED) {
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
        for e in &i.events {
            if q.len() > 500 {
                q.clear();
                q.push([5, 0, 0, 0, 0]);
                self.drag = [false; 3];
                self.mods = [false; 3];
                break;
            }
            if let Event::Key { modifiers, .. }
            | Event::PointerButton { modifiers, .. }
            | Event::MouseWheel { modifiers, .. } = e
            {
                self.sync_modifiers(*modifiers, q);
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
                    if key == Key::F11 {
                        continue;
                    }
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
                        [4, 17, self.mods[1] as u8, 0, 0],
                    ]);
                }
                _ => {}
            }
        }
        if q.len() <= 507 {
            self.sync_modifiers(m, q);
        }
    }
    fn sync_modifiers(&mut self, m: Modifiers, q: &mut Vec<[u8; 5]>) {
        for (j, on) in [m.shift, m.ctrl || m.mac_cmd, m.alt]
            .into_iter()
            .enumerate()
        {
            if self.mods[j] != on {
                self.mods[j] = on;
                q.push([4, 16 + j as u8, on as u8, 0, 0])
            }
        }
    }
}

#[cfg(all(test, windows))]
mod hosting_tests {
    use super::*;
    fn frame(desk: &mut Desk, ctx: &Context, minimized: bool) {
        let mut input = RawInput::default();
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .minimized = Some(minimized);
        let _ = ctx.run(input, |ctx| desk.tick(ctx));
    }
    #[test]
    fn host_stop_keeps_listener_ready_and_manual_pause_survives() {
        let ctx = Context::default();
        let mut d = Desk::new(&ctx);
        d.listen = None;
        for paused in [false, true] {
            d.paused = paused;
            d.session = Some(Arc::new(Session {
                host: true,
                ip: Ipv4Addr::LOCALHOST,
                stop: AtomicBool::new(true),
                state: Mutex::new(State {
                    active: true,
                    done: Some("Session stopped.".into()),
                    ..Default::default()
                }),
            }));
            frame(&mut d, &ctx, false);
            assert_eq!(d.paused, paused);
            assert!(d.session.is_none());
        }
    }
    #[test]
    fn minimized_host_waits_for_bar_before_sharing() {
        let ctx = Context::default();
        let mut d = Desk::new(&ctx);
        d.listen = None;
        let s = Arc::new(Session {
            host: true,
            ip: Ipv4Addr::LOCALHOST,
            stop: AtomicBool::new(false),
            state: Mutex::new(State {
                active: true,
                ..Default::default()
            }),
        });
        d.session = Some(s.clone());
        frame(&mut d, &ctx, true);
        assert!(!s.stop.load(SeqCst));
        assert!(s.state.lock().unwrap().visible.is_none());
        frame(&mut d, &ctx, false);
        assert!(s.state.lock().unwrap().visible.is_some());
        frame(&mut d, &ctx, true);
        assert!(s.stop.load(SeqCst));
        d.session = None;
    }
}
