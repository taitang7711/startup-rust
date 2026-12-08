# 001 — Sửa COLORREF và làm mềm bề mặt

**Blocking status:** không `REQUIRES-APPROVAL`, không `TOUCHES-DS`.

## Problem
`G:/Code/NghienCuu/startup-rust/src/main.rs:48-58` định nghĩa màu dạng `0x00RRGGBB` nhưng Win32 `COLORREF` là `0x00BBGGRR`. Hệ quả: `ACCENT = 0x000953B4` render thành nâu `#B45309`; `BAD = 0x00C62828` render thành xanh `#2828C6`. Các card, nút, input đều là hình chữ nhật góc vuông, `frame()` nét 1px `Rectangle`.

## Target
- Thêm `fn rgb(r:u8,g:u8,b:u8)->u32 { ((b as u32)<<16)|((g as u32)<<8)|r as u32 }`.
- Định nghĩa lại palette bằng `rgb()`: BG `#F6F8FB`, PANEL trắng, SOFT `#F1F5FA`, LINE `#E0E6EE`, TEXT `#182230`, MUTED `#697586`, ACCENT `#2563EB`, ACCENT_DARK `#1D4ED8`, ACCENT_SOFT `#EBF2FF`, ON_ACCENT trắng, SELECT `#EFF6FF`, BAD `#DC2626`, BAD_SOFT `#FEE2E2`, GOOD `#16A34A`, GOOD_SOFT `#DCFCE7`, SHADOW `#E5EAF1`.
- Thêm `RoundRect`, `CreatePen`, `MoveToEx`, `LineTo`, `Ellipse`, `Polygon` từ gdi32.
- `card()`: shadow offset 2px + `RoundRect` radius 12, fill PANEL, border LINE. `rounded()` dùng cho input/pill/nút.

## Repo conventions
Win32 thuần, mọi đối tượng GDI tạo bằng `CreateSolidBrush`/`CreatePen` phải `SelectObject` old rồi `DeleteObject`. Giữ mô hình `compute_layout` + `paint` + `hits`.

## Steps
1. Thêm helper `rgb` và đổi 11 hằng màu.
2. Khai báo extern GDI bổ sung và `struct Point`.
3. Thêm `rounded()` và `card()`; thay `fill+frame` của 4 card bằng `card()`.
4. Bo góc ô lệnh (radius 8) và thanh trạng thái (pill radius 12).
5. Dùng `Line` mỏng làm divider header thay vì `Rectangle`.

## Scope bounds
Không đổi `src/startup.rs`, `Cargo.toml`, logic registry, kích thước cửa sổ.

## Verification
- `cargo build` exit 0.
- `--render 1100x720` exit 0; ảnh so sánh trực quan: nền xám nhạt, card trắng bo góc, nút xanh dương, chữ đỏ ở lỗi.
- `--selftest` vẫn 9/9.

