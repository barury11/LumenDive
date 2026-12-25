use super::*;
use egui::*;
const WHITE: Color32 = Color32::from_rgb(248, 250, 255);
const SOFT: Color32 = Color32::from_rgb(188, 202, 223);
const SKY: Color32 = Color32::from_rgb(161, 208, 255);
const INK: Color32 = Color32::from_rgb(17, 29, 53);
const PEACH: Color32 = Color32::from_rgb(255, 176, 160);
fn glass(ui: &Ui, r: Rect, active: bool, round: f32) {
    let p = ui.painter();
    for i in 1..=7 {
        p.rect_filled(
            r.translate(vec2(0., 2.)).expand(i as f32),
            round + i as f32,
            Color32::from_black_alpha(6),
        );
    }
    let (top, bot) = if active {
        ([51., 92., 137.], [67., 70., 116.])
    } else {
        ([48., 64., 77.], [45., 48., 60.])
    };
    let n = r.height().ceil() as usize;
    let mut mesh = Mesh::default();
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let y = f * r.height();
        let q = (round - y.min(r.height() - y)).max(0.);
        let inset = round - (round * round - q * q).max(0.).sqrt();
        let v = |index: usize| {
            (top[index] + (bot[index] - top[index]) * f + 8. * (1. - f).powi(5)) as u8
        };
        let c = Color32::from_rgba_unmultiplied(v(0), v(1), v(2), 243);
        for x in [r.left() + inset, r.right() - inset] {
            mesh.colored_vertex(pos2(x, r.top() + y), c)
        }
        if i != 0 {
            let a = 2 * i as u32;
            mesh.add_triangle(a - 2, a - 1, a);
            mesh.add_triangle(a, a - 1, a + 1)
        }
    }
    p.add(Shape::mesh(mesh));
    p.rect_stroke(
        r,
        round,
        Stroke::new(1.15, Color32::from_white_alpha(120)),
        StrokeKind::Inside,
    );
    p.rect_stroke(
        r.shrink(2.),
        round - 2.,
        Stroke::new(2.4, Color32::from_white_alpha(15)),
        StrokeKind::Inside,
    );
}
fn font(n: f32) -> FontId {
    FontId::proportional(n)
}
fn txt(s: impl Into<String>, n: f32, c: Color32) -> RichText {
    RichText::new(s).size(n).color(c)
}
fn button(s: &str) -> Button<'_> {
    Button::new(txt(s, 14., WHITE))
        .corner_radius(17)
        .fill(Color32::from_white_alpha(20))
}
fn primary(s: &str) -> Button<'_> {
    Button::new(txt(s, 14., INK).strong())
        .fill(WHITE)
        .corner_radius(17)
}
fn pearl(ui: &Ui, c: Pos2, r: f32) {
    let p = ui.painter();
    p.circle_filled(c, r + 1., Color32::from_white_alpha(160));
    for i in (0..=18).rev() {
        let f = i as f32 / 18.;
        p.circle_filled(
            c - vec2(0., r * 0.18 * (1. - f)),
            r * f,
            Color32::from_rgb((176. + 30. * f) as u8, (212. + 16. * f) as u8, 251),
        );
    }
    let tip = c - vec2(0., r * 0.57);
    let l = c + vec2(-r * 0.53, r * 0.44);
    let rr = c + vec2(r * 0.53, r * 0.44);
    let mid = c + vec2(0., r * 0.22);
    p.add(Shape::convex_polygon(vec![tip, l, mid], INK, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![tip, mid, rr], INK, Stroke::NONE));
}
fn mic(ui: &Ui, c: Pos2) {
    let p = ui.painter();
    let s = Stroke::new(1.85, WHITE);
    p.rect_stroke(
        Rect::from_center_size(c - vec2(0., 4.), vec2(8., 14.)),
        4.,
        s,
        StrokeKind::Middle,
    );
    let path: Vec<_> = (0..=16)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 16.;
            c + vec2(a.cos() * 8., a.sin() * 8. - 1.)
        })
        .collect();
    p.add(Shape::line(path, s));
    p.line_segment([c + vec2(0., 7.), c + vec2(0., 11.)], s);
}
fn wave(ui: &Ui, c: Pos2, level: f32) {
    let t = ui.input(|i| i.time) as f32;
    for i in -2..=2 {
        let h = 5. + (7. + 17. * level) * ((t * 6.2 + i as f32 * 0.77).sin() * 0.5 + 0.5);
        ui.painter().rect_filled(
            Rect::from_center_size(c + vec2(i as f32 * 5., 0.), vec2(2.8, h)),
            2.,
            WHITE,
        );
    }
}
fn round_hit(ui: &mut Ui, c: Pos2, r: f32, name: &str) -> bool {
    let hit = ui
        .interact(
            Rect::from_center_size(c, Vec2::splat(2. * r)),
            Id::new(name),
            Sense::click(),
        )
        .on_hover_text(name)
        .on_hover_cursor(CursorIcon::PointingHand);
    if hit.hovered() {
        ui.painter()
            .circle_filled(c, r, Color32::from_white_alpha(26));
    }
    hit.clicked()
}
pub(super) fn style(ctx: &Context) {
    let mut v = Visuals::dark();
    v.override_text_color = Some(WHITE);
    v.hyperlink_color = SKY;
    v.extreme_bg_color = Color32::from_black_alpha(45);
    v.selection.bg_fill = Color32::from_rgb(68, 107, 162);
    v.selection.stroke = Stroke::new(1., WHITE);
    v.widgets.inactive.corner_radius = 9.into();
    v.widgets.hovered.corner_radius = 9.into();
    v.widgets.active.corner_radius = 9.into();
    v.widgets.hovered.bg_stroke = Stroke::new(1., SKY);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(7., 7.);
        s.spacing.button_padding = vec2(11., 6.);
        s.text_styles.insert(TextStyle::Body, font(14.5));
        s.text_styles.insert(TextStyle::Button, font(14.));
    });
}
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(3.);
    ui.label(txt(title, 12., SKY).strong());
}
impl App {
    fn minimize(&mut self) {
        self.settings = false;
        self.small = true;
        self.config.save()
    }
    fn panel_click(&mut self, ui: &mut Ui, area: Rect, id: &str) -> bool {
        let h = ui
            .interact(area, Id::new(id), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Grab);
        if h.drag_started() {
            self.ctx.send_viewport_cmd(VC::StartDrag)
        }
        if h.drag_stopped() {
            self.last_position = self.ctx.input(|i| i.viewport().outer_rect.map(|r| r.min))
        }
        h.clicked()
    }
    fn top(&mut self, ui: &mut Ui, rect: Rect) {
        let active = self.mic || self.busy || self.pending.is_some();
        glass(ui, rect, active, rect.height() / 2.);
        let c = rect.left_center() + vec2(28., 0.);
        pearl(ui, c, 15.);
        if self.panel_click(ui, Rect::from_center_size(c, vec2(43., 48.)), "pearl") {
            self.settings = !self.settings;
            if self.settings {
                self.refresh()
            } else {
                self.config.save()
            }
        }
        if self.panel_click(
            ui,
            Rect::from_min_size(
                rect.left_top() + vec2(45., 0.),
                vec2(rect.width() - 98., 9.),
            ),
            "drag",
        ) {
            self.minimize()
        }
        let end = rect.right_center() - vec2(29., 0.);
        let mut w = rect.width() - 110.;
        if active {
            if round_hit(ui, end, 20., "Stop  ·  2 × Esc") {
                self.stop()
            }
            ui.painter().circle_filled(end, 18., WHITE);
            ui.painter().rect_filled(
                Rect::from_center_size(end, Vec2::splat(13.)),
                3.,
                Color32::from_rgb(53, 83, 128),
            );
            let voice_c = end - vec2(46., 0.);
            if self.mic {
                wave(ui, voice_c, self.level)
            } else {
                mic(ui, voice_c)
            }
            if round_hit(ui, voice_c, 18., "Włącz lub wyłącz mikrofon") {
                self.microphone()
            }
            w -= 46.;
        } else if self.input.trim().is_empty() {
            mic(ui, end);
            if round_hit(ui, end, 20., "Mów po polsku  ·  Ctrl+D") {
                self.microphone()
            }
        } else {
            ui.painter().circle_filled(end, 18., WHITE);
            let stroke = Stroke::new(2., INK);
            ui.painter()
                .line_segment([end - vec2(0., 8.), end + vec2(0., 8.)], stroke);
            ui.painter().add(Shape::line(
                vec![end - vec2(7., 1.), end - vec2(0., 8.), end + vec2(7., -1.)],
                stroke,
            ));
            if round_hit(ui, end, 20., "Wyślij  ·  Enter") {
                self.submit(self.input.clone())
            }
        }
        let hint = if !self.partial.is_empty() {
            short(&self.partial, 55)
        } else if self.busy || self.pending.is_some() {
            "Doprecyzuj polecenie…".into()
        } else if self.mic {
            "Mów lub pisz…".into()
        } else if self.config.guide {
            "Pokaż mi, jak…".into()
        } else {
            "Steruj komputerem…".into()
        };
        let id = Id::new("prompt");
        let area = Rect::from_min_size(pos2(c.x + 24., c.y - 15.), vec2(w, 30.));
        let edit = ui.put(
            area,
            TextEdit::singleline(&mut self.input)
                .font(font(17.))
                .frame(false)
                .vertical_align(Align::Center)
                .char_limit(1800)
                .id(id)
                .hint_text(txt(hint, 17., Color32::from_rgb(214, 225, 239))),
        );
        if self.focus {
            edit.request_focus();
            self.focus = false
        }
        if edit.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && !self.input.trim().is_empty()
        {
            self.submit(self.input.clone())
        }
    }
    fn config_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(txt("Lumen Dive", 22., WHITE).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(button("Zamknij program")).clicked() {
                    self.ctx.send_viewport_cmd(VC::Close)
                }
                if ui.add(button("Zwiń")).clicked() {
                    self.minimize()
                }
            });
        });
        if self.config.intro {
            ui.label(txt("Zapytaj o to, co widzisz. Dive wskaże miejsce na ekranie lub zaproponuje kolejny ruch.",14.,SOFT));
        }
        ui.horizontal(|ui| {
            section(ui, "LOKALNY MODEL");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("Odśwież").clicked() {
                    self.refresh()
                }
                ui.label(txt(
                    if self.installed.is_some() {
                        "Ollama działa"
                    } else {
                        "Brak połączenia"
                    },
                    12.,
                    if self.installed.is_some() { SKY } else { PEACH },
                ));
            });
        });
        ui.add_enabled_ui(!self.maintenance, |ui| {
            if self.installed.is_none() {
                ui.horizontal(|ui| {
                    #[cfg(windows)]
                    if ui.add(button("Uruchom Ollamę")).clicked() {
                        let exe = home()
                            .parent()
                            .unwrap()
                            .join("Programs/Ollama/ollama app.exe");
                        if std::process::Command::new(exe).spawn().is_ok() {
                            let b = self.bus(false);
                            thread::spawn(move || {
                                for _ in 0..15 {
                                    thread::sleep(Duration::from_secs(1));
                                    if b.alive().is_err() {
                                        return;
                                    }
                                    if let Ok(list) = models() {
                                        b.emit(crate::Event::Models(Ok(list)));
                                        return;
                                    }
                                }
                                b.emit(crate::Event::Models(Err("Ollama offline".into())))
                            });
                        } else {
                            self.error = "Nie znaleziono Ollamy w standardowej lokalizacji.".into()
                        }
                    }
                    ui.hyperlink_to("Pobierz Ollamę", "https://ollama.com/download/windows");
                    ui.label(txt("Potem odśwież.", 13., SOFT));
                });
            }
            let width = (ui.available_width() - 14.) / 3.;
            ui.horizontal(|ui| {
                for i in 0..3 {
                    let ready = self.installed.is_some_and(|a| a[i]);
                    let selected = i == self.config.model;
                    let (r, resp) = ui.allocate_exact_size(vec2(width, 53.), Sense::click());
                    let color = if selected {
                        Color32::from_rgb(57, 86, 124)
                    } else {
                        Color32::from_white_alpha(14)
                    };
                    ui.painter().rect_filled(r, 12., color);
                    if resp.hovered() || selected {
                        ui.painter().rect_stroke(
                            r,
                            12.,
                            Stroke::new(1., if selected { SKY } else { SOFT }),
                            StrokeKind::Inside,
                        );
                    }
                    ui.painter().text(
                        r.left_top() + vec2(11., 8.),
                        Align2::LEFT_TOP,
                        ["Qwen 3.5   4B", "Qwen 3.5   9B", "Qwen 3.5   2B"][i],
                        font(14.),
                        WHITE,
                    );
                    ui.painter().text(
                        r.left_top() + vec2(11., 29.),
                        Align2::LEFT_TOP,
                        if ready { "Zainstalowany" } else { SIZES[i] },
                        font(12.),
                        if ready { SKY } else { SOFT },
                    );
                    if resp.clicked() {
                        self.config.model = i;
                        self.config.save();
                        self.error.clear()
                    }
                }
            });
            if self.installed.is_some_and(|a| !a[self.config.model])
                && ui
                    .add(primary(&format!(
                        "Pobierz model  ·  około {}",
                        SIZES[self.config.model]
                    )))
                    .clicked()
            {
                self.install(true)
            }
            section(ui, "SPOSÓB PRACY");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.config.guide, true, "Pokaż");
                ui.selectable_value(&mut self.config.guide, false, "Działaj");
                ui.separator();
                for (i, n) in ["Powoli", "Normalnie", "Szybko"].iter().enumerate() {
                    ui.selectable_value(&mut self.config.speed, i, *n);
                }
            });
            ui.label(txt(
                if self.config.guide {
                    "Tylko odpowiedzi, wskazówki i rysowanie na ekranie."
                } else {
                    "Sprawdź każdy krok. Ruch myszą wstrzymuje tryb Auto."
                },
                13.,
                SOFT,
            ));
            if !self.config.guide {
                ui.checkbox(
                    &mut self.automatic,
                    "Auto  ·  przewijanie, nawigacja i menu po 1,8 s",
                );
            }
            ui.checkbox(
                &mut self.config.uia,
                "Rozpoznawaj kontrolki aktywnego okna przez Windows",
            );
            ui.horizontal(|ui| {
                ui.label(txt("Położenie", 13., SOFT));
                for (i, n) in ["Lewa", "Środek", "Prawa"].iter().enumerate() {
                    if ui
                        .selectable_value(&mut self.config.corner, i, *n)
                        .changed()
                    {
                        self.last_position = None;
                        self.size = Vec2::ZERO;
                    }
                }
            });
            ui.add(
                TextEdit::singleline(&mut self.config.prefs)
                    .desired_width(f32::INFINITY)
                    .char_limit(600)
                    .hint_text("Własne instrukcje, np. „odpowiadaj krótko”"),
            );
            section(ui, "GŁOS  /  POLSKI");
            if !voice::ready() {
                if ui.add(button("Pobierz Vosk PL  ·  około 67 MB")).clicked() {
                    self.install(false)
                }
            } else {
                ui.label(txt(
                    "Pakiet offline zainstalowany. Użyj ikony mikrofonu.",
                    13.,
                    SKY,
                ));
            }
        });
        ui.label(txt("Dive analizuje cały ekran główny lokalnie po wysłaniu polecenia i w trakcie mówienia. Mikrofon wysyła rozpoznane frazy automatycznie. Ukryj prywatne dane.",13.,SOFT));
        if self.maintenance {
            ui.label(txt(&self.status, 14., SKY));
            if ui.add(button("Przerwij")).clicked() {
                self.stop()
            }
        }
        if !self.error.is_empty() {
            ui.label(txt(&self.error, 14., PEACH));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui
                .add(primary(if self.config.intro {
                    "Zacznij"
                } else {
                    "Gotowe"
                }))
                .clicked()
            {
                self.config.intro = false;
                self.settings = false;
                self.config.save();
                self.focus = true;
                self.error.clear()
            }
            ui.label(txt(
                "Ctrl+Shift+Spacja  ·  pasek       2 × Esc  ·  stop",
                12.,
                SOFT,
            ));
        });
    }
    fn detail(&mut self, ui: &mut Ui) {
        if !self.error.is_empty() {
            ui.label(txt(&self.error, 15., PEACH));
        }
        if let Some(pending) = &self.pending {
            let desc = pending.p.step.desc();
            let title = short(&pending.p.title, 43);
            let why = short(&pending.p.step.why, 100);
            let auto = pending.automatic;
            ui.label(txt(
                format!(
                    "KROK {}    /    {}",
                    self.job.as_ref().map_or(1, |j| j.step + 1),
                    title
                ),
                12.,
                SKY,
            ));
            ScrollArea::vertical()
                .id_salt("detail")
                .max_height(92.)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(
                        Label::new(txt(desc, 16., WHITE).strong())
                            .wrap()
                            .selectable(true),
                    );
                    if !why.is_empty() {
                        ui.add(Label::new(txt(why, 14., SOFT)).wrap());
                    }
                });
            if let Some(t) = auto {
                ui.add(
                    ProgressBar::new(
                        1. - t.saturating_duration_since(Instant::now()).as_secs_f32() / 1.8,
                    )
                    .desired_height(3.),
                );
            }
            ui.horizontal(|ui| {
                if ui.add(primary("Wykonaj krok")).clicked() {
                    self.approve()
                }
                if ui.add(button("Odrzuć")).clicked() {
                    self.stop()
                }
                if ui.add(button("Sprawdź ponownie")).clicked() {
                    self.pending = None;
                    self.erase();
                    self.request(None, 0)
                }
            });
        } else if self.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(txt(&self.status, 14., SKY));
            });
            if let Some(j) = &self.job {
                ui.add(Label::new(txt(&j.goal, 14., SOFT)).truncate());
            }
        } else if !self.output.is_empty() {
            ScrollArea::vertical()
                .id_salt("answer")
                .auto_shrink([false, true])
                .max_height(138.)
                .show(ui, |ui| {
                    ui.add(
                        Label::new(txt(&self.output, 15., WHITE))
                            .wrap()
                            .selectable(true),
                    );
                });
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !self.busy && self.pending.is_none() {
                if ui.small_button("Wyczyść").clicked() {
                    self.output.clear();
                    self.error.clear();
                    self.erase()
                }
                if !self.output.is_empty() && ui.small_button("Kopiuj").clicked() {
                    ui.ctx().copy_text(self.output.clone())
                }
                if ui.small_button("Nowa sesja").clicked() {
                    self.stop();
                    self.history.clear();
                    self.output.clear();
                    self.input.clear()
                }
            }
            ui.label(txt("2 × Esc   Stop", 12., SOFT));
        });
    }
    pub(super) fn render(&mut self, ctx: &Context) {
        let panel = if self.settings {
            1
        } else if self.pending.is_some()
            || self.busy
            || !self.output.is_empty()
            || !self.error.is_empty()
        {
            2
        } else {
            0
        };
        let h = (desktop::screen().h as f32 / ctx.pixels_per_point() - 24.).clamp(280., 640.);
        let (w, height) = if self.small {
            (126., 62.)
        } else if panel == 1 {
            (504., h)
        } else if panel == 2 {
            (
                478.,
                if self.busy {
                    184.
                } else if self.pending.is_some() || self.output.chars().count() > 104 {
                    292.
                } else {
                    212.
                },
            )
        } else {
            (434., 76.)
        };
        self.position(ctx, vec2(w, height));
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let r = Rect::from_min_size(
                pos2(9., 6.),
                vec2(w - 18., if self.small { 44. } else { 56. }),
            );
            if self.small {
                glass(ui, r, self.mic || self.busy, 22.);
                pearl(ui, r.left_center() + vec2(23., 0.), 14.);
                if self.mic || self.busy {
                    wave(ui, r.center() + vec2(8., 0.), self.level)
                } else {
                    ui.painter().text(
                        r.center() + vec2(10., 0.),
                        Align2::CENTER_CENTER,
                        "Dive",
                        font(14.),
                        WHITE,
                    );
                }
                let end = r.right_center() - vec2(14., 0.);
                ui.painter().circle_filled(
                    end,
                    4.,
                    if self.busy || self.mic || self.pending.is_some() {
                        PEACH
                    } else {
                        SKY
                    },
                );
                if self.panel_click(ui, r, "compact") {
                    self.activate()
                }
                return;
            }
            self.top(ui, r);
            if panel != 0 {
                let bg = Rect::from_min_max(pos2(9., 70.), pos2(w - 9., height - 10.));
                glass(ui, bg, false, 22.);
                let area = bg.shrink2(vec2(17., 13.));
                ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                    ui.set_clip_rect(area);
                    ScrollArea::vertical()
                        .id_salt(panel)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if panel == 1 {
                                self.config_page(ui)
                            } else {
                                self.detail(ui)
                            }
                        });
                });
            }
        });
    }
}
