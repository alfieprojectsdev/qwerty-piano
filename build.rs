// Link the precompiled Windows resources (icon + version info) into the exe.
// They're built by scripts/make-icons.sh, so no resource compiler (rc.exe /
// windres) is needed at build time. No-op on other targets.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/app.res");
    println!("cargo:rerun-if-changed=assets/icon/app-gnu.o");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon");
    let file = match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
        Ok("msvc") => "app.res",   // link.exe converts .res itself (cvtres)
        _ => "app-gnu.o",          // COFF object with a .rsrc section for ld
    };
    let path = dir.join(file);
    if !path.exists() {
        panic!("{} is missing; run scripts/make-icons.sh", path.display());
    }
    println!("cargo:rustc-link-arg-bins={}", path.display());
}
