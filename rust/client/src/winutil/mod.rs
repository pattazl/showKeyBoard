//! 系统相关工具：显示器 / 前台应用 / 锁屏 / 窗口样式 / 字体测量 / 图标。
//! Windows 与 macOS 各自实现，对外接口保持一致。
#![allow(dead_code)]

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

/// 前台应用路径是否为「取不到」的兜底占位值。
///
/// `foreground_proc_path()` 在无法拿到真实可执行文件路径时会返回占位串，
/// 而不是空字符串，若直接落库会污染时间轴与应用统计：
/// - 两平台共有：`NotFoundActive`（无前台窗口 / 无 pid）
/// - macOS：`PID:<pid>`（proc_pidpath 读不到路径，见 macos.rs 的 foreground_proc_path）
/// - Windows：`Unknown`（进程路径为空且窗口无标题，见 windows.rs 的 foreground_proc_path）
pub fn app_path_unresolved(path: &str) -> bool {
    let p = path.trim();
    p.is_empty() || p == "NotFoundActive" || p == "Unknown" || p.starts_with("PID:")
}
