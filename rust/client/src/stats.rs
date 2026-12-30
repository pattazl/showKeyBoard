//! 统计核心：对应 AHK common.ahk / dialog.ahk 中的
//! PushTxt / RecordKey / AddRecord / AddKeyToMap / GetMinuteData(Core) / recordHistory
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use serde::Serialize;

use crate::config::Config;
use crate::winutil;

/// 分钟记录（对应 AHK MinuteRecords 元素）
#[derive(Clone, Debug, Serialize)]
pub struct MinuteRec {
    #[serde(rename = "Minute")]
    pub minute: String,
    #[serde(rename = "MouseCount")]
    pub mouse_count: i64, // 注意：非最终态时为全量累计值，变化时转为差值
    #[serde(rename = "KeyCount")]
    pub key_count: i64,
    #[serde(rename = "Distance")]
    pub distance: i64,
    #[serde(rename = "LastFlag", skip_serializing_if = "Option::is_none")]
    pub last_flag: Option<i32>,
    #[serde(rename = "Apps")]
    pub apps: BTreeMap<String, AppCount>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct AppCount {
    #[serde(rename = "Mouse")]
    pub mouse: i64,
    #[serde(rename = "Key")]
    pub key: i64,
}

/// 全局统计（对应 AHK AllKeyRecord + 相关全局变量）
pub struct Stats {
    pub keys: BTreeMap<String, i64>,
    pub minute_recs: Vec<MinuteRec>,
    pub record_history: Vec<String>, // 新的在前（InsertAt(1)）
    pub tick: i64,
    pub update_time: String,
    pub mouse_distance: i64,
    pub mouse_start: (i32, i32),
    pub global_key_count: i64,
    pub global_mouse_count: i64,
    pub pre_push_key: String,
    pub dirty: bool,
    pub proc_cache: winutil::ProcPathCache,
}

impl Stats {
    pub fn new() -> Stats {
        Stats {
            keys: BTreeMap::new(),
            minute_recs: Vec::new(),
            record_history: Vec::new(),
            tick: winutil::now_ms(),
            update_time: String::new(),
            mouse_distance: 0,
            mouse_start: (0, 0),
            global_key_count: 0,
            global_mouse_count: 0,
            pre_push_key: String::new(),
            dirty: false,
            proc_cache: winutil::ProcPathCache::new(),
        }
    }

    fn add_key(&mut self, key: &str) {
        if key.is_empty() {
            return;
        }
        *self.keys.entry(key.to_string()).or_insert(0) += 1;
    }

    /// GetProcPath + preAppName 转换
    fn proc_path(&mut self, cfg: &Config) -> String {
        if winutil::system_locked() {
            return String::new(); // 锁屏不记录
        }
        let mut path = self.proc_cache.get();
        if path.is_empty() {
            return path;
        }
        if cfg.pre_app_name_enable {
            for rule in &cfg.pre_app_name_list {
                if let Some(re) = &rule.regex {
                    if re.is_match(&path) {
                        path = rule.replacement.clone();
                        break;
                    }
                } else if rule.pattern == path {
                    path = rule.replacement.clone();
                    break;
                }
            }
        }
        path
    }

    /// GetMinuteDataCore(isMouse, isPress) 的移植
    pub fn minute_data(&mut self, cfg: &Config, is_mouse: bool, is_press: bool) {
        if !cfg.record_minute {
            return;
        }
        let curr_minute = winutil::now_string(true);
        let (init_mouse, init_key) = if is_press {
            (if is_mouse { 1 } else { 0 }, if is_mouse { 0 } else { 1 })
        } else {
            (0, 0)
        };
        let app_path = self.proc_path(cfg);
        if app_path.is_empty() {
            return;
        }
        let mut apps = BTreeMap::new();
        apps.insert(
            app_path.clone(),
            AppCount { mouse: init_mouse, key: init_key },
        );
        let curr_data = MinuteRec {
            minute: curr_minute.clone(),
            mouse_count: self.global_mouse_count,
            key_count: self.global_key_count,
            distance: self.mouse_distance,
            last_flag: None,
            apps,
        };

        let len = self.minute_recs.len();
        let max_len = 10usize;
        if len > max_len {
            self.minute_recs.remove(0);
        }
        let len = self.minute_recs.len();
        if len == 0 {
            self.minute_recs.push(curr_data);
            return;
        }
        let is_new_minute = self.minute_recs[len - 1].minute != curr_minute;
        if is_new_minute {
            // 更新之前的数据：由总数变成差值
            let last = self.minute_recs.last_mut().unwrap();
            last.mouse_count = self.global_mouse_count - last.mouse_count;
            last.key_count = self.global_key_count - last.key_count;
            last.distance = self.mouse_distance - last.distance;
            let empty = last.mouse_count == 0 && last.key_count == 0 && last.distance < 50;
            if empty {
                self.minute_recs[len - 1] = curr_data;
            } else {
                self.minute_recs.push(curr_data);
            }
        } else if is_press {
            let last = self.minute_recs.last_mut().unwrap();
            match last.apps.get_mut(&app_path) {
                Some(c) => {
                    if is_mouse {
                        c.mouse += 1;
                    } else {
                        c.key += 1;
                    }
                }
                None => {
                    last.apps.insert(app_path, AppCount { mouse: init_mouse, key: init_key });
                }
            }
        }
    }

    /// AddRecord：统计 + 分钟 + 进程维度
    fn add_record(&mut self, cfg: &Config, key: &str, is_mouse: bool) {
        if cfg.stat_proc_info {
            // GetAppInfo：以 App-Key- / App-Mouse- 维度汇总
            let path = self.proc_path(cfg);
            if !path.is_empty() {
                let app_key = if is_mouse {
                    format!("App-Mouse-{}", path)
                } else {
                    format!("App-Key-{}", path)
                };
                self.add_key(&app_key);
            }
        }
        if cfg.record_minute {
            if is_mouse {
                self.global_mouse_count += 1;
            } else {
                self.global_key_count += 1;
            }
            self.minute_data(cfg, is_mouse, true);
        }
        self.add_key(key);
    }

    /// RecordKey：分解修饰键统计（<^ -> LControl 等，重复计数修正）
    pub fn record_key(&mut self, cfg: &Config, txt: &str, is_mouse: bool) {
        self.add_record(cfg, txt, is_mouse);
        const MAPPING: [(&str, &str); 8] = [
            ("<^", "LControl"), (">^", "RControl"),
            ("<#", "LWin"), (">#", "RWin"),
            ("<!", "LAlt"), (">!", "RAlt"),
            ("<+", "LShift"), (">+", "RShift"),
        ];
        // 修饰键前缀始终位于 txt 开头（add_modifier 输出在前、按键名在后）。
        // 逐个前缀剥离：每剥离一个符号就对应记录该修饰键，并修正重复计数；
        // 剥离后的剩余串作为纯按键名再记录一次。
        // 原先用 left.to_string() + left.replace(sym,"") 每次含符号都重新分配 String，
        // 改为前缀切片后整个过程零堆分配（仅最终 pre_push_key 需一次 to_string）。
        let mut rest = txt;
        let mut stripped_any = false;
        loop {
            let mut matched = false;
            for (sym, name) in MAPPING {
                if let Some(next) = rest.strip_prefix(sym) {
                    if self.pre_push_key == name {
                        if let Some(c) = self.keys.get_mut(name) {
                            *c -= 1; // 重复计数修正（与 AHK 一致）
                        }
                    }
                    self.add_record(cfg, name, is_mouse);
                    rest = next;
                    stripped_any = true;
                    matched = true;
                    break; // 重新从第一个符号匹配剩余串（保持原 MAPPING 遍历顺序）
                }
            }
            if !matched {
                break;
            }
        }
        if stripped_any {
            self.add_record(cfg, rest, is_mouse);
        }
        self.pre_push_key = txt.to_string();
        self.update_time = winutil::now_string(false);
        if cfg.record_minute {
            // MinuteRecords 引用由序列化时动态附加
        }
        if cfg.record_history_max > 0 {
            if self.record_history.len() >= cfg.record_history_max {
                self.record_history.pop(); // 移除结尾（与 AHK RemoveAt(arrLen) 一致）
            }
            self.record_history.insert(0, txt.to_string());
        }
        self.dirty = true; // AutoSendData
    }
}

/// 跨线程共享状态
pub struct Shared {
    pub cfg: RwLock<Config>,
    pub stats: Mutex<Stats>,
    pub monitors: RwLock<Vec<winutil::Rect>>,
    pub screen_bounds: Mutex<(i32, i32, i32, i32)>, // minLeft,minTop,maxRight,maxBottom
    pub ui_tx: crossbeam_channel::Sender<String>,
    /// 实时按键文本 -> 广播给 ahkKeyShow 显示端（对应 AHK handleWS.sendText）
    pub ws_tx: crossbeam_channel::Sender<String>,
    pub exit: AtomicBool,
    /// 退出后是否重新拉起客户端（托盘“重启程序”/跨夜自动重启）
    pub restart: AtomicBool,
    pub pcinfo_dirty: AtomicI32, // SendPCInfo flag（0 不发，否则发送对应 flag）
    pub show_key_generation: AtomicU64,
    pub version: String,
    pub major_version: String,
}

impl Shared {
    pub fn new(
        cfg: Config,
        ui_tx: crossbeam_channel::Sender<String>,
        ws_tx: crossbeam_channel::Sender<String>,
    ) -> Arc<Shared> {
        let full = env_full_version();
        let major = {
            let parts: Vec<&str> = full.split('.').collect();
            if parts.len() >= 2 {
                format!("{}.{}", parts[0], parts[1])
            } else {
                full.clone()
            }
        };
        Arc::new(Shared {
            cfg: RwLock::new(cfg),
            stats: Mutex::new(Stats::new()),
            monitors: RwLock::new(Vec::new()),
            screen_bounds: Mutex::new((0, 0, 0, 0)),
            ui_tx,
            ws_tx,
            exit: AtomicBool::new(false),
            restart: AtomicBool::new(false),
            pcinfo_dirty: AtomicI32::new(0),
            show_key_generation: AtomicU64::new(0),
            version: full,
            major_version: major,
        })
    }

    /// 当前界面语言（读 ini 的 defaultLang）
    pub fn lang(&self) -> crate::i18n::Lang {
        crate::i18n::Lang::from_ini(&self.cfg.read().unwrap().default_lang)
    }
}

pub fn env_full_version() -> String {
    // FULL_VERSION 由 build.rs 通过 cargo:rustc-env 在编译期注入，
    // 必须用 env! 宏（而非 std::env::var 运行时查进程环境）读取。
    // option_env! 在变量未设置时返回 None，直接 rustc 编译时才会触发。
    option_env!("FULL_VERSION")
        .filter(|v| !v.is_empty())
        .map(|v| v.to_string())
        .unwrap_or_else(|| format!("{}", env!("CARGO_PKG_VERSION")))
}

/// PushTxt 的完整移植：显示过滤 + 记录
///
/// 两个参数语义（与 showKeyBoard.desc.ini 一致）：
/// - activeWindowProc：匹配的活跃进程才**显示**按键浮窗（显示过滤）
/// - monitorProc：匹配的进程才**记录**按键统计（记录过滤）
/// 二者独立，互不影响。
///
/// 锁顺序约定：stats 锁必须先于 cfg 读锁获取（与 build_data_body 一致），
/// 避免 push_txt(cfg→stats) 与 build_data_body(stats→cfg) 形成 AB-BA 死锁。
/// 因此这里不再 clone 整个 Config（每次按键 ~50 次堆分配会导致 Windows 分配器
/// 碎片化、常驻内存持续膨胀），而是分阶段读取。
pub fn push_txt(shared: &Shared, txt: &str, is_mouse: bool) {
    // 一次性读取所有需要的配置字段（原先分 3 次获取 cfg 读锁，每次按键
    // 3 次 RwLock 原子操作；合并为 1 次，显著降低热路径锁竞争与原子开销）。
    // 锁顺序约定：不在此持锁期间获取 stats 锁（stats 锁须先于 cfg 读锁）。
    let (
        need_proc_name,
        want_show,
        want_record,
        active_re,
        monitor_re,
        hide_pwd,
        active_empty,
        monitor_empty,
    ) = {
        let cfg = shared.cfg.read().unwrap();
        let is_mouse_show = !is_mouse || (cfg.show_mouse_event >> 1 & 1) == 1;
        let is_mouse_record = !is_mouse || (cfg.show_mouse_event & 1) == 1;
        let want_show = cfg.need_show_key && is_mouse_show;
        let want_record = cfg.need_record_key && is_mouse_record;
        // 仅当确实需要进程名做匹配时才查询前台进程（OpenProcess 代价较高）
        let need_proc_name = want_show && !cfg.active_window_proc.is_empty()
            || want_record && !cfg.monitor_proc.is_empty();
        (
            need_proc_name,
            want_show,
            want_record,
            cfg.active_window_proc_re.clone(),
            cfg.monitor_proc_re.clone(),
            cfg.hide_in_win_pwd,
            cfg.active_window_proc.is_empty(),
            cfg.monitor_proc.is_empty(),
        )
    };

    // 惰性查询进程名（不持锁）
    let proc_name = if need_proc_name {
        winutil::foreground_proc_name()
    } else {
        String::new()
    };

    // 阶段 1：显示过滤（needShowKey + activeWindowProc）
    let should_show = want_show
        && (active_empty
            || active_re
                .as_ref()
                .map_or(false, |re| re.is_match(&proc_name)));
    if should_show {
        // 仅在确实要显示时构造 mask_txt，避免无谓堆分配
        let mask_txt = if hide_pwd && !is_mouse && winutil::focus_is_password() {
            "*".to_string()
        } else {
            txt.to_string()
        };
        let _ = shared.ui_tx.send(mask_txt);
    }

    // 阶段 2：记录过滤（needRecordKey + monitorProc 匹配才记录）
    let need_record = want_record
        && (monitor_empty
            || monitor_re
                .as_ref()
                .map_or(false, |re| re.is_match(&proc_name)));
    if need_record {
        let mut stats = shared.stats.lock().unwrap();
        let cfg = shared.cfg.read().unwrap();
        // 采集 input 事件（Manic Time timeline 用）
        // 活跃/空闲段划分只需要 input 事件本身；App 使用时间统计才需要 app_path（受 stat_proc_info 开关控制）
        // timeline_record_enabled = false 时完全跳过（节省 DB 写入）
        if cfg.timeline_record_enabled {
            let app_path = if cfg.stat_proc_info {
                let path = stats.proc_path(&cfg);
                if path.is_empty() { None } else { Some(path) }
            } else {
                None
            };
            let merge_sec = cfg.timeline_merge_window_sec;
            let merge_strict = cfg.timeline_merge_window_strict;
            crate::server::write_input_event(app_path, Some(merge_sec), merge_strict);
        }
        stats.record_key(&cfg, txt, is_mouse);
    }
}

/// 鼠标移动距离累计（GetDistanceCore）
/// 当 timelineRecordEnabled + timelineMouseMoveActive 均开启时，
/// 有实际位移（dist > 0）会额外写一条 input 事件到 timeline，让鼠标移动也标记为活跃。
pub fn add_mouse_distance(shared: &Shared, x: i32, y: i32) {
    // 先读取配置，避免后续 stats→cfg 锁顺序形成 AB-BA 死锁
    let (timeline_on, mouse_move_as_active, merge_sec, merge_strict) = {
        let cfg = shared.cfg.read().unwrap();
        (cfg.timeline_record_enabled, cfg.timeline_mouse_move_active,
         cfg.timeline_merge_window_sec, cfg.timeline_merge_window_strict)
    };

    let bounds = *shared.screen_bounds.lock().unwrap();
    let (min_left, min_top, max_right, max_bottom) = bounds;
    if x < min_left || x > max_right || y < min_top || y > max_bottom {
        if y > max_bottom * 100 || x > max_right * 100 {
            return; // 锁屏等异常坐标，直接丢弃
        }
        shared.pcinfo_dirty.store(1, Ordering::Relaxed); // SendPCInfo(1)
        return;
    }

    // 先完成距离累计 + 计算本次是否有位移，释放 stats 锁后再写 DB（避免持锁期间 I/O）
    let dist = {
        let mut stats = shared.stats.lock().unwrap();
        let dx = (x - stats.mouse_start.0) as f64;
        let dy = (y - stats.mouse_start.1) as f64;
        let d = (dx * dx + dy * dy).sqrt() as i64;
        if d > 0 {
            let new_total = stats.mouse_distance + d;
            stats.mouse_distance = new_total;
            stats.keys.insert("mouseDistance".into(), new_total);
            stats.mouse_start = (x, y);
        }
        d
    };

    // 有实际位移 && timeline 采集 && 鼠标移动视为活跃 → 写 input 事件
    // timeline_merge_window_sec 的合并窗口会自动将高频移动合并为一条，DB 写入不会膨胀
    if dist > 0 && timeline_on && mouse_move_as_active {
        let app_path = {
            let cfg = shared.cfg.read().unwrap();
            crate::server::resolve_app_path(&cfg)
        };
        crate::server::write_input_event(app_path, Some(merge_sec), merge_strict);
    }
}
