# 002 — Icon vector và điều khiển có trạng thái

**Blocking status:** không `REQUIRES-APPROVAL`, không `TOUCHES-DS`.

## Problem
Các nút chỉ là chữ trên hình chữ nhật; checkbox dùng chữ "x"; không có hover/focus ring. Guide `icons` khuyến cáo icon decorative đi cùng tên nút, contrast ≥3:1, không dùng filter đổi màu. Guide `copy-button` yêu cầu đổi icon khi copy thành công và feedback bằng chữ, không chỉ màu.

## Target
- `enum IconKind { Logo, Play, Clear, Refresh, Trash, Folder, Copy, Plus, Check, Info, Chevron }`.
- `fn icon(hdc, kind, x, y, color)` vẽ bằng `LineTo`/`Ellipse`/`RoundRect`/`Polygon` trong ô 18×18; không tài nguyên ngoài.
- Nút: icon 16px ở trái + chữ; `primary` nền ACCENT, `secondary` nền SOFT; hover sáng hơn, pressed tối hơn; focus (nút được `hit_test`) viền ACCENT.
- Checkbox: ô 20×20 bo góc, check vector, hover viền ACCENT.
- Thêm `hover: u16`, `WM_MOUSEMOVE = 0x0200`; chỉ `InvalidateRect` khi hover đổi.
- Copy path: đổi status thành "Đã copy đường dẫn" + icon `Check` trong nút Copy trong 1.6s (dùng `GetTickCount64` hoặc đơn giản `copied_until: u64`), kèm chữ — không chỉ đổi màu.

## Repo conventions
Icon là decorative: tên nút là accessible name; không gán aria trong Win32. Màu icon `ON_ACCENT` trên nút primary, `ACCENT`/`MUTED` trên nút secondary.

## Steps
1. Thêm enum, `line()`, `dot()`, `icon()`.
2. Đổi `button()` nhận `IconKind`; cập nhật 7 callsite.
3. Đổi `checkbox()` dùng `IconKind::Check`.
4. Thêm `hover` + xử lý `WM_MOUSEMOVE`.
5. Thêm trạng thái `copied_until` và `copy_path()` gắn `Instant::now()`; `paint()` chọn `Check` khi còn hiệu lực.

## Scope bounds
Không thêm file icon, không dùng font biểu tượng, không đổi hành vi Enter/Click.

## Verification
- Build exit 0, selftest 9/9.
- Render: icon hiện rõ ở mọi nút; copy button có icon copy; không icon nào bị cắt.
- Thao tác thực tế: click Copy path → status chữ đổi, icon đổi check rồi về copy.

