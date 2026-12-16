#[path = "src/icon.rs"]
mod icon;
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // ICO directory, then a 32-bit DIB and a transparent AND mask.
    let mut bytes = vec![0u8, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for v in [
        40u32 + 64 * 64 * 4 + 512,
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
        bytes.extend(v.to_le_bytes());
    }
    let pixels = icon::pixels();
    for row in pixels.as_chunks::<256>().0.iter().rev() {
        for p in row.as_chunks::<4>().0 {
            bytes.extend([p[2], p[1], p[0], p[3]])
        }
    }
    bytes.extend([0; 512]);
    fs::write(out.join("eye.ico"), bytes).unwrap();
    fs::write(out.join("eye.rc"), "1 ICON \"eye.ico\"\n").unwrap();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let (tool, args, file) = if msvc {
        ("rc.exe", vec!["/nologo", "eye.rc"], "eye.res")
    } else {
        (
            "windres",
            vec!["eye.rc", "-O", "coff", "-o", "eye.o"],
            "eye.o",
        )
    };
    if Command::new(tool)
        .args(args)
        .current_dir(&out)
        .status()
        .is_ok_and(|s| s.success())
    {
        println!("cargo:rustc-link-arg={}", out.join(file).display());
    } else {
        println!("cargo:warning=Resource compiler unavailable. Skipping Explorer icon.");
    }
}
