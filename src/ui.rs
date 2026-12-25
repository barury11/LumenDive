use super::*;
use egui::{pos2, vec2, Context, Key, Modifiers, ViewportCommand as VC};
mod panel;
struct Pending {
    p: Plan,
    automatic: Option<Instant>,
    input_time: u32,
}
pub(super) struct App {
    ctx: Context,
    tx: Sender<(u64, bool, Event)>,
    rx: Receiver<(u64, bool, Event)>,
    hot: Receiver<Hot>,
    clock: Arc<AtomicU64>,
    voice: Arc<AtomicU64>,
    own: isize,
    active: isize,
    config: Config,
    installed: Option<[bool; 3]>,
    busy: bool,
    maintenance: bool,
    settings: bool,
    small: bool,
    focus: bool,
    status: String,
    error: String,
    output: String,
    history: Vec<String>,
    input: String,
    job: Option<Job>,
    pending: Option<Pending>,
    layer: desktop::Layer,
    marks: Vec<Step>,
    automatic: bool,
    last_position: Option<egui::Pos2>,
    size: egui::Vec2,
    mic: bool,
    partial: String,
    level: f32,
    cache: Option<(Instant, View)>,
    camera: Arc<AtomicBool>,
    next_frame: Instant,
    last_action: String,
    repeated: u8,
}
impl App {
    pub(super) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        panel::style(&ctx);
        let (tx, rx) = mpsc::channel();
        let (hot_tx, hot) = mpsc::channel();
        let clock = Arc::new(AtomicU64::new(0));
        let config = Config::load();
        let own = desktop::setup(cc);
        desktop::hotkeys(ctx.clone(), hot_tx, clock.clone());
        let a = Self {
            ctx,
            tx,
            rx,
            hot,
            clock,
            voice: Arc::new(AtomicU64::new(0)),
            own,
            active: desktop::target(own),
            installed: None,
            settings: config.intro,
            config,
            busy: false,
            maintenance: false,
            small: false,
            focus: false,
            status: String::new(),
            error: String::new(),
            output: String::new(),
            history: vec![],
            input: String::new(),
            job: None,
            pending: None,
            layer: desktop::Layer::new(),
            marks: vec![],
            automatic: false,
            last_position: None,
            size: egui::Vec2::ZERO,
            mic: false,
            partial: String::new(),
            level: 0.,
            cache: None,
            camera: Arc::new(AtomicBool::new(false)),
            next_frame: Instant::now(),
            last_action: String::new(),
            repeated: 0,
        };
        a.refresh();
        a
    }
    fn bus(&self, mic: bool) -> Bus {
        let clock = if mic {
            self.voice.clone()
        } else {
            self.clock.clone()
        };
        Bus {
            ctx: self.ctx.clone(),
            tx: self.tx.clone(),
            gen: clock.load(Ordering::SeqCst),
            clock,
            mic,
        }
    }
    fn refresh(&self) {
        let b = self.bus(false);
        thread::spawn(move || b.emit(Event::Models(models())));
    }
    fn remember(&mut self, s: String) {
        self.history.push(short(&s, 600));
        if self.history.len() > 10 {
            self.history.remove(0);
        }
    }
    fn erase(&mut self) {
        self.marks.clear();
        self.layer.clear()
    }
    fn abort(&mut self) {
        self.clock.fetch_add(1, Ordering::SeqCst);
        self.pending = None;
        self.job = None;
        self.busy = false;
        self.maintenance = false;
        self.status.clear();
        self.cache = None;
        self.erase()
    }
    fn stop(&mut self) {
        self.abort();
        self.mute();
        self.automatic = false;
        self.output = "Zatrzymano.".into();
        self.error.clear();
        self.small = false;
    }
    fn mute(&mut self) {
        self.voice.fetch_add(1, Ordering::SeqCst);
        self.mic = false;
        self.partial.clear();
        self.level = 0.;
        self.cache = None;
    }
    fn microphone(&mut self) {
        if self.mic {
            self.mute();
            return;
        }
        if !voice::ready() {
            self.settings = true;
            self.small = false;
            self.error = "Zainstaluj polski pakiet głosowy.".into();
            return;
        }
        if self.maintenance {
            return;
        }
        self.mute();
        self.mic = true;
        self.small = false;
        self.settings = false;
        self.error.clear();
        self.partial = "Uruchamianie…".into();
        let b = self.bus(true);
        thread::spawn(move || {
            let res = voice::listen(&b);
            b.emit(Event::Muted(res))
        });
    }
    fn install(&mut self, model: bool) {
        self.stop();
        self.output.clear();
        self.busy = true;
        self.maintenance = true;
        self.status = "Przygotowanie pobierania…".into();
        let b = self.bus(false);
        let i = self.config.model;
        thread::spawn(move || {
            let r = if model {
                pull(i, &b)
            } else {
                voice::install(&b)
            };
            b.emit(Event::Finished(r.map(|_| "Zainstalowano.".into())))
        });
    }
    fn activate(&mut self) {
        self.ctx.send_viewport_cmd(VC::Minimized(false));
        self.ctx.send_viewport_cmd(VC::Focus);
        self.small = false;
        self.focus = true;
    }
    fn submit(&mut self, goal: String) {
        let goal = goal.trim().to_owned();
        if goal.is_empty() || self.maintenance {
            return;
        }
        if ["stop", "zatrzymaj", "przerwij"].contains(&goal.to_lowercase().as_str()) {
            self.stop();
            return;
        }
        if ["wyczyść", "wyczyść ekran", "usuń oznaczenia"].contains(&goal.to_lowercase().as_str())
        {
            self.abort();
            self.output.clear();
            self.error.clear();
            return;
        }
        if self.installed.is_none_or(|a| !a[self.config.model]) {
            self.settings = true;
            self.error = "Uruchom Ollamę i wybierz zainstalowany model.".into();
            self.input = goal;
            self.refresh();
            return;
        }
        let cache = self
            .cache
            .take()
            .filter(|(t, v)| t.elapsed() < Duration::from_millis(750) && v.hwnd == self.active)
            .map(|p| p.1);
        if let Some(old) = &self.job {
            let recent = old
                .history
                .iter()
                .rev()
                .filter(|s| s.starts_with("Wykonano:"))
                .take(3)
                .cloned()
                .collect::<Vec<_>>();
            for entry in recent.into_iter().rev() {
                self.remember(entry)
            }
            let old = self.job.as_ref().unwrap();
            self.remember(format!("Poprzednie polecenie skorygowane: {}", old.goal))
        }
        self.abort();
        self.input.clear();
        self.small = false;
        self.settings = false;
        self.error.clear();
        self.output.clear();
        self.last_action.clear();
        self.repeated = 0;
        self.job = Some(Job {
            goal,
            history: self.history.clone(),
            guide: self.config.guide,
            prefs: self.config.prefs.clone(),
            model: self.config.model,
            step: 0,
            target: self.active,
        });
        self.request(cache, 0)
    }
    fn request(&mut self, cache: Option<View>, delay: u64) {
        let Some(j) = self.job.as_mut() else { return };
        if j.step >= 12 {
            self.fail("Limit 12 kroków. Sprawdź wynik i wydaj kolejne polecenie.".into());
            return;
        }
        self.busy = true;
        self.status = format!("Odczyt ekranu   ·   krok {}", j.step + 1);
        let mut job = j.clone();
        let b = self.bus(false);
        let uia = self.config.uia;
        thread::spawn(move || {
            if delay > 0 {
                thread::sleep(Duration::from_millis(delay));
                if desktop::external(desktop::foreground()) {
                    job.target = desktop::foreground()
                }
            }
            let result = next(&b, &job, uia, cache);
            b.emit(Event::Ready(result))
        });
    }
    fn fail(&mut self, e: String) {
        self.abort();
        self.automatic = false;
        self.error = e;
        self.small = false
    }
    fn finish(&mut self, text: String) {
        if let Some(job) = self.job.take() {
            self.remember(format!("Użytkownik: {}", job.goal));
            self.remember(format!("Dive: {text}"))
        }
        self.output = text;
        self.status.clear();
        self.pending = None;
        self.busy = false;
        self.small = false;
        self.automatic = false;
    }
    fn got(&mut self, p: Plan) {
        self.busy = false;
        self.status.clear();
        let s = &p.step;
        if s.action == Kind::Wait {
            self.advance("Odczekano".into());
            return;
        }
        if !s.input() {
            if !matches!(s.action, Kind::Answer | Kind::Clear) {
                self.marks.push(s.clone());
                self.marks.extend(s.marks.iter().cloned());
                if let Err(e) = self.layer.show(&self.marks) {
                    self.fail(e);
                    return;
                }
            }
            let t = s.desc();
            self.finish(if t.is_empty() { "Gotowe.".into() } else { t });
            return;
        }
        if self.config.guide {
            self.fail("Sterowanie jest wyłączone.".into());
            return;
        }
        let key = s.desc();
        if key == self.last_action {
            self.repeated += 1
        } else {
            self.repeated = 0
        }
        if self.repeated >= 2 {
            self.fail("Model powtarza ten sam krok. Zatrzymano.".into());
            return;
        }
        self.last_action = key;
        if s.pointer() {
            self.marks.push(s.clone());
            if let Err(e) = self.layer.show(&self.marks) {
                self.fail(e);
                return;
            }
        }
        let auto = self.automatic
            && s.navigation(&p.view.items)
            && p.dest == p.view.hwnd
            && !self.settings
            && !self.small;
        self.pending = Some(Pending {
            p,
            input_time: desktop::input_time(),
            automatic: auto.then(|| Instant::now() + Duration::from_millis(1800)),
        });
        self.small = false
    }
    fn approve(&mut self) {
        let Some(Pending { p, .. }) = self.pending.take() else {
            return;
        };
        if self.config.guide || !self.job.as_ref().is_some_and(|j| !j.guide) {
            self.fail("Sterowanie wyłączone.".into());
            return;
        }
        self.erase();
        self.busy = true;
        self.status = "Sprawdzam pozycję celu…".into();
        let b = self.bus(false);
        let delay = [180, 110, 60][self.config.speed];
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(170));
            if b.alive().is_err() {
                return;
            }
            if desktop::changed(&p.view) || desktop::title(p.dest) != p.title {
                b.emit(Event::Applied(Err(
                    "Ekran zmienił się od podglądu. Akcja anulowana.".into(),
                )));
                return;
            }
            b.emit(Event::Status("Wykonuję zatwierdzony krok…".into()));
            let res = desktop::perform(&p.step, p.view.screen, p.dest, &b, delay)
                .map(|_| format!("{} · {}", p.step.desc(), p.step.why));
            b.emit(Event::Applied(res))
        });
    }
    fn advance(&mut self, result: String) {
        let Some(j) = &mut self.job else { return };
        j.history.push(format!("Wykonano: {}", short(&result, 400)));
        j.step += 1;
        j.target = self.active;
        if matches!(
            j.goal.to_lowercase().as_str(),
            "przewiń w dół" | "niżej" | "przewiń w górę" | "wyżej"
        ) {
            self.finish("Przewinięto.".into());
            return;
        }
        if j.goal.starts_with('=') {
            self.finish("Wpisano tekst.".into());
            return;
        }
        self.request(None, [1050, 590, 340][self.config.speed])
    }
    fn speech(&mut self, text: String, done: bool, level: f32) {
        self.level = 0.4 * self.level + 0.6 * level;
        self.partial = if done { String::new() } else { text.clone() };
        if done && !text.is_empty() {
            self.submit(text);
            return;
        }
        if !done
            && !text.is_empty()
            && self.next_frame < Instant::now()
            && !self.camera.swap(true, Ordering::SeqCst)
        {
            self.next_frame = Instant::now() + Duration::from_millis(460);
            let active = self.active;
            let b = self.bus(true);
            let camera = self.camera.clone();
            let uia = self.config.uia;
            thread::spawn(move || {
                if let Ok(v) = desktop::look(active, uia) {
                    b.emit(Event::Camera(v))
                }
                camera.store(false, Ordering::SeqCst);
            });
        }
    }
    fn events(&mut self) {
        let current = desktop::foreground();
        if desktop::external(current) {
            self.active = current
        }
        while let Ok(h) = self.hot.try_recv() {
            match h {
                Hot::Stop => self.stop(),
                Hot::Toggle => {
                    if current == self.own && !self.small {
                        self.small = true;
                        self.settings = false
                    } else {
                        self.activate()
                    }
                }
                Hot::Voice => {
                    self.activate();
                    self.microphone()
                }
            }
        }
        while let Ok((id, mic, event)) = self.rx.try_recv() {
            if id
                != if mic {
                    self.voice.load(Ordering::SeqCst)
                } else {
                    self.clock.load(Ordering::SeqCst)
                }
            {
                continue;
            }
            match event {
                Event::Status(t) => self.status = t,
                Event::Ready(Ok(p)) => self.got(p),
                Event::Ready(Err(e)) | Event::Applied(Err(e)) => self.fail(e),
                Event::Applied(Ok(t)) => self.advance(t),
                Event::Camera(v) => self.cache = Some((Instant::now(), v)),
                Event::Speech(t, d, l) => self.speech(t, d, l),
                Event::Muted(r) => {
                    self.mute();
                    if let Err(e) = r {
                        self.error = e
                    }
                    self.small = false
                }
                Event::Models(r) => {
                    self.installed = r.ok();
                    if let Some(list) = self.installed {
                        if !list[self.config.model] && self.config.intro {
                            if let Some(i) = list.iter().position(|v| *v) {
                                self.config.model = i
                            }
                        }
                    }
                }
                Event::Finished(r) => {
                    self.maintenance = false;
                    self.busy = false;
                    self.status.clear();
                    match r {
                        Ok(t) => self.output = t,
                        Err(e) => self.error = e,
                    }
                    self.refresh()
                }
            }
        }
        if self
            .cache
            .as_ref()
            .is_some_and(|(t, _)| t.elapsed() > Duration::from_secs(2))
        {
            self.cache = None
        }
        if let Some(deadline) = self.pending.as_ref().and_then(|p| p.automatic) {
            if self.small
                || self.settings
                || self.pending.as_ref().is_some_and(|p| {
                    desktop::input_time() != p.input_time || p.p.dest != self.active
                })
            {
                if let Some(p) = self.pending.as_mut() {
                    p.automatic = None;
                }
                self.automatic = false;
            } else if Instant::now() >= deadline {
                self.approve()
            } else {
                self.ctx.request_repaint_after(Duration::from_millis(60))
            }
        }
    }
    fn position(&mut self, ctx: &Context, size: egui::Vec2) {
        if self.size == size {
            return;
        }
        let ppp = ctx.pixels_per_point();
        let d = desktop::screen();
        let w = d.w as f32 / ppp;
        let h = d.h as f32 / ppp;
        let mut p = match self.last_position {
            Some(p) => p + vec2((self.size.x - size.x) * 0.5, 0.),
            None => pos2(
                match self.config.corner {
                    0 => 12.,
                    2 => w - size.x - 12.,
                    _ => (w - size.x) * 0.5,
                },
                10.,
            ),
        };
        p.x = p.x.clamp(0., (w - size.x).max(0.));
        p.y = p.y.clamp(0., (h - size.y).max(0.));
        self.last_position = Some(p);
        ctx.send_viewport_cmd(VC::InnerSize(size));
        ctx.send_viewport_cmd(VC::OuterPosition(p));
        self.size = size;
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.events();
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::D)) {
            self.microphone()
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.settings {
                self.settings = false;
                self.config.save()
            } else if self.busy || self.pending.is_some() || self.mic {
                self.stop()
            } else {
                self.erase();
                self.small = true
            }
        }
        self.render(ctx);
        if self.busy || self.mic {
            ctx.request_repaint_after(Duration::from_millis(45));
        } else {
            ctx.request_repaint_after(Duration::from_millis(350))
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.stop();
        self.config.save()
    }
}
