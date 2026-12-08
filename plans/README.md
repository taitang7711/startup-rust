# Kế hoạch cải tiến giao diện Startup Manager

> Trạng thái canon: MCP `unslop` không kết nối trong phiên này, nên **không có audit pass với canon đã xác thực**. Kết quả dùng detector cục bộ (`[]`) + judgement theo skill `unslop-design` + guide `modern-web-guidance`. Không tuyên bố "pass canon".

## Yêu cầu cần giữ nguyên (requirement fidelity)

| Yêu cầu | Nguồn | Trạng thái | Vùng ảnh hưởng | Kiểm chứng |
|---|---|---|---|---|
| Một ô lệnh, Enter hoặc Chạy ngay chạy luôn, không ô đối số | Người dùng m00129 | accepted | command card | `--render` + WM_CHAR Enter |
| Browse chỉ đưa đường dẫn vào ô lệnh, Copy path copy đường dẫn | Người dùng m00129 | accepted | detail card | `--selftest` + thao tác thực tế |
| Bật cả "Chạy cùng Windows" + "Khởi động thu nhỏ" thì tự thêm `StartupRust` | Người dùng m00136 | accepted | auto card | `--selftest` + registry HKCU Run |
| Bảng HKCU + HKLM Run, chọn dòng, gỡ bỏ, làm mới | m00144 / thiết kế trước đó | inherited | table card | `--selftest` 9/9 |
| Nhật ký RUN/OUT/EXIT/ERR/SYS | thiết kế trước đó | inherited | log card | render + thao tác thực tế |
| Giao diện bớt cứng, thêm icon | Người dùng m01013 | accepted | toàn bộ `src/main.rs` | so sánh render trước/sau |
| Không copy mã RAMMap, crate độc lập | Người dùng m00539 | inherited | `Cargo.toml`, `src/` | `cargo test --all-targets` |

## Thứ tự thực hiện

1. `001-colors-and-surfaces.md` — sửa COLORREF BGR, bo góc, bỏ shadow nhẹ.
2. `002-icons-and-controls.md` — icon vector GDI, nút/focus/hover, checkbox.
3. `003-table-log-and-feedback.md` — bảng, badge scope, log có màu, status pill.

Tất cả đều `TOUCHES-DS: no` (không có design-system source riêng; palette nằm trong `src/main.rs`). Không plan nào `REQUIRES-APPROVAL`.

## Thực thi

CLI `unslop execute` không có sẵn; người dùng (m01024) yêu cầu tiếp tục triển khai trực tiếp. Agent áp dụng từng plan bằng công cụ sửa file, sau đó build/test/render và ghi kết quả vào session log.
