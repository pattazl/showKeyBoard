//! macOS 输入捕获：rdev（CGEventTap）。
//! - 需要"系统设置 → 隐私与安全性 → 辅助功能"里授权本程序
//! - 全局键鼠事件经 rdev 回调注册为 VK，再共用 Windows 侧的命名/过滤/显示逻辑
//!
//! 与 Windows 的低级钩子一样，回调只做最轻量的状态更新与入队，
//! 字符串处理、配置读取、界面显示与统计上报都在消费线程完成。
#![allow(dead_code)]
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use crossbeam_channel::{bounded, Receiver, RecvTimeoutError, Sender};

use super::rdev::{listen_with_location, Button, CGEventTapLocation, Event, EventType, Key};

use crate::stats::Shared;
use super::{add_modifier, in_skip, is_ctrl_vk, vk_name};

/// 连续按键（含自动重复）计数，抬起时复位；与控制键分开统计
static REPEAT_RECORD: AtomicI32 = AtomicI32::new(0);
static CTRL_REPEAT_RECORD: AtomicI32 = AtomicI32::new(0);

// ===== 当前按下状态（供 GUI「按下/释放状态显示」使用，与按键显示/统计解耦）=====
/// 鼠标按下位图：bit0 左键 / bit1 右键 / bit2 中键 / bit3 X1 / bit4 X2
static MOUSE_DOWN_BITS: AtomicU32 = AtomicU32::new(0);

fn mouse_bit(name: &str) -> Option<u32> {
    Some(match name {
        "LButton" => 0,
        "RButton" => 1,
        "MButton" => 2,
        "XButton1" => 3,
        "XButton2" => 4,
        _ => return None,
    })
}

/// 当前是否有按键处于按下状态（物理状态，不受 skipRecord/skipShow 等显示过滤影响）
pub(crate) fn any_key_down() -> bool {
    crate::winutil::any_key_down()
}

/// 当前是否有鼠标按键处于按下状态
pub(crate) fn any_mouse_down() -> bool {
    MOUSE_DOWN_BITS.load(Ordering::Relaxed) != 0
}

const EVENT_QUEUE_SIZE: usize = 2048;
static EVENT_TX: OnceLock<Sender<Ev>> = OnceLock::new();

enum Ev {
    Key { vk: u32, extended: bool, down: bool, first: bool },
    Button { name: &'static str, down: bool },
    Wheel { dx: i64, dy: i64, kind: i32 },
}

/// rdev Key -> (VK, extended)。extended 仅用于区分主键盘 Enter 与小键盘 Enter
fn key_to_vk(key: Key) -> Option<(u32, bool)> {
    // 媒体键/设备控制键：tap 里编码为 Key::Unknown(MEDIA_BASE + NX_KEYTYPE_*)
    if let Key::Unknown(code) = key {
        if code >= super::rdev::MEDIA_BASE {
            return media_key_to_vk(code - super::rdev::MEDIA_BASE);
        }
    }
    let pair = match key {
        Key::Alt => (0xA4, false),
        Key::AltGr => (0xA5, false),
        Key::Backspace => (0x08, false),
        Key::CapsLock => (0x14, false),
        Key::ControlLeft => (0xA2, false),
        Key::ControlRight => (0xA3, false),
        Key::Delete => (0x2E, false),
        Key::DownArrow => (0x28, false),
        Key::End => (0x23, false),
        Key::Escape => (0x1B, false),
        Key::F1 => (0x70, false),
        Key::F2 => (0x71, false),
        Key::F3 => (0x72, false),
        Key::F4 => (0x73, false),
        Key::F5 => (0x74, false),
        Key::F6 => (0x75, false),
        Key::F7 => (0x76, false),
        Key::F8 => (0x77, false),
        Key::F9 => (0x78, false),
        Key::F10 => (0x79, false),
        Key::F11 => (0x7A, false),
        Key::F12 => (0x7B, false),
        Key::Home => (0x24, false),
        Key::LeftArrow => (0x25, false),
        Key::MetaLeft => (0x5B, false),
        Key::MetaRight => (0x5C, false),
        Key::PageDown => (0x22, false),
        Key::PageUp => (0x21, false),
        Key::Return => (0x0D, false),
        Key::RightArrow => (0x27, false),
        Key::ShiftLeft => (0xA0, false),
        Key::ShiftRight => (0xA1, false),
        Key::Space => (0x20, false),
        Key::Tab => (0x09, false),
        Key::UpArrow => (0x26, false),
        Key::PrintScreen => (0x2C, false),
        Key::ScrollLock => (0x91, false),
        Key::Pause => (0x13, false),
        Key::NumLock => (0x90, false),
        Key::BackQuote => (0xC0, false),
        Key::Num1 => (0x31, false),
        Key::Num2 => (0x32, false),
        Key::Num3 => (0x33, false),
        Key::Num4 => (0x34, false),
        Key::Num5 => (0x35, false),
        Key::Num6 => (0x36, false),
        Key::Num7 => (0x37, false),
        Key::Num8 => (0x38, false),
        Key::Num9 => (0x39, false),
        Key::Num0 => (0x30, false),
        Key::Minus => (0xBD, false),
        Key::Equal => (0xBB, false),
        Key::KeyQ => (0x51, false),
        Key::KeyW => (0x57, false),
        Key::KeyE => (0x45, false),
        Key::KeyR => (0x52, false),
        Key::KeyT => (0x54, false),
        Key::KeyY => (0x59, false),
        Key::KeyU => (0x55, false),
        Key::KeyI => (0x49, false),
        Key::KeyO => (0x4F, false),
        Key::KeyP => (0x50, false),
        Key::LeftBracket => (0xDB, false),
        Key::RightBracket => (0xDD, false),
        Key::KeyA => (0x41, false),
        Key::KeyS => (0x53, false),
        Key::KeyD => (0x44, false),
        Key::KeyF => (0x46, false),
        Key::KeyG => (0x47, false),
        Key::KeyH => (0x48, false),
        Key::KeyJ => (0x4A, false),
        Key::KeyK => (0x4B, false),
        Key::KeyL => (0x4C, false),
        Key::SemiColon => (0xBA, false),
        Key::Quote => (0xDE, false),
        Key::BackSlash => (0xDC, false),
        Key::IntlBackslash => (0xE2, false),
        Key::KeyZ => (0x5A, false),
        Key::KeyX => (0x58, false),
        Key::KeyC => (0x43, false),
        Key::KeyV => (0x56, false),
        Key::KeyB => (0x42, false),
        Key::KeyN => (0x4E, false),
        Key::KeyM => (0x4D, false),
        Key::Comma => (0xBC, false),
        Key::Dot => (0xBE, false),
        Key::Slash => (0xBF, false),
        Key::Insert => (0x2D, false),
        Key::KpReturn => (0x0D, true),
        Key::KpMinus => (0x6D, false),
        Key::KpPlus => (0x6B, false),
        Key::KpMultiply => (0x6A, false),
        Key::KpDivide => (0x6F, false),
        Key::Kp0 => (0x60, false),
        Key::Kp1 => (0x61, false),
        Key::Kp2 => (0x62, false),
        Key::Kp3 => (0x63, false),
        Key::Kp4 => (0x64, false),
        Key::Kp5 => (0x65, false),
        Key::Kp6 => (0x66, false),
        Key::Kp7 => (0x67, false),
        Key::Kp8 => (0x68, false),
        Key::Kp9 => (0x69, false),
        Key::KpDelete => (0x6E, false),
        // macOS rdev 对 NumLock/ScrollLock 没有显式映射，会落成 Key::Unknown(keycode)。
        // kVK_NumLock = 71, kVK_ScrollLock = 107
        Key::Unknown(71) => (0x90, false),
        Key::Unknown(107) => (0x91, false),
        // 功能键顶排的 Apple 专有键（带 Fn 标志、无 Windows 对应 VK）
        Key::Unknown(177) => (0xE101, false), // 搜索 / Spotlight（F4）
        Key::Unknown(176) => (0xE100, false), // 听写 / Dictation（F5）
        Key::Unknown(178) => (0xE102, false), // 免打扰 / Do Not Disturb（F6）
        Key::Unknown(160) => (0xE103, false), // 调度中心 / Mission Control（F3）
        _ => return None,
    };
    Some(pair)
}

/// NX_KEYTYPE_* -> VK。能用 Windows 同款 VK 的（音量/播放/上下方向/锁定键）复用
/// 同名映射；亮度、背光、电源、Mission Control 等 macOS 专有键用 0xE000 扩展段。
fn media_key_to_vk(code: u32) -> Option<(u32, bool)> {
    let vk = match code {
        0 => 0xAF,  // SOUND_UP
        1 => 0xAE,  // SOUND_DOWN
        4 => 0x14,  // CAPS_LOCK
        5 => 0x2F,  // HELP
        7 => 0xAD,  // MUTE
        8 => 0x26,  // UP_ARROW
        9 => 0x28,  // DOWN_ARROW
        10 => 0x90, // NUM_LOCK
        16 => 0xB3, // PLAY
        17 => 0xB0, // NEXT
        18 => 0xB1, // PREVIOUS
        // 亮度/电源/对比度/LaunchPanel(Mission Control)/Eject/镜像/快进快退/键盘背光
        other @ (2 | 3 | 6 | 11 | 12 | 13 | 14 | 15 | 19 | 20 | 21 | 22 | 23) => {
            0xE000 + other
        }
        _ => return None,
    };
    Some((vk, false))
}

fn button_name(btn: Button) -> Option<&'static str> {
    match btn {
        Button::Left => Some("LButton"),
        Button::Right => Some("RButton"),
        Button::Middle => Some("MButton"),
        Button::Unknown(3) => Some("XButton1"),
        Button::Unknown(4) => Some("XButton2"),
        _ => None,
    }
}

/// rdev 回调：只更新按键状态并投递事件，保持 CGEventTap 快速返回
fn on_event(event: Event) {
    match event.event_type {
        EventType::KeyPress(key) => key_event(key, true),
        EventType::KeyRelease(key) => key_event(key, false),
        EventType::ButtonPress(btn) => button_event(btn, true),
        EventType::ButtonRelease(btn) => button_event(btn, false),
        EventType::Wheel { delta_x, delta_y } => {
            if let Some(tx) = EVENT_TX.get() {
                let _ = tx.try_send(Ev::Wheel {
                    dx: delta_x,
                    dy: delta_y,
                    kind: super::rdev::last_scroll_kind(),
                });
            }
        }
        _ => {}
    }
}

fn key_event(key: Key, down: bool) {
    let Some((vk, extended)) = key_to_vk(key) else { return };
    // 先更新按下状态（add_modifier 依赖），再入队交给消费线程
    let was_down = crate::winutil::key_down(vk as i32);
    crate::winutil::set_key_down(vk, down);
    // macOS CapsLock 等切换键的状态同步：
    // 不能在 rdev 的 CGEventTap 回调内直接读取 CGEventSourceFlagsState，
    // 因为 listen-only 模式下回调先于系统事件分发触发，此时 toggle 位还未切换。
    // 改用延迟异步方式：让 UI 定时轮询 key_toggled（始终读系统权威状态），
    // 这里只需要保证 set_key_down 记录了 KeyPress/KeyRelease 的到达。
    // （NUM/ScrollLock 同理。）
    if matches!(vk, 0x14 | 0x90 | 0x91) {
        // 不调用 sync_lock_states() — 时机太早，读不到新状态
        // UI 层 key_toggled() 定时轮询 CGEventSourceFlagsState 会自然追上
    } else {
        crate::winutil::lock_key_event(vk as i32, down);
    }
    if let Some(tx) = EVENT_TX.get() {
        let _ = tx.try_send(Ev::Key {
            vk,
            extended,
            down,
            first: down && !was_down,
        });
    }
}

fn button_event(btn: Button, down: bool) {
    let Some(name) = button_name(btn) else { return };
    // 先更新物理按下状态：即使该按键被 skipShow 等过滤掉也要有按下反馈
    if let Some(bit) = mouse_bit(name) {
        let mask = 1u32 << bit;
        if down {
            MOUSE_DOWN_BITS.fetch_or(mask, Ordering::Relaxed);
        } else {
            MOUSE_DOWN_BITS.fetch_and(!mask, Ordering::Relaxed);
        }
    }
    if let Some(tx) = EVENT_TX.get() {
        let _ = tx.try_send(Ev::Button { name, down });
    }
}

fn reset_key_repeat(vk: u32) {
    let slot = if is_ctrl_vk(vk) { &CTRL_REPEAT_RECORD } else { &REPEAT_RECORD };
    slot.store(0, Ordering::Relaxed);
}

/// 按键按下：重复计数过滤 + 命名 + 统一走 PushTxt（needShowKey/统计/进程过滤都在其中）
fn handle_key(shared: &Arc<Shared>, vk: u32, extended: bool) {
    let is_ctrl = is_ctrl_vk(vk);
    let rep_atomic = if is_ctrl { &CTRL_REPEAT_RECORD } else { &REPEAT_RECORD };
    let name = vk_name(vk, extended);
    let (max, skipped) = {
        let cfg = shared.cfg.read().unwrap();
        let max = if is_ctrl { cfg.max_ctrlpress_count } else { cfg.max_keypress_count };
        (max, in_skip(&cfg.skip_keys(), &name))
    };
    if skipped || rep_atomic.load(Ordering::Relaxed) >= max {
        return;
    }
    rep_atomic.fetch_add(1, Ordering::Relaxed);
    let full_key = format!("{}{}", add_modifier(), name);
    crate::stats::push_txt(shared, &full_key, false);
}

/// 鼠标按键 / 滚轮
fn handle_mouse(shared: &Arc<Shared>, name: &str) {
    let (skipped, show_mouse) = {
        let cfg = shared.cfg.read().unwrap();
        (in_skip(&cfg.skip_keys(), name), cfg.show_mouse_event != 0)
    };
    if skipped || !show_mouse {
        return;
    }
    let full_key = format!("{}{}", add_modifier(), name);
    crate::stats::push_txt(shared, &full_key, true);
}

/// 滚动显示最小累计增量：触控板单事件增量小且 dx/dy 带正负抖动，
/// 低于该值的累计量视为噪声/微动，不显示
const WHEEL_MIN_DELTA: i64 = 10;

/// 滚动显示节流窗口：窗口内最多显示一条滚轮消息（约 4 次/秒）。
/// 惯性阶段事件直接丢弃。
const WHEEL_THROTTLE: Duration = Duration::from_millis(250);

/// 真鼠标滚轮节流窗口：一格一条消息优先跟手，120ms 内同方向合并，
/// 防止高速拨动时刷屏（约 8 次/秒）
const WHEEL_NOTCH_THROTTLE: Duration = Duration::from_millis(120);

/// 真鼠标滚轮显示入口：每格立即显示（不设死区——单格增量本身很小，
/// 走累计会导致"滚了却没有消息"）；仅同方向 120ms 内合并
fn wheel_notch(shared: &Arc<Shared>, name: &str, last: &mut Option<(String, Instant)>) {
    let now = Instant::now();
    if let Some((last_name, t)) = last {
        if last_name == name && now.duration_since(*t) < WHEEL_NOTCH_THROTTLE {
            return;
        }
    }
    *last = Some((name.to_string(), now));
    handle_mouse(shared, name);
}

/// 滚动累计到点后的显示判定：按累计增量的主导方向显示一条消息。
/// 触控板 60~120Hz 连发小步长事件，且斜划/抖动时 dx 与 dy 同时有值、
/// 符号在正负间摆动（否则会出现大量 WheelUp/WheelLeft 混刷），
/// 必须累计增量 + 时间窗合并。返回是否已显示（调用方据此复位累计值）。
fn wheel_flush(shared: &Arc<Shared>, acc: (i64, i64)) -> bool {
    if acc.1.abs() >= WHEEL_MIN_DELTA {
        let name = if acc.1 > 0 { "WheelUp" } else { "WheelDown" };
        handle_mouse(shared, name);
        return true;
    }
    if acc.0.abs() >= WHEEL_MIN_DELTA {
        let name = if acc.0 > 0 { "WheelRight" } else { "WheelLeft" };
        handle_mouse(shared, name);
        return true;
    }
    false
}

/// 热键字符 -> VK
fn char_to_vk(c: char) -> Option<u32> {
    let u = c.to_ascii_uppercase();
    match u {
        'A'..='Z' | '0'..='9' => Some(u as u32),
        '`' => Some(0xC0),
        '=' => Some(0xBB),
        ',' => Some(0xBC),
        '-' => Some(0xBD),
        '.' => Some(0xBE),
        '/' => Some(0xBF),
        '[' => Some(0xDB),
        '\\' => Some(0xDC),
        ']' => Some(0xDD),
        ';' => Some(0xBA),
        '\'' => Some(0xDE),
        _ => None,
    }
}

/// 检查 hotkey4Show 并切换 needShowKey（空串表示未启用）。
/// macOS 没有 RegisterHotKey，直接在事件流里比对修饰键状态。
fn check_hotkey(shared: &Arc<Shared>, vk: u32) -> bool {
    let hotkey = shared.cfg.read().unwrap().hotkey4_show.clone();
    if hotkey.trim().is_empty() {
        return false;
    }
    let mut need = [false; 4]; // ctrl, alt, shift, win(cmd)
    let mut main = None;
    for c in hotkey.trim().chars() {
        match c {
            '^' => need[0] = true,
            '!' => need[1] = true,
            '+' => need[2] = true,
            '#' => need[3] = true,
            _ => main = Some(c),
        }
    }
    let Some(ch) = main else { return false };
    if char_to_vk(ch) != Some(vk) {
        return false;
    }
    let down = |a: i32, b: i32| crate::winutil::key_down(a) || crate::winutil::key_down(b);
    if need[0] != down(0xA2, 0xA3)
        || need[1] != down(0xA4, 0xA5)
        || need[2] != down(0xA0, 0xA1)
        || need[3] != down(0x5B, 0x5C)
    {
        return false;
    }
    // 切换 needShowKey，并立即写回 ini（与 Web 设置界面双向同步）
    let (new_state, ini_path) = {
        let mut cfg = shared.cfg.write().unwrap();
        cfg.need_show_key = !cfg.need_show_key;
        (cfg.need_show_key, cfg.ini_path.clone())
    };
    let value = if new_state { "1" } else { "0" };
    crate::config::write_ini_value(&ini_path, "common", "needShowKey", value);
    crate::net::notify_server_config("common", "needShowKey", value);
    shared.show_key_generation.fetch_add(1, Ordering::Relaxed);
    true
}

/// 消费线程：按键命名、过滤、显示与统计都在这里完成
fn consume_events(shared: Arc<Shared>, rx: Receiver<Ev>) {
    // 滚轮节流状态：自上次显示以来累计的 (dx, dy) 与上次显示时间（触控板）
    let mut wheel_acc: (i64, i64) = (0, 0);
    let mut last_wheel: Option<Instant> = None;
    // 真鼠标滚轮：最近一次显示的方向与时间（一格一条消息）
    let mut last_notch: Option<(String, Instant)> = None;
    loop {
        if shared.exit.load(Ordering::Relaxed) {
            break;
        }
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Ev::Key { vk, extended, down, first }) => {
                if down {
                    // 命中热键时消费掉该按键（与 Windows RegisterHotKey 行为一致）
                    if first && check_hotkey(&shared, vk) {
                        continue;
                    }
                    handle_key(&shared, vk, extended);
                } else {
                    reset_key_repeat(vk);
                }
            }
            Ok(Ev::Button { name, down }) => {
                if down {
                    handle_mouse(&shared, name);
                } else {
                    REPEAT_RECORD.store(0, Ordering::Relaxed);
                }
            }
            Ok(Ev::Wheel { dx, dy, kind }) => {
                if kind == 2 {
                    // 触控板惯性滚动：松手后系统仍以 60~120Hz 灌入约 1 秒小事件，
                    // 完全丢弃（松手前最后一次主动滚动已显示过），并清空累计值
                    wheel_acc = (0, 0);
                } else if kind == 1 {
                    // 触控板触摸阶段：累计增量，节流窗口到点且累计量
                    // 超过死区时，按主导方向只显示一条消息（防正负抖动刷屏）
                    wheel_acc.0 += dx;
                    wheel_acc.1 += dy;
                    let due = last_wheel
                        .map_or(true, |t| Instant::now().duration_since(t) >= WHEEL_THROTTLE);
                    if due && wheel_flush(&shared, wheel_acc) {
                        wheel_acc = (0, 0);
                        last_wheel = Some(Instant::now());
                    }
                } else {
                    // 真鼠标滚轮（及不报 phase 的来源）：一格一条消息立即显示，
                    // 不走死区累计——单格增量小，累计会导致"滚了却无消息"
                    if dy > 0 {
                        wheel_notch(&shared, "WheelUp", &mut last_notch);
                    } else if dy < 0 {
                        wheel_notch(&shared, "WheelDown", &mut last_notch);
                    }
                    if dx > 0 {
                        wheel_notch(&shared, "WheelRight", &mut last_notch);
                    } else if dx < 0 {
                        wheel_notch(&shared, "WheelLeft", &mut last_notch);
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }
}

/// 检查"辅助功能"授权（AXIsProcessTrustedWithOptions，prompt=false 不触发系统弹窗）
#[cfg(target_os = "macos")]
fn is_accessibility_trusted() -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::string::CFString;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> u8;
    }

    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::false_value();
    let dict = CFDictionary::from_CFType_pairs(&[(key, value)]);
    unsafe { AXIsProcessTrustedWithOptions(dict.as_concrete_TypeRef()) != 0 }
}

/// 弹辅助功能授权提示，返回用户是否选择"去授权"
/// （经 osascript，避免引入 AppKit 绑定依赖）
#[cfg(target_os = "macos")]
fn prompt_accessibility_dialog(lang: crate::i18n::Lang) -> bool {
    let (script, grant_label) = crate::i18n::macos::accessibility_dialog(lang);
    std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).contains(grant_label))
        .unwrap_or(false)
}

/// 弹授权异常提示框（仅提示，无后续动作）
#[cfg(target_os = "macos")]
fn prompt_accessibility_failed(lang: crate::i18n::Lang) {
    let script = crate::i18n::macos::accessibility_failed_dialog(lang);
    let _ = std::process::Command::new("osascript").arg("-e").arg(script).status();
}

/// 跳转到 系统设置 → 隐私与安全性 → 辅助功能
#[cfg(target_os = "macos")]
fn open_accessibility_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

/// 启动输入捕获线程。rdev（CGEventTap）阻塞在自己的线程里，
/// 返回的线程只等待退出标志，保证主线程 join 不会卡死。
pub fn start(shared: Arc<Shared>) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("input-macos".into())
        .spawn(move || {
            let (tx, rx) = bounded(EVENT_QUEUE_SIZE);
            let _ = EVENT_TX.set(tx);

            let consumer_shared = shared.clone();
            std::thread::Builder::new()
                .name("input-consumer".into())
                .spawn(move || consume_events(consumer_shared, rx))
                .expect("spawn input consumer");

            let tap_shared = shared.clone();
            std::thread::Builder::new()
                .name("input-tap".into())
                .spawn(move || {
                    // 未授权提示只弹一次，避免每次循环都打扰
                    let mut prompted = false;
                    loop {
                        if is_accessibility_trusted() {
                            // 读配置选择 tap location：Session 捕获所有来源，HID 只捕获物理硬件
                            let location = if tap_shared.cfg.read().unwrap().timeline_virtual_input {
                                CGEventTapLocation::Session
                            } else {
                                CGEventTapLocation::HID
                            };
                            match listen_with_location(on_event, location) {
                                Ok(()) => break,
                                Err(e) => {
                                    eprintln!("input: rdev listen failed: {:?}", e);
                                    std::thread::sleep(Duration::from_secs(5));
                                    continue;
                                }
                            }
                        }
                        if tap_shared.exit.load(Ordering::Relaxed) {
                            break;
                        }

                        if !prompted {
                            prompted = true;
                            // 首次查询到无权限：自动弹提示（含"更新需先移除旧条目"的说明）
                            if prompt_accessibility_dialog(tap_shared.lang()) {
                                open_accessibility_settings();
                            }
                            // 之后每 1 秒检查一次，30 秒内拿到授权立即开始捕获；
                            // 检查期间不再弹框，避免反复打扰
                            let deadline = Instant::now() + Duration::from_secs(30);
                            while !is_accessibility_trusted()
                                && !tap_shared.exit.load(Ordering::Relaxed)
                                && Instant::now() < deadline
                            {
                                std::thread::sleep(Duration::from_secs(1));
                            }
                            if tap_shared.exit.load(Ordering::Relaxed) {
                                break;
                            }
                            // 30 秒后仍未获得授权：弹异常提示（只弹一次）
                            if !is_accessibility_trusted() {
                                prompt_accessibility_failed(tap_shared.lang());
                            }
                        }

                        // 之后无限静默等待，授权后立即开始捕获
                        while !is_accessibility_trusted()
                            && !tap_shared.exit.load(Ordering::Relaxed)
                        {
                            std::thread::sleep(Duration::from_millis(500));
                        }
                        if tap_shared.exit.load(Ordering::Relaxed) {
                            break;
                        }
                    }
                })
                .expect("spawn rdev listen");

            while !shared.exit.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(200));
            }
        })
        .expect("spawn input thread")
}

/// macOS 每次按键都实时读取配置，无需像 Windows 那样缓存钩子参数。
/// 保留该函数以兼容 net.rs 配置热重载时的调用。
pub fn refresh_hook_params() {}
