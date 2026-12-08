# 003 — Bảng, badge scope và nhật ký có màu

**Blocking status:** không `REQUIRES-APPROVAL`, không `TOUCHES-DS`.

## Problem
Bảng dùng dòng 26px, chữ `* ` đánh dấu mục tự thêm, scope là chữ thường, command dễ bị ép. Log chỉ là một chuỗi màu xám duy nhất, mất phân loại RUN/ERR. Status ở header là chữ thuần. Guide `responsive-table` giữ header và cell một dòng; guide `accessibility` yêu cầu target ≥24px, focus rõ; guide `copy-button` yêu cầu feedback bằng chữ.

## Target
- `ROW_H = 30`; cập nhật 3 chỗ `/26` thành `/ROW_H`.
- Dòng chọn: nền SELECT + thanh ACCENT 3px trái + tên `fonts.strong`.
- Badge scope: pill bo góc 10 — User xanh lá nhạt, Machine vàng nhạt; chữ 12px.
- Mục tự thêm: badge nhỏ "TỰ THÊM" thay cho `* `.
- Log: parse `ngày giờ TAG nội dung`, vẽ giờ xám, TAG pill màu (RUN=xanh, OUT=xanh lá, EXIT=xám, ERR=đỏ, SYS=xanh dương), nội dung một dòng `DT_END_ELLIPSIS`.
- Header: pill trạng thái nền GOOD_SOFT/BAD_SOFT + chấm tròn GOOD/BAD + chữ; không dùng màu đơn lẻ để báo lỗi.

## Repo conventions
Giữ `hits` cho row; `ROW_BASE + offset` không đổi. Mọi text dùng helper `text()` để `DT_SINGLELINE | DT_END_ELLIPSIS`.

## Steps
1. Đổi ROW_H và layout tương ứng.
2. Vẽ header row, separator, selected bar.
3. Thay scope text bằng badge; thay `* ` bằng badge.
4. Thêm `tag_color()` + `draw_log_line()`; vẽ 5 dòng mới nhất.
5. Thay status text bằng pill; giữ `status_bad`.

## Scope bounds
Không đổi thứ tự sắp xếp, không thêm cột, không đổi số dòng log hiển thị (5).

## Verification
- Build/test/render như plan 001.
- Ảnh render: badge User/Machine khác màu, dòng đầu có badge TỰ THÊM, log có tag màu, pill Sẵn sàng xanh.
- Thao tác thực tế: gõ lệnh sai → status pill đỏ + chữ lỗi; click dòng → thanh accent đổi dòng.

