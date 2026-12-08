# Startup Manager

Quản lý các chương trình khởi động cùng Windows — viết bằng Rust thuần Win32/GDI, không phụ thuộc vào bất kỳ runtime hay thư viện ngoài nào.

![Giao diện chính](docs/shots/giao-dien-chinh.png)

## Tính năng

- **Gộp 4 nguồn khởi động** trong một danh sách: Registry Run (HKCU/HKLM), thư mục Startup, Task Scheduler và Windows Services.
- **Bật/tắt từng mục** bằng công tắc ngay trên dòng; thay đổi được ghi thẳng vào nguồn tương ứng.
- **Thêm mục mới**: nhập đường dẫn/lệnh hoặc chọn file, đặt tên hiển thị, nhấn *Thêm vào khởi động*.
- **Chạy thử** một lệnh bất kỳ không cần khởi động lại máy.
- **Nhật ký hoạt động** với timestamp, lưu thao tác thêm/sửa/bật/tắt.
- **Log khởi động**: bật log cho một mục Runner sẽ ghi stdout/stderr vào `%LOCALAPPDATA%\StartupRust\logs\<tên>.log`.
- **Tự khởi động** ứng dụng (chạy thu nhỏ xuống tray) và **tự đăng nhập khi bật máy** — tùy chọn trong panel *Từ khởi động*.
- **Menu chuột phải** trên từng dòng: bật/tắt, mở log, copy path, sửa mục Run.
- Giao diện tiếng Việt, double buffering (không nhấp nháy), hỗ trợ cuộn và lọc theo nguồn/trạng thái.

![Lọc 4 nguồn khởi động](docs/shots/loc-4-nguon.png)

## Yêu cầu

- Windows 10/11 (x64).
- Quyền **Administrator** khi chạy file `startup-rust.exe` (manifest yêu cầu `requireAdministrator` để đọc/ghi HKLM, Task Scheduler và Services). File `startup-runner.exe` chạy ở quyền thường để Windows không hiện UAC lúc đăng nhập.

## Cài đặt

### Cách 1 — Bộ cài MSI (khuyến nghị)

1. Tải `StartupManager-1.0.0-x64.msi` trong [GitHub Release](../../releases/latest) (hoặc qua [trang tải](index.html)).
2. Double-click file MSI → nhấn *Next* → *Install*. Nếu Windows hỏi UAC, cho phép.
3. Sau khi cài xong ứng dụng sẽ tự mở. Có thể chạy lại từ **Desktop** hoặc **Start Menu → Startup Manager**.

Bộ cài cài vào `C:\Program Files\Startup\`, gồm `startup-rust.exe` và `startup-runner.exe`, tạo shortcut Desktop + Start Menu, và gỡ cài sạch qua *Apps & Features*.

### Cách 2 — Bản portable (ZIP)

1. Tải `StartupManager-1.0.0-portable.zip`.
2. Giải nén vào thư mục bất kỳ (ví dụ `D:\Tools\StartupManager\`).
3. Chạy `startup-rust.exe` (nhấn *Yes* khi UAC hỏi). Giữ `startup-runner.exe` cùng thư mục để tính năng log khởi động hoạt động.

### Cách 3 — Build từ source

Yêu cầu [Rust](https://rustup.rs/) (stable) và [WiX Toolset 5](https://wixtoolset.org/) nếu muốn đóng gói MSI.

```powershell
git clone https://github.com/taitang7711/startup-rust.git
cd startup-rust
cargo build --release
# Binary tại target\release\startup-rust.exe và startup-runner.exe

# Đóng gói MSI + ZIP portable:
.\installer\build-msi.ps1
```

## Sử dụng nhanh

- Nhập đường dẫn vào ô *Đường dẫn hoặc lệnh* → nhấn **Enter** để thêm nhanh, hoặc dùng nút **Chọn file**.
- Nhấn **Chạy thử** để kiểm tra lệnh trước khi thêm vào khởi động.
- Dùng các chip lọc *Tất cả / Đang bật / Đã tắt* và *Run / Thư mục / Tác vụ / Dịch vụ* để thu hẹp danh sách.
- Bật công tắc ở panel *Từ khởi động* nếu muốn ứng dụng chạy cùng Windows (thu nhỏ xuống system tray).
- Nhấn **Làm mới** sau khi thay đổi khởi động từ nơi khác (Task Manager, msconfig, services.msc...).

![Log khởi động](docs/shots/log-khoi-dong.png)

## Gỡ cài đặt

- MSI: *Settings → Apps → Installed apps → Startup Manager → Uninstall*.
- Portable: chỉ cần xóa thư mục đã giải nén. Ứng dụng chỉ ghi cấu hình/log vào `%LOCALAPPDATA%\StartupRust\` (xóa thư mục này nếu muốn sạch hoàn toàn).

## Checksum (SHA-256)

```
C69C463B80D295278CF2EB912067BFE62286942A76548A23E570AC31CC17D5ED  StartupManager-1.0.0-x64.msi
4664CD326C9B6D923021A993FC77B7ED968FE59DE8128E482203FEF3EC25D64F  StartupManager-1.0.0-portable.zip
```

Kiểm tra bằng PowerShell: `Get-FileHash <tên file> -Algorithm SHA256`.

## Cấu trúc repo

| Đường dẫn | Mô tả |
| --- | --- |
| `src/main.rs` | Giao diện Win32/GDI (cửa sổ chính, điều khiển, vẽ, tray) |
| `src/startup.rs` | Lõi đọc/ghi registry, shortcut, task, service, runner log |
| `src/runner.rs` | Runner ẩn chạy lệnh khởi động, ghi log |
| `assets/` | Icon và manifest (UAC, DPI aware) |
| `installer/Product.wxs` | Định nghĩa WiX 5 cho bộ cài MSI |
| `installer/build-msi.ps1` | Script build release + MSI + ZIP + SHA-256 |
| `docs/index.html` | Trang tải tĩnh (điểm vào download) |
| `docs/shots/` | Ảnh chụp giao diện thật |
| `2026-12-08-msi-release/` | Artifact đã build (MSI, ZIP, checksum) |

## License

Sở hữu cá nhân — tác giả Tài Tăng. Sử dụng cho mục đích cá nhân.