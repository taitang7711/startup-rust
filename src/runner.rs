//! Runner nhỏ: chạy lệnh của mục khởi động trong chế độ ẩn và ghi
//! toàn bộ stdout/stderr vào %LOCALAPPDATA%\StartupRust\logs\<tên>.log.
//! Không gắn manifest admin để không hiện UAC khi Windows khởi động.
#![windows_subsystem = "windows"]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--log" {
        let _ = startup_core::run_logged(&args[2]);
    } else if args.len() >= 3 && args[1] == "--mount" {
        let id = &args[2];
        // --report <file>: ghi kết quả để GUI (chạy elevated) đọc lại được.
        let report = args.iter().position(|a| a == "--report").and_then(|at| args.get(at + 1)).cloned();
        // --once: chế độ "Thử" trong GUI, chỉ mount 1 lần, không chờ retry.
        let once = args.iter().any(|a| a == "--once");
        let outcome = match startup_core::smb_load().into_iter().find(|i| i.id == *id) {
            Some(item) if once => startup_core::smb_mount(&item),
            Some(item) => startup_core::smb_mount_with_retry(&item),
            None => Err(format!("Không tìm thấy cấu hình {}", id)),
        };
        let text = match &outcome {
            Ok(()) => "OK".to_string(),
            Err(error) => format!("ERR {}", error),
        };
        if let Some(path) = report {
            let _ = std::fs::write(path, &text);
        }
        if outcome.is_err() {
            std::process::exit(1);
        }
    }
}
