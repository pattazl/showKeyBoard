//! macOS 系统工具实现：CoreGraphics / CoreFoundation / libproc。
//! 与 `windows.rs` 保持相同的对外接口，供 config / stats / ui / net 共用。
#![allow(dead_code)]
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI8, Ordering};
use std::time::{Duration, Instant};

use core_graphics::display::CGDisplay;
use cocoa::base::{id, nil};
use objc::{class, msg_send, sel, sel_impl};

pub type Rect = (i32, i32, i32, i32); // left, top, right, bottom

// ---------------- CoreFoundation / CoreGraphics FFI ----------------

type CFTypeRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFStringRef = *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: CFTypeRef);
    fn CFArrayGetCount(array: CFArrayRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: isize) -> CFTypeRef;
    fn CFDictionaryGetValue(dict: CFDictionaryRef, key: CFTypeRef) -> CFTypeRef;
    fn CFNumberGetValue(num: CFTypeRef, the_type: i32, value_ptr: *mut c_void) -> u8;
    fn CFStringCreateWithCString(alloc: CFTypeRef, c_str: *const i8, encoding: u32) -> CFStringRef;
    fn CFBooleanGetValue(b: CFTypeRef) -> u8;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> CFArrayRef;
    fn CGEventCreate(source: CFTypeRef) -> CFTypeRef;
    fn CGEventGetLocation(event: CFTypeRef) -> CGPoint;
    fn CGSessionCopyCurrentDictionary() -> CFDictionaryRef;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    static kCGWindowOwnerPID: CFStringRef;
    static kCGWindowLayer: CFStringRef;
}

// NSWorkspace / NSRunningApplication（读取前台应用）
#[link(name = "AppKit", kind = "framework")]
extern "C" {}

extern "C" {
    fn proc_pidpath(pid: i32, buffer: *mut c_void, buffersize: u32) -> i32;
}

const WINDOW_LIST_ON_SCREEN_ONLY: u32 = 1 << 0;
const WINDOW_LIST_EXCLUDE_DESKTOP: u32 = 1 << 4;
const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const CF_NUMBER_SINT64: i32 = 4;
/// kCGEventSourceStateCombinedSessionState
const EVENT_SOURCE_COMBINED: i32 = 0;
const FLAG_ALPHA_SHIFT: u64 = 0x0001_0000; // CapsLock
const FLAG_NUMERIC_PAD: u64 = 0x0020_0000; // NumLock（外接键盘）

// ---------------- 显示器 / 光标 ----------------

/// 显示器缩放系数（物理像素 / points）：Retina 屏为 2.0，普通屏 1.0。
/// 注意 CGDisplay::pixels_wide() 在部分系统版本上返回的仍是 points 尺寸，
/// 必须用 CGDisplayModeGetPixelWidth（真实帧缓冲像素）计算。
fn display_scale(d: &CGDisplay) -> f64 {
    let b = d.bounds();
    if b.size.width > 0.0 {
        if let Some(mode) = d.display_mode() {
            let pw = mode.pixel_width() as f64;
            if pw > 0.0 {
                let s = pw / b.size.width;
                if s > 0.0 {
                    return s;
                }
            }
        }
    }
    1.0
}

/// 枚举全部显示器（返回物理像素矩形，与 Windows GetMonitorInfo 一致；
/// CoreGraphics bounds 为 points，需乘以各屏 Retina 缩放系数）
pub fn monitors() -> Vec<Rect> {
    let mut list = Vec::new();
    if let Ok(ids) = CGDisplay::active_displays() {
        for id in ids {
            let d = CGDisplay::new(id);
            let b = d.bounds();
            if b.size.width <= 0.0 || b.size.height <= 0.0 {
                continue;
            }
            let s = display_scale(&d);
            list.push((
                (b.origin.x * s) as i32,
                (b.origin.y * s) as i32,
                ((b.origin.x + b.size.width) * s) as i32,
                ((b.origin.y + b.size.height) * s) as i32,
            ));
        }
    }
    if list.is_empty() {
        let d = CGDisplay::main();
        let b = d.bounds();
        let s = display_scale(&d);
        list.push((
            (b.origin.x * s) as i32,
            (b.origin.y * s) as i32,
            ((b.origin.x + b.size.width) * s) as i32,
            ((b.origin.y + b.size.height) * s) as i32,
        ));
    }
    list
}

/// points 坐标所在显示器的缩放系数（找不到时取主屏）
fn scale_at_point_pts(x: f64, y: f64) -> f64 {
    if let Ok(ids) = CGDisplay::active_displays() {
        for id in ids {
            let d = CGDisplay::new(id);
            let b = d.bounds();
            if x >= b.origin.x
                && x < b.origin.x + b.size.width
                && y >= b.origin.y
                && y < b.origin.y + b.size.height
            {
                return display_scale(&d);
            }
        }
    }
    display_scale(&CGDisplay::main())
}

pub fn virtual_screen() -> (i32, i32, i32, i32) {
    let m = monitors();
    (
        m.iter().map(|r| r.0).min().unwrap_or(0),
        m.iter().map(|r| r.1).min().unwrap_or(0),
        m.iter().map(|r| r.2).max().unwrap_or(1920),
        m.iter().map(|r| r.3).max().unwrap_or(1080),
    )
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let ev = CGEventCreate(std::ptr::null());
        if ev.is_null() {
            return None;
        }
        let p = CGEventGetLocation(ev);
        CFRelease(ev);
        // 返回物理像素坐标（与 monitors() 一致，供鼠标距离统计与 active_monitor 使用）
        let s = scale_at_point_pts(p.x, p.y);
        Some(((p.x * s) as i32, (p.y * s) as i32))
    }
}

/// macOS 没有"窗口句柄"概念；保留接口以兼容共用代码
pub fn foreground_hwnd() -> isize {
    0
}

/// 前台窗口所属进程 ID（0 表示无前台窗口）
///
/// 必须用 NSWorkspace.frontmostApplication：CGWindowListCopyWindowInfo 返回的
/// 第一个窗口在现代 macOS 上永远是控制中心（ControlCenter）的状态栏图层窗口
/// （layer=25，如 Wi-Fi / 电池 / 输入法图标），因此旧实现会把前台应用误判为
/// ControlCenter，连带 monitorProc 过滤与按应用统计一起出错。
pub fn foreground_pid() -> u32 {
    unsafe {
        let ws: id = msg_send![class!(NSWorkspace), sharedWorkspace];
        if ws != nil {
            let app: id = msg_send![ws, frontmostApplication];
            if app != nil {
                let pid: i32 = msg_send![app, processIdentifier];
                if pid > 0 {
                    return pid as u32;
                }
            }
        }
    }
    // 回退（NSWorkspace 不可用时）：取最前的普通应用窗口（layer=0），
    // 跳过控制中心 / 菜单栏等覆盖层窗口
    unsafe {
        let arr = CGWindowListCopyWindowInfo(
            WINDOW_LIST_ON_SCREEN_ONLY | WINDOW_LIST_EXCLUDE_DESKTOP,
            0,
        );
        if arr.is_null() {
            return 0;
        }
        let mut pid = 0u32;
        for i in 0..CFArrayGetCount(arr) {
            let dict = CFArrayGetValueAtIndex(arr, i);
            if dict.is_null() {
                continue;
            }
            let layer = cf_number_i64(dict, kCGWindowLayer);
            if layer != 0 {
                continue;
            }
            let n = cf_number_i64(dict, kCGWindowOwnerPID);
            if n > 0 {
                pid = n as u32;
                break;
            }
        }
        CFRelease(arr);
        pid
    }
}

/// 从窗口信息字典取整数属性
unsafe fn cf_number_i64(dict: CFDictionaryRef, key: CFStringRef) -> i64 {
    let val = CFDictionaryGetValue(dict, key);
    if val.is_null() {
        return 0;
    }
    let mut n: i64 = 0;
    if CFNumberGetValue(val, CF_NUMBER_SINT64, &mut n as *mut i64 as *mut c_void) != 0 {
        n
    } else {
        0
    }
}

/// 前台窗口所在屏幕（用光标位置判断，桌面 / 密码框等场景与 Windows 一致地退化为光标）
pub fn active_monitor(monitors: &[Rect]) -> usize {
    if let Some((x, y)) = cursor_pos() {
        for (i, (l, t, r, b)) in monitors.iter().enumerate() {
            if x >= *l && x < *r && y >= *t && y < *b {
                return i;
            }
        }
    }
    0
}

/// 进程可执行文件完整路径
pub fn process_path_by_pid(pid: u32) -> String {
    let mut buf = [0u8; 4096];
    let n = unsafe { proc_pidpath(pid as i32, buf.as_mut_ptr() as *mut c_void, buf.len() as u32) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf8_lossy(&buf[..n as usize]).to_string()
}

/// 前台窗口进程可执行文件完整路径（对应 AHK GetProcPath）
pub fn foreground_proc_path() -> String {
    let pid = foreground_pid();
    if pid == 0 {
        return "NotFoundActive".into();
    }
    let path = process_path_by_pid(pid);
    if path.is_empty() {
        format!("PID:{}", pid)
    } else {
        path
    }
}

/// 前台进程可执行文件名（如 `Safari`），供 monitorProc / activeWindowProc 匹配。
///
/// 每次按键都调用，因此按 pid 缓存上一次结果：同一前台应用连续输入时
/// 不再重复 proc_pidpath。仅缓存一条，前台切换即失效。
pub fn foreground_proc_name() -> String {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(u32, String)>> = Mutex::new(None);

    let pid = foreground_pid();
    if pid == 0 {
        return String::new();
    }
    {
        let guard = CACHE.lock().unwrap();
        if let Some((p, name)) = &*guard {
            if *p == pid {
                return name.clone();
            }
        }
    }
    let path = process_path_by_pid(pid);
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    *CACHE.lock().unwrap() = Some((pid, name.clone()));
    name
}

/// macOS 没有 ES_PASSWORD 样式，密码框检测不适用（hideInWinPwd 在 macOS 下不生效）
pub fn focus_is_password() -> bool {
    false
}

/// 系统是否锁定（CGSSessionScreenIsLocked）
pub fn system_locked() -> bool {
    unsafe {
        let dict = CGSessionCopyCurrentDictionary();
        if dict.is_null() {
            return false;
        }
        let key = CFStringCreateWithCString(
            std::ptr::null(),
            c"CGSSessionScreenIsLocked".as_ptr(),
            CF_STRING_ENCODING_UTF8,
        );
        let mut locked = false;
        if !key.is_null() {
            let val = CFDictionaryGetValue(dict, key);
            if !val.is_null() {
                locked = CFBooleanGetValue(val) != 0;
            }
            CFRelease(key);
        }
        CFRelease(dict);
        locked
    }
}

// ---------------- 时间 ----------------

pub fn now_string(minutes_only: bool) -> String {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        if minutes_only {
            format!(
                "{:04}{:02}{:02}{:02}{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday,
                tm.tm_hour,
                tm.tm_min
            )
        } else {
            format!(
                "{:04}{:02}{:02}{:02}{:02}{:02}",
                tm.tm_year + 1900,
                tm.tm_mon + 1,
                tm.tm_mday,
                tm.tm_hour,
                tm.tm_min,
                tm.tm_sec
            )
        }
    }
}

/// 距离下一个本地 0:00:05 的秒数（对应 AHK ShutDownLeft：DateDiff(明天0点, 现在) + 5 秒余量）
/// 注意：与 AHK 一致，无论当前几点都等到“下一个 0:00:05”，
/// 这样重启后新实例不会立刻再次触发（否则 0:00:05 附近会陷入重启循环）。
pub fn secs_until_next_restart() -> u64 {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        let passed = (tm.tm_hour as u64) * 3600 + (tm.tm_min as u64) * 60 + tm.tm_sec as u64;
        86400 - passed + 5
    }
}

/// 启动即把应用切换为 Accessory（NSApplicationActivationPolicyAccessory）：
/// 不在 Dock/任务栏显示程序图标（对应 Windows GUI 子系统无任务栏按钮的行为）。
/// 必须在创建任何窗口前调用；NSStatusItem 托盘图标不受激活策略影响。
/// 说明：提前调用 sharedApplication 创建的 NSApplication 会被后续 winit 复用，
/// 这是菜单栏应用的标准做法。
pub fn set_dock_hidden() {
    use std::os::raw::c_void;

    // objc_msgSend 是 variadic 转发函数（C: id objc_msgSend(id, SEL, ...)），
    // 按调用点的实际参数类型分别声明签名是标准做法（等价 objc crate 的 msg_send!），
    // 因此这里有意重复声明同一符号，豁免 clashing_extern_declarations 检查
    #[allow(clashing_extern_declarations)]
    extern "C" {
        fn objc_getClass(name: *const std::os::raw::c_char) -> *mut c_void;
        fn sel_registerName(name: *const std::os::raw::c_char) -> *const c_void;
        #[link_name = "objc_msgSend"]
        fn msg_send_shared(cls: *mut c_void, sel: *const c_void) -> *mut c_void;
        #[link_name = "objc_msgSend"]
        fn msg_send_set_policy(app: *mut c_void, sel: *const c_void, policy: i64);
    }

    unsafe {
        let cls = objc_getClass(b"NSApplication\0".as_ptr().cast());
        if cls.is_null() {
            return;
        }
        let app = msg_send_shared(cls, sel_registerName(b"sharedApplication\0".as_ptr().cast()));
        if app.is_null() {
            return;
        }
        // NSApplicationActivationPolicyRegular = 0, Accessory = 1, Prohibited = 2
        msg_send_set_policy(
            app,
            sel_registerName(b"setActivationPolicy:\0".as_ptr().cast()),
            1,
        );
    }
}

/// 取包含指定点（points，Quartz 顶部原点）的屏幕；找不到返回 nil。
unsafe fn screen_containing(x_pt: f64, y_pt: f64, screen_h: f64) -> id {
    let screens: id = msg_send![class!(NSScreen), screens];
    if screens == nil {
        return nil;
    }
    let count: usize = msg_send![screens, count];
    for i in 0..count {
        let s: id = msg_send![screens, objectAtIndex: i];
        let f: cocoa::foundation::NSRect = msg_send![s, frame];
        let top = screen_h - (f.origin.y + f.size.height);
        if x_pt >= f.origin.x
            && x_pt < f.origin.x + f.size.width
            && y_pt >= top
            && y_pt < top + f.size.height
        {
            return s;
        }
    }
    nil
}

/// 目标点（物理像素）所在屏幕的可视区域顶部偏移（物理像素，Quartz 顶部原点）。
/// 用于把浮窗 Y 统一成「菜单栏下方偏移」语义。
pub fn screen_visible_top_physical(probe_x: i32, probe_y: i32, scale: f64) -> i32 {
    if scale <= 0.0 {
        return 0;
    }
    let screen_h = CGDisplay::main().bounds().size.height;
    unsafe {
        let s = screen_containing(probe_x as f64 / scale, probe_y as f64 / scale, screen_h);
        if s == nil {
            return 0;
        }
        let vis: cocoa::foundation::NSRect = msg_send![s, visibleFrame];
        let vis_top = screen_h - (vis.origin.y + vis.size.height);
        (vis_top * scale).round() as i32
    }
}

/// 用 Quartz 顶部原点物理像素直接设置浮窗 frame（macOS 专用）。
///
/// 一次 `setFrame:display:` 同时提交位置与尺寸；origin 只按「目标高度」换算，
/// 不使用窗口当前 frame 高度（winit 的 set_outer_position 会用当前高度做 Y 翻转，
/// 尺寸变化时顶部会偏移）。
/// `y_from_visible_top = true` 时 y 表示「菜单栏下方可视区域顶部」的偏移
/// （ctrlY / activeAppShowY 的统一语义；Windows 屏幕顶部没有菜单栏，等价于绝对坐标）。
/// x 始终为屏幕左侧绝对坐标（ctrlX / activeAppShowX）。
pub fn set_window_frame_physical(
    ns_view: *mut c_void,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    scale: f64,
    y_from_visible_top: bool,
    monitor: Option<(i32, i32, i32, i32)>,
) {
    if ns_view.is_null() || scale <= 0.0 {
        return;
    }
    let w_pt = (w as f64 / scale).round();
    let h_pt = (h as f64 / scale).round();
    let mut x_pt = (x as f64 / scale).round();
    let mut y_top_pt = (y as f64 / scale).round();
    // 选屏用的参考点：浮窗用目标显示器中心（顶部锚定时 y 可能为负，不能拿它选屏）
    let (probe_x_pt, probe_y_pt) = match monitor {
        Some((ml, mt, mr, mb)) => (
            (((ml as i64 + mr as i64) / 2) as f64 / scale).round(),
            (((mt as i64 + mb as i64) / 2) as f64 / scale).round(),
        ),
        None => (x_pt, y_top_pt),
    };
    // AppKit 全局坐标以主屏左下角为原点；CGDisplayBounds 单位为 points
    let screen_h = CGDisplay::main().bounds().size.height;
    unsafe {
        let mut screen = screen_containing(probe_x_pt, probe_y_pt, screen_h);
        if screen == nil {
            screen = msg_send![class!(NSScreen), mainScreen];
        }
        if screen != nil {
            let vis: cocoa::foundation::NSRect = msg_send![screen, visibleFrame];
            let vis_top = screen_h - (vis.origin.y + vis.size.height);
            let vis_bottom = screen_h - vis.origin.y;
            if y_from_visible_top {
                y_top_pt += vis_top;
            }
            if y_top_pt < vis_top {
                y_top_pt = vis_top;
            }
            if y_top_pt + h_pt > vis_bottom {
                y_top_pt = (vis_bottom - h_pt).max(vis_top);
            }
            if x_pt < vis.origin.x {
                x_pt = vis.origin.x;
            }
            if x_pt + w_pt > vis.origin.x + vis.size.width {
                x_pt = (vis.origin.x + vis.size.width - w_pt).max(vis.origin.x);
            }
        }
    }
    let y_appkit = screen_h - y_top_pt - h_pt;
    unsafe {
        let view = ns_view as id;
        let win: id = msg_send![view, window];
        if win == nil {
            return;
        }
        let rect = cocoa::foundation::NSRect::new(
            cocoa::foundation::NSPoint::new(x_pt, y_appkit),
            cocoa::foundation::NSSize::new(w_pt, h_pt),
        );
        // 尺寸与位置一次提交，避免 setContentSize 与 setFrameOrigin 之间被重算
        let _: () = msg_send![win, setFrame: rect display: cocoa::base::YES];
    }
}


/// 关闭标准输出/错误（重定向到 /dev/null）：GUI 应用无控制台，
/// 与 Windows 的 windows_subsystem="windows" 对齐。
pub fn silence_stdio() {
    unsafe {
        let fd = libc::open(b"/dev/null\0".as_ptr().cast(), libc::O_RDWR);
        if fd >= 0 {
            libc::dup2(fd, 1);
            libc::dup2(fd, 2);
            if fd > 2 {
                libc::close(fd);
            }
        }
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// ---------------- 字体 / 文本测量 ----------------

/// macOS 无法在运行期注册字体文件；返回 false 让调用方按字体族名处理
pub fn add_font_resource(_path: &std::path::Path) -> bool {
    false
}

/// 系统是否有指定字体族：用 CoreText 创建 CTFont 并回读 family 名比较。
/// 注意 CTFontCreateWithName 对任意名字都返回一个回退字体（如系统默认字体），
/// 因此必须比较回读的 family 名，不能只看调用是否成功。
pub fn font_family_exists(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        fn CTFontCreateWithNameAndOptions(
            name: *const std::os::raw::c_void,
            size: f64,
            matrix: *const std::os::raw::c_void,
            options: u32,
        ) -> *mut std::os::raw::c_void;
        fn CTFontCopyFamilyName(font: *const std::os::raw::c_void)
            -> *const std::os::raw::c_void;
    }
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;
    let want = CFString::new(name);
    unsafe {
        let font = CTFontCreateWithNameAndOptions(
            want.as_concrete_TypeRef() as *const _,
            12.0,
            std::ptr::null(),
            0,
        );
        if font.is_null() {
            return false;
        }
        let family = CTFontCopyFamilyName(font);
        if family.is_null() {
            return false;
        }
        let got = CFString::wrap_under_create_rule(family as *const _).to_string();
        got.eq_ignore_ascii_case(name)
    }
}

/// macOS 符号字体：keyList 里的 ⇡ ⇣ ⎇ ⊞ ␣ 等字形在 Verdana/Tahoma 等
/// 西文字体中缺失，Slint 的 femtovg 渲染无法按字形回退，直接显示会缺字。
/// 需要整体切换到系统符号字体（对应 Windows 侧的 Segoe UI Symbol）。
pub fn symbol_font_family() -> Option<&'static str> {
    use std::sync::OnceLock;
    static CACHED: OnceLock<Option<&'static str>> = OnceLock::new();
    *CACHED.get_or_init(|| {
        ["Apple Symbols", "Arial Unicode MS", "Menlo"]
            .into_iter()
            .find(|f| font_family_exists(f))
    })
}

/// 文本是否包含需要 SMP 字体回退的符号（🖰 🖱 ⎇ ⇧ 等）
pub fn needs_symbol_font(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c as u32,
            0x2190..=0x21FF
            | 0x2200..=0x23FF
            | 0x2400..=0x243F
            | 0x25A0..=0x25FF
            | 0x2700..=0x27BF
            | 0x2B00..=0x2BFF
            | 0x1F000..=0x1FAFF
        )
    })
}

pub fn strip_variation_selectors(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(*c, '\u{FE0E}' | '\u{FE0F}'))
        .collect()
}

/// 物理像素坐标所在显示器的 DPI 缩放（Retina=2.0；找不到所在屏返回 0 让调用方回退）
pub fn scale_at(x: i32, y: i32) -> f32 {
    if let Ok(ids) = CGDisplay::active_displays() {
        for id in ids {
            let d = CGDisplay::new(id);
            let b = d.bounds();
            let s = display_scale(&d);
            let (l, t, r, bt) = (
                b.origin.x * s,
                b.origin.y * s,
                (b.origin.x + b.size.width) * s,
                (b.origin.y + b.size.height) * s,
            );
            if (x as f64) >= l && (x as f64) < r && (y as f64) >= t && (y as f64) < bt {
                return s as f32;
            }
        }
    }
    0.0
}

extern "C" {
    static NSFontAttributeName: *const c_void;
}

/// 构造 NSFont：与 ui/mac.rs 的实际绘制共用同一套参数（family 名 + bold trait），
/// 保证测量与渲染的字体、字重、字号完全一致，避免宽高测量偏差。
/// `fontWithName:` 需要 PostScript 名，配置里给的是 family 名，因此统一走 NSFontManager。
pub(crate) fn ns_font(family: &str, size: f64, bold: bool) -> id {
    unsafe {
        let size = size.max(1.0);
        if !family.is_empty() {
            if let Ok(cfam) = std::ffi::CString::new(family) {
                let ns_fam: id = msg_send![class!(NSString), alloc];
                let ns_fam: id = msg_send![ns_fam, initWithUTF8String: cfam.as_ptr()];
                if ns_fam != nil {
                    let fm: id = msg_send![class!(NSFontManager), sharedFontManager];
                    // NSFontTraitMask：Bold = 1<<1；weight 5 = regular，9 = bold
                    let font: id = msg_send![fm,
                        fontWithFamily: ns_fam
                        traits: if bold { 0x02u64 } else { 0u64 }
                        weight: if bold { 9i64 } else { 5i64 }
                        size: size];
                    let _: () = msg_send![ns_fam, release];
                    if font != nil {
                        return font;
                    }
                }
            }
        }
        if bold {
            msg_send![class!(NSFont), boldSystemFontOfSize: size]
        } else {
            msg_send![class!(NSFont), systemFontOfSize: size]
        }
    }
}

/// 文本测量：返回 (行数, 行高, 宽度)，单位为物理像素。
/// `font_px` 已是物理像素；文本宽度随字号线性变化，因此直接把物理像素当字号传给 NSFont。
/// `max_width > 0` 时按该宽度换行，返回的「行高」就是换行后的总高（ui.rs 用行数×行高还原总高），
/// 这样 🖱️ 等 emoji/symbol 触发字体 fallback 撑高的行框也会被计入。
pub fn measure_text(
    text: &str,
    family: &str,
    font_px: i32,
    bold: bool,
    max_width: i32,
) -> (i32, i32, i32) {
    if text.is_empty() || font_px <= 0 {
        return (0, 0, 0);
    }
    unsafe {
        let pool: id = cocoa::foundation::NSAutoreleasePool::new(nil);
        let font = ns_font(family, font_px as f64, bold);
        if font == nil {
            let _: () = msg_send![pool, release];
            return (0, 0, 0);
        }
        let Ok(ctext) = std::ffi::CString::new(text) else {
            let _: () = msg_send![pool, release];
            return (0, 0, 0);
        };
        let ns_text: id = msg_send![class!(NSString), alloc];
        let ns_text: id = msg_send![ns_text, initWithUTF8String: ctext.as_ptr()];
        if ns_text == nil {
            let _: () = msg_send![pool, release];
            return (0, 0, 0);
        }
        let attrs: id = msg_send![
            class!(NSDictionary),
            dictionaryWithObject: font
            forKey: NSFontAttributeName
        ];

        if max_width > 0 {
            // 换行测量：与 ui/mac.rs 的 drawWithRect:options:attributes: 使用同一套参数
            let rect: cocoa::foundation::NSRect = msg_send![ns_text,
                boundingRectWithSize: cocoa::foundation::NSSize::new(max_width as f64, 1.0e7)
                options: (1u64 | 2u64)
                attributes: attrs];
            let h = rect.size.height.round().max(1.0) as i32;
            let w = rect.size.width.round() as i32;
            let _: () = msg_send![ns_text, release];
            let _: () = msg_send![pool, release];
            return (1, h, w);
        }

        let attr: id = msg_send![class!(NSAttributedString), alloc];
        let attr: id = msg_send![attr, initWithString: ns_text attributes: attrs];
        if attr == nil {
            let _: () = msg_send![ns_text, release];
            let _: () = msg_send![pool, release];
            return (0, 0, 0);
        }
        let sz: cocoa::foundation::NSSize = msg_send![attr, size];
        let _: () = msg_send![attr, release];
        let _: () = msg_send![ns_text, release];
        // drain 自动释放池：ns_fam/attrs 等 autorelease 对象在此统一回收
        let _: () = msg_send![pool, release];
        (1, sz.height.round() as i32, sz.width.round() as i32)
    }
}

/// 逻辑点单位测量：与 ui/mac.rs 的绘制使用完全相同的字体与宽度参数，
/// 返回按 `max_w_pt` 换行后的文本高度（pt）。
///
/// ui.rs 若用「物理像素换算后的宽度」测换行，会因 pw/scale 取整比视图实际可用
/// 宽度窄 1~2 物理像素，出现文本还没换行窗口却先变高的抖动。这里直接按逻辑点
/// 复算，保证测量与渲染的换行点一致。
pub fn measure_text_height_pt(
    text: &str,
    family: &str,
    size_pt: f64,
    bold: bool,
    max_w_pt: f64,
) -> f64 {
    if text.is_empty() || size_pt <= 0.0 || max_w_pt <= 0.0 {
        return 0.0;
    }
    unsafe {
        let pool: id = cocoa::foundation::NSAutoreleasePool::new(nil);
        let font = ns_font(family, size_pt, bold);
        if font == nil {
            let _: () = msg_send![pool, release];
            return 0.0;
        }
        let Ok(ctext) = std::ffi::CString::new(text) else {
            let _: () = msg_send![pool, release];
            return 0.0;
        };
        let ns_text: id = msg_send![class!(NSString), alloc];
        let ns_text: id = msg_send![ns_text, initWithUTF8String: ctext.as_ptr()];
        if ns_text == nil {
            let _: () = msg_send![pool, release];
            return 0.0;
        }
        let attrs: id = msg_send![
            class!(NSDictionary),
            dictionaryWithObject: font
            forKey: NSFontAttributeName
        ];
        let rect: cocoa::foundation::NSRect = msg_send![ns_text,
            boundingRectWithSize: cocoa::foundation::NSSize::new(max_w_pt, 1.0e7)
            options: (1u64 | 2u64)
            attributes: attrs];
        let _: () = msg_send![ns_text, release];
        let _: () = msg_send![pool, release];
        rect.size.height.max(0.0)
    }
}

// ---------------- 按键状态 ----------------

/// 由输入线程维护的按键物理按下状态（VK 索引，对应 Windows 的 GetAsyncKeyState）
static KEY_DOWN: [AtomicBool; 256] = [const { AtomicBool::new(false) }; 256];

/// 输入线程在按键事件到达时更新（Windows 由系统维护，无需此函数）
pub fn set_key_down(vk: u32, down: bool) {
    if let Some(slot) = KEY_DOWN.get(vk as usize) {
        slot.store(down, Ordering::Relaxed);
    }
}

pub fn key_down(vk: i32) -> bool {
    if !(0..256).contains(&vk) {
        return false;
    }
    KEY_DOWN[vk as usize].load(Ordering::Relaxed)
}

/// 当前是否有按键处于按下状态（供 GUI「按下/释放状态显示」使用，
/// 与按键显示/统计过滤无关）
pub fn any_key_down() -> bool {
    KEY_DOWN.iter().any(|slot| slot.load(Ordering::Relaxed))
}

static CAPS_TOGGLE: AtomicI8 = AtomicI8::new(-1);
static NUM_TOGGLE: AtomicI8 = AtomicI8::new(-1);
static SCROLL_TOGGLE: AtomicI8 = AtomicI8::new(-1);
static CAPS_DOWN: AtomicBool = AtomicBool::new(false);
static NUM_DOWN: AtomicBool = AtomicBool::new(false);
static SCROLL_DOWN: AtomicBool = AtomicBool::new(false);

fn toggle_slots(vk: i32) -> Option<(&'static AtomicI8, &'static AtomicBool)> {
    match vk {
        0x14 => Some((&CAPS_TOGGLE, &CAPS_DOWN)),
        0x90 => Some((&NUM_TOGGLE, &NUM_DOWN)),
        0x91 => Some((&SCROLL_TOGGLE, &SCROLL_DOWN)),
        _ => None,
    }
}

fn system_toggle(vk: i32) -> bool {
    let flags = unsafe { CGEventSourceFlagsState(EVENT_SOURCE_COMBINED) };
    match vk {
        0x14 => (flags & FLAG_ALPHA_SHIFT) != 0,
        0x90 => (flags & FLAG_NUMERIC_PAD) != 0,
        _ => false, // macOS 无 ScrollLock
    }
}

pub fn key_toggled(vk: i32) -> bool {
    // macOS：每次都从 CGEventSourceFlagsState 读系统权威状态。
    // 之前用原子缓存但 CGEventTap 回调里读太早（事件还没分发）导致缓存污染，
    // 改成每次直读，UI 层每帧 ~60ms 调一次，开销可忽略（一次 syscall）。
    if toggle_slots(vk).is_none() {
        return false;
    }
    system_toggle(vk)
}

pub fn sync_lock_states() {
    // macOS CapsLock/NumLock 已改为 key_toggled 直接读 CGEventSourceFlagsState，
    // 不再需要在这里做缓存同步。保留空函数供跨平台统一接口。
}

/// 键盘事件到达时调用：仅对非切换键维护按下/抬起状态（Shift/Ctrl/Alt/Cmd 等）。
/// 切换键（CapsLock/NumLock）不走这里 — key_toggled 每帧直读系统权威状态。
pub fn lock_key_event(vk: i32, is_down: bool) {
    let Some((slot, down)) = toggle_slots(vk) else {
        return;
    };
    if is_down {
        if !down.swap(true, Ordering::Relaxed) {
            let on = slot.load(Ordering::Relaxed) > 0;
            slot.store(!on as i8, Ordering::Relaxed);
        }
    } else {
        down.store(false, Ordering::Relaxed);
    }
}

// ---------------- 窗口样式 ----------------

pub fn open_url(url: &str) {
    let _ = std::process::Command::new("open").arg(url).spawn();
}

/// 带缓存的前台进程路径获取（避免每次按键都查询系统）
pub struct ProcPathCache {
    path: String,
    at: Instant,
    ttl: Duration,
}

impl ProcPathCache {
    pub fn new() -> Self {
        Self {
            path: String::new(),
            at: Instant::now() - Duration::from_secs(10),
            ttl: Duration::from_millis(200),
        }
    }
    pub fn get(&mut self) -> String {
        if self.at.elapsed() > self.ttl {
            self.path = foreground_proc_path();
            self.at = Instant::now();
        }
        self.path.clone()
    }
}

/// GUI 程序没有控制台，启动失败等需立即告知用户的错误用系统模态框提示。
/// 启动阶段早于 Slint 初始化，先确保 NSApplication 已创建。
pub fn show_error_dialog(title: &str, text: &str) {
    use cocoa::foundation::NSString;
    unsafe {
        let _: id = msg_send![class!(NSApplication), sharedApplication];
        let alert: id = msg_send![class!(NSAlert), new];
        if alert == nil {
            return;
        }
        let t: id = NSString::alloc(nil).init_str(title);
        let b: id = NSString::alloc(nil).init_str(text);
        let _: () = msg_send![alert, setMessageText: t];
        let _: () = msg_send![alert, setInformativeText: b];
        let _: () = msg_send![alert, runModal];
        let _: () = msg_send![alert, release];
        let _: () = msg_send![t, release];
        let _: () = msg_send![b, release];
    }
}

/// 检测 macOS 是否有应用阻止休眠。
///
/// 用 `pmset -g assertions`（系统自带），检查输出里是否有
/// `PreventUserIdleSystemSleep` 或 `PreventSystemSleep` 类型的有效 assertion。
/// 失败或子进程不存在时返回 false（保守）。
pub fn system_preventing_sleep() -> bool {
    let Ok(output) = std::process::Command::new("/usr/bin/pmset")
        .arg("-g")
        .arg("assertions")
        .output()
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    // pmset -g assertions 输出示例：
    //   pid 501: PreventUserIdleSystemSleep "Safari" 00:30:00 preventUserIdleSystemSleep
    //   pid 1234: PreventSystemSleep "Downloader" 00:05:00 preventSystemSleep
    // 只要出现这两种 assertion type 之一就算有阻止
    stdout.lines().any(|line| {
        (line.contains("PreventUserIdleSystemSleep") || line.contains("PreventSystemSleep"))
            && line.contains("pid")
    })
}
