//! 输入捕获：合并 hook/getKeyInput.ahk 到主程序。
//! - WH_KEYBOARD_LL 低级键盘钩子（不再使用 WM_COPYDATA 队列，直接进程内通信，效率更高）
//! - WH_MOUSE_LL 低级鼠标钩子（左右中键 / X1 X2 / 滚轮）
//! - hotkey4Show 注册热键切换显示
//!
//! 钩子回调只做最轻量的工作（原子状态 + 入管道），不做字符串/配置/UI 处理，
//! 由独立的消费线程完成显示与统计上报，避免拖慢系统输入（低级钩子超时会被系统摘除）。
#![allow(dead_code)]
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::{bounded, Receiver, Sender};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WAIT_TIMEOUT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, VkKeyScanW, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
    MOD_WIN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, MsgWaitForMultipleObjectsEx, PeekMessageW, PM_REMOVE,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT,
    MSG, MWMO_INPUTAVAILABLE, QS_ALLINPUT, WM_QUIT,
};

use crate::stats::Shared;
use super::{add_modifier, in_skip, is_ctrl_vk, is_media_vk, vk_name};

const WH_KEYBOARD_LL: i32 = 13;
const WH_MOUSE_LL: i32 = 14;
const WM_KEYDOWN: usize = 0x0100;
const WM_KEYUP: usize = 0x0101;
const WM_SYSKEYDOWN: usize = 0x0104;
const WM_SYSKEYUP: usize = 0x0105;
const WM_LBUTTONDOWN: usize = 0x0201;
const WM_LBUTTONUP: usize = 0x0202;
const WM_RBUTTONDOWN: usize = 0x0204;
const WM_RBUTTONUP: usize = 0x0205;
const WM_MBUTTONDOWN: usize = 0x0207;
const WM_MBUTTONUP: usize = 0x0208;
const WM_MOUSEWHEEL: usize = 0x020A;
const WM_XBUTTONDOWN: usize = 0x020B;
const WM_XBUTTONUP: usize = 0x020C;
const WM_MOUSEHWHEEL: usize = 0x020E;
const LLKHF_INJECTED: u32 = 0x10;
const LLMHF_INJECTED: u32 = 0x1;
const WM_HOTKEY: usize = 0x0312;
const HOTKEY_ID: i32 = 0xB00B;

// ===== 当前按下状态（供 GUI「按下/释放状态显示」使用，与按键显示/统计解耦）=====
/// 键盘按下位图：256 个 VK，每 64 个一组
static KEY_DOWN_BITS: [AtomicU64; 4] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
/// 鼠标按下位图：bit0 左键 / bit1 右键 / bit2 中键 / bit3 X1 / bit4 X2
static MOUSE_DOWN_BITS: AtomicU32 = AtomicU32::new(0);

/// 每个键在「当前按下状态下」累计的其他按键 down 事件次数。
///
/// 卡住检测：真实物理上不可能按住一个键同时按 10 次其他键。若某个键的 up 事件
/// 丢失（被前置钩子吞掉、VK 不一致、注入事件只发 down），位图会一直停在「按下」，
/// 键盘示意图随之无法隐藏。这里在每次其他按键 down 时递增对应计数，超过阈值
/// （10）即判定为卡住，强制清掉该键的位图位。
static KEY_DOWN_TICKS: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];
/// 卡住自动释放阈值：持续按下期间累计超过此次数其他按键事件即强制释放
const STUCK_THRESHOLD: u32 = 10;

fn set_key_down(vk: u32, down: bool) {
    let idx = (vk >> 6) as usize;
    if idx >= KEY_DOWN_BITS.len() {
        return;
    }
    let mask = 1u64 << (vk & 63);
    if down {
        // 新按下的键：重置它的计数（如果之前未按下则是 fresh start）
        let was_down = KEY_DOWN_BITS[idx].load(Ordering::Relaxed) & mask != 0;
        if !was_down && (vk as usize) < 256 {
            KEY_DOWN_TICKS[vk as usize].store(0, Ordering::Relaxed);
        }
        KEY_DOWN_BITS[idx].fetch_or(mask, Ordering::Relaxed);
    } else {
        KEY_DOWN_BITS[idx].fetch_and(!mask, Ordering::Relaxed);
        if (vk as usize) < 256 {
            KEY_DOWN_TICKS[vk as usize].store(0, Ordering::Relaxed);
        }
    }
}

/// 在每次新按键 down 事件到达时调用：
/// 对所有当前处于按下状态的其他键递增计数，超过阈值的强制释放。
///
/// 真实物理上不可能按住一个键同时按 10 次其他键；若某个键的 up 事件丢失，
/// 位图会一直停在「按下」，键盘示意图随之无法隐藏。这里在每次其他按键 down 时
/// 检测并强制释放卡住的键。
///
/// 参数 `current_vk`：刚 down 的那个键，其计数刚被重置，需跳过不递增。
///
/// 为避免误释放合法按住的修饰键（如 Shift+输入），超过阈值时再用
/// GetAsyncKeyState 做一次权威校验：物理上确实已抬起的键才强制释放，
/// 物理上仍按住的键保留（刷新计数，下一轮重新计数）。
fn detect_and_release_stuck(current_vk: u32) {
    // 遍历位图中所有按下的键（通常只有 0-3 个：用户同时按住的修饰键）
    for (idx, word) in KEY_DOWN_BITS.iter().enumerate() {
        let mut bits = word.load(Ordering::Relaxed);
        if bits == 0 {
            continue;
        }
        let mut release_mask = 0u64;
        let mut rest = bits;
        while rest != 0 {
            let bit = rest.trailing_zeros();
            rest &= rest - 1;
            let vk = (idx as u32) * 64 + bit;
            if vk == current_vk {
                continue; // 刚按下的键，跳过不计入
            }
            if (vk as usize) >= 256 {
                continue;
            }
            // 递增计数：该键在「按下状态下」又经历了一次其他按键 down
            let ticks = KEY_DOWN_TICKS[vk as usize].fetch_add(1, Ordering::Relaxed) + 1;
            if ticks > STUCK_THRESHOLD {
                // 二次校验：用 GetAsyncKeyState 确认该键物理上是否真的已抬起
                // （合法按住修饰键时物理上仍 down，不释放；up 事件丢失的键物理上已 up，释放）
                let physically_down = unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0;
                if physically_down {
                    // 合法按住：重置计数，避免后续持续触发校验
                    KEY_DOWN_TICKS[vk as usize].store(0, Ordering::Relaxed);
                } else {
                    // 卡住（up 事件丢失）：强制清掉该键位图位
                    release_mask |= 1u64 << bit;
                    KEY_DOWN_TICKS[vk as usize].store(0, Ordering::Relaxed);
                }
            }
        }
        if release_mask != 0 {
            // CAS 清除卡住的位（钩子线程可能同时更新，失败时按最新值重试一次）
            match word.compare_exchange(bits, bits & !release_mask, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => {}
                Err(current) => {
                    word.fetch_and(!release_mask, Ordering::Relaxed);
                    let _ = current;
                }
            }
        }
    }
}

fn set_mouse_down(bit: u32, down: bool) {
    let mask = 1u32 << bit;
    if down {
        MOUSE_DOWN_BITS.fetch_or(mask, Ordering::Relaxed);
    } else {
        MOUSE_DOWN_BITS.fetch_and(!mask, Ordering::Relaxed);
    }
}

/// 当前是否有按键处于按下状态（物理状态，不受 skipRecord/skipShow 等显示过滤影响）
pub(crate) fn any_key_down() -> bool {
    KEY_DOWN_BITS.iter().any(|b| b.load(Ordering::Relaxed) != 0)
}

/// 当前是否有鼠标按键处于按下状态
pub(crate) fn any_mouse_down() -> bool {
    MOUSE_DOWN_BITS.load(Ordering::Relaxed) != 0
}

/// 指定 VK 当前是否按下（读本地按下位图，非系统权威）。
///
/// 供 add_modifier 在按键热路径上使用：位图由钩子 down/up 事件维护，
/// 避免每次按键对 8 个修饰键各调用一次 GetAsyncKeyState 用户态系统调用。
/// 语义与 key_down 一致（down 事件到达即为按下），抬起不成对时由
/// refresh_key_state 周期性校正。
pub(crate) fn is_key_down(vk: u32) -> bool {
    let idx = (vk >> 6) as usize;
    if idx >= KEY_DOWN_BITS.len() {
        return false;
    }
    let mask = 1u64 << (vk & 63);
    KEY_DOWN_BITS[idx].load(Ordering::Relaxed) & mask != 0
}

/// 用系统权威键状态校正按下位图。
/// 位图由钩子事件推导，只保证「按下」事件一定到达（监控/按键显示只依赖它），
/// 而「抬起」事件可能与按下不成对：同一物理键按下/抬起上报的 VK 不一致
/// （输入法的 KANA/KANJI、部分 OEM 键、AltGr 组合），抬起被钩子链更前面的
/// 其他程序钩子吞掉，输入法/宏工具注入的事件只发 down 不发 up 等。
/// 不成对的位会一直停在「按下」，键盘示意图随之无法隐藏，这里把系统已判定
/// 抬起的位清掉，使示意图状态始终与真实按键状态一致。
pub(crate) fn refresh_key_state() {
    for (idx, word) in KEY_DOWN_BITS.iter().enumerate() {
        let mut bits = word.load(Ordering::Relaxed);
        while bits != 0 {
            let mut live = 0u64;
            let mut rest = bits;
            while rest != 0 {
                let bit = rest.trailing_zeros();
                rest &= rest - 1;
                let vk = (idx as u32) * 64 + bit;
                // GetAsyncKeyState 最高位为 1 表示该键当前物理按下
                if unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0 {
                    live |= 1u64 << bit;
                }
            }
            if live == bits {
                break;
            }
            // 钩子线程可能同时更新位图：CAS 失败时按最新值重新校正
            match word.compare_exchange(bits, live, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break,
                Err(cur) => bits = cur,
            }
        }
    }
}

/// 钩子上下文（回调只能拿到全局，因此使用静态）
struct HookCtx {
    shared: &'static Arc<Shared>,
    max_keypress: std::sync::atomic::AtomicI32,
    max_ctrlpress: std::sync::atomic::AtomicI32,
    repeat_record: std::sync::atomic::AtomicI32,
    ctrl_repeat_record: std::sync::atomic::AtomicI32,
    h_kb: std::sync::atomic::AtomicIsize,
    h_mouse: std::sync::atomic::AtomicIsize,
    hotkey_dirty: std::sync::atomic::AtomicBool,
}

static CTX: std::sync::OnceLock<HookCtx> = std::sync::OnceLock::new();

/// 钩子 -> 消费线程的事件（只含基础字段，回调中不做任何字符串/配置处理）
enum HookEvent {
    Key { vk: u32, extended: bool, injected: bool, down: bool },
    Mouse { msg: usize, data: u16, injected: bool },
}

/// 钩子事件管道（有界，满了直接丢弃，绝不在钩子回调里阻塞）
const EVENT_QUEUE_SIZE: usize = 2048;
static EVENT_TX: std::sync::OnceLock<Sender<HookEvent>> = std::sync::OnceLock::new();

unsafe extern "system" fn keyboard_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code >= 0 {
        let info = unsafe { &*(l_param as *const KBDLLHOOKSTRUCT) };
        let msg = w_param;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        // 按下/抬起都交给消费线程：计数与复位必须保持同一顺序，钩子回调立即返回
        if let Some(tx) = EVENT_TX.get() {
            let _ = tx.try_send(HookEvent::Key {
                vk: info.vkCode,
                extended: (info.flags & 1) != 0,
                injected: (info.flags & LLKHF_INJECTED) != 0,
                down: is_down,
            });
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param) }
}

unsafe extern "system" fn mouse_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code >= 0 {
        let info = unsafe { &*(l_param as *const MSLLHOOKSTRUCT) };
        let msg = w_param;
        // 鼠标钩子只收到按键/滚轮消息；按下与抬起都交给消费线程处理（复位计数）
        if let Some(tx) = EVENT_TX.get() {
            let _ = tx.try_send(HookEvent::Mouse {
                msg,
                data: (info.mouseData >> 16) as u16,
                injected: (info.flags & LLMHF_INJECTED) != 0,
            });
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param) }
}

/// 消费线程：按键命名、参数过滤、界面显示与统计上报都在这里完成
fn consume_events(shared: Arc<Shared>, rx: Receiver<HookEvent>) {
    loop {
        if shared.exit.load(Ordering::Relaxed) {
            break;
        }
        let ev = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(ev) => ev,
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        };
        match ev {
            HookEvent::Key { vk, extended, injected, down } => {
                // 先更新物理按下状态：示意图要如实反映键的按下/释放，
                // 即使该键被 skipShow/skipRecord 等过滤掉也要有按下反馈
                set_key_down(vk, down);
                if down {
                    // 卡住检测：其他按键 down 时检查是否有键持续按下过久（up 事件丢失）
                    // 真实物理上不可能按住一个键同时按 10 次其他键，超过即强制释放
                    detect_and_release_stuck(vk);
                    handle_key(&shared, vk, extended, injected);
                } else {
                    reset_key_repeat(vk);
                }
            }
            HookEvent::Mouse { msg, data, injected } => {
                match msg {
                    WM_LBUTTONDOWN => set_mouse_down(0, true),
                    WM_LBUTTONUP => set_mouse_down(0, false),
                    WM_RBUTTONDOWN => set_mouse_down(1, true),
                    WM_RBUTTONUP => set_mouse_down(1, false),
                    WM_MBUTTONDOWN => set_mouse_down(2, true),
                    WM_MBUTTONUP => set_mouse_down(2, false),
                    WM_XBUTTONDOWN => set_mouse_down(if data == 2 { 4 } else { 3 }, true),
                    WM_XBUTTONUP => set_mouse_down(if data == 2 { 4 } else { 3 }, false),
                    _ => {}
                }
                if matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP) {
                    if let Some(ctx) = CTX.get() {
                        ctx.repeat_record.store(0, Ordering::Relaxed);
                    }
                } else {
                    handle_mouse(&shared, msg, data, injected);
                }
            }
        }
    }
}

/// 按键抬起：复位该类别（普通键/控制键）的重复计数
fn reset_key_repeat(vk: u32) {
    if let Some(ctx) = CTX.get() {
        if is_ctrl_vk(vk) {
            ctx.ctrl_repeat_record.store(0, Ordering::Relaxed);
        } else {
            ctx.repeat_record.store(0, Ordering::Relaxed);
        }
    }
}

fn handle_key(shared: &Arc<Shared>, vk: u32, extended: bool, injected: bool) {
    // 注入事件过滤：timelineVirtualInput=true 时放行所有来源（包括 ToDesk/远程桌面）。
    // 默认 false 时只过滤非媒体键的注入事件（媒体键由厂商驱动 SendInput 注入，flags=0x11，必须放行）。
    if injected {
        let allow_virtual = shared.cfg.read().unwrap().timeline_virtual_input;
        if !allow_virtual && !is_media_vk(vk) {
            return;
        }
    }
    let ctx = CTX.get().unwrap();
    let is_ctrl = is_ctrl_vk(vk);
    let (max, rep_atomic) = if is_ctrl {
        (ctx.max_ctrlpress.load(Ordering::Relaxed), &ctx.ctrl_repeat_record)
    } else {
        (ctx.max_keypress.load(Ordering::Relaxed), &ctx.repeat_record)
    };
    let rep = rep_atomic.load(Ordering::Relaxed);
    if rep >= max {
        return;
    }
    let name = vk_name(vk, extended);
    let skipped = {
        let cfg = shared.cfg.read().unwrap();
        in_skip(&cfg.skip_set, &name)
    };
    if skipped {
        return;
    }
    rep_atomic.store(rep + 1, Ordering::Relaxed);
    let full_key = format!("{}{}", add_modifier(), name);
    // 统一走 PushTxt：needShowKey/monitorProc/activeWindowProc/hideInWinPwd
    // 过滤与记录统计都在其中（原来直接发 UI 通道导致这些参数全部失效）
    crate::stats::push_txt(shared, &full_key, false);
}

fn handle_mouse(shared: &Arc<Shared>, msg: usize, data: u16, injected: bool) {
    // 鼠标注入事件过滤：timelineVirtualInput=true 时放行所有来源。
    if injected && !shared.cfg.read().unwrap().timeline_virtual_input {
        return;
    }
    let name = match msg {
        WM_LBUTTONDOWN => "LButton",
        WM_RBUTTONDOWN => "RButton",
        WM_MBUTTONDOWN => "MButton",
        WM_XBUTTONDOWN => {
            if data == 0x0002 {
                "XButton2"
            } else {
                "XButton1"
            }
        }
        WM_MOUSEWHEEL => {
            if (data as i16) > 0 {
                "WheelUp"
            } else {
                "WheelDown"
            }
        }
        WM_MOUSEHWHEEL => {
            if (data as i16) > 0 {
                "WheelRight"
            } else {
                "WheelLeft"
            }
        }
        _ => return,
    };
    let (skipped, show_mouse) = {
        let cfg = shared.cfg.read().unwrap();
        (in_skip(&cfg.skip_set, name), cfg.show_mouse_event != 0)
    };
    if skipped || !show_mouse {
        return;
    }
    let full_key = format!("{}{}", add_modifier(), name);
    crate::stats::push_txt(shared, &full_key, true);
}

/// 解析 hotkey4Show（如 ^!+s）并注册；空串则注销已有热键
fn register_show_hotkey(hotkey: &str) -> bool {
    // 先注销旧热键（重载配置时热键可能变化）
    unsafe { UnregisterHotKey(std::ptr::null_mut(), HOTKEY_ID); }
    if hotkey.trim().is_empty() {
        return false;
    }
    let mut mods = 0u32;
    let mut rest = hotkey.chars();
    loop {
        match rest.next() {
            Some('^') => mods |= MOD_CONTROL,
            Some('!') => mods |= MOD_ALT,
            Some('+') => mods |= MOD_SHIFT,
            Some('#') => mods |= MOD_WIN,
            Some(c) => {
                let mut buf = [0u16; 2];
                c.encode_utf16(&mut buf);
                let vk = unsafe { VkKeyScanW(buf[0]) } as u16;
                let vk = if vk == 0xFFFF {
                    (c.to_ascii_uppercase() as u32) as i32
                } else {
                    (vk & 0xFF) as i32
                };
                unsafe {
                    return RegisterHotKey(std::ptr::null_mut(), HOTKEY_ID, mods, vk as u32) != 0;
                }
            }
            None => return false,
        }
    }
}

/// 启动钩子线程（自带消息循环）
pub fn start(shared: Arc<Shared>) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("input-hooks".into())
        .spawn(move || unsafe {
            let cfg = shared.cfg.read().unwrap();
            let max_kp = cfg.max_keypress_count;
            let max_cp = cfg.max_ctrlpress_count;
            drop(cfg);
            // 注意：切换键（CapsLock/NumLock/ScrollLock）的开启状态由 UI 线程在
            // ctrlState 刷新时直接查询系统 toggle 位（winutil::key_toggled），
            // 钩子不参与状态跟踪，避免 UIPI 拦截与竞态导致的显示错误。
            let consumer_shared = shared.clone();
            let ctx = HookCtx {
                shared: Box::leak(Box::new(shared)),
                max_keypress: std::sync::atomic::AtomicI32::new(max_kp),
                max_ctrlpress: std::sync::atomic::AtomicI32::new(max_cp),
                repeat_record: std::sync::atomic::AtomicI32::new(0),
                ctrl_repeat_record: std::sync::atomic::AtomicI32::new(0),
                h_kb: std::sync::atomic::AtomicIsize::new(0),
                h_mouse: std::sync::atomic::AtomicIsize::new(0),
                hotkey_dirty: std::sync::atomic::AtomicBool::new(false),
            };
            let _ = CTX.set(ctx);

            // 事件管道 + 消费线程：钩子回调只入队，显示/统计/上报在消费线程完成
            let (tx, rx) = bounded(EVENT_QUEUE_SIZE);
            let _ = EVENT_TX.set(tx);
            std::thread::Builder::new()
                .name("input-consumer".into())
                .spawn(move || consume_events(consumer_shared, rx))
                .expect("spawn input consumer");

            let h_kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), std::ptr::null_mut(), 0);
            let h_mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), std::ptr::null_mut(), 0);
            CTX.get().unwrap().h_kb.store(h_kb as isize, Ordering::Relaxed);
            CTX.get().unwrap().h_mouse.store(h_mouse as isize, Ordering::Relaxed);

            // hotkey4Show 热键（失败不致命）
            let hotkey = CTX.get().unwrap().shared.cfg.read().unwrap().hotkey4_show.clone();
            let _ = register_show_hotkey(&hotkey);

            // 消息循环（钩子与热键依赖）。
            // 注意：不能用 GetMessageW 阻塞——空闲时它可能长时间不返回，导致
            // 退出标志检查不到、主线程 join 卡死、进程无法退出（托盘退出无效的根因）。
            let mut msg: MSG = std::mem::zeroed();
            loop {
                let ctx = CTX.get().unwrap();
                if ctx.shared.exit.load(Ordering::Relaxed) {
                    break;
                }
                // 配置热重载后在本线程重新注册热键（RegisterHotKey 与消息循环须同线程）
                if ctx.hotkey_dirty.swap(false, Ordering::Relaxed) {
                    let hotkey = ctx.shared.cfg.read().unwrap().hotkey4_show.clone();
                    register_show_hotkey(&hotkey);
                }
                // 最多等 100ms，有消息立即返回（低级钩子回调依赖本线程取消息）
                let wait = MsgWaitForMultipleObjectsEx(
                    0,
                    std::ptr::null(),
                    100,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                );
                if wait == WAIT_TIMEOUT {
                    continue;
                }
                while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_QUIT {
                        break;
                    }
                    if msg.message == WM_HOTKEY as u32 && msg.wParam == HOTKEY_ID as usize {
                        // 切换 needShowKey，并立即写回 ini（与 Web 设置界面双向同步）
                        let ctx = CTX.get().unwrap();
                        let (new_state, ini_path) = {
                            let mut cfg = ctx.shared.cfg.write().unwrap();
                            cfg.need_show_key = !cfg.need_show_key;
                            (cfg.need_show_key, cfg.ini_path.clone())
                        };
                        let value = if new_state { "1" } else { "0" };
                        crate::config::write_ini_value(
                            &ini_path,
                            "common",
                            "needShowKey",
                            value,
                        );
                        crate::net::notify_server_config("common", "needShowKey", value);
                        ctx.shared.show_key_generation.fetch_add(1, Ordering::Relaxed);
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            if h_kb != std::ptr::null_mut() {
                UnhookWindowsHookEx(h_kb);
            }
            if h_mouse != std::ptr::null_mut() {
                UnhookWindowsHookEx(h_mouse);
            }
        })
        .expect("spawn input thread")
}

/// 钩子参数热更新（maxKeypressCount）+ hotkey4Show 重注册标记
pub fn refresh_hook_params() {
    if let Some(ctx) = CTX.get() {
        let cfg = ctx.shared.cfg.read().unwrap();
        ctx.max_keypress.store(cfg.max_keypress_count, Ordering::Relaxed);
        ctx.max_ctrlpress.store(cfg.max_ctrlpress_count, Ordering::Relaxed);
        drop(cfg);
        ctx.hotkey_dirty.store(true, Ordering::Relaxed);
    }
}
