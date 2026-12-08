//! Runner nhỏ: chạy lệnh của mục khởi động trong chế độ ẩn và ghi
//! toàn bộ stdout/stderr vào %LOCALAPPDATA%\StartupRust\logs\<tên>.log.
//! Không gắn manifest admin để không hiện UAC khi Windows khởi động.
#![windows_subsystem = "windows"]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--log" {
        let _ = startup_core::run_logged(&args[2]);
    }
}
