//! Non-Windows builds exercise the layout and planner, with OS actions disabled.
use crate::*;
pub mod desktop {
    use super::*;
    pub fn setup(_: &eframe::CreationContext<'_>) -> isize {
        1
    }
    pub fn screen() -> Screen {
        Screen { w: 1280, h: 900 }
    }
    pub fn hotkeys(_: egui::Context, _: Sender<Hot>, _: Arc<AtomicU64>) {}
    pub fn target(_: isize) -> isize {
        0
    }
    pub fn title(_: isize) -> String {
        String::new()
    }
    pub fn input_time() -> u32 {
        0
    }
    pub fn foreground() -> isize {
        0
    }
    pub fn external(_: isize) -> bool {
        false
    }
    pub fn destination(_: &Step, _: &View) -> isize {
        0
    }
    pub fn changed(_: &View) -> bool {
        true
    }
    pub fn look(_: isize, _: bool) -> R<View> {
        Err("Funkcja wymaga Windows.".into())
    }
    pub fn perform(_: &Step, _: Screen, _: isize, _: &Bus, _: u64) -> R<()> {
        Err("Windows only".into())
    }
    pub struct Layer;
    impl Layer {
        pub fn new() -> Self {
            Self
        }
        pub fn clear(&mut self) {}
        pub fn show(&mut self, _: &[Step]) -> R<()> {
            Ok(())
        }
    }
}
pub mod voice {
    use super::*;
    pub fn ready() -> bool {
        false
    }
    pub fn install(_: &Bus) -> R<()> {
        Err("Windows only".into())
    }
    pub fn listen(_: &Bus) -> R<()> {
        Err("Windows only".into())
    }
}
