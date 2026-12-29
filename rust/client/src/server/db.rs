use rusqlite::{Connection, params, Result as SqlResult};
use std::path::Path;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use log::{info, warn};
use crate::server::models::{HistoryRecord, UserKeymap, KeymapBrief, MinuteStatRecord, MinuteAppRecord};

/// 进程级共享连接：同一个库只打开一次，避免每次调用 open/close 造成文件句柄抖动。
/// rusqlite 的 Connection 不是 Sync，用 Mutex 串行化访问。
type SharedConn = Arc<Mutex<Connection>>;

static CONNS: OnceLock<Mutex<HashMap<String, SharedConn>>> = OnceLock::new();

fn conn_map() -> &'static Mutex<HashMap<String, SharedConn>> {
    CONNS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 判断 db_path 是否为 dbs/ 下的共享只读库。
/// 这些文件会被 autoShare 定期替换覆盖，必须在读取完立即释放句柄，不能长期持有。
fn is_external_db(db_path: &str) -> bool {
    Path::new(db_path).components().any(|c| c.as_os_str() == "dbs")
}

/// 打开一个 SQLite 连接，设置公共 PRAGMA（journal_mode=DELETE 避免 WAL 临时文件、
/// synchronous=NORMAL 降 fsync 频率、busy_timeout 防止 SQLite_BUSY 立即失败、
/// auto_vacuum=INCREMENTAL DELETE 后标记空闲页，配合 compress_system_events 批量删
/// 减少 DB 体积——INCREMENTAL 比 FULL 更适合高频批量删除场景）。
fn open_db(db_path: &str) -> Result<Connection, String> {
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "PRAGMA journal_mode=DELETE;
         PRAGMA synchronous=NORMAL;
         PRAGMA busy_timeout=5000;
         PRAGMA auto_vacuum=INCREMENTAL;",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

/// 取指定库的连接：
/// - dbs/*.db（外部共享只读库）→ 每次打开新连接，用完即关，不缓存（否则 autoShare 无法覆盖）
/// - 主库 records.db → 全局缓存，每秒写路径复用同一连接
fn shared_conn(db_path: &str) -> Result<SharedConn, String> {
    if is_external_db(db_path) {
        let conn = open_db(db_path)?;
        return Ok(Arc::new(Mutex::new(conn)));
    }
    let mut map = conn_map().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = map.get(db_path) {
        return Ok(Arc::clone(c));
    }
    let conn = open_db(db_path)?;
    let arc = Arc::new(Mutex::new(conn));
    map.insert(db_path.to_string(), Arc::clone(&arc));
    Ok(arc)
}

/// 从全局缓存里移除某个连接（比如 dbs/ 文件被替换前先释放旧句柄）。
pub fn close_conn(db_path: &str) {
    let mut map = match conn_map().lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    if map.remove(db_path).is_some() {
        info!("close_conn: released cached connection for {}", db_path);
    }
}

/// 锁定共享连接；Mutex 中毒时继续使用内部值，避免一次 panic 后数据库永久不可用。
fn lock_conn(c: &SharedConn) -> MutexGuard<'_, Connection> {
    c.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn init_database<P: AsRef<Path>>(db_path: P) -> Result<(), String> {
    let path = db_path.as_ref().to_string_lossy().to_string();
    let shared = shared_conn(&path)?;
    let conn = lock_conn(&shared);
    
    // Create events table — matches Node.js schema for /historyData (today's data)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS events (
            keyname TEXT,
            keycount INTEGER,
            date TEXT,
            tick INTEGER
        )",
        [],
    ).map_err(|e| e.to_string())?;

    // Create stat table — matches Node.js schema for /historyData (historical aggregated data)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS stat (
            keyname TEXT,
            keycount INTEGER,
            date TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    
    // Create app_minutes table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS app_minutes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            app TEXT,
            date TEXT,
            minutes INTEGER DEFAULT 0
        )",
        [],
    ).map_err(|e| e.to_string())?;
    
    // Create keymaps table — matches Node.js schema: mapName/mapDetail
    conn.execute(
        "CREATE TABLE IF NOT EXISTS keymaps (
            mapName TEXT NOT NULL,
            mapDetail TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    
    // Create pc_info table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pc_info (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            display TEXT,
            resolution TEXT,
            cpu_info TEXT,
            date TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    
    // Create dataSetting2 table (key-value config store)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS dataSetting2 (
            keyname TEXT PRIMARY KEY,
            val TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    
    // Migration: if dataSetting2 is empty but old dataSetting table has data, migrate it
    // Matches Node.js updateDBStruct() behavior
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM dataSetting2", [], |row| row.get(0)
    ).unwrap_or(0);
    
    if count == 0 {
        let has_old: bool = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='dataSetting'",
            [], |row| row.get::<_, i64>(0)
        ).map(|c| c > 0).unwrap_or(false);
        
        if has_old {
            // Execute each INSERT separately for compatibility
            let migrations = [
                "INSERT OR IGNORE INTO dataSetting2 (keyname, val) SELECT 'keymap', keymap FROM dataSetting WHERE keymap IS NOT NULL",
                "INSERT OR IGNORE INTO dataSetting2 (keyname, val) SELECT 'screenSize', screenSize FROM dataSetting WHERE screenSize IS NOT NULL",
                "INSERT OR IGNORE INTO dataSetting2 (keyname, val) SELECT 'mouseDPI', mouseDPI FROM dataSetting WHERE mouseDPI IS NOT NULL",
                "INSERT OR IGNORE INTO dataSetting2 (keyname, val) SELECT 'topN', topN FROM dataSetting WHERE topN IS NOT NULL",
            ];
            for sql in &migrations {
                conn.execute(sql, []).map_err(|e| e.to_string())?;
            }
            info!("Migrated data from dataSetting to dataSetting2");
        }
    }
    
    // Create indexes
    conn.execute("CREATE INDEX IF NOT EXISTS idx_events_date ON events(date)", [])
        .map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_stat_date ON stat(date)", [])
        .map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_app_minutes_date ON app_minutes(date)", [])
        .map_err(|e| e.to_string())?;
    
    // Create statFreq table — matches Node.js schema for /minuteData (non-app)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS statFreq (
            keyTime TEXT, 
            keyCount INTEGER, 
            mouseCount INTEGER, 
            distance INTEGER,  
            freqType INTEGER,
            date TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS statFreq_date_IDX ON statFreq (date)", [])
        .map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS statFreq_type_IDX ON statFreq (freqType)", [])
        .map_err(|e| e.to_string())?;
    
    // Create appFreq table — matches Node.js schema for /minuteData (app)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS appFreq (
            keyTime TEXT, 
            appPath TEXT, 
            keyCount INTEGER, 
            mouseCount INTEGER, 
            freqType INTEGER,
            date TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS appFreq_date_IDX ON appFreq (date)", [])
        .map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS appFreq_type_IDX ON appFreq (freqType)", [])
        .map_err(|e| e.to_string())?;

    // Create appStat table — matches Node.js updateDBStruct() (application usage minutes)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS appStat (
            appPath TEXT,
            minuteCount REAL,
            date TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS appStat_date_IDX ON appStat (date)", [])
        .map_err(|e| e.to_string())?;
    
    // Create system_event table — Manic Time 所需：系统生命周期 & 输入状态事件
    conn.execute(
        "CREATE TABLE IF NOT EXISTS system_event (
            ts       INTEGER PRIMARY KEY,
            date     TEXT NOT NULL,
            evt      TEXT NOT NULL,
            app_path TEXT,
            note     TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_system_event_date ON system_event (date)", [])
        .map_err(|e| e.to_string())?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_system_event_evt ON system_event (evt)", [])
        .map_err(|e| e.to_string())?;

    // 已有数据库补建 auto_vacuum=INCREMENTAL：
    // PRAGMA auto_vacuum 只对新建表生效；对老库需要先设 PRAGMA 再 VACUUM 一次
    // 才能让 SQLite 在 schema 里加上 vacuum 页结构。INCREMENTAL(2) 比 FULL(1)
    // 更适合我们的 compress_system_events 批量删除场景。
    // 失败不阻塞启动（VACUUM 临时需双倍磁盘空间）。
    match conn.query_row("PRAGMA auto_vacuum", [], |row| row.get::<_, i32>(0)) {
        Ok(val) if val != 2 => {
            warn!("Database auto_vacuum={}, upgrading to INCREMENTAL with VACUUM...", val);
            match conn.execute_batch("PRAGMA auto_vacuum=INCREMENTAL; VACUUM;") {
                Ok(_) => info!("auto_vacuum upgraded to INCREMENTAL"),
                Err(e) => warn!("auto_vacuum VACUUM skipped (disk space?): {}", e),
            }
        }
        _ => {} // 已是 INCREMENTAL(2) 或读取失败（新库默认 INCREMENTAL）→ 跳过
    }

    info!("Database initialized successfully");
    Ok(())
}

// ============== Key Records Operations (Node.js getRecords) ==============

/// Matches Node.js insertData(records):
/// - tick null/0 → skip
/// - DELETE FROM events WHERE tick = ? (dedupe)
/// - every numeric field (except tick) → one row (keyname, keycount, tick, date)
/// - date = local date from tick timestamp (dayjs(new Date(tick)).format('YYYY-MM-DD'))
/// - skip if stat table already has this date (already summarized)
pub fn insert_key_records(db_path: &str, records: &serde_json::Value) -> Result<i64, String> {
    let tick = records.get("tick").and_then(|v| v.as_i64()).unwrap_or(0);
    if tick == 0 {
        return Ok(0);
    }

    let shared = shared_conn(db_path)?;
    let mut conn = lock_conn(&shared);
    // date from tick (local timezone, matching new Date(tick))
    use chrono::TimeZone;
    let tick_date = chrono::Local
        .timestamp_millis_opt(tick)
        .single()
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_default();

    // Collect numeric fields (typeof records[k] == 'number', k != 'tick')
    let mut arr: Vec<(String, f64)> = Vec::new();
    if let Some(obj) = records.as_object() {
        for (k, v) in obj {
            if k != "tick" {
                if let Some(n) = v.as_f64() {
                    arr.push((k.clone(), n));
                }
            }
        }
    }
    if arr.is_empty() {
        return Ok(0);
    }

    // DELETE + exists check + all INSERTs 包在一个事务里，一次 fsync 搞定
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // Node.js: delete FROM events where tick = ?
    tx.execute("DELETE FROM events WHERE tick = ?1", params![tick])
        .map_err(|e| e.to_string())?;

    // Node.js: skip if stat already summarized this date
    let exists: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM stat WHERE date = ?1 LIMIT 1",
            params![tick_date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if exists > 0 {
        tx.rollback().map_err(|e| e.to_string())?;
        info!("insertData: Exist rows in {}", tick_date);
        return Ok(0);
    }

    let mut changes: i64 = 0;
    for (name, count) in &arr {
        changes += tx
            .execute(
                "INSERT INTO events (keyname, keycount, tick, date) VALUES (?1, ?2, ?3, ?4)",
                params![name, count, tick, tick_date],
            )
            .map_err(|e| e.to_string())? as i64;
    }
    tx.commit().map_err(|e| e.to_string())?;
    info!("insertData: {} rows inserted (tick={}, date={})", changes, tick, tick_date);
    Ok(changes)
}

/// 'YYYYMMDDHHmm' → 'YYYY-MM-DD' (matches Node.js convert2Date)
fn minute_str_to_date(minute: &str) -> String {
    if minute.len() >= 8 {
        format!("{}-{}-{}", &minute[0..4], &minute[4..6], &minute[6..8])
    } else {
        String::new()
    }
}

/// Matches Node.js insertMiniute(records):
/// - statFreq: (keyTime=Minute, keyCount, mouseCount, distance, freqType=0, date)
/// - appFreq: (keyTime, appPath, keyCount=App.Key, mouseCount=App.Mouse, freqType=0, date)
///   for each entry in Apps (skip empty-string keys)
pub fn insert_minute_records(db_path: &str, records: &[serde_json::Value]) -> Result<(), String> {
    if records.is_empty() {
        return Ok(());
    }
    let shared = shared_conn(db_path)?;
    let mut conn = lock_conn(&shared);
    // 所有 statFreq + appFreq INSERT 包在一个事务里，一次 fsync 搞定（原逐条 execute 每次都是独立事务）
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    for r in records {
        let minute = r.get("Minute").and_then(|v| v.as_str()).unwrap_or("");
        if minute.is_empty() {
            continue;
        }
        let date = minute_str_to_date(minute);
        let key_count = r.get("KeyCount").and_then(|v| v.as_i64()).unwrap_or(0);
        let mouse_count = r.get("MouseCount").and_then(|v| v.as_i64()).unwrap_or(0);
        let distance = r.get("Distance").and_then(|v| v.as_i64()).unwrap_or(0);

        tx.execute(
            "INSERT INTO statFreq (keyTime, keyCount, mouseCount, distance, freqType, date) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![minute, key_count, mouse_count, distance, date],
        ).map_err(|e| e.to_string())?;

        // Apps: { appPath: { Key, Mouse } }
        if let Some(apps) = r.get("Apps").and_then(|v| v.as_object()) {
            for (app_path, app) in apps {
                if app_path.is_empty() {
                    continue; // 为空值时跳过
                }
                let app_key = app.get("Key").and_then(|v| v.as_i64()).unwrap_or(0);
                let app_mouse = app.get("Mouse").and_then(|v| v.as_i64()).unwrap_or(0);
                tx.execute(
                    "INSERT INTO appFreq (keyTime, appPath, keyCount, mouseCount, freqType, date) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
                    params![minute, app_path, app_key, app_mouse, date],
                ).map_err(|e| e.to_string())?;
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

/// Matches Node.js getRecords(begin, end, newDbName).
/// - Today (begin == today && end == today): query `events` table → keyname, keycount, date, tick
/// - Single day (begin == end, not today): query `stat` table → keyname, keycount, date
/// - Date range (begin != end): query `stat` table with SUM+GROUP BY → keyname, sum(keycount), min(date)
/// Returns Vec<HistoryRecord> in Node.js format.
pub fn get_records(
    db_path: &str,
    begin: &str,
    end: &str,
) -> Result<Vec<HistoryRecord>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let is_today = begin == today.as_str() && end == today.as_str();

    let (sql, has_tick): (&str, bool) = if is_today {
        // Node.js: SELECT keyname, keycount, date, tick FROM events where date between ? and ?
        ("SELECT keyname, keycount, date, tick FROM events WHERE date BETWEEN ?1 AND ?2", true)
    } else if begin == end {
        // Node.js: SELECT keyname, keycount, date FROM stat where date between ? and ?
        ("SELECT keyname, keycount, date FROM stat WHERE date BETWEEN ?1 AND ?2", false)
    } else {
        // Node.js: SELECT keyname, sum(keycount) as keycount, min(date) as date FROM stat where date between ? and ? group by keyname
        ("SELECT keyname, sum(keycount) as keycount, min(date) as date FROM stat WHERE date BETWEEN ?1 AND ?2 GROUP BY keyname", false)
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;

    let results = if has_tick {
        stmt.query_map(params![begin, end], |row| {
            Ok(HistoryRecord {
                keyname: row.get(0)?,
                keycount: row.get(1)?,
                date: row.get(2)?,
                tick: row.get::<_, Option<i64>>(3)?,
            })
        }).map_err(|e| e.to_string())?
          .collect::<SqlResult<Vec<_>>>()
          .map_err(|e| e.to_string())?
    } else {
        stmt.query_map(params![begin, end], |row| {
            Ok(HistoryRecord {
                keyname: row.get(0)?,
                keycount: row.get(1)?,
                date: row.get(2)?,
                tick: None,
            })
        }).map_err(|e| e.to_string())?
          .collect::<SqlResult<Vec<_>>>()
          .map_err(|e| e.to_string())?
    };

    Ok(results)
}

// ============== App Minutes Operations (Node.js getAppMinute) ==============

/// Format a REAL/INTEGER SQLite number the way Node.js would: integral values
/// serialize without a fractional part (161.0 → 161, 161.32 → 161.32).
fn js_num(v: f64) -> serde_json::Value {
    if v.fract() == 0.0 && v.abs() < 9.007_199_254_740_992e15 {
        serde_json::json!(v as i64)
    } else {
        serde_json::Value::from(v)
    }
}

/// Matches Node.js getAppMinute(beginDate, endDate, isTotal, newDbName):
/// - is_total truthy → per-date totals from `appStat`:
///     `{ "Date": date, "Minutes": sum(minuteCount), "AppCount": count(1) }`
/// - else → per-date top `app_top_n` apps by minutes:
///     `{ "Apps": appPath, "Date": date, "Minutes": minuteCount }`
/// NOTE: `app_top_n` corresponds to Node.js `~~globalAppTopN` (dataSetting2.appTopN, default 10).
pub fn get_app_minute(
    db_path: &str,
    begin_date: Option<&str>,
    end_date: Option<&str>,
    is_total: bool,
    app_top_n: i64,
) -> Result<Vec<serde_json::Value>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    // Node.js: beginDate ?? '' / endDate ?? ''
    let begin = begin_date.unwrap_or("");
    let end = end_date.unwrap_or("");

    let mut out: Vec<serde_json::Value> = Vec::new();

    if is_total {
        // select sum(minuteCount) as minuteCount,date,count(1) as appCount from appStat
        //   where date between ? and ? group by date
        let sql = "SELECT sum(minuteCount) AS minuteCount, date, count(1) AS appCount \
                   FROM appStat WHERE date BETWEEN ? AND ? GROUP BY date";
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![begin, end], |row| {
                let minutes: Option<f64> = row.get(0)?;
                Ok(serde_json::json!({
                    "Date": row.get::<_, Option<String>>(1)?,
                    "Minutes": js_num(minutes.unwrap_or(0.0)),
                    "AppCount": row.get::<_, i64>(2)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
    } else {
        // WITH ranked_data AS (
        //   SELECT date, appPath, minuteCount,
        //          ROW_NUMBER() OVER (PARTITION BY date ORDER BY minuteCount DESC) AS rank_num
        //   FROM appStat where date between ? and ?)
        // SELECT date, appPath, minuteCount FROM ranked_data WHERE rank_num <= ? ORDER BY date
        let sql = "WITH ranked_data AS ( \
                       SELECT date, appPath, minuteCount, \
                              ROW_NUMBER() OVER (PARTITION BY date ORDER BY minuteCount DESC) AS rank_num \
                       FROM appStat WHERE date BETWEEN ? AND ? \
                   ) \
                   SELECT date, appPath, minuteCount FROM ranked_data \
                   WHERE rank_num <= ? ORDER BY date";
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![begin, end, app_top_n], |row| {
                let minutes: Option<f64> = row.get(2)?;
                Ok(serde_json::json!({
                    "Apps": row.get::<_, Option<String>>(1)?,
                    "Date": row.get::<_, Option<String>>(0)?,
                    "Minutes": js_num(minutes.unwrap_or(0.0)),
                }))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
    }

    Ok(out)
}

// ============== Minute/App Frequency Operations (Node.js getMinuteRecords) ==============

/// Query statFreq (non-app) or appFreq (app) matching Node.js getMinuteRecords logic.
pub fn get_minute_records(
    db_path: &str,
    begin_date: Option<&str>,
    end_date: Option<&str>,
    freq_type: i32,
    is_app: bool,
) -> Result<Vec<serde_json::Value>, String> {
    use rusqlite::types::Value as SqlValue;

    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    if is_app {
        // Node.js: if (freqType > 0) sqlFreqType = 'freqType > 0'
        let sql_freq_type = if freq_type > 0 {
            "freqType > 0".to_string()
        } else {
            format!("freqType = {}", freq_type)
        };

        let (sql, params): (String, Vec<SqlValue>) = match (begin_date, end_date) {
            (Some(begin), Some(end)) => (
                format!(
                    "SELECT keyTime, keyCount, mouseCount, appPath, date, freqType \
                     FROM appFreq WHERE {} AND date BETWEEN ?1 AND ?2 ORDER BY date",
                    sql_freq_type
                ),
                vec![SqlValue::Text(begin.to_string()), SqlValue::Text(end.to_string())],
            ),
            _ => (
                format!(
                    "SELECT keyTime, keyCount, mouseCount, appPath, date, freqType \
                     FROM appFreq WHERE {} ORDER BY date",
                    sql_freq_type
                ),
                vec![],
            ),
        };

        let params_ref: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p as &dyn rusqlite::types::ToSql).collect();
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params_ref.as_slice(), |row| {
            Ok(serde_json::to_value(MinuteAppRecord {
                minute: row.get(0)?,
                key_count: row.get(1)?,
                mouse_count: row.get(2)?,
                apps: row.get(3)?,
                date: row.get(4)?,
                duration: row.get(5)?,
            }).unwrap_or(serde_json::Value::Null))
        }).map_err(|e| e.to_string())?;

        Ok(rows.collect::<SqlResult<Vec<_>>>().map_err(|e| e.to_string())?)
    } else {
        // Node.js: sqlFreqType = `freqType = ${freqType} `
        let sql_freq_type = format!("freqType = {}", freq_type);

        let (sql, params): (String, Vec<SqlValue>) = match (begin_date, end_date) {
            (Some(begin), Some(end)) => (
                format!(
                    "SELECT keyTime, keyCount, mouseCount, distance, date \
                     FROM statFreq WHERE {} AND date BETWEEN ?1 AND ?2 ORDER BY date",
                    sql_freq_type
                ),
                vec![SqlValue::Text(begin.to_string()), SqlValue::Text(end.to_string())],
            ),
            _ => (
                format!(
                    "SELECT keyTime, keyCount, mouseCount, distance, date \
                     FROM statFreq WHERE {} ORDER BY date",
                    sql_freq_type
                ),
                vec![],
            ),
        };

        let params_ref: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p as &dyn rusqlite::types::ToSql).collect();
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params_ref.as_slice(), |row| {
            Ok(serde_json::to_value(MinuteStatRecord {
                minute: row.get(0)?,
                key_count: row.get(1)?,
                mouse_count: row.get(2)?,
                distance: row.get(3)?,
                date: row.get(4)?,
            }).unwrap_or(serde_json::Value::Null))
        }).map_err(|e| e.to_string())?;

        Ok(rows.collect::<SqlResult<Vec<_>>>().map_err(|e| e.to_string())?)
    }
}

// ============== History Date Operations ==============

/// Matches Node.js getHistoryDate: query stat table for all distinct dates, descending.
/// Returns a flat array of date strings like ["2025-01-15", "2025-01-14", ...].
/// Empty / NULL dates are filtered out.
pub fn get_history_dates(db_path: &str) -> Result<Vec<String>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    let mut stmt = conn.prepare(
        "SELECT date FROM stat group by date order by date desc"
    ).map_err(|e| e.to_string())?;

    let dates: Vec<String> = stmt.query_map([], |row| {
        row.get::<_, Option<String>>(0)
    }).map_err(|e| e.to_string())?
      .filter_map(|r| r.ok())
      .flatten()
      .map(|d| d.trim().to_string())
      .filter(|d| !d.is_empty())
      .collect();

    Ok(dates)
}

/// 查询 system_event 表中所有有数据的 distinct date，按 ts 降序（新→旧）。
/// 用于 compress_timeline_events 找"前一个有数据的日期"，而非自然日期减一。
pub fn get_system_event_dates(db_path: &str) -> Result<Vec<String>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    let mut stmt = conn.prepare(
        "SELECT DISTINCT date FROM system_event WHERE date IS NOT NULL AND date != '' \
         ORDER BY date DESC"
    ).map_err(|e| e.to_string())?;

    let dates: Vec<String> = stmt.query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    Ok(dates)
}

// ============== Statistics Operations (Node.js statData) ==============

/// Matches Node.js statData(begin, end, newDbName):
/// 4 parallel queries on `stat` table, returns 4-element array:
///   [0] mouseDistance by date
///   [1] mouse + keyboard grouped by date
///   [2] top N keys
///   [3] top N apps
pub fn stat_data(
    db_path: &str,
    begin: &str,
    end: &str,
    top_n: i32,
    app_top_n: i32,
) -> Result<Vec<Vec<serde_json::Value>>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    // pro1: mouseDistance by date
    // NOTE: use plain `?` placeholders (not ?1/?2) so the bind order matches
    // Node.js sqlite3, which binds parameters strictly left-to-right.
    let sql1 = "SELECT keycount, date FROM stat WHERE date BETWEEN ? AND ? AND keyname = 'mouseDistance' ORDER BY date";
    let mut stmt1 = conn.prepare(sql1).map_err(|e| e.to_string())?;
    let pro1: Vec<serde_json::Value> = stmt1.query_map(params![begin, end], |row| {
        Ok(serde_json::json!({
            "keycount": row.get::<_, i64>(0)?,
            "date": row.get::<_, String>(1)?,
        }))
    }).map_err(|e| e.to_string())?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;

    // pro2: mouse + keyboard grouped by date (4 placeholders, Node.js binds begin,end,begin,end)
    let sql2 = "SELECT sum(keycount) as keycount, date, 'mouse' as keyname FROM stat
        WHERE date BETWEEN ? AND ? AND keyname IN ('LButton','RButton','MButton','WheelDown','WheelUp') GROUP BY date
        UNION
        SELECT sum(keycount) as keycount, date, 'keyboard' FROM stat
        WHERE date BETWEEN ? AND ? AND keyname NOT IN ('mouseDistance','LButton','RButton','MButton','WheelDown','WheelUp')
        AND keyname NOT LIKE 'App-%'
        GROUP BY date";
    let mut stmt2 = conn.prepare(sql2).map_err(|e| e.to_string())?;
    let pro2: Vec<serde_json::Value> = stmt2.query_map(params![begin, end, begin, end], |row| {
        Ok(serde_json::json!({
            "keycount": row.get::<_, i64>(0)?,
            "date": row.get::<_, String>(1)?,
            "keyname": row.get::<_, String>(2)?,
        }))
    }).map_err(|e| e.to_string())?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;

    // pro3: top N keys
    let sql3 = format!(
        "WITH temp AS (SELECT * FROM stat WHERE date BETWEEN ? AND ?)
         SELECT keycount, date, keyname FROM temp WHERE keyname IN
         (SELECT keyname FROM temp WHERE keyname NOT IN ('mouseDistance','LButton','RButton','MButton','WheelDown','WheelUp')
          AND keyname NOT LIKE 'App-%'
          GROUP BY keyname ORDER BY sum(keycount) DESC LIMIT {})
         ORDER BY date",
        top_n
    );
    let mut stmt3 = conn.prepare(&sql3).map_err(|e| e.to_string())?;
    let pro3: Vec<serde_json::Value> = stmt3.query_map(params![begin, end], |row| {
        Ok(serde_json::json!({
            "keycount": row.get::<_, i64>(0)?,
            "date": row.get::<_, String>(1)?,
            "keyname": row.get::<_, String>(2)?,
        }))
    }).map_err(|e| e.to_string())?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;

    // pro4: top N apps
    let sql4 = format!(
        "WITH temp AS (
            SELECT * FROM stat WHERE keyname LIKE 'App-%' AND date BETWEEN ? AND ?
        ),
        temp2 AS (
            SELECT REPLACE(REPLACE(keyname,'App-Mouse-',''),'App-Key-','') as pathname, sum(keycount) as count
            FROM temp GROUP BY pathname ORDER BY count DESC LIMIT {}
        )
        SELECT * FROM temp WHERE keyname IN (SELECT 'App-Mouse-' || pathname FROM temp2)
        UNION
        SELECT * FROM temp WHERE keyname IN (SELECT 'App-Key-' || pathname FROM temp2)",
        app_top_n
    );
    let mut stmt4 = conn.prepare(&sql4).map_err(|e| e.to_string())?;
    let pro4: Vec<serde_json::Value> = stmt4.query_map(params![begin, end], |row| {
        Ok(serde_json::json!({
            "keyname": row.get::<_, String>(0)?,
            "keycount": row.get::<_, i64>(1)?,
            "date": row.get::<_, String>(2)?,
        }))
    }).map_err(|e| e.to_string())?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;

    Ok(vec![pro1, pro2, pro3, pro4])
}

// ============== Keymap Operations ==============
// All match Node.js schema: keymaps(mapName, mapDetail)

pub fn insert_keymap(db_path: &str, map_name: &str, map_detail: &str) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    conn.execute(
        "INSERT INTO keymaps(mapName, mapDetail) VALUES(?1, ?2)",
        params![map_name, map_detail],
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

pub fn update_keymap(db_path: &str, map_name: &str, map_detail: &str) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    conn.execute(
        "UPDATE keymaps SET mapDetail = ?1 WHERE mapName = ?2",
        params![map_detail, map_name],
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

pub fn delete_keymap(db_path: &str, map_name: &str) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    conn.execute("DELETE FROM keymaps WHERE mapName = ?1", params![map_name])
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

pub fn get_keymaps(db_path: &str) -> Result<Vec<UserKeymap>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    let mut stmt = conn.prepare(
        "SELECT mapName, mapDetail FROM keymaps"
    ).map_err(|e| e.to_string())?;
    
    let keymaps = stmt.query_map([], |row| {
        Ok(UserKeymap {
            map_name: row.get(0)?,
            map_detail: row.get(1)?,
        })
    }).map_err(|e| e.to_string())?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;
    
    Ok(keymaps)
}

// ============== Data Delete Operations ==============

/// Matches Node.js deleteData(date, flag) in records.js:
/// - flag == 0: DELETE FROM events WHERE tick IN (dates)   — dates are tick values
/// - flag == 1: DELETE FROM stat / statFreq / appFreq WHERE date IN (dates)
/// Only operates on the main db (records.db), matches Node.js `new sqlite3.Database(dbName)`.
pub fn delete_data(db_path: &str, dates: &[String], flag: i64) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    let placeholders = dates.iter().map(|_| "?").collect::<Vec<_>>().join(",");

    match flag {
        0 => {
            let sql = format!("DELETE FROM events WHERE tick IN ({})", placeholders);
            conn.execute(&sql, rusqlite::params_from_iter(dates.iter()))
                .map_err(|e| e.to_string())?;
        }
        1 => {
            for table in ["stat", "statFreq", "appFreq"] {
                let sql = format!("DELETE FROM {} WHERE date IN ({})", table, placeholders);
                conn.execute(&sql, rusqlite::params_from_iter(dates.iter()))
                    .map_err(|e| e.to_string())?;
            }
        }
        _ => return Err(format!("Unknown flag: {}", flag)),
    }

    Ok(())
}

// ============== Data Setting Operations (dataSetting2 table) ==============

/// Get all key-value settings for getPara response.
///
/// Matches Node.js getDataSetting():
/// 1. Read key-value pairs from dataSetting2 table
/// 2. UNION join keymaps.mapDetail with dataSetting2 when keyname='keymap'
/// 3. Merge deprecated dataSetting table's 4 columns (keymap, screenSize, mouseDPI, topN)
///    as fallback in case dataSetting2 migration hasn't run
pub fn get_data_setting(db_path: &str) -> Result<HashMap<String, String>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    // 1. Query from dataSetting2 + UNION keymaps join (matching Node.js exactly)
    let sql1 = "SELECT keyname, val FROM dataSetting2
        UNION
        SELECT 'mapDetail', mapDetail FROM keymaps 
        JOIN dataSetting2 ON mapName = val 
        WHERE keyname = 'keymap'";
    
    let mut stmt = conn.prepare(sql1).map_err(|e| {
        format!("get_data_setting: prepare dataSetting2 failed: {}", e)
    })?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            // val 列可能为 NULL（Node 允许存 NULL）或数字类型，统一容忍
            row.get::<_, Option<String>>(1)?
                .unwrap_or_default(),
        ))
    }).map_err(|e| format!("get_data_setting: query dataSetting2 failed: {}", e))?;

    let mut settings = HashMap::new();
    for row in rows {
        let (key, val) = row.map_err(|e| e.to_string())?;
        settings.insert(key, val);
    }
    
    // 2. If old dataSetting table exists, merge its first row's 4 columns
    //    (keymap, screenSize, mouseDPI, topN) as key-value pairs.
    //    dataSetting2 takes precedence, only fill in missing keys.
    let table_exists: bool = conn
        .prepare("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='dataSetting'")
        .and_then(|mut stmt| {
            stmt.query_row([], |row| row.get::<_, i64>(0))
        })
        .map(|count| count > 0)
        .unwrap_or(false);
    
    if table_exists {
        let sql2 = "SELECT keymap, screenSize, mouseDPI, topN FROM dataSetting LIMIT 1";
        if let Ok(mut stmt2) = conn.prepare(sql2) {
            if let Ok(row) = stmt2.query_row([], |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            }) {
                let mut insert_if_present = |key: &str, val: Option<String>| {
                    if let Some(v) = val {
                        if !v.is_empty() {
                            settings.entry(key.to_string()).or_insert(v);
                        }
                    }
                };
                insert_if_present("keymap", row.0);
                insert_if_present("screenSize", row.1);
                insert_if_present("mouseDPI", row.2);
                insert_if_present("topN", row.3);
            }
        }
    }
    
    info!("get_data_setting: loaded {} settings", settings.len());
    Ok(settings)
}

/// Set key-value settings into dataSetting2
pub fn set_data_setting(db_path: &str, hash: &HashMap<String, String>) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    for (key, val) in hash {
        conn.execute(
            "INSERT OR REPLACE INTO dataSetting2 (keyname, val) VALUES (?1, ?2)",
            params![key, val],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

// ============== Keymaps (mapName/mapDetail format for getPara) ==============

/// Get keymaps in {mapName, mapDetail} format for getPara compatibility
/// Matches Node.js getKeymaps(): SELECT mapName,mapDetail FROM keymaps
pub fn get_keymaps_brief(db_path: &str) -> Result<Vec<KeymapBrief>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    
    let mut stmt = conn.prepare(
        "SELECT mapName, mapDetail FROM keymaps"
    ).map_err(|e| format!("get_keymaps_brief: prepare failed: {}", e))?;
    
    let keymaps = stmt.query_map([], |row| {
        Ok(KeymapBrief {
            map_name: row.get(0)?,
            map_detail: row.get(1)?,
        })
    }).map_err(|e| format!("get_keymaps_brief: query failed: {}", e))?
      .collect::<SqlResult<Vec<_>>>()
      .map_err(|e| e.to_string())?;
    
    info!("get_keymaps_brief: loaded {} keymaps", keymaps.len());
    Ok(keymaps)
}

// ============== 定时数据整理（Node.js records.js doCleanData / mergeAppStat） ==============

/// Matches Node.js mergeAppStat(): 将旧的 appFreq 中的应用时长数据合并到 appStat 中。
/// tz: sqlite date() 修正串，如 "8 hours"（Node: -(new Date().getTimezoneOffset()/60) + ' hours'）
pub fn merge_app_stat(db_path: &str, tz: &str) -> Result<usize, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    merge_app_stat_impl(&conn, tz)
}

/// merge_app_stat 的实际逻辑；clean_daily_data 内已持有连接时直接调用，避免重复加锁死锁。
fn merge_app_stat_impl(conn: &Connection, tz: &str) -> Result<usize, String> {
    let sql = format!(
        "insert into appStat(date,appPath,minuteCount)
        SELECT
            date,
            appPath,
            ROUND(SUM(1.0 / minute_a_count), 2) AS minuteCount  -- 保留两位小数
        FROM (
            -- 子查询：计算每个日期的每分钟内A的数量
            SELECT
                date,
                appPath,
                keyTime,
                COUNT(appPath) OVER (PARTITION BY date, keyTime) AS minute_a_count  -- 同一日期和分钟内A的总数
            FROM appFreq where date < DATE('now','{tz}') and date>(select IFNULL(max(date),'1900-01-01') from appStat WHERE date <= date('now','{tz}') ) and freqType = 0
        ) AS subquery
        GROUP BY date, appPath  -- 按日期和A分组汇总"
    );
    let lines = conn.execute(&sql, []).map_err(|e| e.to_string())?;
    info!("转移分钟应用行数: {}", lines);
    Ok(lines)
}

/// Matches Node.js doCleanData()：
/// 1. events 中早于今天的旧数据汇总进 stat 后删除
/// 2. statFreq/appFreq 中超过 minuteKeepDays（默认 7 天）的分钟数据删除
/// 3. appStat 最大日期小于昨天 → mergeAppStat
/// 4. statFreq freqType=1 最大日期小于昨天 → 按 24 小时汇总分钟数据（statFreq + appFreq 平分）
/// 返回执行报告（供日志输出）。
pub fn clean_daily_data(
    db_path: &str,
    str_now: &str,
    before_days: &str,
    yesterday: &str,
    tz: &str,
) -> Result<String, String> {
    let mut report = String::new();
    let shared = shared_conn(db_path)?;
    let mut conn = lock_conn(&shared);

    // 1. 检查 events 是否有小于当天的数据（Node: SELECT tick FROM events where date<? limit 1）
    let has_old: bool = conn
        .query_row(
            "SELECT tick FROM events where date < ? limit 1",
            params![str_now],
            |row| row.get::<_, i64>(0),
        )
        .is_ok();
    if has_old {
        // Node: runBatchExec —— 两条 SQL 作为一个批次（此处包在事务里保证原子性）
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO stat (keyname, keycount, date)
             SELECT keyname, sum(keycount), date FROM events
             WHERE date < ?1 GROUP BY date, keyname",
            params![str_now],
        ).map_err(|e| e.to_string())?;
        let deleted = tx
            .execute("DELETE FROM events where date < ?1", params![str_now])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        report.push_str(&format!("doCleanData: events→stat 转移并删除 {} 行; ", deleted));
    }

    // 2. 删除 statFreq 中超过保留天数的分钟数据
    let lines1 = conn
        .execute(
            "DELETE FROM statFreq where freqType = 0 and date < ?",
            params![before_days],
        )
        .map_err(|e| e.to_string())?;
    report.push_str(&format!("删除分钟统计 {} 行; ", lines1));

    // 3. appStat 最大日期小于昨天（且不能是未来）则汇总转移
    let need_merge = conn
        .query_row(
            &format!(
                "SELECT MAX(date) AS max_date FROM appStat
                 WHERE date <= date('now','{}')
                 HAVING max_date < date('now', '-1 day','{}')",
                tz, tz
            ),
            [],
            |row| row.get::<_, String>(0),
        )
        .is_ok();
    if need_merge {
        merge_app_stat_impl(&conn, tz)?;
        report.push_str("mergeAppStat 执行; ");
    }

    // 4. 删除 appFreq 中超过保留天数的分钟应用数据
    let lines2 = conn
        .execute(
            "DELETE FROM appFreq where freqType = 0 and date < ?",
            params![before_days],
        )
        .map_err(|e| e.to_string())?;
    report.push_str(&format!("删除分钟应用 {} 行; ", lines2));

    // 5. statFreq 的小时数据最大日期小于昨天 → 按 24 小时汇总
    let max_date: String = conn
        .query_row(
            &format!(
                "SELECT COALESCE(max(date),'1900-00-00') as maxDate FROM statFreq
                 where freqType = 1 and date <= date('now','{}')",
                tz
            ),
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if max_date.as_str() < yesterday {
        // 5.1 分钟 → 小时汇总
        let lines3 = conn
            .execute(
                "INSERT INTO statFreq (keyTime, keyCount, mouseCount, distance, freqType, date)
SELECT
    SUBSTR(keyTime, 0, 11) as kt,
    SUM(keyCount),
    SUM(mouseCount),
    SUM(distance),
    1,
    date
FROM
    statFreq
WHERE
    freqType = 0
    AND date BETWEEN ?1 AND ?2
    AND NOT EXISTS (
        SELECT 1
        FROM statFreq sf
        WHERE sf.keyTime = SUBSTR(statFreq.keyTime, 0, 11)
    )
GROUP BY
    kt;",
                params![max_date, yesterday],
            )
            .map_err(|e| e.to_string())?;
        report.push_str(&format!("插入小时统计 {} 行; ", lines3));

        // 5.2 应用分钟 → 小时（一分钟内多个应用平分时长）
        let lines4 = conn
            .execute(
                "WITH tempApp AS (
    SELECT keyTime, appPath, keyCount, mouseCount, date
    FROM appFreq
    WHERE freqType = 0 AND date BETWEEN ?1 AND ?2
),
tempApp2 AS (
    SELECT a.*, 1.0 / b.times AS times
    FROM tempApp a
    LEFT JOIN (
        SELECT keyTime, COUNT(keyTime) AS times
        FROM tempApp
        GROUP BY keyTime
    ) b ON b.keyTime = a.keyTime
),
tempInsertData AS (
    SELECT
        SUBSTR(keyTime, 0, 11) AS kt,
        appPath,
        SUM(keyCount) AS keyCount,
        SUM(mouseCount) AS mouseCount,
        SUM(times) AS times,
        date
    FROM tempApp2
    GROUP BY appPath, SUBSTR(keyTime, 0, 11)
)
INSERT INTO appFreq (keyTime, appPath, keyCount, mouseCount, freqType, date)
SELECT
    kt,
    appPath,
    keyCount,
    mouseCount,
    1,
    date
FROM tempInsertData
WHERE NOT EXISTS (
    SELECT 1
    FROM appFreq
    WHERE keyTime = tempInsertData.kt AND appPath = tempInsertData.appPath
);",
                params![max_date, yesterday],
            )
            .map_err(|e| e.to_string())?;
        report.push_str(&format!("插入小时应用 {} 行", lines4));
    }

    Ok(report)
}

// ============== System Event Operations (Manic Time) ==============

/// 写入一条 system_event（同步，可从任何线程调用）。
/// ts: 毫秒时间戳；evt: 'boot' | 'shutdown' | 'input' | 'idle_start' | 'prevent_sleep'
/// merge_window_ms: input 事件的合并窗口 ms（**合并判断已在 server::write_input_event 上层用内存完成**，
/// 此处仅保留参数签名兼容性；任何传入值都会被忽略，直接 INSERT）。
///
/// 所有事件类型统一：ts 是主键，INSERT OR REPLACE 语义。
pub fn write_system_event(
    db_path: &str,
    ts: i64,
    evt: &str,
    app_path: Option<&str>,
    note: Option<&str>,
    _merge_window_ms: Option<i64>,
) -> Result<(), String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    use chrono::TimeZone;
    let date = chrono::Local
        .timestamp_millis_opt(ts)
        .single()
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_default();

    conn.execute(
        "INSERT OR REPLACE INTO system_event (ts, date, evt, app_path, note) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![ts, date, evt, app_path, note],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

/// 按日期查询 system_event，按 ts 升序。
pub fn query_system_events(
    db_path: &str,
    date: &str,
    evt: Option<&str>,
) -> Result<Vec<serde_json::Value>, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    let sql = if evt.is_some() {
        "SELECT ts, date, evt, app_path, note FROM system_event \
         WHERE date = ?1 AND evt = ?2 ORDER BY ts ASC"
    } else {
        "SELECT ts, date, evt, app_path, note FROM system_event \
         WHERE date = ?1 ORDER BY ts ASC"
    };
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;

    let rows: Vec<serde_json::Value> = if let Some(e) = evt {
        stmt.query_map(params![date, e], row_to_event)
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .filter_map(|v| serde_json::to_value(v.0).ok())
            .collect()
    } else {
        stmt.query_map(params![date], row_to_event)
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .filter_map(|v| serde_json::to_value(v.0).ok())
            .collect()
    };
    Ok(rows)
}

/// 辅助闭包：单行 row → (json, dummy) — 用固定类型消除 if/else 分支的闭包类型不兼容
fn row_to_event(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<(serde_json::Value, ())> {
    Ok((serde_json::json!({
        "ts": row.get::<_, i64>(0)?,
        "date": row.get::<_, String>(1)?,
        "evt": row.get::<_, String>(2)?,
        "appPath": row.get::<_, Option<String>>(3)?,
        "note": row.get::<_, Option<String>>(4)?,
    }), ()))
}

/// 删除 system_event 表中指定日期的全部记录。
pub fn delete_system_events_by_date(
    db_path: &str,
    date: &str,
) -> Result<i64, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    conn.execute(
        "DELETE FROM system_event WHERE date = ?1",
        params![date],
    ).map_err(|e| e.to_string())?;
    Ok(conn.changes() as i64)
}

/// 删除 system_event 表中 date 早于 cutoff_date（YYYY-MM-DD）的全部记录，返回删除条数。
/// 用于「时间轴日志保留天数」清理：cutoff 由服务端按「今天 - N 天」计算。
pub fn delete_system_events_before_date(
    db_path: &str,
    cutoff_date: &str,
) -> Result<i64, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);
    conn.execute(
        "DELETE FROM system_event WHERE date < ?1",
        params![cutoff_date],
    ).map_err(|e| e.to_string())?;
    Ok(conn.changes() as i64)
}

/// 写 boot 前检查：取 DB 最后一条事件，只要不是 shutdown 就补一条 auto-repaired shutdown。
/// shutdown_ts 取 last_ts + merge_window_ms（input 合并窗口，默认 5s）。
pub fn repair_tail_shutdown(db_path: &str, new_boot_ts: i64, merge_window_ms: i64) -> Result<i64, String> {
    let shared = shared_conn(db_path)?;
    let conn = lock_conn(&shared);

    // 取最后一条事件（不限 evt）
    let last = conn.query_row(
        "SELECT ts, evt FROM system_event ORDER BY ts DESC LIMIT 1",
        [],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    );

    let last = match last {
        Ok(v) => v,
        Err(_) => return Ok(0), // DB 空
    };

    // 最后一条是 shutdown → 正常收尾，不用补
    if last.1 == "shutdown" { return Ok(0); }

    // 不是 shutdown → 补 shutdown
    let last_ts = last.0;
    let merge_ms = merge_window_ms.max(1_000);
    let mut shutdown_ts = last_ts + merge_ms;
    if shutdown_ts >= new_boot_ts {
        // gap 比 merge window 还短 → 退回到中点
        shutdown_ts = (last_ts + new_boot_ts) / 2;
        if shutdown_ts <= last_ts { return Ok(0); }
    }

    let dt = chrono::DateTime::from_timestamp_millis(shutdown_ts)
        .map(|d| d.with_timezone(&chrono::Local))
        .unwrap_or_else(|| chrono::Local::now());
    let date = dt.format("%Y-%m-%d").to_string();
    let note = format!("auto-repaired @{}", dt.format("%Y-%m-%d %H:%M:%S").to_string());

    conn.execute(
        "INSERT OR IGNORE INTO system_event (ts, date, evt, app_path, note) \
         VALUES (?1, ?2, 'shutdown', NULL, ?3)",
        params![shutdown_ts, date, note],
    ).map_err(|e| e.to_string())?;

    Ok(conn.changes() as i64)
}

/// 兼容旧入口（server::repair_shutdowns），现在委托给 write_boot_event 内部的 repair_tail_shutdown。
/// 返回 0（实际 repair 已由 write_boot_event 完成）。
pub fn repair_shutdowns(_db_path: &str) -> Result<i64, String> {
    Ok(0)
}

/// system_event 表中 input/prevent_sleep 记录的压缩结构体。
#[derive(Debug, Clone)]
struct InputEvent {
    ts: i64,
    date: String,
    evt: String,
    app_path: Option<String>,
    note: Option<String>,
}

/// 压缩 system_event 表中指定日期的 input/prevent_sleep 密集记录。
///
/// 三步算法（保证与 compute_timeline 的全局合并组划分完全对齐）：
///   Phase 1: 锁全局合并组边界 —— 全局拉平 input+prevent_sleep，相邻 gap <= idle_threshold 同组
///   Phase 2: 锁 (app_path, evt) 连续子段边界 —— 每个合并组内部按 (app_path, evt) 连续变化切子段
///   Phase 3: 子段内贪心跳过 —— 保留首尾 + 保证压缩后相邻 gap 仍 <= idle_threshold
///
/// 返回：(删除记录数, 更新记录数)
pub fn compress_system_events(
    db_path: &str,
    date: &str,
    idle_threshold_ms: i64,
) -> Result<(i64, i64), String> {
    let shared = shared_conn(db_path)?;
    let mut conn = lock_conn(&shared);

    // Phase 0: 查询所有 input / prevent_sleep，全局按 ts 升序
    let all_events: Vec<InputEvent> = {
        let mut stmt = conn
            .prepare(
                "SELECT ts, date, evt, app_path, note FROM system_event \
                 WHERE date = ?1 AND evt IN ('input', 'prevent_sleep') ORDER BY ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let result: Vec<InputEvent> = stmt
            .query_map(params![date], |row| {
                Ok(InputEvent {
                    ts: row.get(0)?,
                    date: row.get(1)?,
                    evt: row.get(2)?,
                    app_path: row.get(3)?,
                    note: row.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect();
        result
    };

    if all_events.len() < 3 {
        return Ok((0, 0)); // 少于 3 条无需压缩
    }

    // Phase 1: 锁全局合并组边界 —— 与 compute_timeline 规则完全对齐
    // gap > idle 切分，但若 prev 含 [c_next] 且 curr 含 [c_prev]（压缩配对），强制同组不切分
    let global_groups: Vec<&[InputEvent]> = {
        let mut groups: Vec<(usize, usize)> = Vec::new(); // (start_idx, end_idx_exclusive)
        let mut seg_start = 0usize;
        for i in 1..all_events.len() {
            let gap = all_events[i].ts - all_events[i - 1].ts;
            let force_together = is_compress_pair(
                all_events[i - 1].note.as_deref(),
                all_events[i].note.as_deref(),
            );
            if gap > idle_threshold_ms && !force_together {
                groups.push((seg_start, i));
                seg_start = i;
            }
        }
        groups.push((seg_start, all_events.len()));
        groups
            .into_iter()
            .map(|(s, e)| &all_events[s..e])
            .collect()
    };

    let mut to_delete: Vec<i64> = Vec::new();
    let mut to_update: Vec<(i64, String)> = Vec::new();

    // Phase 2 & 3: 对每个全局合并组内部做连续子段切分 + 贪心跳过
    for group in &global_groups {
        if group.len() < 3 {
            continue;
        }

        // Phase 2: 按 (app_path, evt) 连续变化切子段
        let mut sub_segments: Vec<(usize, usize)> = Vec::new(); // (start_idx_in_group, end_idx_in_group_exclusive)
        let mut sub_start = 0usize;
        for i in 1..group.len() {
            if group[i].app_path != group[i - 1].app_path || group[i].evt != group[i - 1].evt {
                sub_segments.push((sub_start, i));
                sub_start = i;
            }
        }
        sub_segments.push((sub_start, group.len()));

        // Phase 3: 每个子段内贪心跳过
        for (ss, se) in &sub_segments {
            let sub = &group[*ss..*se];
            if sub.len() < 3 {
                continue;
            }
            greedy_compress_segment(sub, &mut to_delete, &mut to_update);
        }
    }

    if to_delete.is_empty() && to_update.is_empty() {
        return Ok((0, 0));
    }

    // 事务内执行 DELETE + UPDATE
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    for ts in &to_delete {
        tx.execute("DELETE FROM system_event WHERE ts = ?1", params![ts])
            .map_err(|e| e.to_string())?;
    }

    for (ts, new_note) in &to_update {
        tx.execute("UPDATE system_event SET note = ?1 WHERE ts = ?2", params![new_note, ts])
            .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    let deleted = to_delete.len() as i64;
    let updated = to_update.len() as i64;
    info!(
        "compress_system_events: date={}, deleted={} middle events, updated={} boundary events",
        date, deleted, updated
    );

    Ok((deleted, updated))
}

/// 压缩单个 (app_path, evt) 连续子段。
///
/// 简化策略：只保留首尾两条，中间全删。
/// 全局 ts 排序后配对必然相邻，所以 note 只需简单标记：
///   首条: `[c_next]`（我有被压缩删除的后继）
///   末条: `[c_prev]`（我有被压缩删除的前驱）
/// 查询端 gap > idle 时，prev 含 c_next 且 curr 含 c_prev 即视为压缩配对，强制同组。
fn greedy_compress_segment(
    sub: &[InputEvent],
    to_delete: &mut Vec<i64>,
    to_update: &mut Vec<(i64, String)>,
) {
    let n = sub.len();
    if n < 3 {
        return;
    }

    let first_ts = sub[0].ts;
    let last_ts = sub[n - 1].ts;

    // 删除中间所有
    for idx in 1..n - 1 {
        to_delete.push(sub[idx].ts);
    }

    // 首条: 标记自己是压缩配对起点 [c_next]
    to_update.push((first_ts, append_tag(sub[0].note.as_deref(), "[c_next]")));
    // 末条: 标记自己是压缩配对终点 [c_prev]
    to_update.push((last_ts, append_tag(sub[n - 1].note.as_deref(), "[c_prev]")));
}

/// 把简单标记追加到 note 字段（避免重复追加同类标记）。
fn append_tag(existing: Option<&str>, tag: &str) -> String {
    match existing {
        Some(n) if !n.is_empty() => {
            if n.contains("c_next") || n.contains("c_prev") {
                n.to_string() // 已有压缩标记，不重复
            } else {
                format!("{} | {}", n, tag)
            }
        }
        _ => tag.to_string(),
    }
}

/// 检查 prev ↔ curr 是否构成压缩首尾配对。
/// 因为 ts 全局排序后配对必然相邻，只需查 note 简单标记即可。
fn is_compress_pair(prev_note: Option<&str>, curr_note: Option<&str>) -> bool {
    let p_next = prev_note.map(|n| n.contains("[c_next]")).unwrap_or(false);
    let c_prev = curr_note.map(|n| n.contains("[c_prev]")).unwrap_or(false);
    p_next && c_prev
}

/// 从 dataSetting2 读取 timelineIdleMinutes 配置，返回毫秒值。
/// 默认 180000ms（3分钟），最低 1000ms 防误配。
pub fn get_idle_threshold_ms(db_path: &str) -> i64 {
    get_data_setting(db_path)
        .ok()
        .and_then(|map| {
            map.get("timelineIdleMinutes")
                .and_then(|s| s.trim().parse::<f64>().ok())
        })
        .map(|min| (min * 60_000.0) as i64)
        .unwrap_or(180_000) // 默认 3 分钟
        .max(1000)
}

/// 计算一天的状态块列表（timeline）。
/// idle_threshold_ms：多少毫秒无输入算 idle（默认 3 分钟 = 180000）。
/// merge_window_ms：活跃段的最小持续时长（timelineMergeWindowSec，默认 10 秒），
///   组内单笔孤立 input（前后间隔都超 idle 阈值）也按该时长展示为活跃段。
/// now_ts：当前毫秒时间戳。None 时用 day_end（历史日期模式）；
///   有值时用于当天截断：run 段不会延伸到 now_ts 之后；shutdown 丢失时用 now_ts 替代。
pub fn compute_timeline(
    db_path: &str,
    date: &str,
    idle_threshold_ms: i64,
    merge_window_ms: i64,
    now_ts: Option<i64>,
) -> Result<Vec<serde_json::Value>, String> {
    use chrono::{TimeZone, Duration};
    // 当天起止时间戳
    let day_start = chrono::Local
        .with_ymd_and_hms(
            date[..4].parse::<i32>().unwrap_or(2025),
            date[5..7].parse::<u32>().unwrap_or(1),
            date[8..10].parse::<u32>().unwrap_or(1),
            0, 0, 0,
        )
        .single()
        .ok_or_else(|| "invalid date".to_string())?;
    let day_end = day_start + Duration::days(1);
    let start_ts = day_start.timestamp_millis();
    let day_end_ts = day_end.timestamp_millis();
    // 有效结束时间：历史日期用当天 24:00；当天用 min(24:00, now)
    let effective_end = now_ts
        .map(|n| n.min(day_end_ts))
        .unwrap_or(day_end_ts);

    let events = query_system_events(db_path, date, None)?;

    // 提取 boot/shutdown 边界 + input/idle 事件
    let mut boots: Vec<i64> = events.iter()
        .filter(|e| e["evt"] == "boot")
        .filter_map(|e| e["ts"].as_i64())
        .collect();
    let mut shutdowns: Vec<i64> = events.iter()
        .filter(|e| e["evt"] == "shutdown")
        .filter_map(|e| e["ts"].as_i64())
        .collect();
    // inputs 带 note 携带压缩配对标记（c_next / c_prev），供 gap 超 idle 时强制同组
    let mut inputs: Vec<(i64, Option<String>)> = events.iter()
        .filter(|e| e["evt"] == "input" || e["evt"] == "prevent_sleep")
        .filter_map(|e| {
            let ts = e["ts"].as_i64()?;
            let note = e["note"].as_str().map(|s| s.to_string());
            Some((ts, note))
        })
        .collect();
    let mut idle_starts: Vec<i64> = events.iter()
        .filter(|e| e["evt"] == "idle_start")
        .filter_map(|e| e["ts"].as_i64())
        .collect();

    boots.sort();
    shutdowns.sort();
    inputs.sort_by_key(|(ts, _)| *ts);
    idle_starts.sort();

    // ============================================================
    // boot / shutdown 配对算法（v3 最终版）
    // ------------------------------------------------------------
    // 核心洞察：boot 开始一个 run 段，shutdown **或下一个 boot** 结束它。
    // 当两个 boot 连续出现（崩溃重启）时，前一个 boot 没有 shutdown，
    // 它的结束边界就是后一个 boot 的开始时间（系统在那一刻重启了）。
    //
    // 用单个 active_boot 变量跟踪当前运行的 boot：
    //   boot 事件 → 把旧 active 收尾（用当前 boot ts），然后设置新 active
    //   shutdown → 配 active（正常关机），清空 active
    //   流末尾 → active 用 effective_end 收尾
    // ============================================================
    let mut run_segments: Vec<(i64, i64)> = Vec::new();
    let mut orphan_shutdowns: Vec<i64> = Vec::new();

    let mut stream: Vec<(i64, &str)> = Vec::new();
    for &b in &boots {
        stream.push((b, "boot"));
    }
    for &s in &shutdowns {
        stream.push((s, "shut"));
    }
    stream.sort_by(|a, b| match a.0.cmp(&b.0) {
        std::cmp::Ordering::Equal => match (a.1, b.1) {
            ("shut", "boot") => std::cmp::Ordering::Less,
            ("boot", "shut") => std::cmp::Ordering::Greater,
            _ => std::cmp::Ordering::Equal,
        },
        other => other,
    });

    let mut active_boot: Option<i64> = None;
    for (ts, kind) in &stream {
        if *kind == "boot" {
            // 新 boot 到来 → 结束之前所有活跃 boot（它们崩溃了，用当前 ts 收尾）
            if let Some(prev) = active_boot.take() {
                if *ts > prev {
                    run_segments.push((prev, *ts));
                } else {
                    // 同一 ts（理论上 sort 会让 shut 先，这种情况罕见）
                    run_segments.push((prev, prev.max(*ts)));
                }
            }
            active_boot = Some(*ts);
        } else {
            // shutdown
            match active_boot.take() {
                Some(b) if *ts >= b => run_segments.push((b, *ts)),
                _ => orphan_shutdowns.push(*ts),
            }
        }
    }
    // 末尾还活跃的 boot → effective_end
    if let Some(b) = active_boot {
        run_segments.push((b, effective_end));
    }

    // orphan shutdowns 中 ≤ 第一个 run 的 boot 的 → 上一轮在当天的收尾
    let prev_round_end = {
        let first_boot = run_segments.first().map(|(b, _)| *b);
        orphan_shutdowns.iter()
            .filter(|s| first_boot.map_or(true, |b| **s < b))
            .max()
            .copied()
    };

    // clamp 到 [day_start, effective_end]（仍然排序，但不会有重叠了）
    run_segments.sort();
    let run_segments: Vec<(i64, i64)> = run_segments.into_iter()
        .map(|(b, e)| (b.max(start_ts).min(day_end_ts), e.max(start_ts).min(effective_end)))
        .filter(|(b, e)| e > b)
        .collect();

    // 构建 timeline 状态块
    let mut result: Vec<serde_json::Value> = Vec::new();

    let first_boot_ts = run_segments.first().map(|(b, _)| *b);

    // 处理孤立 shutdown（比所有当天 boot 都早）：
    // 它是上一轮在当天的收尾，用来在"第一个 boot 之前"生成正确的 OFF 段。
    let mut prev_end: Option<i64> = None;
    if let (Some(pe), Some(first_boot)) = (prev_round_end, first_boot_ts) {
        if pe < first_boot && pe > start_ts {
            // OFF: start_ts 到 prev_round_end（上一轮运行的关机时间，无 boot 当 OFF）
            result.push(serde_json::json!({
                "type": "off",
                "start": start_ts,
                "end": pe,
                "duration": pe - start_ts,
            }));
            // shutdown 边界（上一轮在此结束）
            result.push(serde_json::json!({
                "type": "shutdown",
                "start": pe - 1,
                "end": pe,
                "duration": 1,
            }));
            prev_end = Some(pe);
        }
    }

    // OFF: 如果 prev_end 还没设置，start_ts 到第一个 boot（正常情况）
    if prev_end.is_none() {
        if let Some(&(b_start, _)) = run_segments.first() {
            if b_start > start_ts {
                result.push(serde_json::json!({
                    "type": "off",
                    "start": start_ts,
                    "end": b_start.min(effective_end),
                    "duration": b_start.min(effective_end) - start_ts,
                }));
            }
        }
    }

    for (b_start, b_end) in &run_segments {
        let b_start = (*b_start).max(start_ts);
        let b_end = (*b_end).min(effective_end);
        if b_end <= b_start {
            continue;
        }

        // OFF: 上一个 shutdown 到本次 boot（两次运行之间的关机时间段）
        if let Some(pe) = prev_end {
            if b_start > pe {
                result.push(serde_json::json!({
                    "type": "off",
                    "start": pe,
                    "end": b_start,
                    "duration": b_start - pe,
                }));
            }
        }
        prev_end = Some(b_end);

        result.push(serde_json::json!({
            "type": "boot",
            "start": b_start,
            "end": b_start + 1,
            "duration": 1,
        }));

        // 在 run 区间内划分 ACTIVE / IDLE ——「追溯标记」语义：
        // ACTIVE 段的起点 = 合并组内第一笔 input 的时间
        // ACTIVE 段的终点 = 合并组内最后一笔 input 的时间（**不向外延伸**）
        // 相邻 input 间隔 <= idle_threshold_ms 视为同一合并组（说明你一直在操作）
        // 若 gap > idle 但构成压缩首尾配对（c_next / c_prev），也强制同组
        // 从 boot 到 first_in、last_in 到 boot_end、以及组间空隙，全部归为 IDLE
        let mut active_points: Vec<(i64, Option<String>)> = inputs.iter()
            .filter(|(ts, _)| *ts >= b_start && *ts <= b_end)
            .cloned()
            .collect();
        active_points.sort_by_key(|(ts, _)| *ts);

        // ── 预计算尾部延伸：last_in → boot_end 空隙短于 idle_threshold 时合并进最后一个 ACTIVE ──
        let first_in = active_points.first().map(|(ts, _)| *ts);
        let last_in = active_points.last().map(|(ts, _)| *ts);
        let tail_gap = last_in.map(|l| b_end - l).unwrap_or(0);
        let extend_tail = tail_gap > 0 && tail_gap < idle_threshold_ms;

        // boot → first_in → 无条件生成 IDLE（刚启动后的空闲允许短于阈值，诚实展示）
        if let Some(fi) = first_in {
            if fi > b_start {
                result.push(serde_json::json!({
                    "type": "idle",
                    "start": b_start,
                    "end": fi,
                    "duration": fi - b_start,
                }));
            }
        } else {
            // 整个 run 段都没有 input → 全部 IDLE（需要 ≥ idle_threshold 才算）
            let run_dur = b_end - b_start;
            if run_dur >= idle_threshold_ms {
                result.push(serde_json::json!({
                    "type": "idle",
                    "start": b_start,
                    "end": b_end,
                    "duration": run_dur,
                }));
            }
            prev_end = Some(b_end);
            result.push(serde_json::json!({
                "type": "shutdown",
                "start": b_end - 1,
                "end": b_end,
                "duration": 1,
            }));
            continue;
        }

        // 扫描 input 点，合并相邻组并输出 ACTIVE + 组间 IDLE
        let mut group_start_ts: Option<i64> = None;
        let mut group_last_ts: Option<i64> = None;
        let mut prev_ts_opt: Option<i64> = None;
        let mut prev_note_opt: Option<String> = None;

        for (ts, note) in &active_points {
            let matched = match (group_start_ts, group_last_ts, prev_ts_opt) {
                (None, None, _) => {
                    group_start_ts = Some(*ts);
                    group_last_ts = Some(*ts);
                    true
                }
                (Some(_), Some(last), Some(_prev_ts)) => {
                    let gap = *ts - last;
                    if gap <= idle_threshold_ms
                        || is_compress_pair(prev_note_opt.as_deref(), note.as_deref())
                    {
                        group_last_ts = Some(*ts);
                        true
                    } else {
                        // 关闭上一个组：活跃段至少持续 merge_window_ms，
                        // 这样孤立单笔 input 也能展示为一段可见的活跃
                        let gs = group_start_ts.unwrap();
                        let seg_end = last.max(gs + merge_window_ms).min(*ts);
                        if seg_end > gs {
                            result.push(serde_json::json!({
                                "type": "active",
                                "start": gs,
                                "end": seg_end,
                                "duration": seg_end - gs,
                            }));
                        }
                        // 组间空隙 → IDLE（gap > idle 且非压缩配对）
                        if *ts > seg_end {
                            result.push(serde_json::json!({
                                "type": "idle",
                                "start": seg_end,
                                "end": *ts,
                                "duration": *ts - seg_end,
                            }));
                        }
                        // 开启新组
                        group_start_ts = Some(*ts);
                        group_last_ts = Some(*ts);
                        false
                    }
                }
                _ => unreachable!(),
            };
            let _ = matched;
            // 更新 prev，供下次 is_compress_pair 判断用
            prev_ts_opt = Some(*ts);
            prev_note_opt = note.clone();
        }

        // 关闭最后一个组（同样保证活跃段至少持续 merge_window_ms）
        if let (Some(gs), Some(gl)) = (group_start_ts, group_last_ts) {
            let min_end = gl.max(gs + merge_window_ms);
            // 尾部空隙短于 idle 阈值（extend_tail）→ 直接并入活跃段
            let seg_end = if extend_tail { b_end } else { min_end.min(b_end) };
            if seg_end > gs {
                result.push(serde_json::json!({
                    "type": "active",
                    "start": gs,
                    "end": seg_end,
                    "duration": seg_end - gs,
                }));
            }
            // 尾部空隙较长 → IDLE
            if !extend_tail && seg_end < b_end {
                result.push(serde_json::json!({
                    "type": "idle",
                    "start": seg_end,
                    "end": b_end,
                    "duration": b_end - seg_end,
                }));
            }
        }

        result.push(serde_json::json!({
            "type": "shutdown",
            "start": b_end - 1,
            "end": b_end,
            "duration": 1,
        }));
    }

    // OFF: 最后一个 run 段末尾到 effective_end
    if let Some(&(_, s_end)) = run_segments.last() {
        let s_end = s_end.min(effective_end);
        if s_end < effective_end {
            result.push(serde_json::json!({
                "type": "off",
                "start": s_end,
                "end": effective_end,
                "duration": effective_end - s_end,
            }));
        }
    } else {
        // 当天完全没有运行记录 → 全 OFF（截断到 effective_end）
        result.push(serde_json::json!({
            "type": "off",
            "start": start_ts,
            "end": effective_end,
            "duration": effective_end - start_ts,
        }));
    }

    // 按 start 排序
    result.sort_by_key(|v| v["start"].as_i64().unwrap_or(0));
    Ok(result)
}

/// 计算 App 使用时间段（从 input 事件中提取 app_path）。
/// 返回 [{ appPath, evt, start, end, duration }]，按 start 升序。
/// evt 为 input（用户操作）或 prevent_sleep（阻止休眠），相同 App 下两者会拆分成不同段。
/// prevent_sleep 是轮询检测事件：真实阻止休眠起点 = 首笔 ps 时间 - poll_ms（timelinePreventSleepPollSec）。
/// App 段会自动 clamp 到当天的 active（活跃）段内——off/shutdown/idle 段内不显示 App。
pub fn compute_app_segments(
    db_path: &str,
    date: &str,
    idle_threshold_ms: i64,
    merge_window_ms: i64,
    poll_ms: i64,
) -> Result<Vec<serde_json::Value>, String> {
    // input + prevent_sleep 都算活跃事件（prevent_sleep 表示系统有应用阻止休眠，等同活跃）
    let events = query_system_events(db_path, date, None)?;
    // pts 携带 note，供 gap 超 idle 时判断压缩首尾配对
    let mut pts: Vec<(i64, String, Option<String>, String)> = events.iter()
        .filter(|e| e["evt"] == "input" || e["evt"] == "prevent_sleep")
        .filter_map(|e| {
            let ts = e["ts"].as_i64()?;
            let path = e["appPath"].as_str()?.to_string();
            if path.is_empty() {
                return None;
            }
            let note = e["note"].as_str().map(|s| s.to_string());
            let evt = e["evt"].as_str().unwrap_or("input").to_string();
            Some((ts, path, note, evt))
        })
        .collect();
    pts.sort_by_key(|(ts, _, _, _)| *ts);

    let mut raw_apps: Vec<(i64, i64, String, String)> = Vec::new();
    if !pts.is_empty() {
        let mut i = 0;
        while i < pts.len() {
            let (start_ts, cur_app, _, cur_evt) = &pts[i];
            let mut j = i + 1;
            let mut end_ts = *start_ts + idle_threshold_ms;
            while j < pts.len() {
                let (next_ts, next_app, next_note, next_evt) = &pts[j];
                if next_app != cur_app || next_evt != cur_evt {
                    break; // app 切换或事件类型（input/prevent_sleep）切换 → 截断
                }
                // 正常扩展条件：next_ts <= end_ts
                // 或者 gap 超了但构成压缩首尾配对（同 app 且 c_next/c_prev 配对）
                if *next_ts <= end_ts {
                    end_ts = *next_ts + idle_threshold_ms;
                    j += 1;
                    continue;
                }
                // gap 超 idle，尝试检查压缩配对（必须是 pts[j-1] ↔ pts[j] 这对）
                let prev_note = pts[j - 1].2.as_deref();
                if is_compress_pair(prev_note, next_note.as_deref()) {
                    // 强制扩展：跳过 gap，直接把 end_ts 推到 next_ts + idle
                    end_ts = *next_ts + idle_threshold_ms;
                    j += 1;
                    continue;
                }
                break; // 真·gap 超 idle → 截断
            }
            let final_end = if j < pts.len() {
                let (next_ts, next_app, _, next_evt) = &pts[j];
                if next_app != cur_app || next_evt != cur_evt {
                    *next_ts
                } else {
                    end_ts
                }
            } else {
                end_ts
            };
            raw_apps.push((*start_ts, final_end.max(*start_ts + 1000), cur_app.clone(), cur_evt.clone()));
            i = j;
        }
    }

    // prevent_sleep 是轮询检测事件（每 poll_ms 检测一次「最近 poll_ms 内无 input」），
    // 因此真实阻止休眠起点 = 首笔 ps 时间 - poll_ms。
    // 把 ps 段起点前移，并让前一段收在该起点（前一段必定是不同 App 或同 App 的操作段，
    // 且其真实最后一笔事件早于该起点——ps 成立的前提就是 poll_ms 内无 input），保证 ps 段不短于轮询间隔。
    if poll_ms > 0 {
        for idx in 0..raw_apps.len() {
            if raw_apps[idx].3 != "prevent_sleep" {
                continue;
            }
            let orig_start = raw_apps[idx].0;
            let mut new_start = orig_start - poll_ms;
            if idx > 0 {
                let prev_start = raw_apps[idx - 1].0;
                new_start = new_start.max(prev_start + 1);
                if raw_apps[idx - 1].1 > new_start {
                    // 前一段的显示终点原本被拉到 ps 时间，这里收在真实阻止休眠起点
                    raw_apps[idx - 1].1 = new_start;
                }
            }
            if new_start < raw_apps[idx].1 {
                raw_apps[idx].0 = new_start;
            }
        }
    }

    // --- 关键：clamp 到 active 段内 ---
    // 先调用 compute_timeline 拿当天所有 active 段
    let timeline = compute_timeline(db_path, date, idle_threshold_ms, merge_window_ms, None)?;
    let active_ranges: Vec<(i64, i64)> = timeline.iter()
        .filter(|s| s["type"] == "active")
        .filter_map(|s| {
            let start = s["start"].as_i64()?;
            let end = s["end"].as_i64()?;
            if end > start { Some((start, end)) } else { None }
        })
        .collect();

    let mut result: Vec<serde_json::Value> = Vec::new();
    for (app_start, app_end, app_path, evt) in &raw_apps {
        // 找 overlap 的 active 段，把 App 条切成若干小条
        for &(a_start, a_end) in &active_ranges {
            let clipped_s = (*app_start).max(a_start);
            let clipped_e = (*app_end).min(a_end);
            if clipped_e > clipped_s {
                let dur = clipped_e - clipped_s;
                result.push(serde_json::json!({
                    "appPath": app_path,
                    "evt": evt,
                    "start": clipped_s,
                    "end": clipped_e,
                    "duration": dur,
                }));
            }
        }
    }

    // sort 保持稳定
    result.sort_by_key(|r| r["start"].as_i64().unwrap_or(0));
    Ok(result)
}

/// 统计日期区间 [start_date, end_date] 内的关机 / 开机 / 空闲 / 活跃时间与各 App 使用时长。
/// - 未来日期不计入统计；当天只统计到当前时刻。
/// - offMs：关机时间（OFF 段）；runMs：开机时间 = 区间总时长 - 关机时间。
/// - idleMs / activeMs：开机时间内的空闲与活跃时长。
/// - apps：按 appPath 聚合所有活跃段内的 App 时长，percent 为占全部 App 时长的百分比。
///   统计全部在服务端完成，前端只负责展示。
pub fn compute_range_stats(
    db_path: &str,
    start_date: &str,
    end_date: &str,
    idle_threshold_ms: i64,
    merge_window_ms: i64,
    poll_ms: i64,
) -> Result<serde_json::Value, String> {
    use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

    let start = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    let end = NaiveDate::parse_from_str(end_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    if end < start {
        return Err("end date is before start date".to_string());
    }

    let now = Local::now();
    let today = now.date_naive();
    let now_ts = now.timestamp_millis();

    let mut total_ms: i64 = 0;
    let mut off_ms: i64 = 0;
    let mut idle_ms: i64 = 0;
    let mut active_ms: i64 = 0;
    let mut app_map: HashMap<String, i64> = HashMap::new();

    let mut cur = start;
    while cur <= end {
        // 未来日期不参与统计
        if cur > today {
            break;
        }
        let date = cur.format("%Y-%m-%d").to_string();
        let day_start = Local
            .with_ymd_and_hms(cur.year(), cur.month(), cur.day(), 0, 0, 0)
            .single()
            .ok_or_else(|| format!("invalid date: {}", date))?
            .timestamp_millis();
        let day_end_ts = day_start + 86_400_000;
        let is_today = cur == today;
        // 当天截断到当前时刻，历史日期统计整天
        let effective_end = if is_today { now_ts.min(day_end_ts) } else { day_end_ts };
        if effective_end <= day_start {
            cur += Duration::days(1);
            continue;
        }
        total_ms += effective_end - day_start;

        if let Ok(tl) = compute_timeline(
            db_path, &date, idle_threshold_ms, merge_window_ms,
            if is_today { Some(effective_end) } else { None },
        ) {
            for seg in tl {
                let dur = seg["duration"].as_i64().unwrap_or(0);
                match seg["type"].as_str().unwrap_or("") {
                    "off" => off_ms += dur,
                    "idle" => idle_ms += dur,
                    "active" => active_ms += dur,
                    _ => {}
                }
            }
        }

        if let Ok(apps) = compute_app_segments(
            db_path, &date, idle_threshold_ms, merge_window_ms, poll_ms,
        ) {
            for app in apps {
                if let (Some(path), Some(dur)) = (app["appPath"].as_str(), app["duration"].as_i64()) {
                    *app_map.entry(path.to_string()).or_insert(0) += dur;
                }
            }
        }

        cur += Duration::days(1);
    }

    let run_ms = (total_ms - off_ms).max(0);
    let app_total: i64 = app_map.values().sum();
    let mut apps: Vec<serde_json::Value> = app_map.into_iter()
        .map(|(path, dur)| {
            let percent = if app_total > 0 {
                ((dur as f64) * 1000.0 / (app_total as f64)).round() / 10.0
            } else {
                0.0
            };
            serde_json::json!({
                "appPath": path,
                "duration": dur,
                "percent": percent,
            })
        })
        .collect();
    apps.sort_by(|a, b| {
        b["duration"].as_i64().unwrap_or(0).cmp(&a["duration"].as_i64().unwrap_or(0))
    });

    Ok(serde_json::json!({
        "start": start_date,
        "end": end_date,
        "totalMs": total_ms,
        "offMs": off_ms,
        "runMs": run_ms,
        "idleMs": idle_ms,
        "activeMs": active_ms,
        "appTotalMs": app_total,
        "apps": apps,
    }))
}

/// 统计日期区间 [start_date, end_date] 内某个 App 每天的使用时长。
/// - 口径与 compute_range_stats 的 app 时长一致：只累计 active 段内该 App 的时长；
/// - 未来日期不参与统计；
/// - 只返回有时长（> 0）的日期，按日期升序，便于前端旭日图按日期展开。
pub fn compute_app_daily_stats(
    db_path: &str,
    start_date: &str,
    end_date: &str,
    app_path: &str,
    idle_threshold_ms: i64,
    merge_window_ms: i64,
    poll_ms: i64,
) -> Result<Vec<serde_json::Value>, String> {
    use chrono::{Duration, Local, NaiveDate};

    let start = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    let end = NaiveDate::parse_from_str(end_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    if end < start {
        return Err("end date is before start date".to_string());
    }
    let today = Local::now().date_naive();

    let mut days: Vec<serde_json::Value> = Vec::new();
    let mut cur = start;
    while cur <= end {
        // 未来日期不参与统计
        if cur > today {
            break;
        }
        let date = cur.format("%Y-%m-%d").to_string();
        let mut dur: i64 = 0;
        if let Ok(apps) = compute_app_segments(db_path, &date, idle_threshold_ms, merge_window_ms, poll_ms) {
            for app in apps {
                if app["appPath"].as_str() == Some(app_path) {
                    dur += app["duration"].as_i64().unwrap_or(0);
                }
            }
        }
        if dur > 0 {
            days.push(serde_json::json!({ "date": date, "duration": dur }));
        }
        cur += Duration::days(1);
    }

    Ok(days)
}

/// 统计日期区间 [start_date, end_date] 内每天的空闲时长（旭日图点击空闲时间后按日期展开）。
/// - 口径与 compute_range_stats 的 idleMs 一致：累计每天 timeline 中 idle 段的时长；
/// - 当天截断到当前时刻，未来日期不参与统计；
/// - 只返回有时长（> 0）的日期，按日期升序，便于前端旭日图按日期展开。
pub fn compute_idle_daily_stats(
    db_path: &str,
    start_date: &str,
    end_date: &str,
    idle_threshold_ms: i64,
    merge_window_ms: i64,
) -> Result<Vec<serde_json::Value>, String> {
    use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

    let start = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    let end = NaiveDate::parse_from_str(end_date, "%Y-%m-%d")
        .map_err(|e| e.to_string())?;
    if end < start {
        return Err("end date is before start date".to_string());
    }
    let now = Local::now();
    let today = now.date_naive();
    let now_ts = now.timestamp_millis();

    let mut days: Vec<serde_json::Value> = Vec::new();
    let mut cur = start;
    while cur <= end {
        // 未来日期不参与统计
        if cur > today {
            break;
        }
        let date = cur.format("%Y-%m-%d").to_string();
        let day_start = Local
            .with_ymd_and_hms(cur.year(), cur.month(), cur.day(), 0, 0, 0)
            .single()
            .ok_or_else(|| format!("invalid date: {}", date))?
            .timestamp_millis();
        let day_end_ts = day_start + 86_400_000;
        let is_today = cur == today;
        // 当天截断到当前时刻，历史日期统计整天
        let effective_end = if is_today { now_ts.min(day_end_ts) } else { day_end_ts };
        if effective_end <= day_start {
            cur += Duration::days(1);
            continue;
        }
        let mut dur: i64 = 0;
        if let Ok(tl) = compute_timeline(
            db_path, &date, idle_threshold_ms, merge_window_ms,
            if is_today { Some(effective_end) } else { None },
        ) {
            for seg in tl {
                if seg["type"].as_str() == Some("idle") {
                    dur += seg["duration"].as_i64().unwrap_or(0);
                }
            }
        }
        if dur > 0 {
            days.push(serde_json::json!({ "date": date, "duration": dur }));
        }
        cur += Duration::days(1);
    }

    Ok(days)
}


