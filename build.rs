use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=Arc.ico");
    println!("cargo:rerun-if-changed=arc.rc");
    println!("cargo:rerun-if-env-changed=ARC_RC_PREPROCESSOR");
    if env::var("TARGET").unwrap() != "x86_64-pc-windows-gnu" {
        panic!("Build Arc with --target x86_64-pc-windows-gnu");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("arc-icon.o");
    let mut rc = Command::new("windres");
    if let Ok(preprocessor) = env::var("ARC_RC_PREPROCESSOR") {
        rc.arg(format!("--preprocessor={preprocessor}"));
    }
    let status = rc
        .args(["-i", "arc.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("Install MinGW-w64 binutils and put windres on PATH");
    assert!(status.success(), "Could not compile Arc.ico with windres");
    println!("cargo:rustc-link-arg-bin=Arc={}", out.display());
}
