// Link the precompiled Windows resources (icon + version info) into the exe.
// They're built by scripts/make-icons.sh, so no resource compiler (rc.exe /
// windres) is needed at build time. No-op on other targets.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/app.res");
    println!("cargo:rerun-if-changed=assets/icon/app-gnu.o");
    println!("cargo:rerun-if-changed=assets/icon/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon");
    let file = match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
        Ok("msvc") => "app.res",   // link.exe converts .res itself (cvtres)
        _ => "app-gnu.o",          // COFF object with a .rsrc section for ld
    };
    // app-gnu.o is an x86_64 COFF object; other GNU-ABI arches can't link it.
    if file == "app-gnu.o"
        && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("x86_64")
    {
        println!("cargo:warning=no precompiled Windows resources for this target arch; exe has no icon");
        return;
    }
    // Version info is hard-coded in app.rc; flag drift from Cargo.toml.
    let version = env!("CARGO_PKG_VERSION");
    let rc = std::fs::read_to_string(dir.join("app.rc")).unwrap_or_default();
    if !rc.contains(&format!("\"{version}\"")) {
        println!("cargo:warning=assets/icon/app.rc version info does not match {version}; update it and run scripts/make-icons.sh");
    }
    let path = dir.join(file);
    if !path.exists() {
        panic!("{} is missing; run scripts/make-icons.sh", path.display());
    }
    println!("cargo:rustc-link-arg-bins={}", path.display());
}
