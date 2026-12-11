//! Startup Manager — giao diện Rust thuần Win32/GDI, không phụ thuộc RAMMap.

use startup_core as startup;
use startup::{RetryUnit, SmbItem};

use startup::Scope;
use std::ffi::c_void;
use std::ptr;
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Instant;

type Hwnd = isize;
type Hdc = isize;
type Hbrush = isize;
type Hfont = isize;
type Hbitmap = isize;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_RUN_DONE: u32 = 0x8001;
const WM_SMB_DONE: u32 = 0x8003;
const WM_TRAY: u32 = 0x8002;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_NULL: u32 = 0x0000;
const WM_SETFONT: u32 = 0x0030;
const EM_SETSEL: u32 = 0x00B1;
const EM_SETCUEBANNER: u32 = 0x1501;
const EN_CHANGE: usize = 0x0300;
const SW_HIDE: i32 = 0;
const SW_RESTORE: i32 = 9;
const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;
const TPM_RIGHTBUTTON: u32 = 2;
const MF_SEPARATOR: u32 = 0x0000_0800;
const MENU_OPEN: usize = 9001;
const MENU_EXIT: usize = 9002;
const MENU_LOG_TOGGLE: usize = 9101;
const MENU_LOG_OPEN: usize = 9102;
const MENU_LOG_COPY: usize = 9103;
const MENU_ENTRY_TOGGLE: usize = 9104;
const WM_RBUTTONUP: u32 = 0x0205;
const MB_YESNO: u32 = 0x0000_0004;
const MB_ICONWARNING: u32 = 0x0000_0030;
const IDYES: i32 = 6;

const DT_LEFT: u32 = 0;
const DT_CENTER: u32 = 1;
const DT_VCENTER: u32 = 4;
const DT_SINGLELINE: u32 = 0x20;
const DT_END_ELLIPSIS: u32 = 0x8000;
const DT_PATH_ELLIPSIS: u32 = 0x4000;
const DT_NOPREFIX: u32 = 0x800;

const TRANSPARENT: i32 = 1;
const SW_SHOW: i32 = 5;
const IDC_ARROW: isize = 32512;
const IDC_HAND: isize = 32649;
const ROW_H: i32 = 38;
const VK_CONTROL: i32 = 0x11;
const VK_V: u32 = 0x56;
const TIP: &str = "Mẹo: Enter để thêm nhanh · Ctrl+V để dán đường dẫn · ↑ ↓ để chọn dòng";

const ID_PATH: u16 = 100;
const ID_BROWSE: u16 = 101;
const ID_NAME: u16 = 102;
const ID_ADD: u16 = 103;
const ID_TEST: u16 = 104;
const ID_CLEAR: u16 = 105;
const ID_SEARCH: u16 = 106;
const ID_FILTER_ALL: u16 = 107;
const ID_FILTER_ON: u16 = 108;
const ID_FILTER_OFF: u16 = 109;
const ID_SOURCE_ALL: u16 = 120;
const ID_SOURCE_RUN: u16 = 121;
const ID_SOURCE_FOLDER: u16 = 122;
const ID_SOURCE_TASK: u16 = 123;
const ID_SOURCE_SERVICE: u16 = 124;
const ID_REFRESH: u16 = 110;
const ID_ENABLE_ALL: u16 = 111;
const ID_TOGGLE_SELECTED: u16 = 112;
const ID_COPY_SELECTED: u16 = 113;
const ID_CLEAR_LOG: u16 = 114;
const ID_AUTORUN: u16 = 115;
const ID_MINIMIZED: u16 = 116;
const ID_RUNLOG_TOGGLE: u16 = 117;
const ID_RUNLOG_OPEN: u16 = 118;
const ID_RUNLOG_CLEAR: u16 = 119;
const ID_ROW_BASE: u16 = 500;
const ID_ROW_END: u16 = 699;
const ID_TOGGLE_BASE: u16 = 700;
const ID_CHECK_BASE: u16 = 900;
const ID_EDIT_BASE: u16 = 1100;

// --- SMB tab ---
const ID_TAB_STARTUP: u16 = 1300;
const ID_TAB_SMB: u16 = 1301;
const ID_SMB_ADD: u16 = 1310;
const ID_SMB_TEST: u16 = 1312;
const ID_SMB_REMOVE: u16 = 1313;
const ID_SMB_COPY: u16 = 1314;
const ID_SMB_EXPORT: u16 = 1315;
const ID_SMB_IMPORT: u16 = 1316;
const ID_SMB_PASTE: u16 = 1317;
const ID_SMB_SELECT_ALL: u16 = 1318;
const ID_SMB_RETRY_COUNT: u16 = 1324;
const ID_SMB_RETRY_INTERVAL: u16 = 1325;
const ID_SMB_LOCAL: u16 = 1320;
const ID_SMB_REMOTE: u16 = 1321;
const ID_SMB_USER: u16 = 1322;
const ID_SMB_PASS: u16 = 1323;
const ID_SMB_ROW_BASE: u16 = 1330;
const ID_SMB_ROW_END: u16 = 1359;
const ID_SMB_TOGGLE_BASE: u16 = 1360;
const ID_SMB_TOGGLE_END: u16 = 1389;
const ID_SMB_CHECK_BASE: u16 = 1390;
const ID_SMB_CHECK_END: u16 = 1419;
const ID_SMB_EDIT_BASE: u16 = 1420;
const ID_SMB_EDIT_END: u16 = 1449;
const ID_SMB_AUTORUN_BASE: u16 = 1450;
const ID_SMB_AUTORUN_END: u16 = 1479;
const ID_SMB_TESTROW_BASE: u16 = 1480;
const ID_SMB_TESTROW_END: u16 = 1509;

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    ((b & 0xFF) << 16) | ((g & 0xFF) << 8) | (r & 0xFF)
}

const BG: u32 = rgb(246, 248, 251);
const PANEL: u32 = rgb(255, 255, 255);
const SOFT: u32 = rgb(241, 245, 250);
const HOVER_SOFT: u32 = rgb(226, 235, 250);
const LINE: u32 = rgb(224, 230, 238);
const TEXT: u32 = rgb(24, 34, 48);
const MUTED: u32 = rgb(105, 117, 134);
const ACCENT: u32 = rgb(37, 99, 235);
const ACCENT_DARK: u32 = rgb(29, 78, 216);
const ACCENT_SOFT: u32 = rgb(235, 242, 255);
const ON_ACCENT: u32 = rgb(255, 255, 255);
const SELECT: u32 = rgb(239, 246, 255);
const BAD: u32 = rgb(220, 38, 38);
const BAD_SOFT: u32 = rgb(254, 226, 226);
const GOOD: u32 = rgb(22, 163, 74);
const GOOD_SOFT: u32 = rgb(220, 252, 231);
const WARN_SOFT: u32 = rgb(254, 243, 199);
const USER_INK: u32 = rgb(21, 128, 61);
const MACHINE_INK: u32 = rgb(146, 64, 14);
const SHADOW: u32 = rgb(229, 234, 241);

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }

#[repr(C)]
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Size { cx: i32, cy: i32 }

#[derive(Clone, Copy)]
struct Box2 { x: i32, y: i32, w: i32, h: i32 }

impl Box2 {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self { Self { x, y, w: w.max(0), h: h.max(0) } }
    fn right(&self) -> i32 { self.x + self.w }
    fn bottom(&self) -> i32 { self.y + self.h }
    fn cy(&self) -> i32 { self.y + self.h / 2 }
    fn to_native(&self) -> Rect {
        Rect { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() }
    }
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: i32,
    paint: Rect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct WndClassEx {
    size: u32,
    style: u32,
    wnd_proc: usize,
    cls_extra: i32,
    win_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: Hbrush,
    menu_name: *const u16,
    class_name: *const u16,
    icon_small: isize,
}

#[repr(C)]
struct Message {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct MinMaxInfo {
    reserved: [i32; 2],
    max_size: Point,
    max_position: Point,
    min_track: Point,
    max_track: Point,
}

#[repr(C)]
struct OpenFileName {
    size: u32,
    owner: Hwnd,
    instance: isize,
    filter: *const u16,
    custom_filter: *mut u16,
    max_custom_filter: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_file_title: u32,
    initial_dir: *const u16,
    title: *const u16,
    flags: u32,
    file_offset: u16,
    file_extension: u16,
    def_ext: *const u16,
    custom_data: isize,
    hook: usize,
    template_name: *const u16,
    reserved: *mut c_void,
    reserved_dword: u32,
    flags_ex: u32,
}

#[repr(C)]
struct NotifyIconData {
    size: u32,
    hwnd: Hwnd,
    uid: u32,
    flags: u32,
    callback: u32,
    icon: isize,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    timeout: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: [u8; 16],
    balloon_icon: isize,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(class: *const WndClassEx) -> u16;
    fn LoadIconW(instance: isize, name: *const u16) -> isize;
    fn LoadCursorW(instance: isize, name: *const u16) -> isize;
    fn SetCursor(cursor: isize) -> isize;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, width: i32, height: i32, parent: Hwnd, menu: isize,
        instance: isize, param: *mut c_void) -> Hwnd;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Message, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Message) -> i32;
    fn DispatchMessageW(msg: *const Message) -> isize;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    fn GetDC(hwnd: Hwnd) -> Hdc;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
    fn SetTimer(hwnd: Hwnd, id: usize, timeout: u32, callback: usize) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn SetCapture(hwnd: Hwnd) -> Hwnd;
    fn ReleaseCapture() -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn DrawTextW(hdc: Hdc, text: *const u16, count: i32, rect: *mut Rect, flags: u32) -> i32;
    fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn MoveWindow(hwnd: Hwnd, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn SendMessageW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize;
    fn GetFocus() -> Hwnd;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32,
        hwnd: Hwnd, rect: *const Rect) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const NotifyIconData) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn CreatePen(style: i32, width: i32, color: u32) -> isize;
    fn DeleteObject(object: isize) -> i32;
    fn SelectObject(hdc: Hdc, object: isize) -> isize;
    fn GetTextExtentPoint32W(hdc: Hdc, text: *const u16, len: i32, size: *mut Size) -> i32;
    fn RoundRect(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> i32;
    fn MoveToEx(hdc: Hdc, x: i32, y: i32, point: *mut Point) -> i32;
    fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
    fn Ellipse(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn Polygon(hdc: Hdc, points: *const Point, count: i32) -> i32;
    fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32,
        italic: u32, underline: u32, strikeout: u32, charset: u32, out_precision: u32,
        clip_precision: u32, quality: u32, pitch: u32, face: *const u16) -> Hfont;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn CreateCompatibleBitmap(hdc: Hdc, width: i32, height: i32) -> Hbitmap;
    fn GetBitmapBits(bitmap: Hbitmap, count: i32, bits: *mut c_void) -> i32;
    fn BitBlt(dest: Hdc, x: i32, y: i32, width: i32, height: i32,
        source: Hdc, source_x: i32, source_y: i32, rop: u32) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(options: *mut OpenFileName) -> i32;
    fn CommDlgExtendedError() -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn FreeConsole() -> i32;
}

struct Fonts { title: Hfont, body: Hfont, strong: Hfont, small: Hfont, caption: Hfont }

impl Fonts {
    fn new() -> Self {
        unsafe {
            let face = startup::to_wide("Segoe UI");
            let make = |height: i32, weight: i32| CreateFontW(height, 0, 0, 0, weight, 0, 0, 0,
                1, 0, 0, 0, 0, face.as_ptr());
            Self { title: make(25, 700), body: make(16, 600), strong: make(15, 600),
                small: make(14, 400), caption: make(12, 400) }
        }
    }

    fn drop(&self) {
        unsafe {
            DeleteObject(self.title);
            DeleteObject(self.body);
            DeleteObject(self.strong);
            DeleteObject(self.small);
            DeleteObject(self.caption);
        }
    }
}

#[derive(Clone, Copy)]
struct Hit { id: u16, area: Box2 }

#[derive(Clone, Copy, PartialEq, Eq)]
enum IconKind { Logo, Play, Clear, Refresh, Folder, Copy, Plus, Check, Info, Search }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Btn { Primary, Secondary, Ghost }

struct Layout {
    header: Box2,
    add_card: Box2,
    path_field: Box2,
    browse_button: Box2,
    name_field: Box2,
    add_button: Box2,
    test_button: Box2,
    clear_button: Box2,
    hint: Box2,
    list_card: Box2,
    search_field: Box2,
    chip_all: Box2,
    chip_on: Box2,
    chip_off: Box2,
    source_all: Box2,
    source_run: Box2,
    source_folder: Box2,
    source_task: Box2,
    source_service: Box2,
    refresh_button: Box2,
    enable_all_button: Box2,
    head: Box2,
    body: Box2,
    footer: Box2,
    toggle_button: Box2,
    copy_button: Box2,
    auto_card: Box2,
    autorun_row: Box2,
    minimized_row: Box2,
    runlog_card: Box2,
    runlog_body: Box2,
    log_card: Box2,
    tab_startup: Box2,
    tab_smb: Box2,
    smb_card: Box2,
    smb_local: Box2,
    smb_remote: Box2,
    smb_user: Box2,
    smb_pass: Box2,
    smb_add: Box2,
    smb_toolbar: Box2,
    smb_retry_count: Box2,
    smb_retry_interval: Box2,
    smb_head: Box2,
    smb_body: Box2,
}

fn compute_layout(w: i32, h: i32) -> Layout {
    let pad = 20;
    let gap = 16;
    let header = Box2::new(0, 0, w, 100);
    let top = 116;
    let right_w = (if w >= 1240 { 348 } else { 312 }).min((w - 2 * pad - gap - 420).max(268));
    let left_w = (w - 2 * pad - gap - right_w).max(400);
    let left = Box2::new(pad, top, left_w, (h - top - pad).max(500));
    let right = Box2::new(left.right() + gap, top, right_w, left.h);

    let add_card = Box2::new(left.x, left.y, left.w, 210);
    let inner = add_card.w - 32;
    let path_field = Box2::new(add_card.x + 16, add_card.y + 84, inner - 118, 40);
    let browse_button = Box2::new(path_field.right() + 10, path_field.y, 108, 40);
    // Thu hẹp ô tên khi cửa sổ hẹp để cả hàng nút không tràn sang cột phải.
    let fixed_after_name = 10 + 192 + 8 + 110 + 8 + 84;
    let name_w = (inner - fixed_after_name).max(160);
    let name_field = Box2::new(add_card.x + 16, add_card.y + 146, name_w, 40);
    let add_button = Box2::new(name_field.right() + 10, name_field.y, 192, 40);
    let test_button = Box2::new(add_button.right() + 8, name_field.y, 110, 40);
    let clear_button = Box2::new(test_button.right() + 8, name_field.y, 84, 40);
    let hint = Box2::new(add_card.x + 16, add_card.y + 188, inner, 16);

    let list_card = Box2::new(left.x, add_card.bottom() + gap, left.w,
        (left.bottom() - add_card.bottom() - gap).max(220));
    let search_field = Box2::new(list_card.x + 16, list_card.y + 44, 220, 34);
    let chip_all = Box2::new(search_field.right() + 10, list_card.y + 46, 70, 30);
    let chip_on = Box2::new(chip_all.right() + 6, chip_all.y, 92, 30);
    let chip_off = Box2::new(chip_on.right() + 6, chip_on.y, 82, 30);
    let refresh_button = Box2::new(list_card.right() - 16 - 96, list_card.y + 10, 96, 30);
    let enable_all_button = Box2::new(refresh_button.x - 8 - 104, list_card.y + 10, 104, 30);
    let source_all = Box2::new(list_card.x + 16 + 48, list_card.y + 82, 82, 28);
    let source_run = Box2::new(source_all.right() + 6, source_all.y, 74, 28);
    let source_folder = Box2::new(source_run.right() + 6, source_all.y, 96, 28);
    let source_task = Box2::new(source_folder.right() + 6, source_all.y, 76, 28);
    let source_service = Box2::new(source_task.right() + 6, source_all.y, 96, 28);
    let head = Box2::new(list_card.x + 16, list_card.y + 116, list_card.w - 32, 26);
    let footer = Box2::new(list_card.x, list_card.bottom() - 44, list_card.w, 44);
    let body = Box2::new(head.x, head.bottom(), head.w, (footer.y - head.bottom() - 6).max(60));
    let toggle_button = Box2::new(footer.right() - 16 - 136, footer.y + 6, 136, 32);
    let copy_button = Box2::new(toggle_button.x - 8 - 112, footer.y + 6, 112, 32);

    let auto_card = Box2::new(right.x, right.y, right.w, 186);
    let autorun_row = Box2::new(auto_card.x + 16, auto_card.y + 50, auto_card.w - 32, 44);
    let minimized_row = Box2::new(auto_card.x + 16, auto_card.y + 94, auto_card.w - 32, 44);
    let avail = (right.bottom() - auto_card.bottom() - gap * 2).max(150);
    let runlog_h = ((avail as f32 * 0.5) as i32).clamp(190, 260)
        .min((avail - 110).max(110));
    let runlog_card = Box2::new(right.x, auto_card.bottom() + gap, right.w, runlog_h);
    let runlog_body = Box2::new(runlog_card.x + 16, runlog_card.y + 58, runlog_card.w - 32,
        (runlog_card.h - 108).max(24));
    let log_card = Box2::new(right.x, runlog_card.bottom() + gap, right.w,
        (right.bottom() - runlog_card.bottom() - gap).max(120));

    // SMB tab: card nhập liệu ở trái, danh sách cấu hình chiếm phần còn lại.
    let tab_startup = Box2::new(pad, 54, 162, 34);
    let tab_smb = Box2::new(tab_startup.right() + 8, tab_startup.y, 130, 34);
    let smb_card = Box2::new(pad, top, left_w, 292);
    let fw = (smb_card.w - 48) / 2;
    let smb_local = Box2::new(smb_card.x + 16, smb_card.y + 66, fw, 36);
    let smb_remote = Box2::new(smb_local.right() + 12, smb_local.y, fw, 36);
    let smb_user = Box2::new(smb_card.x + 16, smb_card.y + 122, fw, 36);
    let smb_pass = Box2::new(smb_user.right() + 12, smb_user.y, fw, 36);
    let smb_retry_count = Box2::new(smb_card.x + 16, smb_card.y + 160, 150, 26);
    let smb_retry_interval = Box2::new(smb_retry_count.right() + 10, smb_retry_count.y, 150, 26);
    let smb_add = Box2::new(smb_card.x + 16, smb_card.y + 202, 150, 36);
    let smb_toolbar = Box2::new(smb_add.right() + 10, smb_add.y, smb_card.w - 42 - smb_add.w, 36);
    let smb_head = Box2::new(smb_card.x + 16, smb_card.y + 252, smb_card.w - 32, 22);
    let smb_body = Box2::new(smb_card.x, smb_card.bottom() + gap, left_w, (h - smb_card.bottom() - gap - pad).max(180));
    Layout { header, add_card, path_field, browse_button, name_field, add_button,
        test_button, clear_button, hint, list_card, search_field, chip_all, chip_on,
        chip_off, source_all, source_run, source_folder, source_task, source_service,
        refresh_button, enable_all_button, head, body, footer, toggle_button,
        copy_button, auto_card, autorun_row, minimized_row, runlog_card, runlog_body,
    log_card, tab_startup, tab_smb, smb_card, smb_local, smb_remote, smb_user,
    smb_pass, smb_retry_count, smb_retry_interval, smb_add, smb_toolbar, smb_head, smb_body }
}


unsafe fn fill(hdc: Hdc, area: Box2, color: u32) {
    let brush = CreateSolidBrush(color);
    let rect = area.to_native();
    FillRect(hdc, &rect, brush);
    DeleteObject(brush);
}

unsafe fn rounded_bw(hdc: Hdc, area: Box2, radius: i32, fill_color: u32, border: u32, border_w: i32) {
    let brush = CreateSolidBrush(fill_color);
    let pen = CreatePen(0, border_w, border);
    let old_brush = SelectObject(hdc, brush);
    let old_pen = SelectObject(hdc, pen);
    RoundRect(hdc, area.x, area.y, area.right(), area.bottom(), radius, radius);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    DeleteObject(pen);
    DeleteObject(brush);
}

unsafe fn rounded(hdc: Hdc, area: Box2, radius: i32, fill_color: u32, border: u32) {
    rounded_bw(hdc, area, radius, fill_color, border, 1);
}

unsafe fn draw_line(hdc: Hdc, x1: i32, y1: i32, x2: i32, y2: i32, color: u32, width: i32) {
    let pen = CreatePen(0, width, color);
    let old = SelectObject(hdc, pen);
    MoveToEx(hdc, x1, y1, ptr::null_mut());
    LineTo(hdc, x2, y2);
    SelectObject(hdc, old);
    DeleteObject(pen);
}

unsafe fn dot(hdc: Hdc, cx: i32, cy: i32, radius: i32, color: u32) {
    let brush = CreateSolidBrush(color);
    let pen = CreatePen(0, 1, color);
    let old_brush = SelectObject(hdc, brush);
    let old_pen = SelectObject(hdc, pen);
    Ellipse(hdc, cx - radius, cy - radius, cx + radius, cy + radius);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    DeleteObject(pen);
    DeleteObject(brush);
}

unsafe fn arc(hdc: Hdc, cx: i32, cy: i32, radius: i32, from: f32, to: f32, color: u32, width: i32) {
    let pen = CreatePen(0, width, color);
    let old = SelectObject(hdc, pen);
    let mut angle = from;
    let mut first = true;
    while angle <= to {
        let radians = angle * std::f32::consts::PI / 180.0;
        let x = cx + (radius as f32 * radians.cos()) as i32;
        let y = cy + (radius as f32 * radians.sin()) as i32;
        if first { MoveToEx(hdc, x, y, ptr::null_mut()); first = false; } else { LineTo(hdc, x, y); }
        angle += 12.0;
    }
    SelectObject(hdc, old);
    DeleteObject(pen);
}

unsafe fn text_flags(hdc: Hdc, value: &str, area: Box2, font: Hfont, color: u32, align: u32, clip: u32) {
    let wide = startup::to_wide(value);
    let old = SelectObject(hdc, font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    let mut rect = area.to_native();
    DrawTextW(hdc, wide.as_ptr(), -1, &mut rect, align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | clip);
    SelectObject(hdc, old);
}

unsafe fn measure(hdc: Hdc, font: Hfont, value: &str) -> i32 {
    let wide: Vec<u16> = value.encode_utf16().collect();
    let old = SelectObject(hdc, font);
    let mut size = Size::default();
    GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut size);
    SelectObject(hdc, old);
    size.cx
}

unsafe fn text(hdc: Hdc, value: &str, area: Box2, font: Hfont, color: u32, align: u32) {
    text_flags(hdc, value, area, font, color, align, DT_END_ELLIPSIS);
}

unsafe fn icon(hdc: Hdc, kind: IconKind, x: i32, y: i32, size: i32, color: u32) {
    let s = size as f32;
    let p = |fx: f32, fy: f32| Point { x: x + (s * fx) as i32, y: y + (s * fy) as i32 };
    let width = (size / 9).max(1);
    match kind {
        IconKind::Logo => {
            rounded(hdc, Box2::new(x, y, size, size), size / 4, color, color);
            let a = p(0.34, 0.24);
            let b = p(0.74, 0.50);
            let c = p(0.34, 0.76);
            let points = [a, b, c];
            let brush = CreateSolidBrush(ON_ACCENT);
            let pen = CreatePen(0, 1, ON_ACCENT);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            Polygon(hdc, points.as_ptr(), 3);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
        IconKind::Play => {
            let a = p(0.30, 0.20);
            let b = p(0.80, 0.50);
            let c = p(0.30, 0.80);
            let points = [a, b, c];
            let brush = CreateSolidBrush(color);
            let pen = CreatePen(0, 1, color);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            Polygon(hdc, points.as_ptr(), 3);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
        IconKind::Clear => {
            draw_line(hdc, p(0.28, 0.28).x, p(0.28, 0.28).y, p(0.72, 0.72).x, p(0.72, 0.72).y, color, width);
            draw_line(hdc, p(0.72, 0.28).x, p(0.72, 0.28).y, p(0.28, 0.72).x, p(0.28, 0.72).y, color, width);
        }
        IconKind::Plus => {
            let c = p(0.5, 0.5);
            draw_line(hdc, c.x, p(0.5, 0.24).y, c.x, p(0.5, 0.76).y, color, width);
            draw_line(hdc, p(0.24, 0.5).x, c.y, p(0.76, 0.5).x, c.y, color, width);
        }
        IconKind::Check => {
            draw_line(hdc, p(0.24, 0.52).x, p(0.24, 0.52).y, p(0.43, 0.71).x, p(0.43, 0.71).y, color, width);
            draw_line(hdc, p(0.43, 0.71).x, p(0.43, 0.71).y, p(0.77, 0.30).x, p(0.77, 0.30).y, color, width);
        }
        IconKind::Search => {
            let brush = CreateSolidBrush(SOFT);
            let pen = CreatePen(0, width, color);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            Ellipse(hdc, p(0.16, 0.16).x, p(0.16, 0.16).y, p(0.62, 0.62).x, p(0.62, 0.62).y);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
            draw_line(hdc, p(0.60, 0.60).x, p(0.60, 0.60).y, p(0.82, 0.82).x, p(0.82, 0.82).y, color, width);
        }
        IconKind::Folder => {
            draw_line(hdc, p(0.14, 0.34).x, p(0.14, 0.34).y, p(0.14, 0.74).x, p(0.14, 0.74).y, color, width);
            draw_line(hdc, p(0.14, 0.74).x, p(0.14, 0.74).y, p(0.86, 0.74).x, p(0.86, 0.74).y, color, width);
            draw_line(hdc, p(0.86, 0.74).x, p(0.86, 0.74).y, p(0.86, 0.40).x, p(0.86, 0.40).y, color, width);
            draw_line(hdc, p(0.86, 0.40).x, p(0.86, 0.40).y, p(0.46, 0.40).x, p(0.46, 0.40).y, color, width);
            draw_line(hdc, p(0.46, 0.40).x, p(0.46, 0.40).y, p(0.38, 0.30).x, p(0.38, 0.30).y, color, width);
            draw_line(hdc, p(0.38, 0.30).x, p(0.38, 0.30).y, p(0.14, 0.30).x, p(0.14, 0.30).y, color, width);
            draw_line(hdc, p(0.14, 0.30).x, p(0.14, 0.30).y, p(0.14, 0.34).x, p(0.14, 0.34).y, color, width);
        }
        IconKind::Copy => {
            let back = Box2::new(p(0.36, 0.18).x, p(0.36, 0.18).y, (s * 0.44) as i32, (s * 0.48) as i32);
            let front = Box2::new(p(0.20, 0.34).x, p(0.20, 0.34).y, (s * 0.46) as i32, (s * 0.50) as i32);
            let pen = CreatePen(0, width, color);
            let old = SelectObject(hdc, pen);
            let null_brush = stock_object(5);
            let old_brush = SelectObject(hdc, null_brush);
            RoundRect(hdc, back.x, back.y, back.right(), back.bottom(), 4, 4);
            RoundRect(hdc, front.x, front.y, front.right(), front.bottom(), 4, 4);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old);
            DeleteObject(pen);
        }
        IconKind::Refresh => {
            arc(hdc, p(0.5, 0.5).x, p(0.5, 0.5).y, (s * 0.29) as i32, 40.0, 320.0, color, width);
            let a = p(0.73, 0.16);
            let b = p(0.86, 0.34);
            let c = p(0.64, 0.36);
            let points = [a, b, c];
            let brush = CreateSolidBrush(color);
            let pen = CreatePen(0, 1, color);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            Polygon(hdc, points.as_ptr(), 3);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
        IconKind::Info => {
            let pen = CreatePen(0, width, color);
            let old = SelectObject(hdc, pen);
            let null_brush = stock_object(5);
            let old_brush = SelectObject(hdc, null_brush);
            Ellipse(hdc, p(0.14, 0.14).x, p(0.14, 0.14).y, p(0.86, 0.86).x, p(0.86, 0.86).y);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old);
            DeleteObject(pen);
            let cx = p(0.5, 0.5).x;
            draw_line(hdc, cx, p(0.46, 0.46).y, cx, p(0.72, 0.72).y, color, width);
            dot(hdc, cx, p(0.5, 0.32).y, width.max(1), color);
        }
    }
}

#[link(name = "gdi32")]
extern "system" {
    #[link_name = "GetStockObject"]
    fn stock_object(kind: i32) -> isize;
}

struct App {
    hwnd: Hwnd,
    field: u16,
    command: String,
    name: String,
    entries: Vec<startup::StartupEntry>,
    selected: Option<usize>,
    checked_keys: HashSet<String>,
    editing_key: Option<String>,
    command_edit: Hwnd,
    name_edit: Hwnd,
    scroll: usize,
    filter: u8,
    source_filter: u8,
    search: String,
    logs: Vec<String>,
    runlog_lines: Vec<String>,
    ticks: u32,
    autorun: bool,
    minimized: bool,
    client_w: i32,
    client_h: i32,
    hits: Vec<Hit>,
    pressed: Option<u16>,
    hover: u16,
    copied_at: Option<Instant>,
    tab: u8,
    smb: Vec<SmbItem>,
    smb_selected: Option<String>,
    smb_checked: HashSet<String>,
    smb_draft: SmbItem,
    smb_field: u16,
    smb_local_edit_hwnd: Hwnd,
    smb_remote_edit_hwnd: Hwnd,
    smb_user_edit_hwnd: Hwnd,
    smb_pass_edit_hwnd: Hwnd,
    smb_scroll: usize,
    busy: bool,
    smb_busy: bool,
    smb_edits_ready: bool,
    caret: bool,
    fonts: Fonts,
    status: String,
    status_bad: bool,
}

impl App {
    fn new(hwnd: Hwnd, live: bool) -> Self {
        let autorun = startup::setting_get("Autorun").unwrap_or(0) != 0;
        let minimized = startup::setting_get("Minimized").unwrap_or(0) != 0;
        let mut app = Self {
            hwnd, field: 0, command: String::new(), name: String::new(),
            entries: Vec::new(), selected: None, checked_keys: HashSet::new(), editing_key: None, command_edit: 0, name_edit: 0, scroll: 0,
            filter: 0, source_filter: 0, search: String::new(), logs: Vec::new(), runlog_lines: Vec::new(),
            ticks: 0, autorun, minimized,
            client_w: 1184, client_h: 761, hits: Vec::new(), pressed: None, hover: 0,
            copied_at: None, busy: false, smb_busy: false, smb_edits_ready: false, caret: true, fonts: Fonts::new(),
            status: "Sẵn sàng".to_string(), status_bad: false,

            tab: 0, smb: startup::smb_load(), smb_selected: None, smb_checked: HashSet::new(),
            smb_draft: startup::SmbItem { id: String::new(), enabled: true, local: "X:".into(), remote: r"\\192.168.0.125\E".into(), user: "Administrator".into(), pass: String::new(), persist: true, autorun: true, retry_count: 3, retry_interval: 5, retry_unit: RetryUnit::Minute },
    smb_field: 0, smb_scroll: 0, smb_local_edit_hwnd: 0, smb_remote_edit_hwnd: 0, smb_user_edit_hwnd: 0, smb_pass_edit_hwnd: 0,
        };
        app.push_log("SYS", "Sẵn sàng quản lý mục khởi động");
        if live {
            let exe = Self::exe_path();
            if let Some(line) = startup::sync_self(&exe, autorun, minimized) {
                app.push_log("SYS", &line);
            }
        }
        app.refresh();
        unsafe {
            ShowWindow(app.smb_local_edit_hwnd, SW_HIDE);
            ShowWindow(app.smb_remote_edit_hwnd, SW_HIDE);
            ShowWindow(app.smb_user_edit_hwnd, SW_HIDE);
            ShowWindow(app.smb_pass_edit_hwnd, SW_HIDE);
        }
        app
    }

    unsafe fn create_native_edits(&mut self) {
        if self.hwnd == 0 || self.command_edit != 0 { return; }
        let class = startup::to_wide("EDIT");
        let empty = startup::to_wide("");
        let style = 0x4000_0000u32 | 0x1000_0000 | 0x0001_0000 | 0x0080;
        self.command_edit = CreateWindowExW(0x0000_0200, class.as_ptr(), empty.as_ptr(), style,
            0, 0, 0, 0, self.hwnd, ID_PATH as isize, GetModuleHandleW(ptr::null()), ptr::null_mut());
        self.name_edit = CreateWindowExW(0x0000_0200, class.as_ptr(), empty.as_ptr(), style,
            0, 0, 0, 0, self.hwnd, ID_NAME as isize, GetModuleHandleW(ptr::null()), ptr::null_mut());
        for (edit, cue) in [(self.command_edit, "Ví dụ: C:/Tools/app.exe hoặc cmd /c start app"),
                            (self.name_edit, "Tên hiển thị")] {
            if edit != 0 {
                SendMessageW(edit, WM_SETFONT, self.fonts.small as usize, 1);
                let wide = startup::to_wide(cue);
                SendMessageW(edit, EM_SETCUEBANNER, 0, wide.as_ptr() as isize);
            }
        }
        // Ẩn cho tới khi mở tab SMB; giữ ES_AUTOHSCROLL, riêng mật khẩu thì che bằng ES_PASSWORD.
        let smb_base = style & !0x1000_0000;
        for (id, cue) in [(ID_SMB_LOCAL, "G:"), (ID_SMB_REMOTE, r"\\100.73.38.20\G"), (ID_SMB_USER, "taita"), (ID_SMB_PASS, "Mật khẩu")] {
            let smb_styles = if id == ID_SMB_PASS { smb_base | 0x0020 } else { smb_base };
            let edit = CreateWindowExW(0x0000_0200, class.as_ptr(), empty.as_ptr(), smb_styles,
                0, 0, 0, 0, self.hwnd, id as isize, GetModuleHandleW(ptr::null()), ptr::null_mut());
            if edit != 0 {
                SendMessageW(edit, WM_SETFONT, self.fonts.small as usize, 1);
                let wide = startup::to_wide(cue);
                SendMessageW(edit, EM_SETCUEBANNER, 0, wide.as_ptr() as isize);
            }
            match id {
                ID_SMB_LOCAL => self.smb_local_edit_hwnd = edit,
                ID_SMB_REMOTE => self.smb_remote_edit_hwnd = edit,
                ID_SMB_USER => self.smb_user_edit_hwnd = edit,
                _ => self.smb_pass_edit_hwnd = edit,
            }
        }
        self.sync_smb_edits();
        self.smb_edits_ready = true;
        self.layout_native_edits();
    }

    unsafe fn layout_native_edits(&self) {
        let layout = compute_layout(self.client_w, self.client_h);
        for (edit, area) in [(self.command_edit, layout.path_field), (self.name_edit, layout.name_field)] {
            if edit != 0 { MoveWindow(edit, area.x + 2, area.y + 2, area.w - 4, area.h - 4, 1); }
        }
        for (id, edit) in [(ID_SMB_LOCAL, self.smb_local_edit_hwnd), (ID_SMB_REMOTE, self.smb_remote_edit_hwnd), (ID_SMB_USER, self.smb_user_edit_hwnd), (ID_SMB_PASS, self.smb_pass_edit_hwnd)] {
            let area = match id { ID_SMB_LOCAL => layout.smb_local, ID_SMB_REMOTE => layout.smb_remote, ID_SMB_USER => layout.smb_user, _ => layout.smb_pass };
            if edit != 0 { MoveWindow(edit, area.x + 2, area.y + 2, area.w - 4, area.h - 4, 1); }
        }
    }

    unsafe fn native_text(edit: Hwnd) -> String {
        if edit == 0 { return String::new(); }
        let mut buffer = vec![0u16; 32768];
        let len = GetWindowTextW(edit, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
        String::from_utf16_lossy(&buffer[..len])
    }

    unsafe fn read_native_edits(&mut self) {
        if self.command_edit != 0 { self.command = Self::native_text(self.command_edit); }
        if self.name_edit != 0 { self.name = Self::native_text(self.name_edit); }
    }

    unsafe fn sync_native_edits(&self) {
        if self.command_edit != 0 { SetWindowTextW(self.command_edit, startup::to_wide(&self.command).as_ptr()); }
        if self.name_edit != 0 { SetWindowTextW(self.name_edit, startup::to_wide(&self.name).as_ptr()); }
    }

    fn exe_path() -> String {
        std::env::current_exe().map(|path| path.to_string_lossy().to_string()).unwrap_or_default()
    }

    fn push_log(&mut self, tag: &str, message: &str) {
        let line = startup::log_line(tag, message);
        self.logs.push(line);
        let total = self.logs.len();
        if total > 400 { self.logs.drain(0..total - 400); }
    }

    fn set_status(&mut self, message: String, bad: bool) {
        self.status = message;
        self.status_bad = bad;
    }

    fn refresh(&mut self) {
        let items = startup::list_all_entries();
        let selected_key = self.selected.and_then(|index| self.entries.get(index)).map(|entry| entry.key());
        self.entries = items;
        let existing: HashSet<String> = self.entries.iter().map(|entry| entry.key()).collect();
        self.checked_keys.retain(|key| existing.contains(key));
        self.selected = selected_key.and_then(|key| {
            self.entries.iter().position(|entry| entry.key() == key)
        });
        self.clamp_scroll();
        self.refresh_runlog();
    }

    fn checked_count(&self) -> usize { self.checked_keys.len() }

    fn toggle_checked(&mut self, index: usize) {
        let Some(entry) = self.entries.get(index) else { return; };
        let key = entry.key();
        if !self.checked_keys.remove(&key) { self.checked_keys.insert(key); }
    }

    fn can_log(&self, entry: &startup::StartupEntry) -> bool {
        matches!(&entry.origin, startup::Origin::Run { wow64: false, once: false, .. })
    }

    fn refresh_runlog(&mut self) {
        // Đọc cả log cũ khi đã tắt ghi log, để vẫn xem được kết quả lần chạy trước.
        self.runlog_lines = match self.selected.and_then(|index| self.entries.get(index)) {
            Some(entry) if self.can_log(entry) => startup::log_tail(&entry.name, 200),
            _ => Vec::new(),
        };
    }

    fn toggle_logging(&mut self) {
        let index = match self.selected {
            Some(index) if index < self.entries.len() => index,
            _ => {
                self.set_status("Chọn một mục trong danh sách trước".to_string(), true);
                return;
            }
        };
        let entry = self.entries[index].clone();
        if !self.can_log(&entry) {
            let message = "Ghi log chỉ hỗ trợ mục trong Run (64-bit)".to_string();
            self.push_log("ERR", &message);
            self.set_status(message, true);
            return;
        }
        if startup::is_self(&entry.name) {
            let message = "Mục StartupRust do công tắc 'Chạy cùng Windows' quản lý".to_string();
            self.push_log("ERR", &message);
            self.set_status(message, true);
            return;
        }
        let result = if startup::log_enabled(&entry.name) {
            startup::disable_logging(&entry.name, entry.scope)
        } else {
            startup::enable_logging(&entry.name, entry.scope)
        };
        match result {
            Ok(message) => {
                self.push_log("SYS", &message);
                self.set_status(message, false);
                self.refresh();
            }
            Err(error) => {
                self.push_log("ERR", &error);
                self.set_status(error, true);
            }
        }
        self.refresh_runlog();
    }

    fn open_runlog(&mut self) {
        let Some(entry) = self.selected.and_then(|index| self.entries.get(index)) else {
            self.set_status("Chọn một mục trong danh sách trước".to_string(), true);
            return;
        };
        if !self.can_log(entry) {
            self.set_status("Ghi log chỉ hỗ trợ mục trong Run (64-bit)".to_string(), true);
            return;
        }
        if !startup::log_enabled(&entry.name) && !startup::log_file(&entry.name).exists() {
            self.set_status("Mục này chưa bật ghi log".to_string(), true);
            return;
        }
        match startup::open_log(&entry.name) {
            Ok(()) => {
                let line = format!("Đã mở file log của '{}'", entry.name);
                self.push_log("SYS", &line);
                self.set_status(line, false);
            }
            Err(error) => {
                self.push_log("ERR", &error);
                self.set_status(error, true);
            }
        }
    }

    fn clear_runlog(&mut self) {
        let Some(entry) = self.selected.and_then(|index| self.entries.get(index)) else {
            self.set_status("Chọn một mục trong danh sách trước".to_string(), true);
            return;
        };
        if !self.can_log(entry) {
            self.set_status("Ghi log chỉ hỗ trợ mục trong Run (64-bit)".to_string(), true);
            return;
        }
        match startup::clear_runlog(&entry.name) {
            Ok(()) => {
                self.runlog_lines.clear();
                let line = format!("Đã xoá log của '{}'", entry.name);
                self.push_log("SYS", &line);
                self.set_status(line, false);
            }
            Err(error) => {
                self.push_log("ERR", &error);
                self.set_status(error, true);
            }
        }
    }

    fn rows_visible(&self) -> i32 {
        let layout = compute_layout(self.client_w, self.client_h);
        ((layout.body.h + 2) / ROW_H).max(1)
    }

    fn clamp_scroll(&mut self) {
        let rows = self.filtered().len();
        let visible = self.rows_visible() as usize;
        let max = rows.saturating_sub(visible);
        if self.scroll > max { self.scroll = max; }
    }

    fn filtered(&self) -> Vec<usize> {
        let needle = self.search.trim().to_lowercase();
        self.entries.iter().enumerate()
            .filter(|(_, entry)| {
                let off = entry.disabled;
                let by_state = match self.filter { 1 => !off, 2 => off, _ => true };
                let by_source = match self.source_filter {
                    1 => entry.source() == startup::Source::Run,
                    2 => entry.source() == startup::Source::Folder,
                    3 => entry.source() == startup::Source::Task,
                    4 => entry.source() == startup::Source::Service,
                    _ => true,
                };
                let by_text = needle.is_empty()
                    || entry.name.to_lowercase().contains(&needle)
                    || entry.command.to_lowercase().contains(&needle);
                by_state && by_source && by_text
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn display_name(&self) -> String {
        let trimmed = self.name.trim();
        if trimmed.is_empty() { startup::suggest_name(self.command.trim()) } else { normalize_label(trimmed) }
    }

    fn cancel_edit(&mut self, message: &str) {
        self.editing_key = None;
        self.command.clear();
        self.name.clear();
        self.field = ID_PATH;
        self.caret = true;
        self.set_status(message.to_string(), false);
        unsafe { self.sync_native_edits(); }
    }

    fn begin_edit(&mut self, index: usize) {
        let Some(entry) = self.entries.get(index).cloned() else { return; };
        if !entry.is_run() {
            self.cancel_edit("Nguồn này chỉ hỗ trợ bật/tắt; chỉ mục Run có thể chỉnh sửa");
            return;
        }
        if startup::is_self(&entry.name) {
            self.cancel_edit("Mục StartupRust do công tắc 'Chạy cùng Windows' quản lý");
            return;
        }
        self.editing_key = Some(entry.key());
        self.command = if self.can_log(&entry) {
            startup::logged_command(&entry.name).unwrap_or(entry.command)
        } else { entry.command };
        self.name = entry.name.clone();
        self.field = ID_PATH;
        self.caret = true;
        self.set_status(format!("Đang chỉnh sửa '{}'", entry.name), false);
        unsafe { self.sync_native_edits(); if self.command_edit != 0 { SetFocus(self.command_edit); SendMessageW(self.command_edit, EM_SETSEL, 0, -1); } }
    }

    fn save_edit(&mut self) {
        unsafe { self.read_native_edits(); }
        let Some(key) = self.editing_key.clone() else { self.add_current(); return; };
        let Some(entry) = self.entries.iter().find(|entry| entry.key() == key).cloned() else {
            self.set_status("Mục đang sửa không còn trong danh sách; hãy làm mới".to_string(), true);
            return;
        };
        let command = self.command.trim().to_string();
        let name = self.display_name();
        match startup::update_run_entry_details(&entry, &name, &command) {
            Ok(line) => {
                self.push_log("SYS", &line);
                self.editing_key = None;
                self.command.clear();
                self.name.clear();
                self.field = ID_PATH;
                self.refresh();
                self.selected = self.entries.iter().position(|item| item.name.eq_ignore_ascii_case(&name)
                    && item.source() == startup::Source::Run);
                self.set_status(format!("Đã lưu thay đổi cho '{}'", name), false);
                unsafe { self.sync_native_edits(); }
            }
            Err(err) => { self.push_log("ERR", &err); self.set_status(err, true); }
        }
    }

    fn add_current(&mut self) {
        let command = self.command.trim().to_string();
        if command.is_empty() {
            self.set_status("Hãy nhập đường dẫn hoặc lệnh trước khi thêm".to_string(), true);
            self.field = ID_PATH;
            return;
        }
        let name = self.display_name();
        match startup::add_entry(&name, &command) {
            Ok(line) => {
                self.push_log("SYS", &line);
                self.set_status(format!("Đã thêm '{}' vào khởi động", name), false);
                self.command.clear();
                self.name.clear();
                self.field = ID_PATH;
                self.refresh();
                unsafe { self.sync_native_edits(); }
            }
            Err(err) => {
                self.push_log("ERR", &err);
                self.set_status(err, true);
            }
        }
    }

    fn toggle_checked_entries(&mut self) {
        if self.checked_keys.is_empty() {
            self.set_status("Hãy tích ít nhất một chương trình".to_string(), true);
            return;
        }
        let selected: Vec<startup::StartupEntry> = self.entries.iter()
            .filter(|entry| self.checked_keys.contains(&entry.key())).cloned().collect();
        let enable = selected.iter().all(|entry| entry.disabled);
        let mut changed = 0usize;
        let mut errors = Vec::new();
        for entry in selected {
            if entry.disabled == !enable { continue; }
            if startup::is_self(&entry.name) && entry.is_run() {
                errors.push(format!("{}: do công tắc Chạy cùng Windows quản lý", entry.name));
                continue;
            }
            match startup::set_entry_enabled(&entry, enable) {
                Ok(line) => { changed += 1; self.push_log("SYS", &line); }
                Err(error) => { self.push_log("ERR", &error); errors.push(error); }
            }
        }
        self.refresh();
        if errors.is_empty() {
            self.set_status(format!("Đã {} {} mục đã tích", if enable { "bật" } else { "tắt" }, changed), false);
        } else {
            self.set_status(format!("Đã đổi {} mục; {} mục lỗi", changed, errors.len()), true);
        }
    }

    fn toggle_confirm_text(&self, index: usize) -> Option<String> {
        let entry = self.entries.get(index)?;
        if !entry.needs_confirm() { return None; }
        let action = if entry.disabled { "BẬT LẠI" } else { "TẮT" };
        Some(format!(
            "Bạn sắp {} mục hệ thống:\n\n{}\n\nThay đổi này ảnh hưởng toàn máy. Tiếp tục?",
            action, entry.name
        ))
    }

    fn toggle_index(&mut self, index: usize) {
        let entry = match self.entries.get(index) { Some(item) => item.clone(), None => return };
        if startup::is_self(&entry.name) && entry.is_run() {
            self.set_status("Mục này do công tắc 'Chạy cùng Windows' quản lý".to_string(), true);
            return;
        }
        let was_disabled = entry.disabled;
        let result = startup::set_entry_enabled(&entry, was_disabled);
        match result {
            Ok(line) => {
                self.push_log("SYS", &line);
                let message = if was_disabled {
                    format!("Đã bật tự khởi động '{}' ở lần đăng nhập sau", entry.name)
                } else {
                    format!("Đã tắt tự khởi động '{}'; ứng dụng đang chạy không bị đóng", entry.name)
                };
                self.set_status(message, false);
                self.refresh();
            }
            Err(err) => {
                self.push_log("ERR", &err);
                self.set_status(err, true);
            }
        }
    }

    fn copy_command(&mut self) {
        let Some(entry) = self.selected.and_then(|index| self.entries.get(index)) else {
            self.set_status("Hãy chọn một mục để copy lệnh".to_string(), true);
            return;
        };
        let source = if self.can_log(entry) {
            startup::logged_command(&entry.name).unwrap_or_else(|| entry.command.clone())
        } else {
            entry.command.clone()
        };
        if startup::copy_to_clipboard(&source) {
            self.copied_at = Some(Instant::now());
            let line = format!("Đã copy lệnh của '{}'", entry.name);
            self.push_log("SYS", &line);
            self.set_status(line, false);
        } else {
            self.set_status("Không copy được lệnh".to_string(), true);
        }
    }

    fn copy_selected(&mut self) {
        let index = match self.selected {
            Some(value) => value,
            None => { self.set_status("Hãy chọn một mục để copy đường dẫn".to_string(), true); return; }
        };
        if let Some(entry) = self.entries.get(index) {
            let source = if self.can_log(entry) {
                startup::logged_command(&entry.name).unwrap_or_else(|| entry.command.clone())
            } else {
                entry.command.clone()
            };
            let path = startup::command_path(&source);
            if startup::copy_to_clipboard(&path) {
                self.copied_at = Some(Instant::now());
                self.push_log("SYS", &format!("Đã copy {}", path));
                self.set_status("Đã copy đường dẫn".to_string(), false);
            } else {
                self.set_status("Không mở được clipboard".to_string(), true);
            }
        }
    }

    /// ID của dòng/công tắc chỉ mang số thứ tự đang nhìn thấy; phải cộng vị trí cuộn
    /// để luôn tác động đúng mục sau khi người dùng cuộn danh sách.
    fn index_for_slot(&self, slot: usize) -> Option<usize> {
        self.filtered().get(self.scroll + slot).copied()
    }

    fn focused_rect(&self) -> Option<Rect> {
        if self.tab == 1 && self.smb_field != 0 {
            let layout = compute_layout(self.client_w, self.client_h);
            let area = match self.smb_field {
                ID_SMB_LOCAL => layout.smb_local,
                ID_SMB_REMOTE => layout.smb_remote,
                ID_SMB_USER => layout.smb_user,
                ID_SMB_PASS => layout.smb_pass,
                _ => return None,
            };
            return Some(area.to_native());
        }
        let layout = compute_layout(self.client_w, self.client_h);
        let area = match self.field {
            ID_PATH => layout.path_field,
            ID_NAME => layout.name_field,
            ID_SEARCH => layout.search_field,
            _ => return None,
        };
        Some(area.to_native())
    }

    fn browse(&mut self) {
        unsafe {
            let mut buffer = [0u16; 1024];
            let filter = startup::to_wide("Chương trình (*.exe;*.bat;*.cmd;*.com)\0*.exe;*.bat;*.cmd;*.com\0Mọi tệp (*.*)\0*.*\0\0");
            let title = startup::to_wide("Chọn chương trình khởi động");
            let mut options: OpenFileName = std::mem::zeroed();
            options.size = std::mem::size_of::<OpenFileName>() as u32;
            options.owner = self.hwnd;
            options.filter = filter.as_ptr();
            options.filter_index = 1;
            options.title = title.as_ptr();
            options.file = buffer.as_mut_ptr();
            options.max_file = buffer.len() as u32;
            options.flags = 0x0008_0000 | 0x0000_1000 | 0x0000_0800 | 0x0000_0008;
            if GetOpenFileNameW(&mut options) != 0 {
                let text = String::from_utf16_lossy(&buffer)
                    .trim_end_matches('\0')
                    .to_string();
                if !text.is_empty() {
                    let had_command = !self.command.is_empty();
                    self.command = append_file_to_command(&self.command, &text);
                    if !had_command { self.name.clear(); }
                    self.field = ID_PATH;
                    self.caret = true;
                    let message = if had_command {
                        "Đã thêm tệp vào lệnh, bấm Thêm vào khởi động".to_string()
                    } else {
                        "Đã chọn tệp, bấm Thêm vào khởi động".to_string()
                    };
                    self.set_status(message, false);
                    self.sync_native_edits();
                    if self.command_edit != 0 {
                        SetFocus(self.command_edit);
                        SendMessageW(self.command_edit, EM_SETSEL, usize::MAX, -1);
                    }
                }
            } else {
                let code = CommDlgExtendedError();
                if code != 0 {
                    self.push_log("ERR", &format!("Hộp chọn tệp lỗi 0x{:X}", code));
                    self.set_status("Không mở được hộp chọn tệp".to_string(), true);
                }
            }
        }
    }

    fn apply_auto(&mut self) {
        let _ = startup::setting_set("Autorun", if self.autorun { 1 } else { 0 });
        let _ = startup::setting_set("Minimized", if self.minimized { 1 } else { 0 });
        let exe = Self::exe_path();
        if let Some(line) = startup::sync_self(&exe, self.autorun, self.minimized) {
            self.push_log("SYS", &line);
        }
        self.refresh();
        let message = if self.autorun && self.minimized {
            "Đã tự thêm vào Startup (chạy thu nhỏ)".to_string()
        } else if self.autorun {
            "Sẽ chạy cùng Windows ở dạng cửa sổ".to_string()
        } else {
            "Đã tắt tự khởi động".to_string()
        };
        self.set_status(message, false);
    }

    fn run_test(&mut self) {
        let command = self.command.trim().to_string();
        if command.is_empty() {
            self.set_status("Chưa có lệnh để chạy thử".to_string(), true);
            self.field = ID_PATH;
            return;
        }
        if self.busy {
            self.set_status("Đang chạy thử, vui lòng chờ…".to_string(), false);
            return;
        }
        self.busy = true;
        self.push_log("RUN", &format!("Chạy thử: {}", command));
        self.set_status("Đang chạy thử…".to_string(), false);
        let hwnd = self.hwnd;
        let label = self.display_name();
        std::thread::spawn(move || {
            let payload = (label, startup::launch_command(&command, 2500));
            let boxed = Box::new(payload);
            let raw = Box::into_raw(boxed);
            unsafe { PostMessageW(hwnd, WM_RUN_DONE, 0, raw as isize); }
        });
    }

    fn finish_run(&mut self, lparam: isize) {
        self.busy = false;
        let payload = unsafe { Box::from_raw(lparam as *mut (String, Result<startup::LaunchResult, String>)) };
        let (label, result) = *payload;
        match result {
            Ok(outcome) => {
                if outcome.running {
                    self.push_log("RUN", &format!("{} đang chạy nền sau {} ms", label, outcome.elapsed_ms));
                    self.set_status(format!("{} đang chạy", label), false);
                } else {
                    let code = outcome.exit_code.unwrap_or(-1);
                    self.push_log("EXIT", &format!("{} kết thúc với mã {} sau {} ms", label, code, outcome.elapsed_ms));
                    if !outcome.stdout.trim().is_empty() {
                        self.push_log("OUT", outcome.stdout.trim());
                    }
                    if code == 0 {
                        self.set_status(format!("{} chạy thành công", label), false);
                    } else {
                        self.set_status(format!("{} trả mã lỗi {}", label, code), true);
                    }
                }
            }
            Err(err) => {
                self.push_log("ERR", &err);
                self.set_status(err, true);
            }
        }
    }
}

fn normalize_label(raw: &str) -> String {
    let mut value: String = raw.chars().filter(|ch| *ch != '\r' && *ch != '\n' && *ch != '\0').collect();
    if value.chars().count() > 60 {
        value = value.chars().take(60).collect();
    }
    value
}

unsafe fn tray_add(hwnd: Hwnd) {
    let mut data: NotifyIconData = std::mem::zeroed();
    data.size = std::mem::size_of::<NotifyIconData>() as u32;
    data.hwnd = hwnd;
    data.uid = 1;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback = WM_TRAY;
    let instance = GetModuleHandleW(ptr::null());
    let icon = LoadIconW(instance, 1usize as *const u16);
    data.icon = if icon != 0 { icon } else { LoadIconW(0, 32512usize as *const u16) };
    let tip = startup::to_wide("Startup Manager - quản lý khởi động");
    let count = tip.len().min(127);
    data.tip[..count].copy_from_slice(&tip[..count]);
    data.tip[count] = 0;
    Shell_NotifyIconW(NIM_ADD, &data);
}

unsafe fn tray_remove(hwnd: Hwnd) {
    let mut data: NotifyIconData = std::mem::zeroed();
    data.size = std::mem::size_of::<NotifyIconData>() as u32;
    data.hwnd = hwnd;
    data.uid = 1;
    Shell_NotifyIconW(NIM_DELETE, &data);
}

unsafe fn reveal_window(hwnd: Hwnd) {
    ShowWindow(hwnd, SW_RESTORE);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
}

unsafe fn tray_menu(hwnd: Hwnd) {
    let menu = CreatePopupMenu();
    if menu == 0 { return; }
    let open = startup::to_wide("Mở Startup Manager");
    let quit = startup::to_wide("Thoát");
    AppendMenuW(menu, 0, MENU_OPEN, open.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, 0, MENU_EXIT, quit.as_ptr());
    let mut point: Point = std::mem::zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, point.x, point.y, 0, hwnd, ptr::null());
    DestroyMenu(menu);
    PostMessageW(hwnd, WM_NULL, 0, 0);
}

unsafe fn entry_menu(hwnd: Hwnd, disabled: bool, logging: bool, can_log: bool) {
    let menu = CreatePopupMenu();
    if menu == 0 { return; }
    let entry_toggle = startup::to_wide(if disabled { "Bật mục này" } else { "Tắt mục này" });
    AppendMenuW(menu, 0, MENU_ENTRY_TOGGLE, entry_toggle.as_ptr());
    let copy = startup::to_wide("Copy lệnh");
    AppendMenuW(menu, 0, MENU_LOG_COPY, copy.as_ptr());
    if can_log {
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let toggle = startup::to_wide(if logging { "Tắt ghi log" } else { "Bật ghi log" });
        AppendMenuW(menu, 0, MENU_LOG_TOGGLE, toggle.as_ptr());
        let open = startup::to_wide("Mở file log");
        AppendMenuW(menu, 0, MENU_LOG_OPEN, open.as_ptr());
    }
    let mut point: Point = std::mem::zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, point.x, point.y, 0, hwnd, ptr::null());
    DestroyMenu(menu);
    PostMessageW(hwnd, WM_NULL, 0, 0);
}

unsafe fn toggle_with_confirm(hwnd: Hwnd, index: usize) {
    let question = with_app(|app| app.toggle_confirm_text(index)).unwrap_or(None);
    if let Some(text) = question {
        let body = startup::to_wide(&text);
        let title = startup::to_wide("Xác nhận thay đổi hệ thống");
        if MessageBoxW(hwnd, body.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONWARNING) != IDYES {
            return;
        }
    }
    with_app(|app| app.toggle_index(index));
}

unsafe fn quit_app(hwnd: Hwnd) {
    tray_remove(hwnd);
    DestroyWindow(hwnd);
}


impl App {
    fn paint(&mut self, hdc: Hdc) {
        unsafe {
            self.hits.clear();
            self.read_native_edits();
            if self.tab == 1 { self.read_smb_edits(); }
            let layout = compute_layout(self.client_w, self.client_h);
            fill(hdc, Box2::new(0, 0, self.client_w, self.client_h), BG);
            self.paint_header(hdc, &layout);
            if self.tab == 0 {
                self.paint_add(hdc, &layout);
                self.paint_list(hdc, &layout);
                self.paint_auto(hdc, &layout);
                self.paint_runlog(hdc, &layout);
                self.paint_log(hdc, &layout);
            } else {
                self.paint_smb(hdc, &layout);
                let column = Box2::new(layout.log_card.x, layout.smb_card.y, layout.log_card.w,
                    (layout.smb_body.bottom() - layout.smb_card.y).max(180));
                self.paint_log_at(hdc, column);
            }
        }
    }

    fn hit_test(&self, x: i32, y: i32) -> u16 {
        for hit in self.hits.iter().rev() {
            let area = hit.area;
            if x >= area.x && x < area.right() && y >= area.y && y < area.bottom() {
                return hit.id;
            }
        }
        0
    }

    unsafe fn card(&self, hdc: Hdc, area: Box2) {
        rounded(hdc, Box2::new(area.x + 1, area.y + 2, area.w, area.h), 12, SHADOW, SHADOW);
        rounded(hdc, area, 12, PANEL, LINE);
    }

    unsafe fn paint_header(&mut self, hdc: Hdc, layout: &Layout) {
        icon(hdc, IconKind::Logo, 22, 18, 30, ACCENT);
        text(hdc, "Startup Manager", Box2::new(62, 12, 460, 30), self.fonts.title, TEXT, DT_LEFT);
        text(hdc, "Khởi động & ổ mạng SMB", Box2::new(300, 18, 300, 18),
            self.fonts.caption, MUTED, DT_LEFT);
        let pill = Box2::new(self.client_w - 356, 20, 336, 30);
        self.status_pill(hdc, pill);
        self.chip(hdc, layout.tab_startup, ID_TAB_STARTUP, self.tab == 0, "Khởi động");
        self.chip(hdc, layout.tab_smb, ID_TAB_SMB, self.tab == 1, "Ổ mạng (SMB)");
        fill(hdc, Box2::new(0, layout.header.bottom() - 1, self.client_w, 1), LINE);
    }

    unsafe fn status_pill(&self, hdc: Hdc, area: Box2) {
        let (bg, ink) = if self.status_bad { (BAD_SOFT, BAD) } else { (GOOD_SOFT, GOOD) };
        rounded(hdc, area, 15, bg, bg);
        dot(hdc, area.x + 16, area.cy(), 4, ink);
        text(hdc, &self.status, Box2::new(area.x + 28, area.y, area.w - 40, area.h),
            self.fonts.small, ink, DT_LEFT);
    }

    unsafe fn paint_add(&mut self, hdc: Hdc, layout: &Layout) {
        self.card(hdc, layout.add_card);
        let x = layout.add_card.x + 16;
        text(hdc, if self.editing_key.is_some() { "Chỉnh sửa mục Run" } else { "Thêm mục khởi động" },
            Box2::new(x, layout.add_card.y + 14, 320, 22), self.fonts.body, TEXT, DT_LEFT);
        text(hdc, if self.editing_key.is_some() {
                "Sửa tên hoặc lệnh rồi lưu lại đúng mục đang chọn."
            } else { "Chọn tệp hoặc gõ lệnh, đặt tên rồi thêm vào danh sách bên dưới." },
            Box2::new(x, layout.add_card.y + 38, layout.add_card.w - 32, 18),
            self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "Đường dẫn hoặc lệnh", Box2::new(x, layout.add_card.y + 64, 220, 16),
            self.fonts.caption, MUTED, DT_LEFT);
        let command = self.command.clone();
        self.input(hdc, layout.path_field, ID_PATH, &command,
            "Ví dụ: C:/Tools/app.exe hoặc cmd /c start app", DT_PATH_ELLIPSIS);
        self.button(hdc, layout.browse_button, ID_BROWSE, Btn::Secondary, IconKind::Folder, "Chọn file");
        text(hdc, "Tên hiển thị", Box2::new(x, layout.add_card.y + 128, 220, 16),
            self.fonts.caption, MUTED, DT_LEFT);
        let name_value = self.name.clone();
        let preview = self.display_name();
        self.input(hdc, layout.name_field, ID_NAME, &name_value, &preview, DT_END_ELLIPSIS);
        self.button(hdc, layout.add_button, ID_ADD, Btn::Primary,
            if self.editing_key.is_some() { IconKind::Check } else { IconKind::Plus },
            if self.editing_key.is_some() { "Lưu thay đổi" } else { "Thêm vào khởi động" });
        self.button(hdc, layout.test_button, ID_TEST, Btn::Secondary, IconKind::Play,
            if self.busy { "Đang chạy…" } else { "Chạy thử" });
        self.button(hdc, layout.clear_button, ID_CLEAR, Btn::Ghost, IconKind::Clear,
            if self.editing_key.is_some() { "Hủy" } else { "Xóa" });
        let hint = layout.hint;
        icon(hdc, IconKind::Info, hint.x, hint.y, 14, MUTED);
        text(hdc, TIP, Box2::new(hint.x + 20, hint.y - 3, (hint.w - 20).max(10), hint.h),
            self.fonts.caption, MUTED, DT_LEFT);
    }

    unsafe fn input(&mut self, hdc: Hdc, area: Box2, id: u16, value: &str, placeholder: &str, clip: u32) {
        let focused = self.field == id;
        let hovered = self.hover == id;
        let fill_color = if focused { PANEL } else { SOFT };
        let border = if focused { ACCENT } else if hovered { MUTED } else { LINE };
        rounded_bw(hdc, area, 9, fill_color, border, if focused { 2 } else { 1 });
        let mut display = String::new();
        if value.is_empty() {
            if focused { if self.caret { display.push('|'); } } else { display.push_str(placeholder); }
        } else {
            display.push_str(value);
            if focused && self.caret { display.push('|'); }
        }
        let ink = if value.is_empty() && !focused { MUTED } else { TEXT };
        let lead = if id == ID_SEARCH { 32 } else { 14 };
        text_flags(hdc, &display, Box2::new(area.x + lead, area.y, (area.w - lead - 10).max(10), area.h),
            self.fonts.small, ink, DT_LEFT, clip);
        self.hits.push(Hit { id, area });
    }

    unsafe fn button(&mut self, hdc: Hdc, area: Box2, id: u16, style: Btn, kind: IconKind, label: &str) {
        let hovered = self.hover == id;
        let pressed = self.pressed == Some(id);
        let (fill_color, border, ink) = match style {
            Btn::Primary => if hovered || pressed { (ACCENT_DARK, ACCENT_DARK, ON_ACCENT) } else { (ACCENT, ACCENT, ON_ACCENT) },
            Btn::Secondary => if pressed { (HOVER_SOFT, ACCENT_SOFT, TEXT) } else if hovered { (HOVER_SOFT, LINE, TEXT) } else { (SOFT, LINE, TEXT) },
            Btn::Ghost => (PANEL, PANEL, MUTED),
        };
        if style == Btn::Ghost {
            if hovered || pressed { rounded(hdc, area, 8, SOFT, SOFT); }
        } else {
            rounded(hdc, area, 8, fill_color, border);
        }
        let icon_color = match style { Btn::Primary => ON_ACCENT, Btn::Secondary => ACCENT, Btn::Ghost => MUTED };
        icon(hdc, kind, area.x + 12, area.y + (area.h - 16) / 2, 16, icon_color);
        text(hdc, label, Box2::new(area.x + 34, area.y, (area.w - 42).max(10), area.h),
            self.fonts.small, ink, DT_LEFT);
        self.hits.push(Hit { id, area });
    }

    unsafe fn chip(&mut self, hdc: Hdc, area: Box2, id: u16, active: bool, label: &str) {
        let hovered = self.hover == id;
        let (bg, border, ink) = if active { (ACCENT, ACCENT, ON_ACCENT) }
            else if hovered { (HOVER_SOFT, LINE, TEXT) } else { (SOFT, LINE, TEXT) };
        rounded(hdc, area, 16, bg, border);
        text(hdc, label, area, self.fonts.caption, ink, DT_CENTER);
        self.hits.push(Hit { id, area });
    }

    fn set_tab(&mut self, tab: u8) {
        if self.tab == tab { return; }
        self.tab = tab;
        self.field = 0;
        self.smb_field = 0;
        unsafe {
            ShowWindow(self.command_edit, SW_HIDE);
            ShowWindow(self.name_edit, SW_HIDE);
            for edit in [self.smb_local_edit_hwnd, self.smb_remote_edit_hwnd, self.smb_user_edit_hwnd, self.smb_pass_edit_hwnd] {
                ShowWindow(edit, SW_HIDE);
            }
            if tab == 0 {
                ShowWindow(self.command_edit, SW_SHOW);
                ShowWindow(self.name_edit, SW_SHOW);
            } else {
                ShowWindow(self.smb_local_edit_hwnd, SW_SHOW);
                ShowWindow(self.smb_remote_edit_hwnd, SW_SHOW);
                ShowWindow(self.smb_user_edit_hwnd, SW_SHOW);
                ShowWindow(self.smb_pass_edit_hwnd, SW_SHOW);
            }
            self.sync_native_edits();
            self.sync_smb_edits();
        }
    }

    unsafe fn smb_native_text(edit: Hwnd) -> String {
        if edit == 0 { return String::new(); }
        let mut buffer = vec![0u16; 4096];
        let len = GetWindowTextW(edit, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
        String::from_utf16_lossy(&buffer[..len])
    }

    unsafe fn read_smb_edits(&mut self) {
        if !self.smb_edits_ready { return; }
        if self.smb_local_edit_hwnd != 0 { self.smb_draft.local = Self::smb_native_text(self.smb_local_edit_hwnd).trim().to_string(); }
        if self.smb_remote_edit_hwnd != 0 { self.smb_draft.remote = Self::smb_native_text(self.smb_remote_edit_hwnd).trim().to_string(); }
        if self.smb_user_edit_hwnd != 0 { self.smb_draft.user = Self::smb_native_text(self.smb_user_edit_hwnd).trim().to_string(); }
        if self.smb_pass_edit_hwnd != 0 { self.smb_draft.pass = Self::smb_native_text(self.smb_pass_edit_hwnd); }
        if let Some(id) = self.smb_selected.clone() {
            if let Some(item) = self.smb.iter_mut().find(|item| item.id == id) {
                if self.smb_local_edit_hwnd != 0 { item.local = Self::smb_native_text(self.smb_local_edit_hwnd).trim().to_string(); }
                if self.smb_remote_edit_hwnd != 0 { item.remote = Self::smb_native_text(self.smb_remote_edit_hwnd).trim().to_string(); }
                if self.smb_user_edit_hwnd != 0 { item.user = Self::smb_native_text(self.smb_user_edit_hwnd).trim().to_string(); }
                if self.smb_pass_edit_hwnd != 0 { item.pass = Self::smb_native_text(self.smb_pass_edit_hwnd); }
            }
        }
    }

    unsafe fn sync_smb_edits(&self) {
        let item = self.smb_selected.as_ref().and_then(|id| self.smb.iter().find(|i| &i.id == id)).unwrap_or(&self.smb_draft);
        for (edit, value) in [(self.smb_local_edit_hwnd, item.local.as_str()), (self.smb_remote_edit_hwnd, item.remote.as_str()),
                              (self.smb_user_edit_hwnd, item.user.as_str()), (self.smb_pass_edit_hwnd, item.pass.as_str())] {
            if edit != 0 { SetWindowTextW(edit, startup::to_wide(value).as_ptr()); }
        }
    }

    fn smb_persist(&mut self) {
        if let Err(err) = startup::smb_save(&self.smb) {
            self.push_log("ERR", &format!("Lưu cấu hình SMB: {}", err));
            self.set_status(format!("Không lưu được cấu hình: {}", err), true);
            return;
        }
        if let Err(err) = startup::smb_sync_autorun(&self.smb) {
            self.push_log("ERR", &format!("Đồng bộ tự khởi động SMB: {}", err));
        }
    }

    unsafe fn paint_smb(&mut self, hdc: Hdc, layout: &Layout) {
        self.card(hdc, layout.smb_card);
        let x = layout.smb_card.x + 16;
        text(hdc, "Thêm cấu hình ổ mạng", Box2::new(x, layout.smb_card.y + 14, 300, 22), self.fonts.body, TEXT, DT_LEFT);
        text(hdc, "Điền thông tin máy chia sẻ, rồi bấm Thêm / Lưu", Box2::new(x, layout.smb_card.y + 32, layout.smb_card.w - 32, 16),
            self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "Ổ local", Box2::new(layout.smb_local.x, layout.smb_local.y - 16, layout.smb_local.w, 14), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "Đường dẫn SMB", Box2::new(layout.smb_remote.x, layout.smb_remote.y - 16, layout.smb_remote.w, 14), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "Tài khoản", Box2::new(layout.smb_user.x, layout.smb_user.y - 16, layout.smb_user.w, 14), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "Mật khẩu", Box2::new(layout.smb_pass.x, layout.smb_pass.y - 16, layout.smb_pass.w, 14), self.fonts.caption, MUTED, DT_LEFT);
        self.button(hdc, layout.smb_add, ID_SMB_ADD, Btn::Primary, IconKind::Plus,
            if self.smb_selected.is_some() { "Lưu thay đổi" } else { "Thêm cấu hình" });
        let retry = self.smb_draft.retry_count;
        let unit = match self.smb_draft.retry_unit { RetryUnit::Minute => "phút", RetryUnit::Hour => "giờ" };
        self.button(hdc, layout.smb_retry_count, ID_SMB_RETRY_COUNT, Btn::Secondary, IconKind::Refresh,
            &format!("Thử lại {} lần", retry));
        self.button(hdc, layout.smb_retry_interval, ID_SMB_RETRY_INTERVAL, Btn::Secondary, IconKind::Info,
            &format!("Mỗi {} {}", self.smb_draft.retry_interval, unit));
        let tools = [(ID_SMB_COPY, "Copy"), (ID_SMB_EXPORT, "Export"), (ID_SMB_IMPORT, "Import"),
                     (ID_SMB_PASTE, "Dán"), (ID_SMB_TEST, "Thử"), (ID_SMB_REMOVE, "Xóa")];
        let tool_w = (layout.smb_toolbar.w - 5 * 6) / tools.len() as i32;
        for (n, (id, label)) in tools.iter().enumerate() {
            let area = Box2::new(layout.smb_toolbar.x + (n as i32) * (tool_w + 6), layout.smb_toolbar.y, tool_w, layout.smb_toolbar.h);
            self.button(hdc, area, *id, Btn::Secondary, IconKind::Copy, label);
        }
        self.chip(hdc, Box2::new(layout.smb_head.x, layout.smb_head.y, 120, layout.smb_head.h), ID_SMB_SELECT_ALL,
            !self.smb.is_empty() && self.smb_checked.len() == self.smb.len(), "Chọn tất cả");
        text(hdc, &format!("{} cấu hình", self.smb.len()), Box2::new(layout.smb_head.x + 130, layout.smb_head.y, 120, layout.smb_head.h),
            self.fonts.caption, MUTED, DT_LEFT);
        self.card(hdc, layout.smb_body);
        let body = Box2::new(layout.smb_body.x + 10, layout.smb_body.y + 8, layout.smb_body.w - 20, layout.smb_body.h - 16);
        let row_h = 58;
        let visible = ((body.h / row_h).max(1)) as usize;
        let max_scroll = self.smb.len().saturating_sub(visible);
        if self.smb_scroll > max_scroll { self.smb_scroll = max_scroll; }
        if self.smb.is_empty() {
            text(hdc, "Chưa có cấu hình. Điền thông tin rồi bấm 'Thêm cấu hình'.", Box2::new(body.x + 8, body.y + 12, body.w - 16, 24),
                self.fonts.small, MUTED, DT_LEFT);
        }
        for slot in 0..visible {
            let at = self.smb_scroll + slot;
            if at >= self.smb.len() { break; }
            let row = Box2::new(body.x, body.y + slot as i32 * row_h, body.w, row_h - 4);
            let row_id = ID_SMB_ROW_BASE + slot as u16;
            let check_id = ID_SMB_CHECK_BASE + slot as u16;
            let toggle_id = ID_SMB_TOGGLE_BASE + slot as u16;
            let edit_id = ID_SMB_EDIT_BASE + slot as u16;
            let autorun_id = ID_SMB_AUTORUN_BASE + slot as u16;
            let test_row_id = ID_SMB_TESTROW_BASE + slot as u16;
            let item = self.smb[at].clone();
            let ink = if item.enabled { TEXT } else { MUTED };
            if self.smb_selected.as_ref() == Some(&item.id) {
                rounded(hdc, row, 8, SELECT, ACCENT_SOFT);
            } else if self.hover == row_id {
                rounded(hdc, row, 8, SOFT, SOFT);
            }
            self.hits.push(Hit { id: row_id, area: row });
            let check_area = Box2::new(row.x + 6, row.y + 9, 18, 18);
            let checked = self.smb_checked.contains(&item.id);
            rounded_bw(hdc, check_area, 4, if checked { ACCENT } else { PANEL }, if checked { ACCENT } else { LINE }, 1);
            if checked { icon(hdc, IconKind::Check, check_area.x + 2, check_area.y + 2, 14, ON_ACCENT); }
            self.hits.push(Hit { id: check_id, area: check_area });
            let switch_area = Box2::new(row.right() - 50, row.y + 11, 38, 22);
            let edit_w = (measure(hdc, self.fonts.caption, "Sửa") + 20).max(42);
            let edit_area = Box2::new(switch_area.x - 8 - edit_w, row.y + 7, edit_w, 22);
            let test_w = (measure(hdc, self.fonts.caption, "Thử") + 22).max(46);
            let test_area = Box2::new(edit_area.x - 6 - test_w, row.y + 7, test_w, 22);
            let auto_label = if item.autorun { "Win+" } else { "Win" };
            let auto_w = (measure(hdc, self.fonts.caption, "Win+") + 20).max(54);
            let auto = Box2::new(test_area.x - 6 - auto_w, row.y + 7, auto_w, 22);
            let label_w = (auto.x - (row.x + 30) - 10).max(80);
            let label = if item.id.is_empty() { format!("{} → {}", item.local, item.remote) } else { item.id.clone() };
            text(hdc, &label, Box2::new(row.x + 30, row.y + 2, label_w, 20), self.fonts.small, ink, DT_LEFT);
            let retry = format!("{} → {} · {} · thử lại {} lần sau {} {}", item.local, item.remote, item.user,
                item.retry_count, item.retry_interval, match item.retry_unit { RetryUnit::Minute => "phút", RetryUnit::Hour => "giờ" });
            text(hdc, &retry, Box2::new(row.x + 30, row.y + 24, label_w, 16), self.fonts.caption, MUTED, DT_LEFT);
            self.chip(hdc, auto, autorun_id, item.autorun, auto_label);
            rounded(hdc, test_area, 6, if self.hover == test_row_id { HOVER_SOFT } else { SOFT }, LINE);
            text(hdc, "Thử", test_area, self.fonts.caption, ACCENT, DT_CENTER);
            self.hits.push(Hit { id: test_row_id, area: test_area });
            rounded(hdc, edit_area, 6, if self.hover == edit_id { HOVER_SOFT } else { SOFT }, LINE);
            text(hdc, "Sửa", edit_area, self.fonts.caption, ACCENT, DT_CENTER);
            self.hits.push(Hit { id: edit_id, area: edit_area });
            self.switch_control(hdc, switch_area, item.enabled, self.hover == toggle_id, toggle_id);
        }
    }

    unsafe fn paint_list(&mut self, hdc: Hdc, layout: &Layout) {
        self.card(hdc, layout.list_card);
        let x = layout.list_card.x + 16;
        let y = layout.list_card.y;
        text(hdc, "Danh sách khởi động", Box2::new(x, y + 12, 250, 24), self.fonts.body, TEXT, DT_LEFT);
        let count = format!("{} mục", self.entries.len());
        text(hdc, &count, Box2::new(x + 190, y + 16, 120, 18), self.fonts.caption, MUTED, DT_LEFT);
        self.button(hdc, layout.enable_all_button, ID_ENABLE_ALL, Btn::Secondary, IconKind::Check, "Bật Run");
        self.button(hdc, layout.refresh_button, ID_REFRESH, Btn::Secondary, IconKind::Refresh, "Làm mới");

        let search = self.search.clone();
        self.input(hdc, layout.search_field, ID_SEARCH, &search, "Tìm theo tên hoặc lệnh", DT_END_ELLIPSIS);
        icon(hdc, IconKind::Search, layout.search_field.x + 12, layout.search_field.y + 11, 14, MUTED);
        self.chip(hdc, layout.chip_all, ID_FILTER_ALL, self.filter == 0, "Tất cả");
        self.chip(hdc, layout.chip_on, ID_FILTER_ON, self.filter == 1, "Đang bật");
        self.chip(hdc, layout.chip_off, ID_FILTER_OFF, self.filter == 2, "Đã tắt");

        let total = self.entries.len();
        let count_source = |source: startup::Source| self.entries.iter().filter(|entry| entry.source() == source).count();
        let run_count = count_source(startup::Source::Run);
        let folder_count = count_source(startup::Source::Folder);
        let task_count = count_source(startup::Source::Task);
        let service_count = count_source(startup::Source::Service);
        text(hdc, "NGUỒN", Box2::new(x, layout.source_all.y, 44, layout.source_all.h),
            self.fonts.caption, MUTED, DT_LEFT);
        self.chip(hdc, layout.source_all, ID_SOURCE_ALL, self.source_filter == 0, &format!("Tất cả {}", total));
        self.chip(hdc, layout.source_run, ID_SOURCE_RUN, self.source_filter == 1, &format!("Run {}", run_count));
        self.chip(hdc, layout.source_folder, ID_SOURCE_FOLDER, self.source_filter == 2, &format!("Thư mục {}", folder_count));
        self.chip(hdc, layout.source_task, ID_SOURCE_TASK, self.source_filter == 3, &format!("Tác vụ {}", task_count));
        self.chip(hdc, layout.source_service, ID_SOURCE_SERVICE, self.source_filter == 4, &format!("Dịch vụ {}", service_count));

        let head = layout.head;
        let switch_w = 52;
        let scope_w = 112;
        let cmd_w = ((head.w as f32 * 0.28) as i32).clamp(130, 240);
        let name_w = (head.w - 82 - cmd_w - 10 - scope_w - 12 - switch_w).max(100);
        let name_x = head.x + 82;
        let cmd_x = name_x + name_w + 10;
        let switch_x = head.right() - 8 - switch_w;
        let scope_x = switch_x - 12 - scope_w;
        text(hdc, "TRẠNG THÁI", Box2::new(head.x, head.y, 78, head.h), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "TÊN", Box2::new(name_x, head.y, name_w, head.h), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "LỆNH / ĐƯỜNG DẪN", Box2::new(cmd_x, head.y, cmd_w, head.h), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "NGUỒN · PHẠM VI", Box2::new(scope_x, head.y, scope_w, head.h), self.fonts.caption, MUTED, DT_LEFT);
        text(hdc, "BẬT", Box2::new(switch_x, head.y, switch_w, head.h), self.fonts.caption, MUTED, DT_CENTER);
        fill(hdc, Box2::new(head.x, head.bottom(), head.w, 1), LINE);

        let body = layout.body;
        let items = self.filtered();
        let visible = ((body.h + 2) / ROW_H).max(1) as usize;
        let max_scroll = items.len().saturating_sub(visible);
        if self.scroll > max_scroll { self.scroll = max_scroll; }
        if items.is_empty() {
            text(hdc, "Không có mục nào khớp bộ lọc hiện tại.", Box2::new(body.x, body.y + 14, body.w, 24),
                self.fonts.small, MUTED, DT_LEFT);
        }
        for slot in 0..visible {
            let at = self.scroll + slot;
            if at >= items.len() { break; }
            let index = items[at];
            let entry = self.entries[index].clone();
            let off = entry.disabled;
            let row = Box2::new(body.x, body.y + slot as i32 * ROW_H, body.w - 8, ROW_H - 2);
            let row_id = ID_ROW_BASE + slot as u16;
            let toggle_id = ID_TOGGLE_BASE + slot as u16;
            let check_id = ID_CHECK_BASE + slot as u16;
            let edit_id = ID_EDIT_BASE + slot as u16;
            let selected = self.selected == Some(index);
            if selected {
                rounded(hdc, row, 8, SELECT, ACCENT_SOFT);
            } else if self.hover == row_id {
                rounded(hdc, row, 8, SOFT, SOFT);
            }
            self.hits.push(Hit { id: row_id, area: row });
            let check_area = Box2::new(row.x + 4, row.y + 9, 18, 18);
            let checked = self.checked_keys.contains(&entry.key());
            rounded_bw(hdc, check_area, 4, if checked { ACCENT } else { PANEL },
                if checked { ACCENT } else { MUTED }, 1);
            if checked { icon(hdc, IconKind::Check, check_area.x + 2, check_area.y + 2, 14, ON_ACCENT); }
            self.hits.push(Hit { id: check_id, area: check_area });
            let chip_area = Box2::new(row.x + 26, row.y + 6, 50, 24);
            self.status_chip(hdc, chip_area, off);
            let ink = if off { MUTED } else { TEXT };
            let edit_w = if entry.is_run() && !startup::is_self(&entry.name) { 48 } else { 0 };
            text(hdc, &entry.name, Box2::new(name_x, row.y, (name_w - edit_w).max(30), row.h), self.fonts.small, ink, DT_LEFT);
            if edit_w > 0 {
                let edit_area = Box2::new(name_x + name_w - 46, row.y + 7, 42, 22);
                rounded(hdc, edit_area, 6, if self.hover == edit_id { HOVER_SOFT } else { SOFT }, LINE);
                text(hdc, "Sửa", edit_area, self.fonts.caption, ACCENT, DT_CENTER);
                self.hits.push(Hit { id: edit_id, area: edit_area });
            }
            let logging = self.can_log(&entry) && startup::log_enabled(&entry.name);
            let display = if self.can_log(&entry) {
                startup::logged_command(&entry.name).unwrap_or_else(|| entry.command.clone())
            } else {
                entry.command.clone()
            };
            let path = startup::command_path(&display);
            let text_w = if logging { (cmd_w - 36).max(40) } else { cmd_w };
            text(hdc, &path, Box2::new(cmd_x, row.y, text_w, row.h), self.fonts.small, MUTED, DT_LEFT);
            if logging {
                let badge = Box2::new(cmd_x + cmd_w - 30, row.y + (row.h - 16) / 2, 30, 16);
                rounded(hdc, badge, 8, ACCENT_SOFT, ACCENT_SOFT);
                text(hdc, "LOG", badge, self.fonts.caption, ACCENT, DT_CENTER);
            }
            let (src_bg, src_ink, src_label, src_w) = match entry.source() {
                startup::Source::Run => (ACCENT_SOFT, ACCENT, "Run", 44),
                startup::Source::Folder => (GOOD_SOFT, GOOD, "Folder", 58),
                startup::Source::Task => (WARN_SOFT, MACHINE_INK, "Task", 44),
                startup::Source::Service => (rgb(254, 226, 226), rgb(190, 18, 60), "Dịch vụ", 62),
            };
            let src_badge = Box2::new(scope_x, row.y + (row.h - 18) / 2, src_w, 18);
            rounded(hdc, src_badge, 9, src_bg, src_bg);
            text(hdc, src_label, src_badge, self.fonts.caption, src_ink, DT_CENTER);
            let (scope_bg, scope_ink, scope_label) = match entry.scope {
                Scope::User => (GOOD_SOFT, USER_INK, "User"),
                Scope::Machine => (WARN_SOFT, MACHINE_INK, "Máy"),
            };
            let scope_badge = Box2::new(src_badge.right() + 4, src_badge.y, 44, 18);
            rounded(hdc, scope_badge, 9, scope_bg, scope_bg);
            text(hdc, scope_label, scope_badge, self.fonts.caption, scope_ink, DT_CENTER);
            let sw_area = Box2::new(switch_x + (switch_w - 38) / 2, row.y + (row.h - 22) / 2, 38, 22);
            self.switch_control(hdc, sw_area, !off, self.hover == toggle_id, toggle_id);
        }
        if items.len() > visible {
            let track = Box2::new(body.right() - 2, body.y, 4, body.h);
            rounded(hdc, track, 2, SOFT, SOFT);
            let height = ((body.h as f32) * visible as f32 / items.len() as f32).max(24.0) as i32;
            let span = (body.h - height).max(0);
            let offset = if max_scroll == 0 { 0 } else { span * self.scroll as i32 / max_scroll as i32 };
            rounded(hdc, Box2::new(track.x, track.y + offset, 4, height), 2, MUTED, MUTED);
        }

        let footer = layout.footer;
        fill(hdc, Box2::new(footer.x, footer.y, footer.w, 1), LINE);
        let on = self.entries.iter().filter(|entry| !entry.disabled).count();
        let off = self.entries.len().saturating_sub(on);
        let mut summary = format!("{} đang bật · {} đã tắt · {} đã tích", on, off, self.checked_count());
        if let Some(entry) = self.selected.and_then(|index| self.entries.get(index)) {
            summary.push_str(&format!(" · Đang xem: {}", entry.name));
        }
        text(hdc, &summary, Box2::new(footer.x + 16, footer.y + 8, (footer.w - 320).max(120), 32),
            self.fonts.caption, MUTED, DT_LEFT);
        let toggled_on = !self.checked_keys.is_empty() && self.entries.iter()
            .filter(|entry| self.checked_keys.contains(&entry.key())).all(|entry| entry.disabled);
        let toggle_label = if toggled_on { "Bật mục chọn" } else { "Tắt mục chọn" };
        let toggle_icon = if toggled_on { IconKind::Check } else { IconKind::Clear };
        rounded(hdc, layout.toggle_button, 8,
            if self.hover == ID_TOGGLE_SELECTED { HOVER_SOFT } else { SOFT }, LINE);
        icon(hdc, toggle_icon, layout.toggle_button.x + 12,
            layout.toggle_button.y + (layout.toggle_button.h - 16) / 2, 16, MUTED);
        text(hdc, toggle_label, Box2::new(layout.toggle_button.x + 34, layout.toggle_button.y,
            layout.toggle_button.w - 42, layout.toggle_button.h), self.fonts.small, TEXT, DT_LEFT);
        self.hits.push(Hit { id: ID_TOGGLE_SELECTED, area: layout.toggle_button });
        self.copy_button(hdc, layout);
    }

    unsafe fn copy_button(&mut self, hdc: Hdc, layout: &Layout) {
        let copied = self.copied_at.is_some();
        let area = layout.copy_button;
        let hovered = self.hover == ID_COPY_SELECTED;
        rounded(hdc, area, 8, if hovered { HOVER_SOFT } else { SOFT }, LINE);
        let (kind, label) = if copied { (IconKind::Check, "Đã copy") } else { (IconKind::Copy, "Copy path") };
        icon(hdc, kind, area.x + 12, area.y + (area.h - 16) / 2, 16, if copied { GOOD } else { MUTED });
        text(hdc, label, Box2::new(area.x + 34, area.y, area.w - 42, area.h),
            self.fonts.small, TEXT, DT_LEFT);
        self.hits.push(Hit { id: ID_COPY_SELECTED, area });
    }

    unsafe fn status_chip(&mut self, hdc: Hdc, area: Box2, off: bool) {
        let (bg, ink, label) = if off { (SOFT, MUTED, "Đã tắt") } else { (GOOD_SOFT, GOOD, "Đang bật") };
        rounded(hdc, area, 11, bg, bg);
        dot(hdc, area.x + 13, area.cy(), 3, ink);
        text(hdc, label, Box2::new(area.x + 22, area.y, area.w - 26, area.h), self.fonts.caption, ink, DT_LEFT);
    }

    unsafe fn switch_control(&mut self, hdc: Hdc, area: Box2, value: bool, hovered: bool, id: u16) {
        let track = if value {
            if hovered { rgb(21, 148, 68) } else { GOOD }
        } else if hovered {
            rgb(203, 213, 225)
        } else {
            LINE
        };
        rounded_bw(hdc, area, 11, track, track, 1);
        let knob_x = if value { area.right() - 11 } else { area.x + 11 };
        dot(hdc, knob_x, area.cy(), 8, ON_ACCENT);
        self.hits.push(Hit { id, area: Box2::new(area.x - 5, area.y - 6, area.w + 10, area.h + 12) });
    }

    unsafe fn paint_auto(&mut self, hdc: Hdc, layout: &Layout) {
        self.card(hdc, layout.auto_card);
        let x = layout.auto_card.x + 16;
        let y = layout.auto_card.y;
        text(hdc, "Tự khởi động", Box2::new(x, y + 10, 260, 22), self.fonts.body, TEXT, DT_LEFT);
        text(hdc, "Đồng bộ với Windows", Box2::new(x, y + 30, 260, 16), self.fonts.caption, MUTED, DT_LEFT);
        self.switch_row(hdc, layout.autorun_row, ID_AUTORUN, self.autorun,
            "Chạy cùng Windows", "Thêm chương trình này vào Startup");
        self.switch_row(hdc, layout.minimized_row, ID_MINIMIZED, self.minimized,
            "Khởi động thu nhỏ", "Ẩn xuống khay hệ thống khi mở");
        let note = Box2::new(x, layout.minimized_row.bottom() + 4, layout.auto_card.w - 32, 36);
        if self.autorun && self.minimized {
            rounded(hdc, note, 8, GOOD_SOFT, GOOD_SOFT);
            icon(hdc, IconKind::Check, note.x + 10, note.y + 10, 14, GOOD);
            text(hdc, "Đã tự thêm vào Startup (chạy thu nhỏ)", Box2::new(note.x + 30, note.y, note.w - 38, note.h),
                self.fonts.caption, GOOD, DT_LEFT);
        } else {
            let hint = if self.autorun {
                "Bật cả hai để tự thêm chương trình vào Startup."
            } else {
                "Bật 'Chạy cùng Windows' để tự thêm vào Startup."
            };
            text(hdc, hint, Box2::new(note.x, note.y, note.w, note.h), self.fonts.caption, MUTED, DT_LEFT);
        }
    }

    unsafe fn switch_row(&mut self, hdc: Hdc, area: Box2, id: u16, value: bool, title: &str, subtitle: &str) {
        let hovered = self.hover == id;
        if hovered { rounded(hdc, area, 10, SOFT, SOFT); }
        let track = Box2::new(area.right() - 50, area.y + 11, 38, 22);
        rounded(hdc, track, 11, if value { ACCENT } else { LINE }, if value { ACCENT } else { LINE });
        let knob_x = if value { track.right() - 11 } else { track.x + 11 };
        dot(hdc, knob_x, track.cy(), 8, ON_ACCENT);
        text(hdc, title, Box2::new(area.x, area.y + 5, (area.w - 62).max(40), 18),
            self.fonts.small, TEXT, DT_LEFT);
        text(hdc, subtitle, Box2::new(area.x, area.y + 23, (area.w - 62).max(40), 16),
            self.fonts.caption, MUTED, DT_LEFT);
        self.hits.push(Hit { id, area });
    }

    unsafe fn paint_runlog(&mut self, hdc: Hdc, layout: &Layout) {
        self.card(hdc, layout.runlog_card);
        let card = layout.runlog_card;
        let x = card.x + 16;
        let y = card.y;
        text(hdc, "Log khởi động", Box2::new(x, y + 12, 200, 22), self.fonts.body, TEXT, DT_LEFT);
        let entry = self.selected.and_then(|index| self.entries.get(index)).cloned();
        let logging = entry.as_ref().map(|item| startup::log_enabled(&item.name)).unwrap_or(false);
        if logging {
            let badge = Box2::new(card.right() - 16 - 40, y + 14, 40, 18);
            rounded(hdc, badge, 9, GOOD_SOFT, GOOD_SOFT);
            text(hdc, "LOG", badge, self.fonts.caption, GOOD, DT_CENTER);
        }
        let subtitle = match &entry {
            Some(item) if logging => format!("Đang ghi log cho {}", item.name),
            Some(item) => format!("{} chưa bật ghi log", item.name),
            None => "Chọn một mục trong danh sách".to_string(),
        };
        text(hdc, &subtitle, Box2::new(x, y + 34, card.w - 32, 18),
            self.fonts.caption, MUTED, DT_LEFT);

        let buttons_y = card.bottom() - 40;
        let toggle = Box2::new(x, buttons_y, 100, 30);
        let open = Box2::new(toggle.right() + 6, buttons_y, 66, 30);
        let clear = Box2::new(open.right() + 6, buttons_y, 64, 30);
        let label = if logging { "Tắt log" } else { "Bật log" };
        self.button(hdc, toggle, ID_RUNLOG_TOGGLE, Btn::Secondary, IconKind::Check, label);
        self.button(hdc, open, ID_RUNLOG_OPEN, Btn::Secondary, IconKind::Folder, "Mở");
        self.button(hdc, clear, ID_RUNLOG_CLEAR, Btn::Secondary, IconKind::Clear, "Xoá");

        let body = Box2::new(layout.runlog_body.x, layout.runlog_body.y, layout.runlog_body.w,
            buttons_y - 8 - layout.runlog_body.y);
        if entry.is_none() {
            text(hdc, "Chọn một mục trong danh sách để xem log.", Box2::new(body.x, body.y, body.w, 22),
                self.fonts.caption, MUTED, DT_LEFT);
            return;
        }
        if self.runlog_lines.is_empty() {
            let hint = if logging { "Chưa có log — mục này chưa chạy kể từ khi bật ghi log." }
                else { "Mục này chưa bật ghi log." };
            text(hdc, hint, Box2::new(body.x, body.y, body.w, 22),
                self.fonts.caption, MUTED, DT_LEFT);
            return;
        }
        let capacity = (body.h / 18).max(1) as usize;
        let start = self.runlog_lines.len().saturating_sub(capacity);
        for (slot, line) in self.runlog_lines[start..].iter().enumerate() {
            let row_y = body.y + slot as i32 * 18;
            let color = if line.starts_with("=====") { ACCENT }
                else if line.starts_with("---") {
                    if line.contains("exit=0") { GOOD } else if line.contains("exit=") { BAD } else { MUTED }
                }
                else if line.starts_with("cmd:") { MUTED }
                else { TEXT };
            text(hdc, line, Box2::new(body.x, row_y, body.w, 18),
                self.fonts.caption, color, DT_LEFT);
        }
    }

    unsafe fn paint_log(&mut self, hdc: Hdc, layout: &Layout) {
        self.paint_log_at(hdc, layout.log_card);
    }

    unsafe fn paint_log_at(&mut self, hdc: Hdc, area: Box2) {
        self.card(hdc, area);
        let x = area.x + 16;
        let y = area.y;
        text(hdc, "Nhật ký hoạt động", Box2::new(x, y + 12, 260, 22), self.fonts.body, TEXT, DT_LEFT);
        let clear = Box2::new(area.right() - 16 - 62, y + 11, 62, 26);
        let hovered = self.hover == ID_CLEAR_LOG;
        if hovered { rounded(hdc, clear, 6, SOFT, SOFT); }
        icon(hdc, IconKind::Clear, clear.x + 8, clear.y + 6, 14, MUTED);
        text(hdc, "Xóa", Box2::new(clear.x + 26, clear.y, 30, clear.h), self.fonts.caption, MUTED, DT_LEFT);
        self.hits.push(Hit { id: ID_CLEAR_LOG, area: clear });
        fill(hdc, Box2::new(area.x, y + 42, area.w, 1), LINE);

        let body = Box2::new(area.x + 16, area.y + 52, area.w - 32, (area.h - 64).max(24));
        if self.logs.is_empty() {
            text(hdc, "Chưa có hoạt động.", Box2::new(body.x, body.y, body.w, 24),
                self.fonts.caption, MUTED, DT_LEFT);
            return;
        }
        let capacity = (body.h / 24).max(1) as usize;
        for (slot, line) in self.logs.iter().rev().take(capacity).enumerate() {
            let row_y = body.y + slot as i32 * 24;
            let (time, tag, message) = split_log(line);
            text(hdc, time, Box2::new(body.x, row_y, 46, 24), self.fonts.caption, MUTED, DT_LEFT);
            let (tag_bg, tag_ink) = tag_colors(tag);
            let pill = Box2::new(body.x + 46, row_y + 4, 52, 17);
            rounded(hdc, pill, 8, tag_bg, tag_bg);
            text(hdc, tag, pill, self.fonts.caption, tag_ink, DT_CENTER);
            text(hdc, message, Box2::new(body.x + 106, row_y, (body.w - 106).max(20), 24),
                self.fonts.caption, TEXT, DT_LEFT);
        }
    }
}

fn split_log(line: &str) -> (&str, &str, &str) {
    match line.split_once(' ') {
        Some((time, rest)) => match rest.split_once(' ') {
            Some((tag, message)) => (time, tag, message),
            None => (time, "SYS", rest),
        },
        None => ("", "SYS", line),
    }
}

fn tag_colors(tag: &str) -> (u32, u32) {
    match tag {
        "RUN" => (ACCENT_SOFT, ACCENT),
        "OUT" => (GOOD_SOFT, GOOD),
        "ERR" => (BAD_SOFT, BAD),
        "EXIT" => (SOFT, MUTED),
        _ => (rgb(238, 242, 255), rgb(79, 70, 229)),
    }
}


static APP: Mutex<Option<App>> = Mutex::new(None);

const IDC_IBEAM: isize = 32513;
const VK_ESCAPE: i32 = 0x1B;
const VK_UP: i32 = 0x26;
const VK_DOWN: i32 = 0x28;
const VK_PRIOR: i32 = 0x21;
const VK_NEXT: i32 = 0x22;
const VK_HOME: i32 = 0x24;
const VK_END: i32 = 0x23;

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    let mut guard = APP.lock().ok()?;
    guard.as_mut().map(f)
}

fn low_word(value: isize) -> i32 {
    ((value as u32) & 0xFFFF) as u16 as i16 as i32
}

fn high_word(value: isize) -> i32 {
    (((value as u32) >> 16) & 0xFFFF) as u16 as i16 as i32
}

fn append_file_to_command(current: &str, path: &str) -> String {
    if current.is_empty() { return path.to_string(); }
    let mut result = current.to_string();
    if !result.chars().last().map_or(true, |c| c.is_whitespace()) { result.push(' '); }
    let quoted = path.starts_with('"') && path.ends_with('"');
    if !quoted && path.chars().any(char::is_whitespace) {
        result.push('"');
        result.push_str(path);
        result.push('"');
    } else {
        result.push_str(path);
    }
    result
}

impl App {
    fn activate(&mut self, id: u16) {
        match id {
            ID_PATH | ID_NAME | ID_SEARCH => {
                self.field = id;
                self.caret = true;
            }
            ID_ROW_BASE..=ID_ROW_END => {
                let slot = (id - ID_ROW_BASE) as usize;
                if let Some(index) = self.index_for_slot(slot) {
                    self.selected = Some(index);
                    self.refresh_runlog();
                }
            }
            _ => {}
        }
    }

    fn clicked(&mut self, id: u16) {
        match id {
              ID_TAB_STARTUP => self.set_tab(0),
              ID_TAB_SMB => self.set_tab(1),
              ID_SMB_LOCAL | ID_SMB_REMOTE | ID_SMB_USER | ID_SMB_PASS => {
                  self.smb_field = id;
                  self.caret = true;
              }
              ID_SMB_RETRY_COUNT => {
                  let next = if self.smb_draft.retry_count >= 9 { 1 } else { self.smb_draft.retry_count + 1 };
                  self.smb_draft.retry_count = next;
                  if let Some(id) = self.smb_selected.clone() {
                      if let Some(item) = self.smb.iter_mut().find(|i| i.id == id) { item.retry_count = next; }
                  }
                  self.smb_persist();
              }
              ID_SMB_RETRY_INTERVAL => {
                  let next = if self.smb_draft.retry_interval >= 60 { 1 } else { self.smb_draft.retry_interval * 2 };
                  self.smb_draft.retry_interval = next;
                  if next == 60 { self.smb_draft.retry_unit = RetryUnit::Hour; }
                  if next == 1 { self.smb_draft.retry_unit = RetryUnit::Minute; }
                  if let Some(id) = self.smb_selected.clone() {
                      if let Some(item) = self.smb.iter_mut().find(|i| i.id == id) {
                          item.retry_interval = next;
                          item.retry_unit = self.smb_draft.retry_unit.clone();
                      }
                  }
                  self.smb_persist();
              }
              ID_SMB_SELECT_ALL => {
                  if self.smb_checked.len() == self.smb.len() { self.smb_checked.clear(); }
                  else { self.smb_checked = self.smb.iter().map(|i| i.id.clone()).collect(); }
              }
              ID_SMB_ADD => self.smb_add_or_save(),
              ID_SMB_TEST => self.smb_test_selected(),
              ID_SMB_REMOVE => self.smb_remove_selected(),
              ID_SMB_COPY => self.smb_copy_json(false),
              ID_SMB_EXPORT => self.smb_copy_json(true),
              ID_SMB_IMPORT => self.smb_import_json(),
              ID_SMB_PASTE => self.smb_paste_clipboard(),
              ID_SMB_ROW_BASE..=ID_SMB_ROW_END => {
                let slot = (id - ID_SMB_ROW_BASE) as usize;
                if let Some(item) = self.smb.get(self.smb_scroll + slot).cloned() {
                    if self.smb_selected.as_deref() != Some(item.id.as_str()) {
                        unsafe { self.read_smb_edits(); }
                        self.smb_selected = Some(item.id);
                        unsafe { self.sync_smb_edits(); }
                    }
                }
            }
            ID_SMB_CHECK_BASE..=ID_SMB_CHECK_END => {
                  let slot = (id - ID_SMB_CHECK_BASE) as usize;
                  if let Some(item) = self.smb.get(self.smb_scroll + slot).cloned() {
                      if !self.smb_checked.remove(&item.id) { self.smb_checked.insert(item.id); }
                  }
              }
              ID_SMB_AUTORUN_BASE..=ID_SMB_AUTORUN_END => {
                  let slot = (id - ID_SMB_AUTORUN_BASE) as usize;
                  if let Some(index) = self.smb.get_mut(self.smb_scroll + slot) {
                      index.autorun = !index.autorun;
                      self.smb_persist();
                  }
              }
              ID_SMB_EDIT_BASE..=ID_SMB_EDIT_END => {
                  let slot = (id - ID_SMB_EDIT_BASE) as usize;
                  if let Some(item) = self.smb.get(self.smb_scroll + slot).cloned() {
                      unsafe { self.read_smb_edits(); }
                      self.smb_selected = Some(item.id);
                      unsafe { self.sync_smb_edits(); }
                  }
              }
            ID_SMB_TESTROW_BASE..=ID_SMB_TESTROW_END => {
                let slot = (id - ID_SMB_TESTROW_BASE) as usize;
                if let Some(item) = self.smb.get(self.smb_scroll + slot).cloned() {
                    self.smb_selected = Some(item.id);
                    unsafe { self.sync_smb_edits(); }
                    self.smb_test_selected();
                }
            }
            ID_ADD => self.save_edit(),
            ID_TEST => self.run_test(),
            ID_CLEAR => {
                if self.editing_key.is_some() { self.cancel_edit("Đã hủy chỉnh sửa"); }
                else {
                    self.command.clear();
                    self.name.clear();
                    self.field = ID_PATH;
                    self.caret = true;
                    self.set_status("Đã xóa nội dung đang nhập".to_string(), false);
                    unsafe { self.sync_native_edits(); }
                }
            }
            ID_SEARCH => {
                self.field = ID_SEARCH;
                self.caret = true;
            }
            ID_FILTER_ALL => { self.filter = 0; self.scroll = 0; }
            ID_FILTER_ON => { self.filter = 1; self.scroll = 0; }
            ID_FILTER_OFF => { self.filter = 2; self.scroll = 0; }
            ID_SOURCE_ALL => { self.source_filter = 0; self.scroll = 0; }
            ID_SOURCE_RUN => { self.source_filter = 1; self.scroll = 0; }
            ID_SOURCE_FOLDER => { self.source_filter = 2; self.scroll = 0; }
            ID_SOURCE_TASK => { self.source_filter = 3; self.scroll = 0; }
            ID_SOURCE_SERVICE => { self.source_filter = 4; self.scroll = 0; }
            ID_REFRESH => {
                self.refresh();
                self.push_log("SYS", "Đã làm mới danh sách khởi động");
                self.set_status("Đã làm mới danh sách".to_string(), false);
            }
            ID_ENABLE_ALL => match startup::enable_all() {
                Ok(line) => {
                    self.push_log("SYS", &line);
                    self.set_status(line, false);
                    self.refresh();
                }
                Err(err) => {
                    self.push_log("ERR", &err);
                    self.set_status(err, true);
                }
            },
            ID_TOGGLE_SELECTED => self.toggle_checked_entries(),
            ID_COPY_SELECTED => self.copy_selected(),
            ID_RUNLOG_TOGGLE => self.toggle_logging(),
            ID_RUNLOG_OPEN => self.open_runlog(),
            ID_RUNLOG_CLEAR => self.clear_runlog(),
            ID_CLEAR_LOG => self.logs.clear(),
            ID_AUTORUN => { self.autorun = !self.autorun; self.apply_auto(); }
            ID_MINIMIZED => { self.minimized = !self.minimized; self.apply_auto(); }
            ID_ROW_BASE..=ID_ROW_END => {
                let slot = (id - ID_ROW_BASE) as usize;
                if let Some(index) = self.index_for_slot(slot) {
                    self.selected = Some(index);
                    self.refresh_runlog();
                }
            }
            ID_CHECK_BASE..=1099 => {
                let slot = (id - ID_CHECK_BASE) as usize;
                if let Some(index) = self.index_for_slot(slot) { self.toggle_checked(index); }
            }
            ID_EDIT_BASE..=1299 => {
                let slot = (id - ID_EDIT_BASE) as usize;
                if let Some(index) = self.index_for_slot(slot) { self.begin_edit(index); }
            }
            ID_TOGGLE_BASE..=899 => {
                let slot = (id - ID_TOGGLE_BASE) as usize;
                if let Some(index) = self.index_for_slot(slot) { self.toggle_index(index); }
            }
            _ => {}
        }
    }

    fn smb_add_or_save(&mut self) {
        unsafe { self.read_smb_edits(); }
        let draft = self.smb_draft.clone();
        if draft.local.trim().is_empty() || draft.remote.trim().is_empty() {
            self.set_status("Cần điền ổ local và đường dẫn SMB".to_string(), true);
            return;
        }
        if draft.user.trim().is_empty() || draft.pass.trim().is_empty() {
            self.set_status("Cần điền tài khoản và mật khẩu".to_string(), true);
            return;
        }
        let id = if draft.id.trim().is_empty() {
            format!("smb-{}-{}", draft.local.trim().trim_end_matches(':'), draft.remote.trim().trim_start_matches("\\").replace('\\', "-"))
        } else { draft.id.clone() };
        let item = SmbItem { id, ..draft.clone() };
        if let Some(pos) = self.smb.iter().position(|i| i.id == item.id) { self.smb[pos] = item.clone(); }
        else { self.smb.push(item.clone()); }
        self.smb_selected = Some(item.id.clone());
        self.smb_draft = item;
        self.smb_persist();
        self.set_status(format!("Đã lưu cấu hình {}", draft.local), false);
        self.push_log("SMB", &format!("Đã lưu {} → {}", draft.local, draft.remote));
    }

    fn smb_test_selected(&mut self) {
        if self.smb_selected.is_none() {
            unsafe { self.read_smb_edits(); }
            let draft = self.smb_draft.clone();
            if draft.local.trim().is_empty() || draft.remote.trim().is_empty()
                || draft.user.trim().is_empty() || draft.pass.trim().is_empty() {
                self.set_status("Điền đủ ổ local, đường dẫn SMB, tài khoản và mật khẩu rồi thử lại".to_string(), true);
                return;
            }
            self.smb_add_or_save();
        }
        let id = match self.smb_selected.clone() {
            Some(id) => id,
            None => { self.set_status("Chọn một cấu hình trong danh sách để chạy thử".to_string(), true); return; }
        };
        let item = match self.smb.iter().find(|i| i.id == id).cloned() { Some(i) => i, None => return };
        if self.smb_busy {
            self.set_status("Đang thử mount, vui lòng chờ kết quả trong nhật ký…".to_string(), false);
            return;
        }
        if item.local.trim().is_empty() || item.remote.trim().is_empty() {
            self.set_status("Cấu hình thiếu ổ local hoặc đường dẫn SMB".to_string(), true);
            return;
        }
        self.smb_busy = true;
        self.push_log("SMB", &format!("Chạy thử {} → {} (user {}, {}lần lỗi sẽ thử lại, chế độ thử chạy 1 lần)",
            item.local, item.remote, item.user, item.retry_count));
        self.set_status(format!("Đang thử mount {}…", item.local), false);
        let hwnd = self.hwnd;
        std::thread::spawn(move || {
            let result = startup::smb_mount_for_ui(&item);
            let payload = Box::new((item.local.clone(), item.remote.clone(), result));
            let raw = Box::into_raw(payload);
            unsafe { PostMessageW(hwnd, WM_SMB_DONE, 0, raw as isize); }
        });
    }

    fn finish_smb_test(&mut self, lparam: isize) {
        self.smb_busy = false;
        let payload = unsafe { Box::from_raw(lparam as *mut (String, String, Result<(), String>)) };
        let (local, remote, result) = *payload;
        match result {
            Ok(()) => {
                self.push_log("SMB", &format!("Mount {} → {} THÀNH CÔNG", local, remote));
                self.set_status(format!("Mount {} thành công", local), false);
            }
            Err(err) => {
                self.push_log("ERR", &format!("Mount {} → {} THẤT BẠI: {}", local, remote, err));
                self.set_status(format!("Mount thất bại: {}", err), true);
            }
        }
    }

    fn smb_remove_selected(&mut self) {
        let id = match self.smb_selected.clone() { Some(id) => id, None => { self.set_status("Chọn một cấu hình để xóa".to_string(), true); return; } };
        self.smb.retain(|i| i.id != id);
        self.smb_checked.remove(&id);
        self.smb_selected = None;
        self.smb_draft = SmbItem { id: String::new(), enabled: true, local: "G:".into(), remote: r"\\100.73.38.20\G".into(), user: "taita".into(), pass: String::new(), persist: true, autorun: true, retry_count: 3, retry_interval: 5, retry_unit: RetryUnit::Minute };
        unsafe { self.sync_smb_edits(); }
        self.smb_persist();
        self.set_status("Đã xóa cấu hình SMB".to_string(), false);
    }

    fn smb_selected_items(&self) -> Vec<SmbItem> {
        if self.smb_checked.is_empty() { self.smb.clone() }
        else { self.smb.iter().filter(|i| self.smb_checked.contains(&i.id)).cloned().collect() }
    }

    fn smb_copy_json(&mut self, _export: bool) {
        let json = startup::smb_to_json(&self.smb_selected_items());
        if startup::copy_to_clipboard(&json) {
            self.set_status("Đã copy cấu hình SMB dạng JSON".to_string(), false);
            self.push_log("SMB", "Đã copy JSON cấu hình");
        } else { self.set_status("Không mở được clipboard".to_string(), true); }
    }

    fn smb_import_json(&mut self) {
        let json = match startup::read_clipboard() { Some(value) => value, None => { self.set_status("Clipboard trống".to_string(), true); return; } };
        let items = match startup::smb_from_json(&json) { Ok(items) => items, Err(err) => { self.set_status(format!("JSON không hợp lệ: {}", err), true); return; } };
        let mut merged = self.smb.clone();
        let mut added = 0usize;
        for item in items {
            if item.id.trim().is_empty() { continue; }
            if let Some(pos) = merged.iter().position(|i| i.id == item.id) { merged[pos] = item; }
            else { merged.push(item); added += 1; }
        }
        self.smb = merged;
        self.smb_persist();
        self.set_status(format!("Đã nhập {} cấu hình SMB", added), false);
    }

    fn smb_paste_clipboard(&mut self) {
        let value = match startup::read_clipboard() { Some(value) => value, None => { self.set_status("Clipboard trống".to_string(), true); return; } };
        let clean: String = value.chars().filter(|c| *c != '\r' && *c != '\n' && *c != '\0').collect();
        if clean.is_empty() { return; }
        self.smb_draft.remote = clean;
        unsafe { self.sync_smb_edits(); }
        self.set_status("Đã dán đường dẫn SMB".to_string(), false);
    }

    fn type_char(&mut self, code: usize) {
        let ch = match char::from_u32(code as u32) { Some(value) => value, None => return };
        if ch.is_control() { return; }
        if self.tab == 1 && self.smb_field != 0 { self.caret = true; return; }
        match self.field {
            ID_PATH => self.command.push(ch),
            ID_NAME => self.name.push(ch),
            ID_SEARCH => { self.search.push(ch); self.scroll = 0; }
            _ => return,
        }
        self.caret = true;
    }

    fn backspace(&mut self) {
        if self.tab == 1 && self.smb_field != 0 { self.caret = true; return; }
        match self.field {
            ID_PATH => { self.command.pop(); }
            ID_NAME => { self.name.pop(); }
            ID_SEARCH => { self.search.pop(); self.scroll = 0; }
            _ => {}
        }
        self.caret = true;
    }

    fn paste(&mut self) {
        let text = match startup::read_clipboard() { Some(value) => value, None => return };
        let clean: String = text.chars().filter(|ch| *ch != '\r' && *ch != '\n' && *ch != '\0').collect();
        if clean.is_empty() { return; }
        if self.tab == 1 && self.smb_field != 0 {
            let edit = match self.smb_field {
                ID_SMB_LOCAL => self.smb_local_edit_hwnd,
                ID_SMB_REMOTE => self.smb_remote_edit_hwnd,
                ID_SMB_USER => self.smb_user_edit_hwnd,
                ID_SMB_PASS => self.smb_pass_edit_hwnd,
                _ => 0,
            };
            if edit != 0 { unsafe { SendMessageW(edit, 0x000C, 0, startup::to_wide(&clean).as_ptr() as isize); } }
            self.caret = true;
            return;
        }
        match self.field {
            ID_PATH => self.command.push_str(&clean),
            ID_NAME => self.name.push_str(&clean),
            ID_SEARCH => { self.search.push_str(&clean); self.scroll = 0; }
            _ => return,
        }
        self.caret = true;
    }

    fn submit(&mut self) {
        if self.tab == 1 && self.smb_field != 0 { self.smb_field = 0; return; }
        match self.field {
            ID_PATH | ID_NAME => self.save_edit(),
            ID_SEARCH => { self.field = 0; }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: i32) {
        let items = self.filtered();
        if items.is_empty() { return; }
        let current = self.selected.and_then(|index| items.iter().position(|value| *value == index));
        let next = match current {
            Some(position) => (position as i32 + delta).clamp(0, items.len() as i32 - 1) as usize,
            None => if delta < 0 { items.len() - 1 } else { 0 },
        };
        self.selected = Some(items[next]);
        let visible = self.rows_visible() as usize;
        if next < self.scroll { self.scroll = next; }
        if next >= self.scroll + visible { self.scroll = next + 1 - visible; }
    }

    fn wheel(&mut self, delta: i32) {
        if self.tab == 1 {
            let max_scroll = self.smb.len().saturating_sub(1);
            let step = if delta > 0 { 1 } else { -1 };
            self.smb_scroll = (self.smb_scroll as i32 + step).clamp(0, max_scroll as i32) as usize;
            return;
        }
        let rows = self.filtered().len();
        let visible = self.rows_visible() as usize;
        let max = rows.saturating_sub(visible) as i32;
        let step = if delta > 0 { -3 } else { 3 };
        self.scroll = (self.scroll as i32 + step).clamp(0, max) as usize;
    }
}

unsafe fn apply_cursor() {
    let id = with_app(|app| app.hover).unwrap_or(0);
    let cursor = match id {
        ID_PATH | ID_NAME | ID_SEARCH => IDC_IBEAM,
        0 => IDC_ARROW,
        _ => IDC_HAND,
    };
    SetCursor(LoadCursorW(0, cursor as *const u16));
}

fn open_browse_dialog(hwnd: Hwnd) {
    let mut taken = match APP.lock() { Ok(mut guard) => guard.take(), Err(_) => None };
    if let Some(app) = taken.as_mut() { app.browse(); }
    if let Some(app) = taken {
        if let Ok(mut guard) = APP.lock() { *guard = Some(app); }
    }
    unsafe { InvalidateRect(hwnd, ptr::null(), 0); }
}

#[allow(unused_must_use)]
unsafe extern "system" fn wnd_proc(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize {
    match message {
        WM_CREATE => {
            let mut app = App::new(hwnd, true);
            app.create_native_edits();
            if let Ok(mut guard) = APP.lock() { *guard = Some(app); }
            SetTimer(hwnd, 1, 500, 0);
            tray_add(hwnd);
            return 0;
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            return 0;
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            let notify = (wparam >> 16) & 0xFFFF;
            if (id == ID_PATH as usize || id == ID_NAME as usize) && notify == EN_CHANGE {
                if let Ok(mut guard) = APP.try_lock() {
                    if let Some(app) = guard.as_mut() { app.read_native_edits(); }
                }
                return 0;
            }
            if id == MENU_OPEN { reveal_window(hwnd); }
            else if id == MENU_EXIT { quit_app(hwnd); }
            else if id == MENU_ENTRY_TOGGLE {
                if let Some(index) = with_app(|app| app.selected).unwrap_or(None) {
                    toggle_with_confirm(hwnd, index);
                }
            }
            else if id == MENU_LOG_TOGGLE { with_app(|app| app.toggle_logging()); }
            else if id == MENU_LOG_OPEN { with_app(|app| app.open_runlog()); }
            else if id == MENU_LOG_COPY { with_app(|app| app.copy_command()); }
            if id >= MENU_LOG_TOGGLE && id <= MENU_ENTRY_TOGGLE {
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            return 0;
        }
        WM_TRAY => {
            match lparam as u32 {
                0x0201 | 0x0202 | 0x0203 => reveal_window(hwnd),
                0x0205 => tray_menu(hwnd),
                _ => {}
            }
            return 0;
        }
        WM_SIZE => {
            if wparam as u32 == 1 {
                ShowWindow(hwnd, SW_HIDE);
                return 0;
            }
            let width = low_word(lparam).max(400);
            let height = high_word(lparam).max(300);
            with_app(|app| {
                app.client_w = width;
                app.client_h = height;
                app.hits.clear();
                unsafe { app.layout_native_edits(); }
            });
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam as *mut MinMaxInfo);
            info.min_track = Point { x: 1016, y: 720 };
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut paint: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut client: Rect = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            let width = client.right - client.left;
            let height = client.bottom - client.top;
            if width > 0 && height > 0 {
                let mem = CreateCompatibleDC(hdc);
                let bitmap = CreateCompatibleBitmap(hdc, width, height);
                if mem != 0 && bitmap != 0 {
                    let previous = SelectObject(mem, bitmap);
                    if let Ok(mut guard) = APP.lock() {
                        if let Some(app) = guard.as_mut() { app.paint(mem); }
                    }
                    BitBlt(hdc, 0, 0, width, height, mem, 0, 0, 0x00CC_0020);
                    SelectObject(mem, previous);
                    DeleteObject(bitmap);
                    DeleteDC(mem);
                } else {
                    if mem != 0 { DeleteDC(mem); }
                    if bitmap != 0 { DeleteObject(bitmap); }
                    if let Ok(mut guard) = APP.lock() {
                        if let Some(app) = guard.as_mut() { app.paint(hdc); }
                    }
                }
            }
            EndPaint(hwnd, &paint);
            return 0;
        }
        WM_SETCURSOR => {
            if low_word(lparam) == 1 {
                apply_cursor();
                return 1;
            }
        }
        WM_MOUSEMOVE => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            let changed = with_app(|app| {
                let hit = app.hit_test(x, y);
                if app.hover == hit { return false; }
                app.hover = hit;
                true
            }).unwrap_or(false);
            if changed {
                apply_cursor();
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            return 0;
        }
        WM_LBUTTONDOWN => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            let hit = with_app(|app| app.hit_test(x, y)).unwrap_or(0);
            if hit == 0 {
                with_app(|app| { app.field = 0; });
            } else {
                SetCapture(hwnd);
                with_app(|app| {
                    app.pressed = Some(hit);
                    app.activate(hit);
                });
            }
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_LBUTTONUP => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            let hit = with_app(|app| app.hit_test(x, y)).unwrap_or(0);
            let pressed = with_app(|app| app.pressed.take()).unwrap_or(None);
            ReleaseCapture();
            let mut open_dialog = false;
            if let Some(id) = pressed {
                if id == hit {
                    if id == ID_BROWSE { open_dialog = true; }
                    else if id >= ID_SMB_TOGGLE_BASE && id <= ID_SMB_TOGGLE_END {
                        let slot = (id - ID_SMB_TOGGLE_BASE) as usize;
                        with_app(|app| {
                            if let Some(item) = app.smb.get_mut(app.smb_scroll + slot) {
                                item.enabled = !item.enabled;
                                app.smb_persist();
                            }
                        });
                    }
                    else if id >= ID_TOGGLE_BASE && id < ID_CHECK_BASE {
                        let slot = (id - ID_TOGGLE_BASE) as usize;
                        if let Some(index) = with_app(|app| app.index_for_slot(slot)).unwrap_or(None) {
                            toggle_with_confirm(hwnd, index);
                        }
                    } else { with_app(|app| app.clicked(id)); }
                }
            }
            if open_dialog { open_browse_dialog(hwnd); }
            else { InvalidateRect(hwnd, ptr::null(), 0); }
            return 0;
        }
        WM_RBUTTONUP => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            let picked = with_app(|app| {
                let hit = app.hit_test(x, y);
                if hit < ID_ROW_BASE || hit > ID_ROW_END { return None; }
                let slot = (hit - ID_ROW_BASE) as usize;
                let index = app.index_for_slot(slot)?;
                app.selected = Some(index);
                app.field = 0;
                app.refresh_runlog();
                let entry = &app.entries[index];
                let logging = app.can_log(entry) && startup::log_enabled(&entry.name);
                Some((entry.disabled, logging, app.can_log(entry)))
            }).unwrap_or(None);
            if let Some((disabled, logging, can_log)) = picked {
                entry_menu(hwnd, disabled, logging, can_log);
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            return 0;
        }
        WM_CAPTURECHANGED => {
            with_app(|app| { app.pressed = None; });
            return 0;
        }
        WM_MOUSEWHEEL => {
            let delta = high_word(wparam as isize);
            with_app(|app| app.wheel(delta));
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_KEYDOWN => {
            let key = wparam as i32;
            let control = GetKeyState(VK_CONTROL) < 0;
            let handled = with_app(|app| {
                if control && key == VK_V as i32 { app.paste(); return true; }
                match key {
                    VK_ESCAPE => { app.field = 0; true }
                    VK_UP => { if app.field == 0 { app.move_selection(-1); } true }
                    VK_DOWN => { if app.field == 0 { app.move_selection(1); } true }
                    VK_PRIOR => { if app.field == 0 { app.move_selection(-5); } true }
                    VK_NEXT => { if app.field == 0 { app.move_selection(5); } true }
                    VK_HOME => { if app.field == 0 { app.move_selection(-1000); } true }
                    VK_END => { if app.field == 0 { app.move_selection(1000); } true }
                    _ => false,
                }
            }).unwrap_or(false);
            if handled { InvalidateRect(hwnd, ptr::null(), 0); }
            return 0;
        }
        WM_CHAR => {
            let code = wparam as u32;
            if code == 8 {
                with_app(|app| app.backspace());
            } else if code == 13 {
                with_app(|app| app.submit());
            } else if code >= 32 {
                with_app(|app| app.type_char(code as usize));
            } else {
                return 0;
            }
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_TIMER => {
            let (caret_area, full) = with_app(|app| {
                let mut area = None;
                let mut full = false;
                if app.field != 0 {
                    app.caret = !app.caret;
                    area = app.focused_rect();
                }
                if let Some(at) = app.copied_at {
                    if at.elapsed().as_millis() >= 1600 { app.copied_at = None; full = true; }
                }
                app.ticks = app.ticks.wrapping_add(1);
                if app.ticks % 4 == 0 {
                    let before = app.runlog_lines.clone();
                    app.refresh_runlog();
                    if before != app.runlog_lines { full = true; }
                }
                (area, full)
            }).unwrap_or((None, false));
            if full {
                InvalidateRect(hwnd, ptr::null(), 0);
            } else if let Some(area) = caret_area {
                InvalidateRect(hwnd, &area, 0);
            }
            return 0;
        }
        WM_RUN_DONE => {
            with_app(|app| app.finish_run(lparam));
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_SMB_DONE => {
            with_app(|app| app.finish_smb_test(lparam));
            InvalidateRect(hwnd, ptr::null(), 0);
            return 0;
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            tray_remove(hwnd);
            if let Ok(mut guard) = APP.lock() {
                if let Some(app) = guard.take() { app.fonts.drop(); }
            }
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, message, wparam, lparam)
}

fn push_u32(buffer: &mut Vec<u8>, value: u32) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

unsafe fn render_to_file(path: &str, width: i32, height: i32) -> bool {
    let screen = GetDC(0);
    let dc = CreateCompatibleDC(screen);
    let bitmap = CreateCompatibleBitmap(screen, width, height);
    let previous = SelectObject(dc, bitmap);
    let mut app = App::new(0, false);
    app.client_w = width;
    app.client_h = height;
    if std::env::args().any(|a| a == "--tab-smb") { app.set_tab(1); }
    app.smb.push(SmbItem {
        id: "gen-machine-G:".into(), enabled: true, local: "G:".into(),
        remote: r"\\100.73.38.20\G".into(), user: "100.73.38.20\\taita".into(),
        pass: "".into(), persist: true, autorun: true,
        retry_count: 3, retry_interval: 5, retry_unit: RetryUnit::Minute,
    });
    app.paint(dc);

    let image_size = (width as usize) * 4 * (height as usize);
    let mut pixels = vec![0u8; image_size];
    GetBitmapBits(bitmap, image_size as i32, pixels.as_mut_ptr() as *mut c_void);
    SelectObject(dc, previous);
    DeleteObject(bitmap);
    DeleteDC(dc);
    ReleaseDC(0, screen);
    app.fonts.drop();

    let total = 54 + image_size;
    let mut file = Vec::with_capacity(total);
    file.push(b'B');
    file.push(b'M');
    push_u32(&mut file, total as u32);
    push_u32(&mut file, 0);
    push_u32(&mut file, 54);
    push_u32(&mut file, 40);
    push_u32(&mut file, width as u32);
    push_u32(&mut file, height as u32);
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&32u16.to_le_bytes());
    push_u32(&mut file, 0);
    push_u32(&mut file, image_size as u32);
    push_u32(&mut file, 0);
    push_u32(&mut file, 0);
    push_u32(&mut file, 0);
    push_u32(&mut file, 0);
    let row_bytes = (width as usize) * 4;
    for row in (0..height as usize).rev() {
        let start = row * row_bytes;
        file.extend_from_slice(&pixels[start..start + row_bytes]);
    }
    std::fs::write(path, file).is_ok()
}

struct TestGuard(String);
impl Drop for TestGuard {
    fn drop(&mut self) { let _ = startup::remove_entry(&self.0, Scope::User); }
}

fn selftest() -> i32 {
    let mut count = 0usize;
    let mut bad = 0usize;
    macro_rules! check {
        ($condition:expr, $label:expr) => {{
            count += 1;
            let ok = $condition;
            if !ok { bad += 1; }
            println!("SELFTEST {:02} {} {}", count, if ok { "PASS" } else { "FAIL" }, $label);
        }};
    }
    check!(rgb(37, 99, 235) == 0x00EB6325, "COLORREF dung BGR, khong phai RGB");
    check!(std::mem::size_of::<OpenFileName>() == 152, "OPENFILENAME dung kich thuoc x64 (152 byte)");
    check!(startup::suggest_name("\"C:/Tools/My Tool.exe\" /run") == "My Tool", "đặt tên từ đường dẫn");
    check!(startup::command_path("\"C:/Program Files/a.exe\" --x") == "C:/Program Files/a.exe", "trích đường dẫn");
    check!(startup::is_self("startuprust"), "nhận diện mục của chính mình");
    let list = startup::list_entries();
    let sorted = list.iter().map(|entry| entry.name.to_lowercase()).collect::<Vec<_>>();
    let mut expected = sorted.clone();
    expected.sort();
    check!(sorted == expected, "danh sách Startup được sắp xếp");

    let narrow = compute_layout(984, 700);
    check!(narrow.add_button.right() <= narrow.add_card.right() - 8, "bố cục hẹp: nút Thêm không tràn thẻ");
    check!(narrow.body.h >= 60 && narrow.copy_button.right() <= narrow.footer.right() - 8,
        "bố cục danh sách và chân trang hợp lệ");
    check!(narrow.source_service.right() <= narrow.list_card.right() - 16,
        "bố cục hẹp: hàng lọc nguồn không tràn thẻ");
    // Tab SMB: card input, 6 toolbar buttons, retry controls and list must stay inside their cards.
    let smb = compute_layout(1200, 800);
    check!(smb.smb_card.right() <= smb.smb_card.x + smb.smb_card.w && smb.smb_card.w >= 400,
        "SMB: thẻ nhập nằm trong khung trái (≥400px)");
    check!(smb.smb_pass.bottom() <= smb.smb_card.bottom() - 8, "SMB: ô mật khẩu không tràn thẻ");
    let tool_w = (smb.smb_toolbar.w - 5 * 6) / 6;
    check!(tool_w >= 60, "SMB: 6 nút công cụ đủ rộng (≥60px)");
    let retry_w = (smb.smb_retry_count.w.max(smb.smb_retry_interval.w)).min(smb.smb_toolbar.w);
    check!(retry_w >= 60 && smb.smb_retry_interval.right() <= smb.smb_card.right() - 8,
        "SMB: điều khiển retry nằm trong thẻ");
    check!(smb.smb_body.h >= 120 && smb.smb_body.right() == smb.smb_card.right() && smb.smb_body.x == smb.smb_card.x,
        "SMB: danh sách cấu hình khớp chiều ngang thẻ nhập");
    check!(normalize_label("a\nb\0c") == "abc", "làm sạch tên hiển thị");

    let marker = format!("RsStartupTest{}", std::process::id());
    let marker_command = format!("\"C:/Windows/{}.exe\"", marker);
    let _guard = TestGuard(marker.clone());
    check!(startup::add_entry(&marker, &marker_command).is_ok(), "thêm mục HKCU Run");
    check!(startup::list_entries().iter().any(|entry| entry.name == marker), "mục mới xuất hiện trong danh sách");
    check!(startup::remove_entry(&marker, Scope::User).is_ok(), "gỡ mục HKCU Run");
    check!(!startup::list_entries().iter().any(|entry| entry.name == marker), "mục đã biến mất");

    match startup::run_command("cmd /c echo hello-startup", 5000) {
        Ok(result) => {
            check!(result.exit_code == Some(0) && result.stdout.contains("hello-startup"), "chạy lệnh và lấy stdout");
        }
        Err(error) => check!(false, &format!("chạy lệnh thất bại: {}", error)),
    }
    match startup::launch_command("cmd /c echo hello-launch", 5000) {
        Ok(result) => {
            check!(!result.running && result.exit_code == Some(0) && result.stdout.contains("hello-launch"),
                "chạy thử không chặn và trả kết quả");
        }
        Err(error) => check!(false, &format!("chạy thử thất bại: {}", error)),
    }

    let marker_all = format!("RsStartupAll{}", std::process::id());
    let _guard_all = TestGuard(marker_all.clone());
    let _ = startup::add_entry(&marker_all, "C:/Windows/notepad.exe");
    let _ = startup::disable_entry(&marker_all, Scope::User);
    let all = startup::list_all_entries();
    let duplicates = all.iter().filter(|entry| entry.name == marker_all).count();
    check!(duplicates == 1 && startup::is_disabled(&marker_all, Scope::User),
        "danh sách gộp hiển thị mục đã tắt đúng một lần");

    let mut probe = App::new(0, false);
    probe.filter = 2;
    let off_rows = probe.filtered().len();
    let off_expected = probe.entries.iter().filter(|entry| entry.disabled).count();
    check!(off_rows == off_expected, "bộ lọc 'Đã tắt' khớp số mục đã tắt");
    probe.filter = 1;
    let on_rows = probe.filtered().len();
    let on_expected = probe.entries.iter().filter(|entry| !entry.disabled).count();
    check!(on_rows == on_expected, "bộ lọc 'Đang bật' khớp số mục đang bật");
    probe.filter = 0;
    let needle = probe.entries.iter()
        .map(|entry| entry.name.chars().take(4).collect::<String>().to_lowercase())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    probe.search = needle.clone();
    let matches = probe.filtered();
    let expected = probe.entries.iter()
        .filter(|entry| entry.name.to_lowercase().contains(&needle) || entry.command.to_lowercase().contains(&needle))
        .count();
    check!(!needle.is_empty() && matches.len() == expected && matches.len() < probe.entries.len(),
        "tìm kiếm lọc đúng theo tên hoặc lệnh");
    probe.search.clear();
    probe.filter = 0;
    probe.source_filter = 0;
    let visible_items = probe.filtered();
    if visible_items.len() >= 3 {
        probe.scroll = 2;
        let expected_index = visible_items[2];
        check!(probe.index_for_slot(0) == Some(expected_index)
            && probe.entries[expected_index].key() == probe.entries[probe.index_for_slot(0).unwrap()].key(),
            "sau khi cuộn, công tắc dòng đầu ánh xạ đúng mục đang hiển thị");
        probe.selected = Some(expected_index);
        let expected_key = probe.entries[expected_index].key();
        probe.refresh();
        check!(probe.selected.and_then(|index| probe.entries.get(index)).map(|entry| entry.key())
            == Some(expected_key),
            "làm mới sau bật/tắt giữ đúng mục đã chọn");
    } else {
        check!(false, "có đủ ba mục để thử ánh xạ sau cuộn");
        check!(false, "có mục để thử giữ lựa chọn sau làm mới");
    }
    probe.scroll = 0;
    let selectable: Vec<usize> = probe.entries.iter().enumerate()
        .filter(|(_, entry)| !startup::is_self(&entry.name)).map(|(index, _)| index).take(2).collect();
    if selectable.len() == 2 {
        let first_key = probe.entries[selectable[0]].key();
        let second_key = probe.entries[selectable[1]].key();
        probe.toggle_checked(selectable[0]);
        probe.toggle_checked(selectable[1]);
        check!(probe.checked_count() == 2 && probe.checked_keys.contains(&first_key)
            && probe.checked_keys.contains(&second_key),
            "checkbox giữ đồng thời hai chương trình đã chọn");
        probe.selected = Some(selectable[0]);
        check!(probe.editing_key.is_none(), "chọn dòng không tự mở chế độ chỉnh sửa");
    } else { check!(false, "có hai mục để thử chọn nhiều"); }
    if let Some(run_index) = probe.entries.iter().position(|entry| entry.is_run()
        && !startup::is_self(&entry.name)) {
        let run = probe.entries[run_index].clone();
        probe.begin_edit(run_index);
        check!(probe.editing_key.as_deref() == Some(run.key().as_str())
            && probe.name == run.name && !probe.command.is_empty(),
            "chọn Run nạp tên và lệnh vào chế độ chỉnh sửa");
        probe.cancel_edit("Đã hủy chỉnh sửa");
        check!(probe.editing_key.is_none() && probe.name.is_empty() && probe.command.is_empty(),
            "hủy chỉnh sửa trở về chế độ thêm mới");
    } else { check!(false, "có mục Run để thử chế độ chỉnh sửa"); }
    if let Some(other_index) = probe.entries.iter().position(|entry| !entry.is_run()) {
        probe.begin_edit(other_index);
        check!(probe.editing_key.is_none(), "nguồn ngoài Run không vào chế độ chỉnh sửa");
    } else { check!(false, "có nguồn ngoài Run để thử giới hạn chỉnh sửa"); }
    for source in [startup::Source::Run, startup::Source::Folder,
                   startup::Source::Task, startup::Source::Service] {
        check!(probe.entries.iter().any(|entry| entry.source() == source),
            &format!("danh sách gộp có nguồn {}", source.label()));
    }
    for (code, source) in [(1u8, startup::Source::Run), (2, startup::Source::Folder),
                           (3, startup::Source::Task), (4, startup::Source::Service)] {
        probe.source_filter = code;
        let rows = probe.filtered();
        check!(!rows.is_empty() && rows.iter().all(|&index| probe.entries[index].source() == source),
            &format!("lọc nguồn {} chỉ trả đúng nguồn đó", source.label()));
        let expected_rows = probe.entries.iter()
            .filter(|entry| entry.source() == source)
            .count();
        check!(rows.len() == expected_rows,
            &format!("lọc nguồn {} khớp tổng số mục của nguồn", source.label()));
    }
    probe.source_filter = 0;
    probe.filter = 0;
    let rows = probe.filtered();
    let service_index = rows.iter().position(|&index| probe.entries[index].source() == startup::Source::Service);
    let run_index = rows.iter().position(|&index| probe.entries[index].source() == startup::Source::Run);
    check!(service_index.and_then(|index| probe.toggle_confirm_text(index)).is_some(),
        "mục Dịch vụ yêu cầu xác nhận trước khi tắt");
    check!(run_index.and_then(|index| probe.toggle_confirm_text(index)).is_none(),
        "mục Run không hỏi xác nhận");
    check!(append_file_to_command("", r"C:\Tools\app.exe") == r"C:\Tools\app.exe",
        "chọn file khi ô lệnh trống chỉ ghi đường dẫn");
    check!(append_file_to_command(r"C:\a.exe --flag", r"C:\b.exe") == r"C:\a.exe --flag C:\b.exe",
        "chọn file nối vào lệnh cũ có đối số");
    check!(append_file_to_command(r"C:\a.exe ", r"C:\b.exe") == r"C:\a.exe C:\b.exe",
        "không thêm khoảng trắng thừa khi lệnh cũ đã kết thúc bằng khoảng trắng");
    check!(append_file_to_command(r"C:\a.exe", r"C:\Program Files\b.exe") == r#"C:\a.exe "C:\Program Files\b.exe""#,
        "đường dẫn có dấu cách được đặt trong ngoặc kép");
    probe.fonts.drop();
    let _ = startup::enable_entry(&marker_all, Scope::User);
    println!("SELFTEST: {}", if bad == 0 { format!("ALL PASS ({}/{})", count - bad, count) } else { format!("{} FAILED of {}", bad, count) });
    if bad == 0 { 0 } else { 1 }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let diagnostic = args.iter().any(|item| item == "--selftest" || item == "--render");
    if !diagnostic {
        unsafe { FreeConsole(); }
    }
    if args.iter().any(|item| item == "--selftest") {
        std::process::exit(selftest());
    }
    if let Some(position) = args.iter().position(|item| item == "--render") {
        let path = args.get(position + 1).cloned().unwrap_or_else(|| "startup-render.bmp".to_string());
        let width = args.get(position + 2).and_then(|value| value.parse().ok()).unwrap_or(1200);
        let height = args.get(position + 3).and_then(|value| value.parse().ok()).unwrap_or(800);
        unsafe {
            SetProcessDPIAware();
            std::process::exit(if render_to_file(&path, width, height) { 0 } else { 1 });
        }
    }
    let start_minimized = args.iter().any(|item| item == "--minimized");
    unsafe {
        SetProcessDPIAware();
        let instance = GetModuleHandleW(ptr::null());
        let class_name = startup::to_wide("StartupRustWindow");
        let title = startup::to_wide("Startup Manager - Rust");
        let mut class: WndClassEx = std::mem::zeroed();
        class.size = std::mem::size_of::<WndClassEx>() as u32;
        class.style = 0x0002 | 0x0008;
        class.wnd_proc = wnd_proc as *const () as usize;
        class.instance = instance;
        class.class_name = class_name.as_ptr();
        class.background = CreateSolidBrush(BG);
        let app_icon = LoadIconW(instance, 1usize as *const u16);
        class.icon = if app_icon != 0 { app_icon } else { LoadIconW(0, 32512usize as *const u16) };
        class.icon_small = class.icon;
        let registered = RegisterClassExW(&class);
        if registered == 0 { std::process::exit(2); }

        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);
        let width = 1200.min(screen_w - 60).max(1016);
        let height = 800.min(screen_h - 60).max(720);
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;
        let hwnd = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), 0x00CF_0000,
            x, y, width, height, 0, 0, instance, ptr::null_mut());
        if hwnd == 0 { std::process::exit(3); }
        if start_minimized {
            ShowWindow(hwnd, SW_HIDE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
        }

        let mut message: Message = std::mem::zeroed();
        loop {
            let status = GetMessageW(&mut message, 0, 0, 0);
            if status <= 0 { break; }
            if message.message == WM_KEYDOWN && message.wparam == 0x41 && GetKeyState(VK_CONTROL) < 0 {
                let focus = GetFocus();
                let native_edit = with_app(|app| focus != 0 && (focus == app.command_edit || focus == app.name_edit)).unwrap_or(false);
                if native_edit { SendMessageW(focus, EM_SETSEL, 0, -1); continue; }
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
