//! Polish recognition stays on the PC. No Python or background service.
use crate::*;
use sha2::{Digest, Sha256};
use std::ffi::{c_char, c_void, CStr, CString};
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Media::Audio::*;
const ENGINE:&str="https://files.pythonhosted.org/packages/c0/4c/deb0861f7da9696f8a255f1731bb73e9412cca29c4b3888a3fcb2a930a59/vosk-0.3.45-py3-none-win_amd64.whl";
const MODEL: &str = "https://alphacephei.com/vosk/models/vosk-model-small-pl-0.22.zip";
const DIR: &str = "vosk-model-small-pl-0.22";
pub fn ready() -> bool {
    let v = home().join("voice");
    v.join("vosk/libvosk.dll").is_file()
        && v.join(DIR).join("am/final.mdl").is_file()
        && v.join("ready").is_file()
}
pub fn install(b: &Bus) -> R<()> {
    let path = home().join("voice");
    std::fs::create_dir_all(&path).map_err(err)?;
    let _ = std::fs::remove_file(path.join("ready"));
    for (n, url, hash) in [
        (
            "Silnik mowy",
            ENGINE,
            "6994ddc68556c7e5730c3b6f6bad13320e3519b13ce3ed2aa25a86724e7c10ac",
        ),
        (
            "Model polski",
            MODEL,
            "c4cd16498ea544f446f9e9a55cbd602b71cfe5a2b6f2b0834d81e1b6fce15f0d",
        ),
    ] {
        b.alive()?;
        b.emit(Event::Status(format!("Pobieranie · {n}…")));
        let out = path.join("voice.zip");
        let status = system("curl.exe")
            .args([
                "-q",
                "--fail",
                "--silent",
                "--show-error",
                "--proto",
                "=https",
                "--max-time",
                "480",
                "--retry",
                "2",
                "-o",
            ])
            .arg(&out)
            .arg(url)
            .status()
            .map_err(err)?;
        b.alive()?;
        if !status.success() {
            return Err(format!("Nie pobrano pakietu {n}."));
        }
        let mut file = std::fs::File::open(&out).map_err(err)?;
        let mut h = Sha256::new();
        std::io::copy(&mut file, &mut h).map_err(err)?;
        drop(file);
        if format!("{:x}", h.finalize()) != hash {
            return Err("Niezgodny SHA-256 pakietu mowy.".into());
        }
        let status=system("WindowsPowerShell/v1.0/powershell.exe").current_dir(&path).args(["-NoProfile","-NonInteractive","-Command","$ErrorActionPreference='Stop'; Expand-Archive -LiteralPath .\\voice.zip -DestinationPath . -Force"]).status().map_err(err)?;
        if !status.success() {
            return Err("Błąd rozpakowywania pakietu mowy.".into());
        }
        std::fs::remove_file(out).map_err(err)?;
    }
    b.alive()?;
    std::fs::write(path.join("ready"), "PL").map_err(err)
}
const LEN: u32 = size_of::<WAVEHDR>() as u32;
struct Mic {
    handle: HWAVEIN,
    headers: Vec<WAVEHDR>,
    _pcm: Vec<Vec<i16>>,
}
impl Mic {
    fn open() -> R<Self> {
        unsafe {
            let fmt = WAVEFORMATEX {
                wFormatTag: 1,
                nChannels: 1,
                nSamplesPerSec: 16000,
                nAvgBytesPerSec: 32000,
                nBlockAlign: 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut handle = std::ptr::null_mut();
            if waveInOpen(&mut handle, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL) != 0 {
                return Err("Brak mikrofonu. Sprawdź dostęp w ustawieniach Windows.".into());
            }
            let mut mic = Self {
                handle,
                headers: Vec::with_capacity(16),
                _pcm: vec![vec![0; 1280]; 16],
            };
            for data in &mut mic._pcm {
                let mut h: WAVEHDR = zeroed();
                h.lpData = data.as_mut_ptr().cast();
                h.dwBufferLength = 2560;
                mic.headers.push(h);
                let head = mic.headers.last_mut().unwrap();
                if waveInPrepareHeader(handle, head, LEN) != 0
                    || waveInAddBuffer(handle, head, LEN) != 0
                {
                    return Err("Nie można przygotować buforów mikrofonu.".into());
                }
            }
            if waveInStart(handle) != 0 {
                return Err("Mikrofon nie odpowiada.".into());
            }
            Ok(mic)
        }
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.handle);
            for h in &mut self.headers {
                waveInUnprepareHeader(self.handle, h, LEN);
            }
            waveInClose(self.handle);
        }
    }
}
type Ptr = *mut c_void;
struct Owned(Ptr, unsafe extern "C" fn(Ptr));
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { (self.1)(self.0) }
    }
}
pub fn listen(b: &Bus) -> R<()> {
    unsafe {
        let path = home().join("voice");
        let lib =
            libloading::os::windows::Library::load_with_flags(path.join("vosk/libvosk.dll"), 0x900)
                .map_err(err)?;
        macro_rules! sym {
            ($key:literal,$ty:ty) => {
                *lib.get::<$ty>($key).map_err(err)?
            };
        }
        let load = sym!(
            b"vosk_model_new",
            unsafe extern "C" fn(*const c_char) -> Ptr
        );
        let create = sym!(
            b"vosk_recognizer_new",
            unsafe extern "C" fn(Ptr, f32) -> Ptr
        );
        let feed = sym!(
            b"vosk_recognizer_accept_waveform_s",
            unsafe extern "C" fn(Ptr, *const i16, i32) -> i32
        );
        let finish = sym!(
            b"vosk_recognizer_result",
            unsafe extern "C" fn(Ptr) -> *const c_char
        );
        let partial = sym!(
            b"vosk_recognizer_partial_result",
            unsafe extern "C" fn(Ptr) -> *const c_char
        );
        let model = CString::new(path.join(DIR).to_string_lossy().as_bytes()).map_err(err)?;
        let m = load(model.as_ptr());
        if m.is_null() {
            return Err("Nie udało się otworzyć modelu PL.".into());
        }
        let _m = Owned(m, sym!(b"vosk_model_free", unsafe extern "C" fn(Ptr)));
        let recognizer = create(m, 16000.);
        if recognizer.is_null() {
            return Err("Błąd rozpoznawania mowy.".into());
        }
        let _r = Owned(
            recognizer,
            sym!(b"vosk_recognizer_free", unsafe extern "C" fn(Ptr)),
        );
        b.alive()?;
        let mut mic = Mic::open()?;
        let mut i = 0;
        while b.alive().is_ok() {
            let h = mic.headers.as_mut_ptr().add(i);
            if std::ptr::read_volatile(std::ptr::addr_of!((*h).dwFlags)) & WHDR_DONE == 0 {
                thread::sleep(Duration::from_millis(12));
                continue;
            }
            let count = ((*h).dwBytesRecorded / 2).min(1280) as usize;
            let data = std::slice::from_raw_parts((*h).lpData.cast::<i16>(), count);
            let amp = data.iter().map(|n| n.unsigned_abs()).max().unwrap_or(0) as f32 / 16000.;
            let done = feed(recognizer, data.as_ptr(), count as i32);
            if done < 0 {
                return Err("Błąd dekodowania głosu.".into());
            }
            let result = if done == 1 {
                finish(recognizer)
            } else {
                partial(recognizer)
            };
            if !result.is_null() {
                let value: serde_json::Value =
                    serde_json::from_slice(CStr::from_ptr(result).to_bytes()).unwrap_or_default();
                let text = value[if done == 1 { "text" } else { "partial" }]
                    .as_str()
                    .unwrap_or_default();
                b.emit(Event::Speech(text.into(), done == 1, amp.min(1.)));
            }
            if waveInAddBuffer(mic.handle, h, LEN) != 0 {
                return Err("Utracono mikrofon.".into());
            }
            i = (i + 1) % mic.headers.len();
        }
        Ok(())
    }
}
