//! 内嵌 HTTP/WS 服务端（原 showkeyboard_server 功能迁入客户端进程）。
//!
//! 与客户端在同一进程内运行：客户端主线程跑 Slint UI/输入钩子/托盘，
//! 服务端在独立线程的 tokio runtime 上跑 axum + 后台任务。
//! 客户端通过本模块暴露的同步 API 直接进程内调用，不再走 HTTP/WS 外发。

pub mod config;
pub mod db;
pub mod font;
pub mod handlers;
pub mod models;
pub mod tasks;
pub mod websocket;

use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tokio::sync::{broadcast, Notify, RwLock};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use log::{info, warn};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;

/// 最近一次 input 事件的时间戳（毫秒），供阻止休眠检测线程判断是否需要跳过。
/// input 本身就代表用户活跃，有 input 时无需再查询 powercfg。
static LAST_INPUT_TS: AtomicI64 = AtomicI64::new(0);

/// 最近一次**真正写入 DB** 的 input 事件快照：
///   (insert_ts, insert_path, last_path_change_ts)
/// 三个字段：
///   insert_ts / insert_path:    mergeWindow 合并判断用（窗口内 同path → SKIP）
///   last_path_change_ts:       抖动抑制用（连续 path 切换间隔 < 300ms → SKIP）
///
/// INSERT 触发条件（全部满足才 INSERT）：
///   1. 窗口过期  OR  path 变了
///   2. 如果 path 变了 → 两次 path 变化间隔 ≥ PATH_CHANGE_MIN_GAP
static LAST_INPUT_INSERT: Mutex<(i64, Option<String>, i64)> = Mutex::new((0, None, 0));

/// path 变化抖动抑制阈值（ms）：两次 path 切换间隔小于此值视为抖动，跳过。
/// 正常 Alt+Tab 切换 ≥ 1s，快速拖动/手滑 Alt+Tab 一般 < 300ms。
const PATH_CHANGE_MIN_GAP_MS: i64 = 300;

pub type AppState = Arc<RwLock<SharedState>>;

pub struct SharedState {
    pub config: config::AppConfig,
    pub db_path: String,
    pub base_dir: String,
    /// 用户数据目录（%USERPROFILE%\Documents\ShowKeyBoard）
    pub data_dir: String,
    pub desc_ini_path: String,
    pub user_ini_path: String,
    pub key_list_path: String,
    pub ui_path: String,
    pub network_ip: Vec<String>,
    pub info_pc: serde_json::Value,
    /// WebSocket broadcast: (target_type, message)
    /// target_type: "" = web, "ahkKeyShow" = key display
    pub ws_tx: broadcast::Sender<(String, String)>,
    pub pre_data: serde_json::Value,
    /// 最近一次上报的统计数据快照（tick 不会被归档置零），供新页面连接时回推
    pub last_data: serde_json::Value,
    pub last_minute_record: serde_json::Value,
    pub last_flag_record: serde_json::Value,
    pub shutdown_notify: Arc<Notify>,
    pub clean_notify: Arc<Notify>,
    /// 进程内配置推送：服务端 set_para 变更配置后，把 {common,dialog} 推给客户端。
    pub client_config_tx: Option<crossbeam_channel::Sender<serde_json::Value>>,
}

/// 服务端句柄：客户端其它线程据此进程内调用服务端逻辑。
pub struct ServerHandle {
    pub state: AppState,
    pub handle: tokio::runtime::Handle,
    pub ws_tx: broadcast::Sender<(String, String)>,
    /// 优雅关闭信号（axum serve + WebSocket 长连接同时订阅）
    pub shutdown_notify: Arc<Notify>,
    /// 服务线程句柄：关闭时 join，确保监听端口已释放
    pub serve_thread: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
}

static HANDLE: std::sync::OnceLock<ServerHandle> = std::sync::OnceLock::new();

fn handle() -> Option<&'static ServerHandle> {
    HANDLE.get()
}

/// 启动内嵌服务端：同步完成 配置加载 / DB 初始化 / 端口绑定（含重试），
/// 随后在后台线程运行 tokio runtime（axum + 后台任务）。
/// `allow_port_fallback`：端口被占用时是否顺延尝试下一个端口。
/// 正常启动为 true；由“重启程序”拉起的子进程为 false（端口必须沿用原值）。
/// 返回最终绑定的端口。`client_config_tx` 用于服务端→客户端的配置推送。
pub fn start(
    client_config_tx: crossbeam_channel::Sender<serde_json::Value>,
    allow_port_fallback: bool,
) -> Result<u16, String> {
    if HANDLE.get().is_some() {
        return Err("server already started".to_string());
    }
    // 与原 server main 一致：GUI 应用下 stdout/stderr 已分离，日志走 env_logger（被丢弃亦可）
    let _ = env_logger::try_init_from_env(
        env_logger::Env::default().default_filter_or("info"),
    );

    let exe_dir = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or_else(|| "no exe dir".to_string())?
        .to_path_buf();
    let cwd = exe_dir.clone();
    // base_dir：旧数据迁移根（安装根），与旧 server 的 base_dir 语义一致
    let base_dir = exe_dir.clone();
    // 服务端资源目录：desc.ini / ui / 旧 records.db 所在。
    // 旧独立 server 的 exe 就在 httpdist/dist（其 exe_dir 即资源目录）；
    // 合并后 client exe 在安装根，资源下移到 <exe>/httpdist/dist。
    let resource_dir = {
        let cand = exe_dir.join("httpdist").join("dist");
        if cand.join("showKeyBoard.desc.ini").exists() {
            cand
        } else {
            exe_dir.clone()
        }
    };

    let data_dir = data_dir_root(&exe_dir);
    if let Err(e) = std::fs::create_dir_all(&data_dir) {
        warn!("failed to create data dir {:?}: {}", data_dir, e);
    }
    // 旧版本 dbs/backup/share 可能留在安装根或资源目录，一并迁移到用户数据目录
    for legacy_root in [&base_dir, &resource_dir] {
        migrate_legacy_dirs(legacy_root, &data_dir);
    }
    migrate_dir_if_absent(&resource_dir.join("uploads"), &data_dir.join("uploads"));

    let desc_path = resource_dir.join("showKeyBoard.desc.ini");
    let user_ini_path = data_dir.join("showKeyBoard.ini");
    if !user_ini_path.exists() {
        let legacy = config::find_config_file(&resource_dir, &cwd, "showKeyBoard.ini");
        if legacy.exists() && legacy != user_ini_path {
            let _ = std::fs::copy(&legacy, &user_ini_path);
        }
    }

    let mut config = config::AppConfig::load_with_override(&desc_path, &user_ini_path);

    let db_filename = config.db_path.trim_start_matches("./");
    let db_path = {
        let user_db = data_dir.join(db_filename);
        if user_db.exists() {
            user_db.to_string_lossy().to_string()
        } else {
            let candidates: Vec<std::path::PathBuf> = vec![
                cwd.join(db_filename),
                base_dir.join(db_filename),
                exe_dir.join(db_filename),
                resource_dir.join(db_filename),
            ];
            if let Some(legacy) = candidates.iter().find(|p| p.exists()) {
                match std::fs::copy(legacy, &user_db) {
                    Ok(_) => user_db.to_string_lossy().to_string(),
                    Err(e) => {
                        warn!("Failed to migrate records.db: {}", e);
                        legacy.to_string_lossy().to_string()
                    }
                }
            } else {
                user_db.to_string_lossy().to_string()
            }
        }
    };

    let ui_path = if std::path::Path::new(&config.ui_path).is_absolute() {
        config.ui_path.clone()
    } else {
        resource_dir.join(&config.ui_path).to_string_lossy().to_string()
    };

    db::init_database(&db_path).map_err(|e| format!("init db failed: {}", e))?;

    // 建 runtime：多线程 + 全部能力（网络/时间/阻塞任务）
    // worker_threads 限制到 4：ShowKeyBoard 只有本地 HTTP + WebSocket + SQLite spawn_blocking，
    // 默认取 CPU 核数太奢侈（8 核机器 = 8 worker），4 个足够应对每秒 1~2 次上报 + 少量阻塞任务。
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;

    // 端口绑定（含重试）在调用线程 block_on 完成，保证 start 返回时服务已就绪
    let (listener, port) = runtime.block_on(async {
        // 正常启动：端口被占用时顺延 +1，最多再试 5 次；全部失败由调用方弹框报错。
        // 重启（allow_port_fallback=false）只用原端口，避免端口漂移。
        let max_port_attempts: u16 = if allow_port_fallback { 6 } else { 1 };
        let initial_port = config.port;
        let mut port = initial_port;
        let listener = loop {
            let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
            match tokio::net::TcpListener::bind(addr).await {
                Ok(l) => break l,
                Err(e) => {
                    let attempts = port - initial_port + 1;
                    if attempts >= max_port_attempts {
                        return Err(format!(
                            "bind port {}..{} failed: {}",
                            initial_port, port, e
                        ));
                    }
                    port += 1;
                }
            }
        };
        Ok::<_, String>((listener, port))
    })?;

    if port != config.port {
        config.port = port;
        config
            .common
            .insert("serverPort".to_string(), port.to_string());
        let _ = config.save(&user_ini_path);
    }

    let key_list_path = data_dir.join("KeyList.txt");
    if !key_list_path.exists() {
        for name in ["KeyList.txt", "keyList.txt"] {
            let legacy = config::find_config_file(&resource_dir, &cwd, name);
            if legacy.exists() && legacy != key_list_path {
                if std::fs::copy(&legacy, &key_list_path).is_ok() {
                    break;
                }
            }
        }
    }
    let key_list_path = key_list_path.to_string_lossy().to_string();

    let network_ip: Vec<String> = match local_ip_address::list_afinet_netifas() {
        Ok(interfaces) => interfaces
            .iter()
            .filter(|(_, ip)| ip.is_ipv4() && !ip.is_loopback())
            .map(|(_, ip)| format!("{}:{}", ip, port))
            .collect(),
        Err(_) => Vec::new(),
    };

    let (ws_tx, _) = broadcast::channel::<(String, String)>(1024);
    let shutdown_notify = Arc::new(Notify::new());

    let shared_state = Arc::new(RwLock::new(SharedState {
        config,
        db_path,
        base_dir: base_dir.to_string_lossy().to_string(),
        data_dir: data_dir.to_string_lossy().to_string(),
        desc_ini_path: desc_path.to_string_lossy().to_string(),
        user_ini_path: user_ini_path.to_string_lossy().to_string(),
        key_list_path,
        ui_path: ui_path.clone(),
        network_ip,
        info_pc: serde_json::Value::Object(serde_json::Map::new()),
        ws_tx: ws_tx.clone(),
        pre_data: serde_json::Value::Object(serde_json::Map::new()),
        last_data: serde_json::Value::Null,
        last_minute_record: serde_json::Value::Null,
        last_flag_record: serde_json::Value::Null,
        shutdown_notify: shutdown_notify.clone(),
        clean_notify: Arc::new(Notify::new()),
        client_config_tx: Some(client_config_tx),
    }));

    let server_handle = ServerHandle {
        state: shared_state.clone(),
        handle: runtime.handle().clone(),
        ws_tx,
        shutdown_notify: shutdown_notify.clone(),
        serve_thread: std::sync::Mutex::new(None),
    };
    HANDLE
        .set(server_handle)
        .map_err(|_| "server already started".to_string())?;

    // 后台线程持有 runtime，跑 axum + 后台任务
    let serve_state = shared_state.clone();
    let serve_thread = std::thread::Builder::new()
        .name("skb-server".into())
        .spawn(move || {
            runtime.block_on(async move {
                tasks::start(serve_state.clone());
                let app = build_router(serve_state.clone());
                let shutdown = serve_state
                    .read()
                    .await
                    .shutdown_notify
                    .clone();
                let _ = axum::serve(listener, app)
                    .with_graceful_shutdown(async move {
                        shutdown.notified().await;
                    })
                    .await;
            });
        })
        .map_err(|e| e.to_string())?;
    if let Some(h) = handle() {
        *h.serve_thread.lock().unwrap() = Some(serve_thread);
    }

    info!("ShowKeyBoard embedded server listening on http://127.0.0.1:{}", port);
    Ok(port)
}

fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let ui_path = state
        .try_read()
        .map(|s| s.ui_path.clone())
        .unwrap_or_default();

    Router::new()
        .route("/", get(websocket::root_handler))
        .nest_service("/Setting", ServeDir::new(&ui_path))
        .nest_service("/Today", ServeDir::new(&ui_path))
        .nest_service("/History", ServeDir::new(&ui_path))
        .nest_service("/Statistics", ServeDir::new(&ui_path))
        .nest_service("/Export", ServeDir::new(&ui_path))
        .nest_service("/Timeline", ServeDir::new(&ui_path))
        .route("/getPara", post(handlers::get_para))
        .route("/setPara", post(handlers::set_para))
        .route("/exit", post(handlers::exit_server))
        .route("/data", post(handlers::upload_data))
        .route("/sendPCInfo", post(handlers::send_pc_info))
        .route("/historyData", post(handlers::history_data))
        .route("/minuteData", post(handlers::minute_data))
        .route("/optKeymap", post(handlers::opt_keymap))
        .route("/getHistoryDate", post(handlers::get_history_date))
        .route("/statData", post(handlers::stat_data))
        .route("/deleteData", post(handlers::delete_data))
        .route("/zipDownload", get(handlers::zip_download))
        .route("/zipUpload", post(handlers::zip_upload))
        .route("/version", get(handlers::version).post(handlers::version))
        .route("/getDbs", post(handlers::get_dbs))
        .route("/getAppMinute", post(handlers::get_app_minute))
        .route("/timeline", post(handlers::timeline))
        .route("/timelineDates", post(handlers::timeline_dates))
        .route("/appSegments", post(handlers::app_segments))
        .route("/rangeStats", post(handlers::range_stats))
        .route("/appDailyStats", post(handlers::app_daily_stats))
        .route("/idleDailyStats", post(handlers::idle_daily_stats))
        .route("/systemEvents", post(handlers::system_events))
        .route("/deleteTimeline", post(handlers::delete_timeline))
        .route("/ws", get(websocket::ws_handler))
        .fallback_service(ServeDir::new(ui_path))
        .layer(cors)
        .with_state(state)
}

// ============== 对客户端暴露的同步 API（进程内调用，替代原 HTTP/WS） ==============

fn block_on<F: std::future::Future>(f: F) -> Option<F::Output> {
    let h = handle()?;
    Some(h.handle.block_on(f))
}

/// 上报按键统计数据（原 POST /data）
pub fn upload_data(data: serde_json::Value) {
    let Some(h) = handle() else { return };
    let _ = h
        .handle
        .block_on(handlers::upload_data_core(&h.state, data));
}

/// 上报屏幕/PC 信息（原 POST /sendPCInfo）
pub fn send_pc_info(req: serde_json::Value) {
    let Some(h) = handle() else { return };
    let _ = h
        .handle
        .block_on(handlers::send_pc_info_core(&h.state, req));
}

/// 客户端本地配置变更同步到服务端（原 WS ConfigUpdate）
pub fn apply_client_config(value: serde_json::Value) {
    let Some(h) = handle() else { return };
    let _ = h
        .handle
        .block_on(handlers::apply_client_config(&h.state, &value));
}

/// 实时按键文本广播给 ahkKeyShow 显示端（原 WS 发送文本帧）
pub fn broadcast_key_show(text: String) {
    let Some(h) = handle() else { return };
    let _ = h
        .ws_tx
        .send((websocket::AHK_KEY_SHOW_FLAG.to_string(), text));
}

/// 退出前把内存中 preData 落库（原 /exit 的 saveLastData 部分）
pub fn save_last_data() {
    let Some(h) = handle() else { return };
    let _ = h.handle.block_on(handlers::save_last_data(&h.state));
}

/// 优雅关闭内嵌 HTTP/WS 服务，并等待服务线程结束（监听端口随之释放）。
/// Windows 上若旧进程仍持有监听就拉起新进程，新进程绑定失败会顺延 +1 端口，
/// 表现为每次重启端口都变化，因此重启前必须先调用本函数。
pub fn shutdown() {
    let Some(h) = handle() else { return };
    h.shutdown_notify.notify_waiters();
    let Some(join) = h.serve_thread.lock().unwrap().take() else {
        return;
    };
    // 有界等待：正常情况长连接会立即关闭；极端情况下最多等 3 秒，避免卡死退出
    let (tx, rx) = std::sync::mpsc::channel();
    let waiter = std::thread::Builder::new()
        .name("skb-server-join".into())
        .spawn(move || {
            let _ = join.join();
            let _ = tx.send(());
        });
    if waiter.is_ok() {
        let _ = rx.recv_timeout(std::time::Duration::from_secs(3));
    }
}

/// 取当前主库路径（进程内调用）
pub fn db_path() -> Option<String> {
    let h = handle()?;
    let sg = h.state.try_read().ok()?;
    Some(sg.db_path.clone())
}

/// 进程内：客户端启动成功后写 boot event
pub fn write_boot_event(merge_window_sec: Option<i32>) {
    let Some(db) = db_path() else { return };
    handlers::write_boot_event(&db, merge_window_sec);
}

/// 进程内：启动时修复上次异常关闭丢失的 shutdown event
pub fn repair_shutdowns() {
    let Some(db) = db_path() else { return };
    match db::repair_shutdowns(&db) {
        Ok(n) if n > 0 => info!("repaired {} missing shutdown event(s)", n),
        _ => {}
    }
}

/// 进程内：按「时间轴日志保留天数」清理 system_event 中过期的历史数据。
/// days <= 0 表示永久保存（不清理）。days=1 时删除 date < 今天-1 的记录，
/// 即只保留今天和昨天（「保留到昨天」）。应在 compress_timeline_events 之前调用。
pub fn cleanup_timeline_retention(days: i32) {
    if days <= 0 {
        return;
    }
    let Some(db) = db_path() else { return };
    let cutoff = (chrono::Local::now().date_naive() - chrono::Duration::days(days as i64))
        .format("%Y-%m-%d")
        .to_string();
    match db::delete_system_events_before_date(&db, &cutoff) {
        Ok(n) if n > 0 => info!(
            "cleanup_timeline_retention: days={}, cutoff={}, deleted={} rows",
            days, cutoff, n
        ),
        _ => {}
    }
}

/// 进程内：启动时压缩当天和前一天的 system_event 中 input/prevent_sleep 密集记录。
/// 减少数据库体积，同时保证 compute_timeline / compute_app_segments 的计算结果不变。
pub fn compress_timeline_events() {
    let Some(db) = db_path() else { return };
    let idle_ms = db::get_idle_threshold_ms(&db);

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();

    // 从 DB 中取当前 date 及其前一个 date（按 ts 排序），而非自然日期减一。
    // 例如当前 2026-12-14，DB 中有 [2026-12-14, 2026-12-10]，则 prev_date=2026-12-10。
    let mut dates_to_compress: Vec<String> = Vec::new();
    if let Ok(dates) = db::get_system_event_dates(&db) {
        if let Some(pos) = dates.iter().position(|d| d == &today) {
            // 先压 prev_date（远离 boot 的一侧），再压 today（刚写入 boot 的一侧）
            if pos + 1 < dates.len() {
                dates_to_compress.push(dates[pos + 1].clone());
            }
            dates_to_compress.push(today.clone());
        } else {
            // today 还没数据，只压 DB 中最新的那个 date
            if let Some(latest) = dates.first() {
                dates_to_compress.push(latest.clone());
            }
        }
    }
    // 如果 DB 查询失败，保底压 today（自然日期兜底）
    if dates_to_compress.is_empty() {
        dates_to_compress.push(today);
    }

    for date in &dates_to_compress {
        match db::compress_system_events(&db, date, idle_ms) {
            Ok((deleted, updated)) if deleted > 0 => {
                info!(
                    "compress_timeline_events: date={}, deleted={} middle events, updated={} boundary",
                    date, deleted, updated
                );
            }
            _ => {}
        }
    }
}

/// 进程内：客户端退出前写 shutdown event
pub fn write_shutdown_event(note: Option<&str>) {
    let Some(db) = db_path() else { return };
    handlers::write_shutdown_event(&db, note);
}

/// 进程内：每次键鼠事件时写一条 input event（进程内纯内存判断，0 DB SELECT）。
///
/// merge_strict（忽略窗口内快速 App 切换）：
///   true  → 窗口内 path 变化直接 SKIP，只保留窗口内**第一个** INSERT 的 path
///           适合日常使用：Alt+Tab 手抖/快速切 App 不会产生杂散记录（默认）
///   false → 窗口内 path 变化触发 INSERT（有 300ms 抖动抑制门槛）
///           适合精确追踪每个 App 切换的场景
///
/// 无论哪种模式，窗口过期后都会 INSERT 新记录，last_insert 重置。
///
/// app_path 取不到（None / 空串 / 平台占位值）时直接返回，不写库。
pub fn write_input_event(
    app_path: Option<String>,
    merge_window_sec: Option<i32>,
    merge_strict: bool,
) {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    // 每次调用都更新，供阻止休眠线程用
    LAST_INPUT_TS.store(ts, Ordering::Relaxed);

    // 取不到前台应用路径时直接丢弃（不落库）：
    // 锁屏、statProcInfo 关闭、进程路径读取失败（macOS 返回 NotFoundActive / PID:n，
    // Windows 返回 NotFoundActive / Unknown）都归入此类——这些 input 记录无法归属到
    // 任何应用，写进 system_event 只会在时间轴里形成空 app_path 噪音。
    let Some(app_path) = app_path.filter(|p| !crate::winutil::app_path_unresolved(p)) else {
        return;
    };

    let window_ms = merge_window_sec.map(|s| (s.max(1) as i64) * 1000).unwrap_or(5_000);
    let mut need_insert = false;

    // 阶段 1：mergeWindow + path 判断
    let mut path_changed = false;
    {
        let last = LAST_INPUT_INSERT.lock().unwrap();
        let (ins_ts, ins_path) = (&last.0, &last.1);

        if *ins_ts == 0 {
            need_insert = true; // 从未 INSERT 过
        } else if (ts - *ins_ts) > window_ms {
            need_insert = true; // 窗口过期
        } else if ins_path.as_deref() != Some(app_path.as_str()) {
            // 窗口内 path 变了：根据 merge_strict 决定
            if merge_strict {
                // 严格模式：窗口内只保留第一个 path，变化直接忽略
                // 注意：不更新 last.2，让窗口内后续 path 变化继续被忽略
                return; // 0 DB 写
            } else {
                path_changed = true; // 非严格：还要过抖动门槛
            }
        }
        // 窗口内且 path 相同 → need_insert=false，跳过
    }

    // 阶段 2：抖动抑制（仅非严格模式下的 path_changed）
    if path_changed {
        let mut last = LAST_INPUT_INSERT.lock().unwrap();
        let gap = ts - last.2;
        if gap < PATH_CHANGE_MIN_GAP_MS {
            // 抖动，跳过。更新 last.2 让下一次变化也继续受抑制
            last.2 = ts;
            return;
        }
        last.2 = ts;
        need_insert = true;
    }

    if !need_insert {
        return; // 窗口内 且 path 同 → 0 DB 写
    }

    // INSERT 新记录
    let Some(db) = db_path() else { return };
    {
        let mut last = LAST_INPUT_INSERT.lock().unwrap();
        last.0 = ts;
        last.1 = Some(app_path.clone());
        if !path_changed {
            last.2 = ts;
        }
    }
    let _ = db::write_system_event(&db, ts, "input", Some(app_path.as_str()), None, None);
}

/// 获取最近一次 input 事件的时间戳（毫秒），0 表示从未有过 input。
pub fn get_last_input_ts() -> i64 {
    LAST_INPUT_TS.load(Ordering::Relaxed)
}

/// 解析当前活跃应用路径，供 timeline 相关事件（input / prevent_sleep）共用。
/// 逻辑与 `stats::proc_path` 完全一致：锁屏返回 None、stat_proc_info 关闭返回 None、
/// 调用 winutil::foreground_proc_path 获取前台路径、应用 preAppName 转换规则。
///
/// 与 stats.proc_path 的区别：这里没有 ProcPathCache 500ms 缓存，
/// 因为 prevent_sleep 轮询间隔 ≥ 15s，无缓存需求。
pub fn resolve_app_path(cfg: &crate::config::Config) -> Option<String> {
    if !cfg.stat_proc_info {
        return None;
    }
    if crate::winutil::system_locked() {
        return None;
    }
    let mut path = crate::winutil::foreground_proc_path();
    if path.is_empty() {
        return None;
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
    Some(path)
}

/// 检测到系统有应用阻止休眠时写 prevent_sleep event。
/// app_path: 当前前台进程完整路径（和 input 事件同口径），timeline 展示层按它聚合活跃 app。
/// 与 input 一致：取不到 app_path（None / 空串 / 平台占位值）时不落库。
pub fn write_prevent_sleep_event(app_path: Option<&str>) {
    let Some(app_path) = app_path.filter(|p| !crate::winutil::app_path_unresolved(p)) else {
        return;
    };
    let Some(db) = db_path() else { return };
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let _ = db::write_system_event(&db, ts, "prevent_sleep", Some(app_path), None, None);
}

// ============== 路径 / 迁移辅助（原 server main.rs） ==============

fn data_dir_root(fallback: &std::path::Path) -> std::path::PathBuf {
    let home = if cfg!(windows) {
        std::env::var_os("USERPROFILE")
    } else {
        std::env::var_os("HOME")
    };
    match home {
        Some(h) => std::path::PathBuf::from(h)
            .join("Documents")
            .join("ShowKeyBoard"),
        None => fallback.join("ShowKeyBoard"),
    }
}

fn migrate_legacy_dirs(legacy_root: &std::path::Path, data_root: &std::path::Path) {
    for sub in ["dbs", "backup", "share"] {
        migrate_dir_if_absent(&legacy_root.join(sub), &data_root.join(sub));
    }
}

fn migrate_dir_if_absent(src: &std::path::Path, dst: &std::path::Path) {
    if !src.is_dir() || dst.exists() {
        return;
    }
    copy_dir_missing(src, dst);
}

fn copy_dir_missing(src: &std::path::Path, dst: &std::path::Path) {
    if let Err(e) = std::fs::create_dir_all(dst) {
        warn!("failed to create {:?}: {}", dst, e);
        return;
    }
    let entries = match std::fs::read_dir(src) {
        Ok(e) => e,
        Err(e) => {
            warn!("failed to read {:?}: {}", src, e);
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_missing(&path, &target);
        } else if path.is_file() && !target.exists() {
            if let Err(e) = std::fs::copy(&path, &target) {
                warn!("failed to copy {:?}: {}", path, e);
            }
        }
    }
}
