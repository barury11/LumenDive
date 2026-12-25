#[path = "src/icon.rs"]
mod icon;
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut bytes = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for v in [
        40u32 + 64 * 64 * 4 + 8 * 64,
        22,
        40,
        64,
        128,
        0x200001,
        0,
        64 * 64 * 4,
        0,
        0,
        0,
        0,
    ] {
        bytes.extend(v.to_le_bytes())
    }
    let image = icon::pixels();
    for row in image.chunks(256).rev() {
        for p in row.chunks(4) {
            bytes.extend([p[2], p[1], p[0], p[3]])
        }
    }
    for row in image.chunks(256).rev() {
        for block in row.chunks(32) {
            bytes.push(
                block
                    .chunks(4)
                    .fold(0u8, |a, p| (a << 1) | u8::from(p[3] == 0)),
            )
        }
    }
    fs::write(dir.join("app.ico"), bytes).unwrap();
    fs::write(dir.join("app.rc"), "1 ICON \"app.ico\"\r\n").unwrap();
    let (file, mut compiler) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
            .join("Windows Kits/10/bin");
        let rc = fs::read_dir(kits)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|d| d.path().join("x64/rc.exe"))
            .filter(|p| p.is_file())
            .max()
            .unwrap_or_else(|| PathBuf::from("rc.exe"));
        let mut c = Command::new(rc);
        c.args(["/nologo", "/fo", "app.res", "app.rc"]);
        ("app.res", c)
    } else {
        let mut c = Command::new("x86_64-w64-mingw32-windres");
        c.args(["app.rc", "app.o"]);
        ("app.o", c)
    };
    if compiler
        .current_dir(&dir)
        .status()
        .is_ok_and(|s| s.success())
    {
        println!("cargo:rustc-link-arg={}", dir.join(file).display())
    } else {
        println!("cargo:warning=Resource compiler unavailable. Using window icon only.")
    }
}
