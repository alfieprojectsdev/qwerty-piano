// Embed the app icon and version info into the Windows .exe.
// No-op on other targets.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    // winresource also reads [package.metadata.winresource] from Cargo.toml.
    println!("cargo:rerun-if-changed=Cargo.toml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/icon.ico")
            .set("ProductName", "QWERTY Piano")
            .set("FileDescription", "QWERTY Piano")
            .set("LegalCopyright", "");
        if let Err(e) = res.compile() {
            // Don't block the build over a cosmetic resource; say why.
            println!("cargo:warning=could not embed Windows icon: {e}");
        }
    }
}
