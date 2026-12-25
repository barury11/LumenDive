//! Primary monitor, native input and a separate transparent annotation window.
use crate::{brain::*, *};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
pub fn screen() -> Screen {
    unsafe {
        Screen {
            w: GetSystemMetrics(SM_CXSCREEN),
            h: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}
pub fn setup(cc: &eframe::CreationContext<'_>) -> isize {
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(win) = handle.as_raw() {
            let hwnd = win.hwnd.get();
            unsafe {
                SetWindowDisplayAffinity(hwnd as HWND, WDA_EXCLUDEFROMCAPTURE);
            }
            return hwnd;
        }
    }
    0
}
pub fn input_time() -> u32 {
    unsafe {
        let mut i = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        GetLastInputInfo(&mut i);
        i.dwTime
    }
}
pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() as isize }
}
pub fn external(h: isize) -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h as HWND, &mut pid);
        pid != 0
            && pid != std::process::id()
            && IsWindowVisible(h as HWND) != 0
            && IsIconic(h as HWND) == 0
    }
}
pub fn target(own: isize) -> isize {
    unsafe {
        let f = foreground();
        if external(f) {
            return f;
        }
        let mut h = GetWindow(own as HWND, GW_HWNDNEXT);
        for _ in 0..128 {
            if h.is_null() {
                break;
            }
            if external(h as isize)
                && GetWindowTextLengthW(h) > 0
                && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
            {
                return h as isize;
            }
            h = GetWindow(h, GW_HWNDNEXT)
        }
        0
    }
}
pub fn title(h: isize) -> String {
    unsafe {
        let mut text = [0; 240];
        let n = GetWindowTextW(h as HWND, text.as_mut_ptr(), 240);
        String::from_utf16_lossy(&text[..n as usize])
    }
}
fn under(x: i32, y: i32) -> isize {
    unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) as isize }
}
pub fn hotkeys(ctx: egui::Context, tx: Sender<Hot>, stop: Arc<AtomicU64>) {
    thread::spawn(move || {
        let mut prev = [false; 3];
        let mut last = None;
        loop {
            let down = |k: u16| unsafe { GetAsyncKeyState(k as i32) < 0 };
            let mods = down(VK_CONTROL) && down(VK_SHIFT);
            let now = [mods && down(VK_SPACE), mods && down(0x44), down(VK_ESCAPE)];
            for i in 0..3 {
                if now[i] && !prev[i] {
                    let event = match i {
                        0 => Hot::Toggle,
                        1 => Hot::Voice,
                        _ => {
                            let t = Instant::now();
                            let second =
                                last.is_some_and(|p| t.duration_since(p) < Duration::from_secs(1));
                            last = Some(t);
                            if !second {
                                continue;
                            }
                            last = None;
                            stop.fetch_add(1, Ordering::SeqCst);
                            Hot::Stop
                        }
                    };
                    if tx.send(event).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            }
            prev = now;
            thread::sleep(Duration::from_millis(32));
        }
    });
}
struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    original: HGDIOBJ,
    data: *mut u8,
    len: usize,
}
impl Dib {
    fn make(w: i32, h: i32) -> R<Self> {
        if w <= 0 || h <= 0 || w as i64 * h as i64 > 36_000_000 {
            return Err("Nieobsługiwany rozmiar ekranu.".into());
        }
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err("Błąd GDI.".into());
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut data = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
            if bmp.is_null() || data.is_null() {
                DeleteDC(dc);
                return Err("Brak pamięci dla obrazu pulpitu.".into());
            }
            let original = SelectObject(dc, bmp);
            Ok(Self {
                dc,
                bmp,
                original,
                data: data.cast(),
                len: (w * h * 4) as usize,
            })
        }
    }
    fn bytes(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.data, self.len) }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
fn grab(d: Screen, w: i32, h: i32) -> R<Vec<u8>> {
    let mut dst = Dib::make(w, h)?;
    unsafe {
        let src = GetDC(null_mut());
        if src.is_null() {
            return Err("Brak dostępu do ekranu.".into());
        }
        SetStretchBltMode(dst.dc, HALFTONE);
        SetBrushOrgEx(dst.dc, 0, 0, null_mut());
        let ok = StretchBlt(
            dst.dc,
            0,
            0,
            w,
            h,
            src,
            0,
            0,
            d.w,
            d.h,
            SRCCOPY | CAPTUREBLT,
        );
        GdiFlush();
        ReleaseDC(null_mut(), src);
        if ok == 0 {
            return Err("Nie udało się odczytać obrazu.".into());
        }
    }
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for px in dst.bytes().chunks_exact(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]])
    }
    Ok(rgb)
}
fn controls(h: isize, d: Screen) -> Vec<Control> {
    if !external(h) {
        return vec![];
    }
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    if ACTIVE.swap(true, Ordering::SeqCst) {
        return vec![];
    }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = automation(|a| unsafe {
            use windows::Win32::UI::Accessibility::*;
            let el = a.ElementFromHandle(windows::Win32::Foundation::HWND(h as HWND))?;
            let cache = a.CreateCacheRequest()?;
            for key in [
                UIA_NamePropertyId,
                UIA_IsOffscreenPropertyId,
                UIA_IsPasswordPropertyId,
                UIA_BoundingRectanglePropertyId,
                UIA_ControlTypePropertyId,
            ] {
                cache.AddProperty(key)?;
            }
            let children =
                el.FindAllBuildCache(TreeScope_Descendants, &a.CreateTrueCondition()?, &cache)?;
            let mut list = Vec::new();
            for i in 0..children.Length()?.min(1600) {
                if list.len() >= 64 {
                    break;
                }
                let Ok(e) = children.GetElement(i) else {
                    continue;
                };
                if e.CachedIsOffscreen().map_or(true, |v| v.as_bool())
                    || e.CachedIsPassword().map_or(true, |v| v.as_bool())
                {
                    continue;
                }
                let Ok(t) = e.CachedControlType() else {
                    continue;
                };
                if ![
                    UIA_ButtonControlTypeId,
                    UIA_HyperlinkControlTypeId,
                    UIA_CheckBoxControlTypeId,
                    UIA_EditControlTypeId,
                    UIA_MenuItemControlTypeId,
                    UIA_TabItemControlTypeId,
                    UIA_ListItemControlTypeId,
                    UIA_RadioButtonControlTypeId,
                    UIA_ComboBoxControlTypeId,
                    UIA_TreeItemControlTypeId,
                    UIA_SplitButtonControlTypeId,
                ]
                .contains(&t)
                {
                    continue;
                }
                let Ok(r) = e.CachedBoundingRectangle() else {
                    continue;
                };
                if r.right <= r.left || r.bottom <= r.top {
                    continue;
                }
                let x = r.left.midpoint(r.right);
                let y = r.top.midpoint(r.bottom);
                if !(0..d.w).contains(&x) || !(0..d.h).contains(&y) || under(x, y) != h {
                    continue;
                }
                let Ok(name) = e.CachedName() else { continue };
                let name = short(name.to_string().trim(), 55);
                if name.is_empty() {
                    continue;
                }
                let (x, y) = d.unit(x, y);
                list.push(Control { name, x, y })
            }
            Ok(list)
        })
        .unwrap_or_default();
        ACTIVE.store(false, Ordering::SeqCst);
        let _ = tx.send(result);
    });
    rx.recv_timeout(Duration::from_millis(680))
        .unwrap_or_default()
}
fn automation<T>(
    f: impl FnOnce(&windows::Win32::UI::Accessibility::IUIAutomation) -> windows::core::Result<T>,
) -> windows::core::Result<T> {
    use windows::Win32::{System::Com::*, UI::Accessibility::*};
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let res = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
            .and_then(|a| f(&a));
        CoUninitialize();
        res
    }
}
pub fn look(h: isize, with_controls: bool) -> R<View> {
    let d = screen();
    let factor = (1440. / d.w as f32).min(960. / d.h as f32).min(1.);
    let (w, hg) = (
        (d.w as f32 * factor).round() as i32,
        (d.h as f32 * factor).round() as i32,
    );
    let rgb = grab(d, w, hg)?;
    let sample = grab(d, 96, 60)?;
    let frame = encode(&rgb, w as u16, hg as u16)?;
    let items = if with_controls {
        controls(h, d)
    } else {
        vec![]
    };
    Ok(View {
        screen: d,
        frame,
        items,
        hwnd: h,
        title: title(h),
        sample,
    })
}
pub fn destination(s: &Step, v: &View) -> isize {
    if !s.pointer() {
        return v.hwnd;
    }
    let (x, y) = s.start();
    let (x, y) = v.screen.pixel(x, y);
    under(x, y)
}
pub fn changed(v: &View) -> bool {
    if screen() != v.screen {
        return true;
    }
    let Ok(now) = grab(v.screen, 96, 60) else {
        return true;
    };
    v.sample
        .iter()
        .zip(&now)
        .filter(|(a, b)| a.abs_diff(**b) > 35)
        .count()
        > now.len() / 15
}
fn kd(key: u16, up: bool) -> INPUT {
    let mut input: INPUT = unsafe { zeroed() };
    input.r#type = INPUT_KEYBOARD;
    input.Anonymous.ki.wVk = key;
    input.Anonymous.ki.dwFlags = if up { KEYEVENTF_KEYUP } else { 0 }
        | if (VK_PRIOR..=VK_DOWN).contains(&key) {
            KEYEVENTF_EXTENDEDKEY
        } else {
            0
        };
    input
}
fn mouse(flags: u32, data: i32) -> INPUT {
    let mut i: INPUT = unsafe { zeroed() };
    i.r#type = INPUT_MOUSE;
    i.Anonymous.mi.dwFlags = flags;
    i.Anonymous.mi.mouseData = data as u32;
    i
}
fn send(batch: &[INPUT]) -> R<()> {
    if unsafe {
        SendInput(
            batch.len() as u32,
            batch.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    } != batch.len() as u32
    {
        return Err("Windows zablokował akcję. Nie podnoś uprawnień programu.".into());
    }
    Ok(())
}
fn chord(key: &str) -> R<Vec<INPUT>> {
    let keys = key
        .split('+')
        .map(|s| {
            Ok(match s {
                "ctrl" => VK_CONTROL,
                "shift" => VK_SHIFT,
                "alt" => VK_MENU,
                "enter" => VK_RETURN,
                "tab" => VK_TAB,
                "esc" => VK_ESCAPE,
                "space" => VK_SPACE,
                "backspace" => VK_BACK,
                "up" => VK_UP,
                "down" => VK_DOWN,
                "left" => VK_LEFT,
                "right" => VK_RIGHT,
                "home" => VK_HOME,
                "end" => VK_END,
                "pageup" => VK_PRIOR,
                "pagedown" => VK_NEXT,
                _ if s.len() == 1 => s.as_bytes()[0].to_ascii_uppercase() as u16,
                _ => return Err("Nieznany klawisz.".to_owned()),
            })
        })
        .collect::<R<Vec<_>>>()?;
    Ok(keys
        .iter()
        .map(|k| kd(*k, false))
        .chain(keys.iter().rev().map(|k| kd(*k, true)))
        .collect())
}
pub fn perform(s: &Step, d: Screen, target: isize, b: &Bus, delay: u64) -> R<()> {
    use Kind::*;
    let check = || -> R<()> {
        b.alive()?;
        if screen() != d || !external(target) {
            return Err("Okno docelowe zniknęło.".into());
        }
        if [
            VK_LWIN, VK_RWIN, VK_MENU, VK_CONTROL, VK_SHIFT, VK_LBUTTON, VK_RBUTTON,
        ]
        .iter()
        .any(|k| unsafe { GetAsyncKeyState(*k as i32) < 0 })
        {
            return Err("Przejęto sterowanie. Zwolnij klawisze i ponów.".into());
        }
        Ok(())
    };
    check()?;
    if s.pointer() {
        let (x, y) = s.start();
        let (x, y) = d.pixel(x, y);
        if under(x, y) != target {
            return Err("Cel jest zasłonięty lub zmienił pozycję.".into());
        }
        if unsafe { SetCursorPos(x, y) } == 0 {
            return Err("Nie udało się ustawić wskaźnika.".into());
        }
        thread::sleep(Duration::from_millis(delay.min(180)));
        check()?;
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
        }
        if (pt.x - x).abs() > 3 || (pt.y - y).abs() > 3 || under(x, y) != target {
            return Err("Wskaźnik lub cel zmienił pozycję.".into());
        }
        let click = [mouse(MOUSEEVENTF_LEFTDOWN, 0), mouse(MOUSEEVENTF_LEFTUP, 0)];
        match s.action {
            Click => send(&click),
            Double => send(&[click[0], click[1], click[0], click[1]]),
            Right => send(&[
                mouse(MOUSEEVENTF_RIGHTDOWN, 0),
                mouse(MOUSEEVENTF_RIGHTUP, 0),
            ]),
            Scroll => send(&[mouse(MOUSEEVENTF_WHEEL, -120 * s.amount)]),
            Drag => {
                let (a, c) = s.end();
                let (a, c) = d.pixel(a, c);
                if under(a, c) != target {
                    return Err("Przeciąganie działa w jednym oknie.".into());
                }
                send(&click[..1])?;
                let mut prev = (x, y);
                for i in 1..=24 {
                    if b.alive().is_err() {
                        break;
                    }
                    unsafe {
                        GetCursorPos(&mut pt);
                    }
                    if (pt.x - prev.0).abs() > 3 || (pt.y - prev.1).abs() > 3 {
                        break;
                    }
                    prev = (x + (a - x) * i / 24, y + (c - y) * i / 24);
                    unsafe {
                        SetCursorPos(prev.0, prev.1);
                    }
                    thread::sleep(Duration::from_millis(13))
                }
                send(&click[1..])?;
                if prev != (a, c) {
                    return Err("Przerwano przeciąganie.".into());
                }
                b.alive()
            }
            _ => Err("Nieprawidłowa operacja myszy.".into()),
        }
    } else {
        if foreground() != target {
            unsafe {
                SetForegroundWindow(target as HWND);
            }
            thread::sleep(Duration::from_millis(130))
        }
        check()?;
        if foreground() != target {
            return Err("Nie odzyskano aktywnego okna.".into());
        }
        if s.action == Key && KEYS.contains(&s.text.as_str()) {
            return send(&chord(&s.text)?);
        }
        if s.action != Type {
            return Err("Nieprawidłowa operacja klawiatury.".into());
        }
        let pass =
            automation(|a| unsafe { Ok(a.GetFocusedElement()?.CurrentIsPassword()?.as_bool()) })
                .unwrap_or(true);
        if pass {
            return Err("Pole chronione lub nie można sprawdzić fokusu.".into());
        }
        check()?;
        if foreground() != target {
            return Err("Zmieniono aktywne okno.".into());
        }
        let mut batch = vec![];
        for unit in s.text.encode_utf16() {
            for up in [false, true] {
                let mut k = kd(0, up);
                k.Anonymous.ki.wScan = unit;
                unsafe { k.Anonymous.ki.dwFlags |= KEYEVENTF_UNICODE };
                batch.push(k)
            }
        }
        send(&batch)
    }
}
pub struct Layer(HWND);
impl Layer {
    pub fn new() -> Self {
        Self(null_mut())
    }
    pub fn clear(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DestroyWindow(self.0);
            }
            self.0 = null_mut();
        }
    }
    pub fn show(&mut self, marks: &[Step]) -> R<()> {
        self.clear();
        if marks.is_empty() {
            return Ok(());
        }
        let d = screen();
        let scale = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.;
        let mut map = crate::ink::draw(d, marks, scale)?;
        let mut dib = Dib::make(d.w, d.h)?;
        for px in map.data_mut().chunks_exact_mut(4) {
            px.swap(0, 2)
        }
        dib.bytes().copy_from_slice(map.data());
        unsafe {
            let h = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW,
                windows_sys::w!("STATIC"),
                null(),
                WS_POPUP,
                0,
                0,
                d.w,
                d.h,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            );
            if h.is_null() {
                return Err("Nie można utworzyć warstwy adnotacji.".into());
            }
            self.0 = h;
            SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
            let zero = POINT { x: 0, y: 0 };
            let size = SIZE { cx: d.w, cy: d.h };
            let blend = BLENDFUNCTION {
                BlendOp: 0,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            if UpdateLayeredWindow(
                h,
                null_mut(),
                &zero,
                &size,
                dib.dc,
                &zero,
                0,
                &blend,
                ULW_ALPHA,
            ) == 0
            {
                self.clear();
                return Err("Nie można pokazać adnotacji.".into());
            }
            ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        Ok(())
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        self.clear()
    }
}
pub fn self_test() -> R<()> {
    let mut dib = Dib::make(24, 16)?;
    dib.bytes().fill(42);
    if dib.bytes().len() != 24 * 16 * 4 || chord("ctrl+f")?.len() != 4 {
        return Err("GDI / input".into());
    }
    Ok(())
}
