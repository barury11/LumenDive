#![cfg_attr(windows, windows_subsystem = "windows")]
mod brain;
#[cfg(windows)]
mod desktop;
mod ink;
#[cfg(not(windows))]
mod preview;
#[cfg(windows)]
mod voice;
#[cfg(not(windows))]
use preview::{desktop, voice};
mod ui;
use brain::*;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
type R<T> = Result<T, String>;
fn err(e: impl ToString) -> String {
    e.to_string()
}
fn short(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn home() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("LumenDive")
}
#[cfg(windows)]
fn system(name: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32")
            .join(name),
    );
    c.creation_flags(0x08000000);
    c
}
enum Hot {
    Toggle,
    Voice,
    Stop,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Config {
    guide: bool,
    model: usize,
    speed: usize,
    prefs: String,
    uia: bool,
    corner: usize,
    intro: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            guide: true,
            model: 0,
            speed: 1,
            prefs: String::new(),
            uia: true,
            corner: 1,
            intro: true,
        }
    }
}
impl Config {
    fn load() -> Self {
        let mut cfg: Self = std::fs::read(home().join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        cfg.model = cfg.model.min(2);
        cfg.corner = cfg.corner.min(2);
        cfg.speed = cfg.speed.min(2);
        cfg
    }
    fn save(&self) {
        if std::fs::create_dir_all(home()).is_ok() {
            if let Ok(data) = serde_json::to_vec_pretty(self) {
                let _ = std::fs::write(home().join("settings.json"), data);
            }
        }
    }
}
struct Plan {
    step: Step,
    view: View,
    dest: isize,
    title: String,
}
enum Event {
    Status(String),
    Ready(R<Plan>),
    Applied(R<String>),
    Finished(R<String>),
    Models(R<[bool; 3]>),
    Speech(String, bool, f32),
    Muted(R<()>),
    Camera(View),
}
#[derive(Clone)]
struct Bus {
    ctx: egui::Context,
    tx: Sender<(u64, bool, Event)>,
    gen: u64,
    clock: Arc<AtomicU64>,
    mic: bool,
}
impl Bus {
    fn alive(&self) -> R<()> {
        if self.clock.load(Ordering::SeqCst) != self.gen {
            Err("Przerwano.".into())
        } else {
            Ok(())
        }
    }
    fn emit(&self, v: Event) {
        if self.alive().is_ok() {
            let _ = self.tx.send((self.gen, self.mic, v));
            self.ctx.request_repaint();
        }
    }
}
fn next(b: &Bus, job: &Job, uia: bool, cache: Option<View>) -> R<Plan> {
    b.alive()?;
    let mut view = if let Some(view) = cache {
        view
    } else {
        desktop::look(job.target, uia)?
    };
    b.emit(Event::Status(format!(
        "Analizuję obraz  ·  {}",
        MODELS[job.model]
    )));
    let step = brain::plan(job, &view, b)?;
    b.alive()?;
    view.frame.clear();
    view.frame.shrink_to_fit();
    let dest = desktop::destination(&step, &view);
    let title = desktop::title(dest);
    if step.input() && !desktop::external(dest) {
        return Err("Cel jest zasłonięty lub nieaktywny. Przesuń pasek albo wybierz okno i spróbuj ponownie.".into());
    }
    Ok(Plan {
        step,
        view,
        dest,
        title,
    })
}
fn self_test() -> R<()> {
    let d = Screen { w: 256, h: 200 };
    let s: Step =
        serde_json::from_str(r#"{"action":"point","x":500,"y":500,"text":"Test"}"#).map_err(err)?;
    let pix = ink::draw(d, &[s], 1.)?;
    if pix.pixels().iter().all(|v| v.alpha() == 0) {
        return Err("ink".into());
    }
    let _ = encode(&[10; 3 * 16 * 16], 16, 16)?;
    #[cfg(windows)]
    desktop::self_test()?;
    Ok(())
}
fn main() -> eframe::Result {
    if std::env::args().nth(1).as_deref() == Some("--self-test") {
        std::process::exit(if self_test().is_ok() { 0 } else { 1 })
    }
    let mut rgba = vec![];
    for y in 0..64 {
        for x in 0..64 {
            let r = ((x as f32 - 31.5).powi(2) + (y as f32 - 31.5).powi(2)).sqrt();
            let c = if r >= 31. {
                [0, 0, 0, 0]
            } else if y > 11
                && y < 48
                && (x as f32 - 31.5).abs() < (y - 11) as f32 * 0.57
                && y < 49 - ((x as f32 - 31.5).abs() * 0.55) as i32
            {
                [29, 48, 82, 255]
            } else {
                [206 - y as u8, 236 - y as u8 / 2, 255, 255]
            };
            rgba.extend(c)
        }
    }
    let opt = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(egui::IconData {
                rgba,
                width: 64,
                height: 64,
            })
            .with_inner_size([492., 92.])
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_position([30., 14.])
            .with_active(false),
        ..Default::default()
    };
    eframe::run_native(
        "Lumen Dive",
        opt,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}
