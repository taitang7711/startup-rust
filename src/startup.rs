//! Startup Manager lõi: đọc/ghi HKCU và HKLM Run, chạy lệnh một phát, tuỳ chọn tự thêm.
//! Crate độc lập, không dùng mã của RAMMap.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr;
use std::thread;
use std::time::Instant;

const HKCU: isize = 0x8000_0001usize as isize;
const HKLM: isize = 0x8000_0002usize as isize;
const RUN_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const SETTINGS_PATH: &str = "Software\\StartupRust";

/// Đường dẫn registry đang dùng. Test đặt biến môi trường STARTUP_RUST_REG_PATH
/// để không ghi vào key thật của người dùng.
fn settings_path() -> String {
    std::env::var("STARTUP_RUST_REG_PATH").unwrap_or_else(|_| SETTINGS_PATH.to_string())
}
const DISABLED_PATH: &str = "Software\\StartupRust\\Disabled";
const KEY_READ: u32 = 0x0002_0019;
const KEY_WRITE: u32 = 0x0002_0006;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_BINARY: u32 = 3;
const REG_DWORD: u32 = 4;
const ERROR_NO_MORE_ITEMS: u32 = 259;
const ERROR_SUCCESS: u32 = 0;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const STARTF_USESTDHANDLES: u32 = 0x0000_0100;
const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x0000_0102;
const GMEM_MOVEABLE: u32 = 0x0002;
const CF_UNICODETEXT: u32 = 13;

#[repr(C)]
struct SecurityAttributes {
    length: u32,
    descriptor: *mut c_void,
    inherit: i32,
}

#[repr(C)]
struct StartupInfo {
    cb: u32,
    reserved: *const u16,
    desktop: *const u16,
    title: *const u16,
    x: u32,
    y: u32,
    size_x: u32,
    size_y: u32,
    chars_x: u32,
    chars_y: u32,
    fill_attribute: u32,
    flags: u32,
    show_window: u16,
    reserved2: u16,
    reserved2_ptr: *mut u8,
    stdin_handle: isize,
    stdout_handle: isize,
    stderr_handle: isize,
}

#[repr(C)]
struct ProcessInfo {
    process: isize,
    thread: isize,
    process_id: u32,
    thread_id: u32,
}

#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(root: isize, sub: *const u16, options: u32, access: u32, out: *mut isize) -> i32;
    fn RegCreateKeyExW(root: isize, sub: *const u16, reserved: u32, class: *const u16,
        options: u32, access: u32, security: *mut c_void, out: *mut isize, disposition: *mut u32) -> i32;
    fn RegCloseKey(key: isize) -> i32;
    fn RegEnumValueW(key: isize, index: u32, name: *mut u16, name_len: *mut u32,
        reserved: *mut u32, kind: *mut u32, data: *mut u8, data_len: *mut u32) -> i32;
    fn RegSetValueExW(key: isize, name: *const u16, reserved: u32, kind: u32,
        data: *const u8, data_len: u32) -> i32;
    fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    fn RegQueryValueExW(key: isize, name: *const u16, reserved: *mut u32, kind: *mut u32,
        data: *mut u8, data_len: *mut u32) -> i32;
    fn RegEnumKeyExW(key: isize, index: u32, name: *mut u16, name_len: *mut u32,
        reserved: *mut u32, class: *mut u16, class_len: *mut u32, last_write: *mut SystemTime) -> i32;
}

#[repr(C)]
struct Guid { data1: u32, data2: u16, data3: u16, data4: [u8; 8] }

const CLSID_SHELL_LINK: Guid = Guid { data1: 0x0002_1401, data2: 0, data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_ISHELL_LINK_W: Guid = Guid { data1: 0x0002_14F9, data2: 0, data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_IPERSIST_FILE: Guid = Guid { data1: 0x0000_010B, data2: 0, data3: 0,
    data4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const CLSCTX_INPROC_SERVER: u32 = 1;
const COINIT_APARTMENTTHREADED: u32 = 2;

type ComRelease = unsafe extern "system" fn(*mut c_void) -> u32;
type ComQuery = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
type ComLoad = unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32;
type ComGetPath = unsafe extern "system" fn(*mut c_void, *mut u16, i32, *mut c_void, u32) -> i32;
type ComGetArgs = unsafe extern "system" fn(*mut c_void, *mut u16, i32) -> i32;

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoCreateInstance(clsid: *const Guid, outer: isize, context: u32,
        iid: *const Guid, out: *mut *mut c_void) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreatePipe(read: *mut isize, write: *mut isize, attributes: *const SecurityAttributes, size: u32) -> i32;
    fn SetHandleInformation(handle: isize, mask: u32, flags: u32) -> i32;
    fn CreateProcessW(app: *const u16, command: *mut u16, process_attr: *const c_void,
        thread_attr: *const c_void, inherit: i32, flags: u32, environment: *const c_void,
        directory: *const u16, startup: *const StartupInfo, info: *mut ProcessInfo) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, timeout: u32) -> u32;
    fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32;
    fn TerminateProcess(handle: isize, code: u32) -> i32;
    fn ReadFile(handle: isize, buffer: *mut u8, size: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
    fn GetLastError() -> u32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(handle: isize) -> *mut c_void;
    fn GlobalUnlock(handle: isize) -> i32;
    fn GlobalFree(handle: isize) -> isize;
    fn GetLocalTime(time: *mut SystemTime);
    fn ExpandEnvironmentStringsW(source: *const u16, target: *mut u16, size: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(owner: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, handle: isize) -> isize;
    fn GetClipboardData(format: u32) -> isize;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope { User, Machine }

impl Scope {
    pub fn label(self) -> &'static str {
        match self { Scope::User => "User (HKCU)", Scope::Machine => "Machine (HKLM)" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source { Run, Folder, Task, Service }

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Run => "RUN",
            Source::Folder => "FOLDER",
            Source::Task => "TASK",
            Source::Service => "SERVICE",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    Run { scope: Scope, wow64: bool, once: bool, name: String },
    Folder { scope: Scope, file: String, parked: bool },
    Task { path: String },
    Service { name: String },
}

#[derive(Clone, Debug)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub scope: Scope,
    pub builtin: bool,
    pub origin: Origin,
    pub disabled: bool,
}

impl StartupEntry {
    pub fn source(&self) -> Source {
        match self.origin {
            Origin::Run { .. } => Source::Run,
            Origin::Folder { .. } => Source::Folder,
            Origin::Task { .. } => Source::Task,
            Origin::Service { .. } => Source::Service,
        }
    }

    pub fn key(&self) -> String {
        match &self.origin {
            Origin::Run { scope, wow64, once, name } => format!("run|{}|{}|{}|{}",
                scope_label(*scope), wow64, once, name.to_lowercase()),
            Origin::Folder { scope, file, .. } => format!("folder|{}|{}",
                scope_label(*scope), file.to_lowercase()),
            Origin::Task { path } => format!("task|{}", path.to_lowercase()),
            Origin::Service { name } => format!("svc|{}", name.to_lowercase()),
        }
    }

    pub fn run_origin(&self) -> Option<(Scope, bool, bool, String)> {
        match &self.origin {
            Origin::Run { scope, wow64, once, name } => Some((*scope, *wow64, *once, name.clone())),
            _ => None,
        }
    }

    pub fn is_run(&self) -> bool { matches!(self.origin, Origin::Run { .. }) }

    /// Mục thuộc vùng nhạy cảm của Windows: task dưới \Microsoft\Windows
    /// hoặc dịch vụ (tắt sai có thể ảnh hưởng hệ thống).
    pub fn needs_confirm(&self) -> bool {
        match &self.origin {
            Origin::Task { path } => path.to_ascii_lowercase().starts_with("\\microsoft\\windows\\"),
            Origin::Service { .. } => true,
            _ => false,
        }
    }
}

pub const SELF_NAME: &str = "StartupRust";

pub fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

pub fn normalize_name(raw: &str) -> String {
    let value = raw.trim();
    if value.is_empty() { "Startup item".to_string() } else { value.to_string() }
}

pub fn is_self(name: &str) -> bool {
    name.eq_ignore_ascii_case(SELF_NAME)
}

pub fn self_command(exe: &str, minimized: bool) -> String {
    if minimized { format!("\"{}\" --minimized", exe) } else { format!("\"{}\"", exe) }
}

pub fn suggest_name(command: &str) -> String {
    let text = command.trim();
    if text.is_empty() { return "Startup item".to_string(); }
    let token = if text.starts_with('"') {
        let rest = &text[1..];
        rest.find('"').map(|at| &rest[..at]).unwrap_or(rest)
    } else {
        text.split_whitespace().next().unwrap_or(text)
    };
    let file = std::path::Path::new(token)
        .file_name().and_then(|part| part.to_str()).unwrap_or(token);
    normalize_name(file.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(file))
}

pub fn command_path(command: &str) -> String {
    let text = command.trim();
    if text.starts_with('"') {
        let rest = &text[1..];
        return rest.find('"').map(|at| rest[..at].to_string()).unwrap_or_else(|| rest.to_string());
    }
    let lower = text.to_ascii_lowercase();
    for extension in [".exe", ".com", ".bat", ".cmd"] {
        if let Some(at) = lower.find(extension) {
            return text[..at + extension.len()].to_string();
        }
    }
    text.split_whitespace().next().unwrap_or("").to_string()
}

pub fn now_string() -> String {
    unsafe {
        let mut time: SystemTime = std::mem::zeroed();
        GetLocalTime(&mut time);
        format!("{:02}/{:02} {:02}:{:02}:{:02}", time.day, time.month, time.hour, time.minute, time.second)
    }
}

pub fn log_line(tag: &str, text: &str) -> String {
    format!("{} {} {}", now_string(), tag, text)
}

const RUN_PATH32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_ONCE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce";
const RUN_ONCE32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\RunOnce";
const APPROVED_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
const APPROVED_RUN32: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32";
const APPROVED_FOLDER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder";

#[derive(Clone, Copy)]
struct RunLocation { scope: Scope, wow64: bool, once: bool }

impl RunLocation {
    fn subkey(self) -> &'static str {
        match (self.once, self.wow64) {
            (false, false) => RUN_PATH,
            (false, true) => RUN_PATH32,
            (true, false) => RUN_ONCE,
            (true, true) => RUN_ONCE32,
        }
    }

    fn approved_key(self) -> Option<&'static str> {
        if self.once { None } else if self.wow64 { Some(APPROVED_RUN32) } else { Some(APPROVED_RUN) }
    }

    fn backup_prefix(self) -> &'static str {
        match (self.once, self.wow64, self.scope) {
            (false, false, Scope::User) => "U",
            (false, false, Scope::Machine) => "M",
            (false, true, Scope::User) => "U32",
            (false, true, Scope::Machine) => "M32",
            (true, false, Scope::User) => "UO",
            (true, false, Scope::Machine) => "MO",
            (true, true, Scope::User) => "UO32",
            (true, true, Scope::Machine) => "MO32",
        }
    }
}

fn run_locations() -> [RunLocation; 8] {
    let mut out = [RunLocation { scope: Scope::User, wow64: false, once: false }; 8];
    let scopes = [Scope::User, Scope::Machine];
    let mut at = 0usize;
    for scope in scopes {
        for (wow64, once) in [(false, false), (true, false), (false, true), (true, true)] {
            out[at] = RunLocation { scope, wow64, once };
            at += 1;
        }
    }
    out
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from)
}

unsafe fn read_reg_binary(root: isize, sub: &str, name: &str) -> Option<Vec<u8>> {
    let path = to_wide(sub);
    let mut key = 0isize;
    if RegOpenKeyExW(root, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return None; }
    let wide_name = to_wide(name);
    let mut kind = 0u32;
    let mut len = 0u32;
    let probe = RegQueryValueExW(key, wide_name.as_ptr(), ptr::null_mut(), &mut kind,
        ptr::null_mut(), &mut len);
    if probe != 0 || len == 0 {
        RegCloseKey(key);
        return None;
    }
    let mut bytes = vec![0u8; len as usize];
    let code = RegQueryValueExW(key, wide_name.as_ptr(), ptr::null_mut(), &mut kind,
        bytes.as_mut_ptr(), &mut len);
    RegCloseKey(key);
    if code != 0 { None } else { Some(bytes[..(len as usize).min(bytes.len())].to_vec()) }
}

unsafe fn read_reg_dword(root: isize, sub: &str, name: &str) -> Option<u32> {
    let path = to_wide(sub);
    let mut key = 0isize;
    if RegOpenKeyExW(root, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return None; }
    let wide = to_wide(name);
    let mut value = 0u32;
    let mut size = 4u32;
    let mut kind = 0u32;
    let code = RegQueryValueExW(key, wide.as_ptr(), ptr::null_mut(), &mut kind,
        &mut value as *mut u32 as *mut u8, &mut size);
    RegCloseKey(key);
    if code == 0 && kind == REG_DWORD { Some(value) } else { None }
}

fn approved_off(sub: &str, name: &str) -> bool {
    unsafe {
        read_reg_binary(HKCU, sub, name)
            .and_then(|bytes| bytes.first().copied())
            .map(|first| first & 1 == 1)
            .unwrap_or(false)
    }
}

fn run_entry(loc: RunLocation, name: String, command: String) -> StartupEntry {
    let disabled = match loc.approved_key() {
        Some(key) => approved_off(key, &name),
        None => false,
    };
    StartupEntry {
        builtin: loc.scope == Scope::User && !loc.once && !loc.wow64 && is_self(&name),
        name: name.clone(),
        command,
        scope: loc.scope,
        origin: Origin::Run { scope: loc.scope, wow64: loc.wow64, once: loc.once, name },
        disabled,
    }
}

unsafe fn read_run_location(loc: RunLocation) -> Vec<StartupEntry> {
    let mut result = Vec::new();
    let path = to_wide(loc.subkey());
    let mut key = 0isize;
    if RegOpenKeyExW(hive(loc.scope), path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return result; }
    let mut index = 0u32;
    loop {
        let mut raw_name = [0u16; 256];
        let mut name_len = raw_name.len() as u32;
        let mut kind = 0u32;
        let mut raw_data = [0u8; 8192];
        let mut data_len = raw_data.len() as u32;
        let code = RegEnumValueW(key, index, raw_name.as_mut_ptr(), &mut name_len,
            ptr::null_mut(), &mut kind, raw_data.as_mut_ptr(), &mut data_len);
        if code == ERROR_NO_MORE_ITEMS as i32 { break; }
        index += 1;
        if code != 0 { continue; }
        if kind != REG_SZ && kind != REG_EXPAND_SZ { continue; }
        let name = from_wide(&raw_name[..(name_len as usize).min(raw_name.len())]);
        let units: Vec<u16> = raw_data[..(data_len as usize).min(raw_data.len())]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let mut command = from_wide(&units);
        while command.ends_with('\0') { command.pop(); }
        if command.is_empty() { continue; }
        result.push(run_entry(loc, name, command));
    }
    RegCloseKey(key);
    result
}

pub fn list_entries() -> Vec<StartupEntry> {
    let mut all = Vec::new();
    for loc in run_locations() {
        if loc.wow64 || loc.once { continue; }
        unsafe { all.extend(read_run_location(loc)); }
    }
    all.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    all
}

fn resolve_shortcut(path: &Path) -> String {
    let fallback = path.to_string_lossy().to_string();
    unsafe {
        let _ = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let mut link: *mut c_void = ptr::null_mut();
        let created = CoCreateInstance(&CLSID_SHELL_LINK, 0, CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W, &mut link);
        if created != 0 || link.is_null() { return fallback; }
        let mut persist: *mut c_void = ptr::null_mut();
        let vtable = *(link as *mut *mut usize);
        let query: ComQuery = std::mem::transmute(*vtable);
        let release: ComRelease = std::mem::transmute(*vtable.add(2));
        let ok = query(link, &IID_IPERSIST_FILE, &mut persist) == 0 && !persist.is_null();
        if ok {
            let pvtable = *(persist as *mut *mut usize);
            let load: ComLoad = std::mem::transmute(*pvtable.add(5));
            let prelease: ComRelease = std::mem::transmute(*pvtable.add(2));
            let wide = to_wide(&fallback);
            if load(persist, wide.as_ptr(), 0) == 0 {
                let get_path: ComGetPath = std::mem::transmute(*vtable.add(3));
                let get_args: ComGetArgs = std::mem::transmute(*vtable.add(10));
                let mut target = [0u16; 1024];
                let mut find_data = [0u8; 592];
                let mut args = [0u16; 1024];
                let path_ok = get_path(link, target.as_mut_ptr(), target.len() as i32,
                    find_data.as_mut_ptr() as *mut c_void, 0) == 0;
                let args_ok = get_args(link, args.as_mut_ptr(), args.len() as i32) == 0;
                let end = target.iter().position(|unit| *unit == 0).unwrap_or(target.len());
                let command = if path_ok && end > 0 {
                    let base = String::from_utf16_lossy(&target[..end]);
                    let arg_end = args.iter().position(|unit| *unit == 0).unwrap_or(args.len());
                    let tail = if args_ok && arg_end > 0 {
                        format!(" {}", String::from_utf16_lossy(&args[..arg_end]))
                    } else { String::new() };
                    format!("\"{}\"{}", base, tail)
                } else {
                    fallback.clone()
                };
                prelease(persist);
                release(link);
                return command;
            }
            prelease(persist);
        }
        release(link);
        fallback
    }
}

fn startup_folder(scope: Scope) -> Option<PathBuf> {
    let base = match scope {
        Scope::User => env_path("APPDATA")?,
        Scope::Machine => env_path("PROGRAMDATA")?,
    };
    Some(base.join("Microsoft").join("Windows").join("Start Menu").join("Programs").join("Startup"))
}

fn parked_folder(scope: Scope) -> PathBuf {
    let base = env_path("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir);
    base.join("StartupRust").join("Parked").join(match scope {
        Scope::User => "user",
        Scope::Machine => "machine",
    })
}

fn folder_entry(scope: Scope, dir: &Path, name: String, parked: bool) -> StartupEntry {
    let path = dir.join(&name);
    let disabled = if parked { true } else {
        approved_off(APPROVED_FOLDER, &name)
    };
    StartupEntry {
        name: name.clone(),
        command: resolve_shortcut(&path),
        scope,
        builtin: false,
        origin: Origin::Folder { scope, file: name, parked },
        disabled,
    }
}

fn folder_entries() -> Vec<StartupEntry> {
    let mut result = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for scope in [Scope::User, Scope::Machine] {
        let Some(dir) = startup_folder(scope) else { continue; };
        let Ok(entries) = std::fs::read_dir(&dir) else { continue; };
        let mut names: Vec<String> = entries.flatten()
            .filter(|item| item.path().is_file())
            .map(|item| item.file_name().to_string_lossy().to_string())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        for name in names {
            let lower = name.to_lowercase();
            if lower == "desktop.ini" || lower.ends_with(".disabled") { continue; }
            let entry = folder_entry(scope, &dir, name, false);
            seen.insert(entry.key());
            result.push(entry);
        }
    }
    for scope in [Scope::User, Scope::Machine] {
        let dir = parked_folder(scope);
        let Ok(entries) = std::fs::read_dir(&dir) else { continue; };
        let mut names: Vec<String> = entries.flatten()
            .filter(|item| item.path().is_file())
            .map(|item| item.file_name().to_string_lossy().to_string())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        for name in names {
            let lower = name.to_lowercase();
            if lower == "desktop.ini" || lower.ends_with(".disabled") { continue; }
            let entry = folder_entry(scope, &dir, name, true);
            if seen.insert(entry.key()) { result.push(entry); }
        }
    }
    result
}

fn task_xml(bytes: &[u8]) -> String {
    let utf16 = bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE;
    if utf16 {
        let units: Vec<u16> = bytes[2..].chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn xml_region<'a>(xml: &'a str, lower: &str, open: &str, close: &str) -> Option<&'a str> {
    let start = lower.find(open)?;
    let body = lower[start..].find('>')? + start + 1;
    let end = lower[body..].find(close)? + body;
    Some(&xml[body..end])
}

fn xml_value(region: &str, tag: &str) -> Option<String> {
    let lower = region.to_ascii_lowercase();
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = lower.find(&open)? + open.len();
    let end = lower[start..].find(&close)? + start;
    Some(unescape_xml(&region[start..end]))
}

fn unescape_xml(text: &str) -> String {
    text.trim()
        .replace("&lt;", "<").replace("&gt;", ">")
        .replace("&quot;", "\"").replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn task_has_live_startup_trigger(xml: &str) -> bool {
    let lower = xml.to_ascii_lowercase();
    for tag in ["logontrigger", "boottrigger"] {
        let open = format!("<{}", tag);
        let close = format!("</{}>", tag);
        let mut at = 0usize;
        while let Some(found) = lower[at..].find(&open) {
            let start = at + found;
            let Some(gt) = lower[start..].find('>') else { break; };
            let body = start + gt + 1;
            let Some(end_found) = lower[body..].find(&close) else { break; };
            let end = body + end_found;
            let block = &lower[start..end];
            if !block.contains("<enabled>false</enabled>") { return true; }
            at = end + close.len();
        }
    }
    false
}

fn parse_task(bytes: &[u8], task_path: &str) -> Option<StartupEntry> {
    let xml = task_xml(bytes);
    if !task_has_live_startup_trigger(&xml) { return None; }
    let lower = xml.to_ascii_lowercase();
    let actions = xml_region(&xml, &lower, "<actions", "</actions>")?;
    let command = xml_value(actions, "command")?;
    if command.trim().is_empty() { return None; }
    let args = xml_value(actions, "arguments").unwrap_or_default();
    let command = if args.trim().is_empty() { command } else { format!("{} {}", command, args.trim()) };
    let enabled = xml_region(&xml, &lower, "<settings", "</settings>")
        .map(|region| !region.to_ascii_lowercase().contains("<enabled>false</enabled>"))
        .unwrap_or(true);
    let name = task_path.rsplit('\\').next().unwrap_or(task_path).to_string();
    Some(StartupEntry {
        name,
        command,
        scope: Scope::Machine,
        builtin: false,
        origin: Origin::Task { path: task_path.to_string() },
        disabled: !enabled,
    })
}

fn walk_tasks(dir: &Path, prefix: &str, out: &mut Vec<StartupEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return; };
    for item in entries.flatten() {
        let path = item.path();
        let name = item.file_name().to_string_lossy().to_string();
        let task_path = format!("{}\\{}", prefix, name);
        if path.is_dir() {
            walk_tasks(&path, &task_path, out);
        } else if path.is_file() {
            if name.eq_ignore_ascii_case("desktop.ini") { continue; }
            let Ok(bytes) = std::fs::read(&path) else { continue; };
            if bytes.len() > 2 * 1024 * 1024 { continue; }
            if let Some(entry) = parse_task(&bytes, &task_path) { out.push(entry); }
        }
    }
}

fn task_entries() -> Vec<StartupEntry> {
    let Some(root) = env_path("SystemRoot").map(|base| base.join("System32").join("Tasks")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    walk_tasks(&root, "", &mut out);
    out
}

unsafe fn enumerate_services() -> Vec<(String, u32, String)> {
    let mut result = Vec::new();
    let path = to_wide("SYSTEM\\CurrentControlSet\\Services");
    let mut key = 0isize;
    if RegOpenKeyExW(HKLM, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return result; }
    let mut index = 0u32;
    loop {
        let mut raw_name = [0u16; 512];
        let mut name_len = raw_name.len() as u32;
        let code = RegEnumKeyExW(key, index, raw_name.as_mut_ptr(), &mut name_len,
            ptr::null_mut(), ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
        if code == ERROR_NO_MORE_ITEMS as i32 { break; }
        index += 1;
        if code != 0 { continue; }
        let name = from_wide(&raw_name[..(name_len as usize).min(raw_name.len())]);
        let sub = format!("SYSTEM\\CurrentControlSet\\Services\\{}", name);
        let Some(start) = read_reg_dword(HKLM, &sub, "Start") else { continue; };
        if start != 2 {
            let marked = read_reg_string(HKCU, DISABLED_PATH, &format!("SVC:{}", name)).is_some();
            if start != 4 || !marked { continue; }
        }
        let command = read_reg_string(HKLM, &sub, "ImagePath").unwrap_or_default();
        result.push((name, start, command));
    }
    RegCloseKey(key);
    result
}

fn service_entry(name: String, command: String, disabled: bool) -> StartupEntry {
    StartupEntry {
        name: name.clone(),
        command,
        scope: Scope::Machine,
        builtin: false,
        origin: Origin::Service { name },
        disabled,
    }
}

pub fn parse_disabled_origin(raw: &str) -> Option<Origin> {
    let (prefix, name) = raw.split_once(':')?;
    if name.is_empty() { return None; }
    let (scope, wow64, once) = match prefix {
        "U" => (Scope::User, false, false),
        "M" => (Scope::Machine, false, false),
        "U32" => (Scope::User, true, false),
        "M32" => (Scope::Machine, true, false),
        "UO" => (Scope::User, false, true),
        "MO" => (Scope::Machine, false, true),
        "UO32" => (Scope::User, true, true),
        "MO32" => (Scope::Machine, true, true),
        "SVC" => return Some(Origin::Service { name: name.to_string() }),
        _ => return None,
    };
    Some(Origin::Run { scope, wow64, once, name: name.to_string() })
}

pub fn list_all_entry_sources() -> Vec<StartupEntry> {
    let mut items: Vec<StartupEntry> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let push = |entry: StartupEntry, items: &mut Vec<StartupEntry>,
                seen: &mut std::collections::HashSet<String>| {
        if seen.insert(entry.key()) { items.push(entry); }
    };
    for loc in run_locations() {
        unsafe {
            for entry in read_run_location(loc) { push(entry, &mut items, &mut seen); }
        }
    }
    for entry in disabled_entries() { push(entry, &mut items, &mut seen); }
    for entry in folder_entries() { push(entry, &mut items, &mut seen); }
    for entry in task_entries() { push(entry, &mut items, &mut seen); }
    unsafe {
        for (name, start, command) in enumerate_services() {
            push(service_entry(name, command, start == 4), &mut items, &mut seen);
        }
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())
        .then(a.source().cmp(&b.source()))
        .then(a.key().cmp(&b.key())));
    items
}

unsafe fn write_reg_binary(root: isize, sub: &str, name: &str, value: &[u8]) -> Result<(), String> {
    let path = to_wide(sub);
    let mut key = 0isize;
    if RegOpenKeyExW(root, path.as_ptr(), 0, KEY_WRITE, &mut key) != 0 {
        if RegCreateKeyExW(root, path.as_ptr(), 0, ptr::null(), 0, KEY_WRITE,
            ptr::null_mut(), &mut key, ptr::null_mut()) != 0 {
            return Err("Khong mo duoc kho cau hinh".to_string());
        }
    }
    let wide_name = to_wide(name);
    let code = RegSetValueExW(key, wide_name.as_ptr(), 0, REG_BINARY,
        value.as_ptr(), value.len() as u32);
    RegCloseKey(key);
    if code == 0 { Ok(()) } else { Err(format!("RegSetValueExW = {}", code)) }
}

/// Windows lưu cờ bật/tắt của từng mục trong StartupApproved. Byte đầu lẻ = đang tắt.
unsafe fn clear_approved(loc: RunLocation, name: &str) -> Result<(), String> {
    let Some(key) = loc.approved_key() else { return Ok(()); };
    let Some(mut bytes) = read_reg_binary(HKCU, key, name) else { return Ok(()); };
    if bytes.is_empty() || bytes[0] & 1 == 0 { return Ok(()); }
    bytes[0] = 2;
    write_reg_binary(HKCU, key, name, &bytes)
}

unsafe fn clear_folder_approved(file: &str) -> Result<(), String> {
    let Some(mut bytes) = read_reg_binary(HKCU, APPROVED_FOLDER, file) else { return Ok(()); };
    if bytes.is_empty() || bytes[0] & 1 == 0 { return Ok(()); }
    bytes[0] = 2;
    write_reg_binary(HKCU, APPROVED_FOLDER, file, &bytes)
}

fn backfill_name(name: &str) -> String {
    if name.trim().is_empty() { "Startup item".to_string() } else { name.to_string() }
}

fn run_location(scope: Scope, wow64: bool, once: bool) -> RunLocation {
    RunLocation { scope, wow64, once }
}

fn set_run_enabled(name: &str, scope: Scope, wow64: bool, once: bool,
                   enabled: bool) -> Result<String, String> {
    let loc = run_location(scope, wow64, once);
    let name = backfill_name(name);
    let sub = loc.subkey();
    let backup = format!("{}:{}", loc.backup_prefix(), name);
    unsafe {
        if enabled {
            let saved = read_reg_string(HKCU, DISABLED_PATH, &backup);
            let current = read_reg_string(hive(scope), sub, &name);
            if current.is_none() {
                let command = saved.ok_or_else(|| {
                    format!("Không tìm thấy lệnh đã lưu của '{}'", name)
                })?;
                write_reg_string(hive(scope), sub, &name, &command)
                    .map_err(|error| explain(error, scope))?;
            }
            let _ = delete_reg_value(HKCU, DISABLED_PATH, &backup);
            clear_approved(loc, &name)?;
            Ok(format!("Đã bật lại '{}'", name))
        } else {
            let current = match read_reg_string(hive(scope), sub, &name) {
                Some(value) => value,
                None if read_reg_string(HKCU, DISABLED_PATH, &backup).is_some() => {
                    return Ok(format!("Mục '{}' đã tắt từ trước", name));
                }
                None => return Err(format!("Không tìm thấy mục '{}' trong Run", name)),
            };
            write_reg_string(HKCU, DISABLED_PATH, &backup, &current)?;
            if let Err(error) = delete_reg_value(hive(scope), sub, &name) {
                let _ = delete_reg_value(HKCU, DISABLED_PATH, &backup);
                return Err(explain(error, scope));
            }
            Ok(format!("Đã tắt '{}'", name))
        }
    }
}

fn safe_file_name(file: &str) -> bool {
    !file.is_empty() && file != "." && file != ".."
        && !file.contains('\\') && !file.contains('/') && !file.contains('\0')
}

fn set_folder_enabled(scope: Scope, file: &str, parked: bool,
                      enabled: bool) -> Result<String, String> {
    if !safe_file_name(file) { return Err("Tên tệp khởi động không hợp lệ".to_string()); }
    let active_dir = startup_folder(scope).ok_or_else(|| "Không xác định được thư mục Startup".to_string())?;
    let parked_dir = parked_folder(scope);
    if enabled {
        if !parked {
            if !active_dir.join(file).is_file() {
                return Err(format!("Không tìm thấy tệp '{}' trong Startup", file));
            }
            unsafe { clear_folder_approved(file)?; }
            return Ok(format!("Đã bật lại '{}'", file));
        }
        if !parked_dir.join(file).is_file() {
            return Err(format!("Không tìm thấy tệp '{}' đã cất", file));
        }
        std::fs::create_dir_all(&active_dir)
            .map_err(|error| format!("Không mở được thư mục Startup: {}", error))?;
        let target = active_dir.join(file);
        if target.exists() {
            return Err(format!("Đã có tệp '{}' trong thư mục Startup", file));
        }
        std::fs::rename(parked_dir.join(file), &target)
            .map_err(|error| format!("Không chuyển lại được tệp: {}", error))?;
        unsafe { clear_folder_approved(file)?; }
        Ok(format!("Đã bật lại '{}'", file))
    } else {
        if parked {
            return Ok(format!("Mục '{}' đã tắt từ trước", file));
        }
        let source = active_dir.join(file);
        if !source.is_file() {
            return Err(format!("Không tìm thấy tệp '{}' trong Startup", file));
        }
        std::fs::create_dir_all(&parked_dir)
            .map_err(|error| format!("Không tạo được kho tạm: {}", error))?;
        let target = parked_dir.join(file);
        if target.exists() {
            return Err(format!("Kho tạm đã có tệp '{}'", file));
        }
        std::fs::rename(&source, &target)
            .map_err(|error| format!("Không chuyển được tệp: {}", error))?;
        Ok(format!("Đã tắt '{}'", file))
    }
}

fn command_failed(output: &RunResult, tool: &str) -> Option<String> {
    if output.timed_out {
        return Some(format!("{} quá thời gian chờ", tool));
    }
    if output.exit_code == Some(0) { return None; }
    let text = format!("{} {}", output.stdout.trim(), output.stderr.trim()).trim().to_string();
    if text.contains("= 5") || text.contains("FAILED 5") || text.contains("Access is denied") {
        Some("Cần quyền quản trị (Admin) để thay đổi mục này".to_string())
    } else if text.is_empty() {
        Some(format!("{} trả mã {:?}", tool, output.exit_code))
    } else {
        Some(format!("{}: {}", tool, text))
    }
}

fn set_task_enabled(path: &str, name: &str, enabled: bool) -> Result<String, String> {
    let action = if enabled { "/enable" } else { "/disable" };
    let command = format!("schtasks /change /tn \"{}\" {}", path, action);
    let output = run_command(&command, 15000)?;
    if let Some(error) = command_failed(&output, "schtasks") { return Err(error); }
    let verb = if enabled { "Đã bật lại" } else { "Đã tắt" };
    Ok(format!("{} tác vụ '{}'", verb, name))
}

fn set_service_enabled(name: &str, command: &str, enabled: bool) -> Result<String, String> {
    let start = if enabled { "auto" } else { "disabled" };
    let line = format!("sc.exe config \"{}\" start= {}", name, start);
    let output = run_command(&line, 15000)?;
    if let Some(error) = command_failed(&output, "sc") { return Err(error); }
    let marker = format!("SVC:{}", name);
    unsafe {
        if enabled {
            let _ = delete_reg_value(HKCU, DISABLED_PATH, &marker);
        } else {
            let saved = if command.trim().is_empty() {
                format!("service:{}", name)
            } else {
                command.to_string()
            };
            if let Err(error) = write_reg_string(HKCU, DISABLED_PATH, &marker, &saved) {
                let _ = run_command(&format!("sc.exe config \"{}\" start= auto", name), 15000);
                return Err(error);
            }
        }
    }
    let verb = if enabled { "Đã bật lại" } else { "Đã tắt" };
    Ok(format!("{} dịch vụ '{}'", verb, name))
}

pub fn set_entry_enabled(entry: &StartupEntry, enabled: bool) -> Result<String, String> {
    match &entry.origin {
        Origin::Run { scope, wow64, once, name } =>
            set_run_enabled(name, *scope, *wow64, *once, enabled),
        Origin::Folder { scope, file, parked } =>
            set_folder_enabled(*scope, file, *parked, enabled),
        Origin::Task { path } => set_task_enabled(path, &entry.name, enabled),
        Origin::Service { name } => set_service_enabled(name, &entry.command, enabled),
    }
}

fn hive(scope: Scope) -> isize {
    match scope { Scope::User => HKCU, Scope::Machine => HKLM }
}

fn scope_label(scope: Scope) -> &'static str {
    match scope { Scope::User => "User", Scope::Machine => "Machine" }
}

fn reg_denied(scope: Scope) -> String {
    format!("Can quyen quan tri (Admin) de sua muc {}", scope_label(scope))
}

fn explain(error: String, scope: Scope) -> String {
    if error.contains("= 5") { reg_denied(scope) } else { error }
}

pub fn add_entry(name: &str, command: &str) -> Result<String, String> {
    add_entry_for(name, command, Scope::User)
}

/// Cập nhật đúng mục Run đã chọn, kể cả mục đang tắt hoặc đang ghi log.
pub fn update_run_entry_details(entry: &StartupEntry, new_name: &str, command: &str) -> Result<String, String> {
    let new_name = normalize_name(new_name);
    if new_name.is_empty() { return Err("Ten hien thi khong duoc de trong".to_string()); }
    if new_name.contains('\\') || new_name.contains('/') {
        return Err("Ten khong duoc chua dau gach cheo".to_string());
    }
    let command = command.trim();
    if command.is_empty() { return Err("Lenh chay khong duoc de trong".to_string()); }
    let Origin::Run { scope, wow64, once, name } = &entry.origin else {
        return Err("Chỉ có thể chỉnh sửa mục Run".to_string());
    };
    if is_self(name) {
        return Err("Mục StartupRust do công tắc 'Chạy cùng Windows' quản lý".to_string());
    }
    let loc = run_location(*scope, *wow64, *once);
    let old_backup = format!("{}:{}", loc.backup_prefix(), name);
    let new_backup = format!("{}:{}", loc.backup_prefix(), new_name);
    let renamed = !name.eq_ignore_ascii_case(&new_name);
    unsafe {
        if renamed && (read_reg_string(hive(*scope), loc.subkey(), &new_name).is_some()
            || read_reg_string(HKCU, DISABLED_PATH, &new_backup).is_some()) {
            return Err(format!("Đã có mục '{}' trong cùng nguồn Run", new_name));
        }
        if read_reg_string(HKCU, DISABLED_PATH, &old_backup).is_some() {
            write_reg_string(HKCU, DISABLED_PATH, &new_backup, command)?;
            if renamed { delete_reg_value(HKCU, DISABLED_PATH, &old_backup)?; }
        } else if !*wow64 && !*once && log_enabled(name) {
            set_logged_command(&new_name, command)?;
            if renamed {
                let wrapper = format!("\"{}\" --log \"{}\"", runner_path(), new_name);
                write_reg_string(hive(*scope), loc.subkey(), &new_name, &wrapper)
                    .map_err(|error| explain(error, *scope))?;
                delete_reg_value(hive(*scope), loc.subkey(), name)
                    .map_err(|error| explain(error, *scope))?;
                let _ = clear_logged_command(name);
            }
        } else {
            write_reg_string(hive(*scope), loc.subkey(), &new_name, command)
                .map_err(|error| explain(error, *scope))?;
            if renamed {
                delete_reg_value(hive(*scope), loc.subkey(), name)
                    .map_err(|error| explain(error, *scope))?;
            }
        }
    }
    Ok(format!("Đã cập nhật '{}'", new_name))
}

pub fn update_run_entry_at(entry: &StartupEntry, command: &str) -> Result<String, String> {
    update_run_entry_details(entry, &entry.name, command)
}

/// API tiện dụng cho vị trí Run 64-bit thông thường.
pub fn update_run_entry(name: &str, scope: Scope, command: &str) -> Result<String, String> {
    let entry = list_all_entry_sources().into_iter()
        .find(|entry| matches!(&entry.origin, Origin::Run {
            scope: item_scope, wow64: false, once: false, name: item_name
        } if *item_scope == scope && item_name.eq_ignore_ascii_case(name)))
        .ok_or_else(|| format!("Không tìm thấy mục '{}' trong Run", name))?;
    update_run_entry_at(&entry, command)
}

pub fn add_entry_for(name: &str, command: &str, scope: Scope) -> Result<String, String> {
    let name = normalize_name(name);
    if name.contains('\\') || name.contains('/') {
        return Err("Ten khong duoc chua dau gach cheo".to_string());
    }
    let command = command.trim();
    if command.is_empty() { return Err("Lenh chay khong duoc de trong".to_string()); }
    unsafe {
        let path = to_wide(RUN_PATH);
        let root = hive(scope);
        let mut key = 0isize;
        let opened = RegOpenKeyExW(root, path.as_ptr(), 0, KEY_WRITE, &mut key);
        if opened != 0 {
            if opened == 5 { return Err(reg_denied(scope)); }
            if RegCreateKeyExW(root, path.as_ptr(), 0, ptr::null(), 0, KEY_WRITE,
                ptr::null_mut(), &mut key, ptr::null_mut()) != 0 {
                return Err(format!("Khong mo duoc {} Run", scope_label(scope)));
            }
        }
        let wide_name = to_wide(&name);
        let wide_command = to_wide(command);
        let bytes = wide_command.len() * 2;
        let code = RegSetValueExW(key, wide_name.as_ptr(), 0, REG_SZ,
            wide_command.as_ptr() as *const u8, bytes as u32);
        RegCloseKey(key);
        if code != 0 { return Err(explain(format!("RegSetValueExW = {}", code), scope)); }
    }
    if scope == Scope::User {
        Ok(format!("Da them {} vao Startup", name))
    } else {
        Ok(format!("Da them {} vao Startup (Machine)", name))
    }
}

pub fn remove_entry(name: &str, scope: Scope) -> Result<String, String> {
    unsafe {
        let path = to_wide(RUN_PATH);
        let mut key = 0isize;
        let opened = RegOpenKeyExW(hive(scope), path.as_ptr(), 0, KEY_WRITE, &mut key);
        if opened != 0 { return Err(explain(format!("RegOpenKeyExW = {}", opened), scope)); }
        let wide = to_wide(name);
        let code = RegDeleteValueW(key, wide.as_ptr());
        RegCloseKey(key);
        if code != ERROR_SUCCESS as i32 {
            return Err(explain(format!("RegDeleteValueW = {}", code), scope));
        }
    }
    Ok(format!("Da go {} khoi Startup", name))
}

fn encode_disabled_name(name: &str, scope: Scope) -> String {
    format!("{}:{}", if scope == Scope::User { "U" } else { "M" }, name)
}

unsafe fn read_reg_string(root: isize, sub: &str, name: &str) -> Option<String> {
    let path = to_wide(sub);
    let mut key = 0isize;
    if RegOpenKeyExW(root, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return None; }
    let wide_name = to_wide(name);
    let mut kind = 0u32;
    let mut len = 0u32;
    let probe = RegQueryValueExW(key, wide_name.as_ptr(), ptr::null_mut(), &mut kind,
        ptr::null_mut(), &mut len);
    if probe != 0 || (kind != REG_SZ && kind != REG_EXPAND_SZ) || len == 0 {
        RegCloseKey(key);
        return None;
    }
    let mut bytes = vec![0u8; len as usize];
    let code = RegQueryValueExW(key, wide_name.as_ptr(), ptr::null_mut(), &mut kind,
        bytes.as_mut_ptr(), &mut len);
    RegCloseKey(key);
    if code != 0 { return None; }
    let units: Vec<u16> = bytes[..(len as usize).min(bytes.len())]
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let mut text = from_wide(&units);
    while text.ends_with('\0') { text.pop(); }
    Some(text)
}

unsafe fn write_reg_string(root: isize, sub: &str, name: &str, value: &str) -> Result<(), String> {
    let path = to_wide(sub);
    let mut key = 0isize;
    if RegOpenKeyExW(root, path.as_ptr(), 0, KEY_WRITE, &mut key) != 0 {
        if RegCreateKeyExW(root, path.as_ptr(), 0, ptr::null(), 0, KEY_WRITE,
            ptr::null_mut(), &mut key, ptr::null_mut()) != 0 {
            return Err("Khong mo duoc kho cau hinh".to_string());
        }
    }
    let wide_name = to_wide(name);
    let wide_value = to_wide(value);
    let code = RegSetValueExW(key, wide_name.as_ptr(), 0, REG_SZ,
        wide_value.as_ptr() as *const u8, (wide_value.len() * 2) as u32);
    RegCloseKey(key);
    if code == 0 { Ok(()) } else { Err(format!("RegSetValueExW = {}", code)) }
}

unsafe fn delete_reg_value(root: isize, sub: &str, name: &str) -> Result<(), String> {
    let path = to_wide(sub);
    let mut key = 0isize;
    let opened = RegOpenKeyExW(root, path.as_ptr(), 0, KEY_WRITE, &mut key);
    if opened != 0 { return Err(format!("RegOpenKeyExW = {}", opened)); }
    let wide = to_wide(name);
    let code = RegDeleteValueW(key, wide.as_ptr());
    RegCloseKey(key);
    if code == ERROR_SUCCESS as i32 { Ok(()) } else { Err(format!("RegDeleteValueW = {}", code)) }
}

pub fn disabled_entries() -> Vec<StartupEntry> {
    let mut result = Vec::new();
    unsafe {
        let path = to_wide(DISABLED_PATH);
        let mut key = 0isize;
        if RegOpenKeyExW(HKCU, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return result; }
        let mut index = 0u32;
        loop {
            let mut raw_name = [0u16; 256];
            let mut name_len = raw_name.len() as u32;
            let mut kind = 0u32;
            let mut raw_data = [0u8; 8192];
            let mut data_len = raw_data.len() as u32;
            let code = RegEnumValueW(key, index, raw_name.as_mut_ptr(), &mut name_len,
                ptr::null_mut(), &mut kind, raw_data.as_mut_ptr(), &mut data_len);
            if code == ERROR_NO_MORE_ITEMS as i32 { break; }
            index += 1;
            if code != 0 || (kind != REG_SZ && kind != REG_EXPAND_SZ) { continue; }
            let raw = from_wide(&raw_name[..(name_len as usize).min(raw_name.len())]);
            let Some(origin) = parse_disabled_origin(&raw) else { continue; };
            let (name, scope) = match &origin {
                Origin::Run { name, scope, .. } => (name.clone(), *scope),
                Origin::Service { name } => (name.clone(), Scope::Machine),
                _ => continue,
            };
            let units: Vec<u16> = raw_data[..(data_len as usize).min(raw_data.len())]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            let mut command = from_wide(&units);
            while command.ends_with('\0') { command.pop(); }
            if command.is_empty() { continue; }
            let builtin = matches!(origin, Origin::Run { scope: Scope::User, wow64: false, once: false, .. }) && is_self(&name);
            result.push(StartupEntry { name, command, scope, builtin, origin, disabled: true });
        }
        RegCloseKey(key);
    }
    result.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    result
}

pub fn is_disabled(name: &str, scope: Scope) -> bool {
    let key = encode_disabled_name(name, scope);
    unsafe { read_reg_string(HKCU, DISABLED_PATH, &key).is_some() }
}

pub fn list_visible_entries() -> Vec<StartupEntry> {
    list_all_entry_sources().into_iter()
        .filter(|entry| !entry.disabled)
        .collect()
}

pub fn list_all_entries() -> Vec<StartupEntry> {
    list_all_entry_sources()
}

pub fn disable_entry(name: &str, scope: Scope) -> Result<String, String> {
    let entry = unsafe { read_run_location(run_location(scope, false, false)) }.into_iter()
        .find(|item| item.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| "Khong tim thay muc can tat".to_string())?;
    set_entry_enabled(&entry, false)
}

pub fn enable_entry(name: &str, scope: Scope) -> Result<String, String> {
    let key = encode_disabled_name(name, scope);
    let command = unsafe { read_reg_string(HKCU, DISABLED_PATH, &key) }
        .ok_or_else(|| "Khong tim thay cau hinh da tat".to_string())?;
    set_run_enabled(name, scope, false, false, true)?;
    let _ = command;
    Ok(format!("Da bat lai {}", name))
}

pub fn enable_all() -> Result<String, String> {
    let disabled: Vec<StartupEntry> = disabled_entries().into_iter()
        .filter(|entry| entry.is_run())
        .collect();
    if disabled.is_empty() { return Ok("Khong co muc nao dang tat".to_string()); }
    let mut done = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for entry in disabled {
        match set_entry_enabled(&entry, true) {
            Ok(_) => done += 1,
            Err(error) => errors.push(format!("{}: {}", entry.name, error)),
        }
    }
    if errors.is_empty() {
        Ok(format!("Da bat lai {} muc", done))
    } else {
        Ok(format!("Da bat {} muc, {} loi ({})", done, errors.len(), errors.join("; ")))
    }
}

pub fn setting_get(name: &str) -> Option<u32> {
    unsafe {
        let path = to_wide(&settings_path());
        let mut key = 0isize;
        if RegOpenKeyExW(HKCU, path.as_ptr(), 0, KEY_READ, &mut key) != 0 { return None; }
        let wide = to_wide(name);
        let mut value = 0u32;
        let mut size = 4u32;
        let mut kind = 0u32;
        let code = RegQueryValueExW(key, wide.as_ptr(), ptr::null_mut(), &mut kind,
            &mut value as *mut u32 as *mut u8, &mut size);
        RegCloseKey(key);
        if code == 0 && kind == REG_DWORD { Some(value) } else { None }
    }
}

pub fn setting_set(name: &str, value: u32) -> Result<(), String> {
    unsafe {
        let path = to_wide(&settings_path());
        let mut key = 0isize;
        if RegOpenKeyExW(HKCU, path.as_ptr(), 0, KEY_WRITE, &mut key) != 0 {
            if RegCreateKeyExW(HKCU, path.as_ptr(), 0, ptr::null(), 0, KEY_WRITE,
                ptr::null_mut(), &mut key, ptr::null_mut()) != 0 {
                return Err("Khong mo duoc kho cai dat".to_string());
            }
        }
        let wide = to_wide(name);
        let code = RegSetValueExW(key, wide.as_ptr(), 0, REG_DWORD,
            &value as *const u32 as *const u8, 4);
        RegCloseKey(key);
        if code == 0 { Ok(()) } else { Err(format!("RegSetValueExW = {}", code)) }
    }
}

pub fn setting_delete(name: &str) -> Result<(), String> {
    unsafe {
        let path = to_wide(&settings_path());
        let mut key = 0isize;
        if RegOpenKeyExW(HKCU, path.as_ptr(), 0, KEY_WRITE, &mut key) != 0 {
            return Err("Khong mo duoc kho cai dat".to_string());
        }
        let wide = to_wide(name);
        let code = RegDeleteValueW(key, wide.as_ptr());
        RegCloseKey(key);
        if code == 0 { Ok(()) } else { Err(format!("RegDeleteValueW = {}", code)) }
    }
}

pub const SMB_CONFIG_VALUE: &str = "SmbConfigJson";

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum RetryUnit { Minute, Hour }

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SmbItem {
    pub id: String,
    pub enabled: bool,
    pub local: String,
    pub remote: String,
    pub user: String,
    pub pass: String,
    pub persist: bool,
    pub autorun: bool,
    pub retry_count: u32,
    pub retry_interval: u32,
    pub retry_unit: RetryUnit,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SmbConfigFile {
    version: u32,
    items: Vec<SmbItem>,
}

pub fn smb_to_json(items: &[SmbItem]) -> String {
    let config = SmbConfigFile { version: 1, items: items.to_vec() };
    serde_json::to_string(&config).unwrap_or_else(|_| "{\"version\":1,\"items\":[]}".to_string())
}

pub fn smb_from_json(json: &str) -> Result<Vec<SmbItem>, String> {
    let config: SmbConfigFile = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(config.items)
}

pub fn smb_load() -> Vec<SmbItem> {
    match unsafe { read_reg_string(HKCU, &settings_path(), SMB_CONFIG_VALUE) } {
        Some(json) => smb_from_json(&json).unwrap_or_default(),
        None => Vec::new(),
    }
}

pub fn smb_save(items: &[SmbItem]) -> Result<(), String> {
    unsafe { write_reg_string(HKCU, &settings_path(), SMB_CONFIG_VALUE, &smb_to_json(items)) }
}

pub fn smb_entry_name(id: &str) -> String {
    format!("StartupRustSmb-{}", id.replace('\\', "_").replace('/', "_"))
}

pub fn smb_sync_autorun(items: &[SmbItem]) -> Result<(), String> {
    let wanted: Vec<String> = items.iter().filter(|i| i.autorun && i.enabled).map(|i| smb_entry_name(&i.id)).collect();
    let existing: Vec<String> = list_entries().into_iter().map(|e| e.name).collect();
    for name in &wanted {
        if !existing.contains(name) {
            let id = name.trim_start_matches("StartupRustSmb-");
            let command = format!("\"{}\" --mount {}", runner_path(), id);
            add_entry_for(name, &command, Scope::User)?;
        }
    }
    for name in existing.iter().filter(|n| n.starts_with("StartupRustSmb-")) {
        if !wanted.contains(name) {
            remove_entry(name, Scope::User)?;
        }
    }
    Ok(())
}

pub fn smb_mount(item: &SmbItem) -> Result<(), String> {
    use windows::Win32::Foundation::NO_ERROR;
    use windows::Win32::NetworkManagement::WNet::{
        WNetAddConnection2W, WNetCancelConnection2W, NETRESOURCEW, NET_CONNECT_FLAGS,
        RESOURCETYPE_DISK, CONNECT_UPDATE_PROFILE,
    };
    let mut local_wide = to_wide(&item.local);
    let mut remote_wide = to_wide(&item.remote);
    let user_wide = to_wide(&item.user);
    let pass_wide = to_wide(&item.pass);
    let resource = NETRESOURCEW {
        dwType: RESOURCETYPE_DISK,
        lpLocalName: windows::core::PWSTR(local_wide.as_mut_ptr()),
        lpRemoteName: windows::core::PWSTR(remote_wide.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        let _ = WNetCancelConnection2W(
            windows::core::PCWSTR(local_wide.as_ptr()),
            NET_CONNECT_FLAGS(0), true,
        );
        let flags = if item.persist { CONNECT_UPDATE_PROFILE } else { NET_CONNECT_FLAGS(0) };
        let code = WNetAddConnection2W(
            &resource,
            windows::core::PCWSTR(pass_wide.as_ptr()),
            windows::core::PCWSTR(user_wide.as_ptr()),
            flags,
        );
        if code == NO_ERROR { Ok(()) } else { Err(format!("{}", wnet_error_text(code.0 as i32))) }
    }
}

pub fn wnet_error_text(code: i32) -> String {
    let text = match code {
        0 => "thành công",
        5 => "máy chủ từ chối quyền truy cập (chạy app bằng quyền phù hợp hoặc kiểm tra chia sẻ)",
        53 => "không tìm thấy đường dẫn mạng (sai IP/tên máy hoặc máy chủ tắt)",
        67 => "tên chia sẻ không tồn tại trên máy chủ",
        86 => "sai mật khẩu",
        1219 => "máy đang có kết nối tới máy chủ này bằng tài khoản khác — hãy ngắt kết nối cũ trước",
        1326 => "sai tài khoản hoặc mật khẩu (đăng nhập thất bại)",
        1311 => "không có máy chủ đăng nhập nào trong mạng",
        1200 => "tên đường dẫn mạng không hợp lệ (kiểm tra lại \\\\máy\\share)",
        _ => "mã lỗi Windows",
    };
    format!("{} (mã {})", text, code)
}

/// Chạy tiến trình trong phiên của người dùng đang đăng nhập (không elevated).
/// Cần thiết vì ổ đĩa map từ tiến trình elevated KHÔNG hiện trong Explorer.
pub fn run_in_user_session(exe: &str, args: &str, timeout_ms: u32) -> Result<u32, String> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ALL_ACCESS,
        TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        CreateProcessWithTokenW, GetExitCodeProcess, OpenProcess, OpenProcessToken,
        WaitForSingleObject, CREATE_NO_WINDOW, LOGON_WITH_PROFILE, PROCESS_INFORMATION,
        PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
    };
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map_err(|e| format!("CreateToolhelp32Snapshot: {}", e))?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut pid = 0u32;
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let raw = from_wide(&entry.szExeFile);
                let name = raw.split('\0').next().unwrap_or("");
                if name.eq_ignore_ascii_case("explorer.exe") {
                    pid = entry.th32ProcessID;
                    break;
                }
                if Process32NextW(snapshot, &mut entry).is_err() { break; }
            }
        }
        let _ = CloseHandle(snapshot);
        if pid == 0 { return Err("Không tìm thấy explorer.exe của phiên người dùng".to_string()); }

        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .map_err(|e| format!("OpenProcess: {}", e))?;
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_QUERY, &mut token)
            .map_err(|e| format!("OpenProcessToken: {}", e))?;
        let mut primary = HANDLE::default();
        DuplicateTokenEx(token, TOKEN_ALL_ACCESS, None, SecurityImpersonation, TokenPrimary, &mut primary)
            .map_err(|e| format!("DuplicateTokenEx: {}", e))?;

        let si = STARTUPINFOW { cb: std::mem::size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut pi = PROCESS_INFORMATION::default();
        let exe_wide = to_wide(exe);
        // lpCommandLine phải chứa cả argv[0], nếu không runner sẽ đọc args lệch 1 vị trí.
        let mut cmd_wide = to_wide(&format!("\"{}\" {}", exe, args));
        let started = CreateProcessWithTokenW(
            primary, LOGON_WITH_PROFILE,
            PCWSTR(exe_wide.as_ptr()), Some(PWSTR(cmd_wide.as_mut_ptr())),
            CREATE_NO_WINDOW, None, PCWSTR::null(), &si, &mut pi,
        );
        if let Err(error) = started {
            let _ = CloseHandle(primary);
            let _ = CloseHandle(token);
            let _ = CloseHandle(process);
            return Err(format!("CreateProcessWithTokenW: {}", error));
        }
        let wait = WaitForSingleObject(pi.hProcess, timeout_ms);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(pi.hProcess, &mut code);
        let _ = CloseHandle(pi.hThread);
        let _ = CloseHandle(pi.hProcess);
        let _ = CloseHandle(primary);
        let _ = CloseHandle(token);
        let _ = CloseHandle(process);
        if wait.0 == 0x0000_0102 {
            return Err("Quá thời gian chờ tiến trình mount".to_string());
        }
        Ok(code)
    }
}

pub fn is_elevated() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = windows::Win32::Foundation::HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token, TokenElevation,
            Some(&mut elevation as *mut _ as *mut core::ffi::c_void),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut size,
        ).is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

/// Mount cho GUI: nếu app đang elevated thì nhờ runner (chạy trong phiên user)
/// để ổ đĩa hiện trong Explorer; nếu không thì mount ngay trong tiến trình.
pub fn smb_mount_for_ui(item: &SmbItem) -> Result<(), String> {
    if !is_elevated() {
        return smb_mount(item);
    }
    let runner = runner_path();
    if !std::path::Path::new(&runner).exists() {
        return Err(format!("Không thấy {} — hãy build cả startup-runner", runner));
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis()).unwrap_or(0);
    let report = std::env::temp_dir().join(format!("startup-smb-{}.txt", stamp));
    let _ = std::fs::remove_file(&report);
    let args = format!("--mount \"{}\" --once --report \"{}\"", item.id, report.display());
    let code = run_in_user_session(&runner, &args, 60_000)?;
    let text = std::fs::read_to_string(&report).unwrap_or_default();
    let _ = std::fs::remove_file(&report);
    let trimmed = text.trim();
    if trimmed.starts_with("OK") {
        Ok(())
    } else if trimmed.is_empty() {
        Err(format!("Runner trả mã {} nhưng không ghi báo cáo", code))
    } else {
        Err(trimmed.to_string())
    }
}

pub fn smb_mount_with_retry(item: &SmbItem) -> Result<(), String> {
    let mut last = String::new();
    let attempts = item.retry_count.max(1);
    for n in 0..attempts {
        match smb_mount(item) {
            Ok(()) => return Ok(()),
            Err(e) => last = e,
        }
        if n + 1 < attempts {
            let secs = item.retry_interval.max(1) * if item.retry_unit == RetryUnit::Hour { 3600 } else { 60 };
            std::thread::sleep(std::time::Duration::from_secs(secs as u64));
        }
    }
    Err(last)
}

pub fn sync_self(exe: &str, autorun: bool, minimized: bool) -> Option<String> {
    let exists = list_entries().iter().any(|item| is_self(&item.name));
    if autorun && minimized {
        let _ = enable_entry(SELF_NAME, Scope::User);
        match add_entry(SELF_NAME, &self_command(exe, minimized)) {
            Ok(_) => Some(log_line("SYS", "Tu them StartupRust vao Startup")),
            Err(error) => Some(log_line("ERR", &format!("Khong them duoc: {}", error))),
        }
    } else if exists {
        match remove_entry(SELF_NAME, Scope::User) {
            Ok(_) => Some(log_line("SYS", "Da go StartupRust khoi Startup")),
            Err(error) => Some(log_line("ERR", &format!("Khong go duoc: {}", error))),
        }
    } else {
        None
    }
}

pub fn copy_to_clipboard(text: &str) -> bool {
    unsafe {
        let wide = to_wide(text);
        let handle = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        if handle == 0 { return false; }
        let target = GlobalLock(handle) as *mut u16;
        if target.is_null() { GlobalFree(handle); return false; }
        ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
        GlobalUnlock(handle);
        if OpenClipboard(0) == 0 { GlobalFree(handle); return false; }
        EmptyClipboard();
        let ok = SetClipboardData(CF_UNICODETEXT, handle) != 0;
        CloseClipboard();
        if !ok { GlobalFree(handle); }
        ok
    }
}
pub fn read_clipboard() -> Option<String> {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 { return None; }
        if OpenClipboard(0) == 0 { return None; }
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle == 0 { CloseClipboard(); return None; }
        let pointer = GlobalLock(handle) as *const u16;
        if pointer.is_null() { CloseClipboard(); return None; }
        let mut length = 0usize;
        while length < 32_768 && *pointer.add(length) != 0 { length += 1; }
        let text = if length == 0 { String::new() } else {
            String::from_utf16_lossy(std::slice::from_raw_parts(pointer, length))
        };
        GlobalUnlock(handle);
        CloseClipboard();
        if text.is_empty() { None } else { Some(text) }
    }
}


#[derive(Clone, Debug)]
pub struct RunResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub elapsed_ms: u64,
}

unsafe fn drain(handle: isize) -> String {
    let mut buffer = [0u8; 4096];
    let mut collected: Vec<u8> = Vec::new();
    loop {
        let mut count = 0u32;
        if ReadFile(handle, buffer.as_mut_ptr(), buffer.len() as u32, &mut count, ptr::null_mut()) == 0 || count == 0 { break; }
        collected.extend_from_slice(&buffer[..count as usize]);
        if collected.len() > 65536 { break; }
    }
    CloseHandle(handle);
    String::from_utf8_lossy(&collected).into_owned()
}

pub fn run_command(command: &str, timeout_ms: u32) -> Result<RunResult, String> {
    if command.trim().is_empty() { return Err("Lenh chay khong duoc de trong".to_string()); }
    unsafe {
        let attributes = SecurityAttributes {
            length: std::mem::size_of::<SecurityAttributes>() as u32,
            descriptor: ptr::null_mut(),
            inherit: 1,
        };
        let (mut out_read, mut out_write, mut err_read, mut err_write) = (0isize, 0isize, 0isize, 0isize);
        if CreatePipe(&mut out_read, &mut out_write, &attributes, 0) == 0 {
            return Err(format!("CreatePipe stdout = {}", GetLastError()));
        }
        if CreatePipe(&mut err_read, &mut err_write, &attributes, 0) == 0 {
            CloseHandle(out_read); CloseHandle(out_write);
            return Err(format!("CreatePipe stderr = {}", GetLastError()));
        }
        SetHandleInformation(out_read, HANDLE_FLAG_INHERIT, 0);
        SetHandleInformation(err_read, HANDLE_FLAG_INHERIT, 0);
        let mut startup: StartupInfo = std::mem::zeroed();
        startup.cb = std::mem::size_of::<StartupInfo>() as u32;
        startup.flags = STARTF_USESTDHANDLES;
        startup.stdout_handle = out_write;
        startup.stderr_handle = err_write;
        let mut process: ProcessInfo = std::mem::zeroed();
        let mut wide = to_wide(command);
        let created = CreateProcessW(ptr::null(), wide.as_mut_ptr(), ptr::null(),
            ptr::null(), 1, CREATE_NO_WINDOW, ptr::null(), ptr::null(), &startup, &mut process);
        CloseHandle(out_write);
        CloseHandle(err_write);
        if created == 0 {
            CloseHandle(out_read); CloseHandle(err_read);
            return Err(format!("CreateProcessW = {}", GetLastError()));
        }
        CloseHandle(process.thread);
        let stdout_thread = thread::spawn(move || drain(out_read));
        let stderr_thread = thread::spawn(move || drain(err_read));
        let started = Instant::now();
        let wait = WaitForSingleObject(process.process, timeout_ms);
        let timed_out = wait == WAIT_TIMEOUT;
        if timed_out {
            TerminateProcess(process.process, 1);
            WaitForSingleObject(process.process, 1000);
        } else if wait != WAIT_OBJECT_0 {
            return Err(format!("WaitForSingleObject = {}", wait));
        }
        let mut raw_code = 0u32;
        GetExitCodeProcess(process.process, &mut raw_code);
        CloseHandle(process.process);
        Ok(RunResult {
            exit_code: Some(raw_code as i32),
            stdout: stdout_thread.join().unwrap_or_default(),
            stderr: stderr_thread.join().unwrap_or_default(),
            timed_out,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}


#[derive(Clone, Debug)]
pub struct LaunchResult {
    pub running: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub elapsed_ms: u64,
}

/// Khoi chay lenh va cho toi da wait_ms. Neu tien trinh con chay thi tra ve
/// running = true va KHONG ket thuc no (khac voi run_command).
pub fn launch_command(command: &str, wait_ms: u32) -> Result<LaunchResult, String> {
    if command.trim().is_empty() { return Err("Lenh chay khong duoc de trong".to_string()); }
    unsafe {
        let attributes = SecurityAttributes {
            length: std::mem::size_of::<SecurityAttributes>() as u32,
            descriptor: ptr::null_mut(),
            inherit: 1,
        };
        let (mut out_read, mut out_write, mut err_read, mut err_write) = (0isize, 0isize, 0isize, 0isize);
        if CreatePipe(&mut out_read, &mut out_write, &attributes, 0) == 0 {
            return Err(format!("CreatePipe stdout = {}", GetLastError()));
        }
        if CreatePipe(&mut err_read, &mut err_write, &attributes, 0) == 0 {
            CloseHandle(out_read); CloseHandle(out_write);
            return Err(format!("CreatePipe stderr = {}", GetLastError()));
        }
        SetHandleInformation(out_read, HANDLE_FLAG_INHERIT, 0);
        SetHandleInformation(err_read, HANDLE_FLAG_INHERIT, 0);
        let mut startup: StartupInfo = std::mem::zeroed();
        startup.cb = std::mem::size_of::<StartupInfo>() as u32;
        startup.flags = STARTF_USESTDHANDLES;
        startup.stdout_handle = out_write;
        startup.stderr_handle = err_write;
        let mut process: ProcessInfo = std::mem::zeroed();
        let mut wide = to_wide(command);
        let created = CreateProcessW(ptr::null(), wide.as_mut_ptr(), ptr::null(),
            ptr::null(), 1, CREATE_NO_WINDOW, ptr::null(), ptr::null(), &startup, &mut process);
        CloseHandle(out_write);
        CloseHandle(err_write);
        if created == 0 {
            CloseHandle(out_read); CloseHandle(err_read);
            return Err(format!("CreateProcessW = {}", GetLastError()));
        }
        CloseHandle(process.thread);
        let stdout_thread = thread::spawn(move || drain(out_read));
        let _stderr_thread = thread::spawn(move || drain(err_read));
        let started = Instant::now();
        let wait = WaitForSingleObject(process.process, wait_ms);
        if wait == WAIT_TIMEOUT {
            CloseHandle(process.process);
            return Ok(LaunchResult { running: true, exit_code: None, stdout: String::new(),
                elapsed_ms: started.elapsed().as_millis() as u64 });
        }
        let mut raw_code = 0u32;
        GetExitCodeProcess(process.process, &mut raw_code);
        CloseHandle(process.process);
        Ok(LaunchResult {
            running: false,
            exit_code: Some(raw_code as i32),
            stdout: stdout_thread.join().unwrap_or_default(),
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}

// ---- Ghi log stdout/stderr cho mục khởi động ----

const LOGGED_PATH: &str = "Software\\StartupRust\\Logged";
const LOG_LIMIT: u64 = 512 * 1024;
const LOG_KEEP: usize = 256 * 1024;

pub fn now_full_string() -> String {
    unsafe {
        let mut time: SystemTime = std::mem::zeroed();
        GetLocalTime(&mut time);
        format!("{:02}/{:02}/{:04} {:02}:{:02}:{:02}", time.day, time.month, time.year,
            time.hour, time.minute, time.second)
    }
}

pub fn runner_path() -> String {
    std::env::current_exe().ok()
        .and_then(|path| path.parent().map(|dir| dir.join("startup-runner.exe")))
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "startup-runner.exe".to_string())
}

pub fn logs_root() -> std::path::PathBuf {
    let base = std::env::var("LOCALAPPDATA").ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("StartupRust").join("logs")
}

pub fn sanitize_log_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' { out.push(ch); }
        else if ch == ' ' || ch == '.' { out.push('_'); }
    }
    if out.is_empty() { "startup-item".to_string() } else { out }
}

pub fn log_file(name: &str) -> std::path::PathBuf {
    logs_root().join(format!("{}.log", sanitize_log_name(name)))
}

pub fn logged_command(name: &str) -> Option<String> {
    unsafe { read_reg_string(HKCU, LOGGED_PATH, name) }
}

pub fn log_enabled(name: &str) -> bool { logged_command(name).is_some() }

pub fn set_logged_command(name: &str, command: &str) -> Result<(), String> {
    unsafe { write_reg_string(HKCU, LOGGED_PATH, name, command) }
}

pub fn clear_logged_command(name: &str) -> Result<(), String> {
    unsafe { delete_reg_value(HKCU, LOGGED_PATH, name) }
}

pub fn expand_env(text: &str) -> String {
    unsafe {
        let source = to_wide(text);
        let needed = ExpandEnvironmentStringsW(source.as_ptr(), ptr::null_mut(), 0);
        if needed == 0 { return text.to_string(); }
        let mut buffer = vec![0u16; needed as usize];
        let written = ExpandEnvironmentStringsW(source.as_ptr(), buffer.as_mut_ptr(), needed);
        if written == 0 { return text.to_string(); }
        let end = buffer.iter().position(|unit| *unit == 0).unwrap_or(buffer.len());
        from_wide(&buffer[..end])
    }
}

pub fn enable_logging(name: &str, scope: Scope) -> Result<String, String> {
    enable_logging_with(name, scope, &runner_path())
}

/// Bật ghi log với runner chỉ định (test dùng đường dẫn runner trong target).
pub fn enable_logging_with(name: &str, scope: Scope, runner: &str) -> Result<String, String> {
    if is_self(name) {
        return Err("Mục StartupRust do công tắc 'Chạy cùng Windows' quản lý".to_string());
    }
    let original = unsafe { read_reg_string(hive(scope), RUN_PATH, name) }
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Không tìm thấy mục '{}' trong Run", name))?;
    if original.contains("startup-runner.exe") {
        return Err("Mục này đã bật ghi log".to_string());
    }
    if !std::path::Path::new(runner).exists() {
        return Err("Thiếu startup-runner.exe cạnh ứng dụng".to_string());
    }
    set_logged_command(name, &original)?;
    let command = format!("\"{}\" --log \"{}\"", runner, name);
    if let Err(error) = unsafe { write_reg_string(hive(scope), RUN_PATH, name, &command) } {
        let _ = clear_logged_command(name);
        return Err(explain(error, scope));
    }
    Ok(format!("Đã bật ghi log cho '{}'", name))
}

pub fn disable_logging(name: &str, scope: Scope) -> Result<String, String> {
    let original = logged_command(name).ok_or_else(|| "Mục này chưa bật ghi log".to_string())?;
    unsafe { write_reg_string(hive(scope), RUN_PATH, name, &original) }
        .map_err(|error| explain(error, scope))?;
    let _ = clear_logged_command(name);
    Ok(format!("Đã tắt ghi log cho '{}'", name))
}

pub fn log_tail(name: &str, max_lines: usize) -> Vec<String> {
    let path = log_file(name);
    let mut file = match std::fs::File::open(&path) { Ok(file) => file, Err(_) => return Vec::new() };
    let len = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let start = len.saturating_sub(64 * 1024);
    if start > 0 { let _ = std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(start)); }
    let mut bytes = Vec::new();
    let _ = std::io::Read::read_to_end(&mut file, &mut bytes);
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<String> = text.lines().map(|line| line.trim_end_matches('\r').to_string()).collect();
    if start > 0 && !lines.is_empty() { lines.remove(0); }
    if lines.len() > max_lines { lines.drain(0..lines.len() - max_lines); }
    lines
}

pub fn clear_runlog(name: &str) -> Result<(), String> {
    match std::fs::remove_file(log_file(name)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn open_log(name: &str) -> Result<(), String> {
    let path = log_file(name);
    if !path.exists() {
        if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
        std::fs::write(&path, b"").map_err(|error| error.to_string())?;
    }
    // App là GUI subsystem: truyền stdio NULL để CreateProcess không lỗi
    // "The request is not supported" khi handle console của tiến trình cha không hợp lệ.
    std::process::Command::new("notepad").arg(&path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ()).map_err(|error| error.to_string())
}

fn rotate_log(path: &std::path::Path) {
    let len = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    if len <= LOG_LIMIT { return; }
    let bytes = std::fs::read(path).unwrap_or_default();
    let start = bytes.len().saturating_sub(LOG_KEEP);
    let cut = bytes[start..].iter().position(|byte| *byte == b'\n')
        .map(|at| start + at + 1).unwrap_or(start);
    let mut out = Vec::with_capacity(bytes.len() - cut + 40);
    out.extend_from_slice("--- (đã cắt bớt log cũ) ---\n".as_bytes());
    out.extend_from_slice(&bytes[cut..]);
    let _ = std::fs::write(path, out);
}

pub fn run_logged(name: &str) -> Result<String, String> {
    let command = logged_command(name)
        .ok_or_else(|| format!("Không tìm thấy lệnh ghi log cho '{}'", name))?;
    let log_path = log_file(name);
    if let Some(dir) = log_path.parent() { let _ = std::fs::create_dir_all(dir); }
    rotate_log(&log_path);
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&log_path)
        .map_err(|error| format!("Không mở được log: {}", error))?;
    {
        use std::io::Write;
        let _ = writeln!(file, "===== {} =====", now_full_string());
        let _ = writeln!(file, "cmd: {}", command);
        let expanded = expand_env(&command);
        if expanded != command { let _ = writeln!(file, "run: {}", expanded); }
    }
    unsafe {
        use std::io::Write;
        use std::os::windows::io::AsRawHandle;
        let handle = file.as_raw_handle() as isize;
        SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        let stdin_file = std::fs::OpenOptions::new().read(true).open("NUL").ok();
        let stdin_handle = stdin_file.as_ref()
            .map(|file| file.as_raw_handle() as isize).unwrap_or(0);
        if stdin_handle != 0 { SetHandleInformation(stdin_handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT); }
        let mut startup: StartupInfo = std::mem::zeroed();
        startup.cb = std::mem::size_of::<StartupInfo>() as u32;
        startup.flags = STARTF_USESTDHANDLES;
        startup.stdin_handle = stdin_handle;
        startup.stdout_handle = handle;
        startup.stderr_handle = handle;
        let mut process: ProcessInfo = std::mem::zeroed();
        let mut wide = to_wide(&expand_env(&command));
        let created = CreateProcessW(ptr::null(), wide.as_mut_ptr(), ptr::null(),
            ptr::null(), 1, CREATE_NO_WINDOW, ptr::null(), ptr::null(), &startup, &mut process);
        if created == 0 {
            let code = GetLastError();
            let _ = writeln!(file, "--- không chạy được: CreateProcessW = {} ---\n", code);
            return Err(format!("CreateProcessW = {}", code));
        }
        CloseHandle(process.thread);
        let started = Instant::now();
        WaitForSingleObject(process.process, u32::MAX);
        let mut raw_code = 0u32;
        GetExitCodeProcess(process.process, &mut raw_code);
        CloseHandle(process.process);
        let _ = writeln!(file, "--- exit={} sau {:.1}s ---\n", raw_code as i32,
            started.elapsed().as_secs_f64());
        Ok(format!("exit={}", raw_code as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_handle_quotes_and_paths() {
        assert_eq!(suggest_name("\"C:/Tools/My Tool.exe\" /run"), "My Tool");
        assert_eq!(command_path("\"C:/Program Files/a.exe\" --flag"), "C:/Program Files/a.exe");
        assert_eq!(command_path("notepad.exe /a"), "notepad.exe");
        assert_eq!(command_path("C:/Program Files/Cloudflare WARP/Cloudflare WARP.exe --flag"), "C:/Program Files/Cloudflare WARP/Cloudflare WARP.exe");
        assert_eq!(normalize_name("  demo  "), "demo");
        assert!(is_self("STARTUPRUST"));
        assert_eq!(self_command("C:/App/s.exe", true), "\"C:/App/s.exe\" --minimized");
        assert!(log_line("SYS", "ok").ends_with("SYS ok"));
    }

    #[test]
    fn rejects_bad_entries() {
        assert!(add_entry("a/b", "notepad.exe").is_err());
        assert!(add_entry("demo", "   ").is_err());
        assert!(remove_entry("demo", Scope::Machine).is_err());
        assert!(run_command("  ", 1000).is_err());
    }
}
