use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("where.exe").arg("rc.exe").output()
        && output.status.success()
        && let Some(line) = String::from_utf8_lossy(&output.stdout).lines().next()
    {
        let p = PathBuf::from(line.trim());
        if p.exists() {
            return Some(p);
        }
    }

    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits_root) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|entry| entry.path().join("x64").join("rc.exe")))
            .filter(|p| p.exists())
            .collect();
        versions.sort();
        return versions.pop();
    }

    None
}

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon_dir = manifest_dir.join("assets").join("icons");
    let rc_file = icon_dir.join("pokewish.rc");
    let ico_file = icon_dir.join("pokewish.ico");

    println!("cargo:rerun-if-changed={}", rc_file.display());
    println!("cargo:rerun-if-changed={}", ico_file.display());

    if !rc_file.exists() || !ico_file.exists() {
        println!("cargo:warning=PokéWish Windows resource files missing; skipping icon embedding.");
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=Windows SDK rc.exe not found; skipping executable icon embedding.");
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res_file = out_dir.join("pokewish.res");

    let status = Command::new(&rc_exe)
        .args(["/nologo", "/c", "65001", "/fo"])
        .arg(&res_file)
        .arg("/I")
        .arg(&icon_dir)
        .arg(&rc_file)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg-bins={}", res_file.display());
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe exited with status {s}; executable icon not embedded.");
        }
        Err(err) => {
            println!("cargo:warning=Failed to invoke rc.exe: {err}");
        }
    }
}
