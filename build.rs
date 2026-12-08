use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" { return; }
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    if out.is_empty() { return; }
    let resource = Path::new(&out).join("startup-icon.res");
    let status = Command::new("windres")
        .arg("assets/app.rc")
        .arg("-O").arg("coff")
        .arg("-o").arg(&resource)
        .status();
    match status {
        Ok(s) if s.success() => {
            // Chỉ exe chính có icon + manifest admin; runner giữ quyền thường để
            // Windows không hiện UAC khi chạy mục khởi động lúc đăng nhập.
            println!("cargo:rustc-link-arg-bin=startup-rust={}", resource.display());
        }
        other => println!("cargo:warning=windres khong chay duoc: {:?}", other),
    }
}
