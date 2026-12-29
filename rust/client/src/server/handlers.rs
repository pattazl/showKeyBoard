use axum::{
    extract::{State, Multipart},
    response::IntoResponse,
    Json,
};
use log::{info, warn};
use std::io::Write;
use crate::server::AppState;
use crate::server::websocket::WEB_CLIENT_FLAG;
use crate::server::models::*;
use crate::server::db;
use crate::server::config::AppConfig;
use crate::server::tasks;

async fn get_db_path(state: &AppState) -> String {
    state.read().await.db_path.clone()
}

/// 把 JSON 值转成 Node.js 经 sqlite3 绑定入库再读出的字符串形态：
/// - string  → 原样
/// - bool    → "1" / "0"（node-sqlite3 将布尔绑定为整数 1/0）
/// - number  → JS 数字字面量（整数无小数点：10 而非 10.0）
/// - null    → ""（Node 存 NULL 读回 null，前端按 falsy 处理，效果一致）
/// - array/object → JSON 文本（Node 实际不支持，此处防御性处理）
fn js_val_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Bool(b) => {
            if *b { "1".to_string() } else { "0".to_string() }
        }
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                match n.as_f64() {
                    Some(f) if f.fract() == 0.0 && f.abs() < 9.007_199_254_740_992e15 => {
                        format!("{}", f as i64)
                    }
                    Some(f) => format!("{}", f),
                    None => String::new(),
                }
            }
        }
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub async fn get_para(
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!("POST /getPara");
    
    let db_path = get_db_path(&state).await;
    
    // Read shared state
    let state_guard = state.read().await;
    let desc_ini_path = state_guard.desc_ini_path.clone();
    let user_ini_path = state_guard.user_ini_path.clone();
    let key_list_path = state_guard.key_list_path.clone();
    let network_ip = state_guard.network_ip.clone();
    let info_pc = state_guard.info_pc.clone();
    drop(state_guard);
    
    // Re-read config from files every time (matching Node.js behavior:
    // Object.assign(config, getConfig()))
    let mut config = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);
    
    // Post-processing: same as Node.js getConfig()
    // If shareDbName is empty, use hostname
    if config.common.get("shareDbName").map_or(true, |v| v.is_empty()) {
        if let Ok(hostname) = hostname::get() {
            if let Some(name) = hostname.to_str() {
                config.common.insert("shareDbName".to_string(), name.to_string());
            }
        }
    }
    // Ensure shareDbHour is a valid number
    let hour_valid = config.common.get("shareDbHour")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    config.common.insert("shareDbHour".to_string(), hour_valid.to_string());

    // Build config section (common + dialog as plain HashMap, serialized directly)
    let config_section = ConfigSection {
        common: config.common,
        dialog: config.dialog,
    };
    
    // Read keyList.txt (Node.js format: "key : value" per line)
    // Node.js splits by ':' and ONLY accepts lines with exactly 2 parts (key, value)
    // Lines with extra colons (e.g. "a:b:c") are skipped because arr2.length != 2
    let mut key_list = std::collections::HashMap::new();
    match std::fs::read_to_string(&key_list_path) {
        Ok(content) => {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() { continue; }
                // Match Node.js: split by ':', check exactly 2 parts
                let parts: Vec<&str> = line.split(':').map(|s| s.trim()).collect();
                if parts.len() == 2 {
                    key_list.insert(parts[0].to_string(), parts[1].to_string());
                }
            }
            info!("keyList: loaded {} entries from {:?}", key_list.len(), key_list_path);
        }
        Err(e) => {
            info!("keyList: failed to read {:?}: {}", key_list_path, e);
        }
    }
    
    // Query database settings (with error logging, matching Node.js behavior)
    let data_setting = match db::get_data_setting(&db_path) {
        Ok(ds) => {
            info!("dataSetting: loaded {} entries from db={}", ds.len(), db_path);
            // Print first few keys for debugging
            if ds.is_empty() {
                info!("dataSetting: WARNING - result is EMPTY! DB path: {}", db_path);
            } else {
                let keys: Vec<&String> = ds.keys().take(5).collect();
                info!("dataSetting: first keys = {:?}", keys);
            }
            ds
        }
        Err(e) => {
            info!("dataSetting: query failed path={} err={}", db_path, e);
            std::collections::HashMap::new()
        }
    };
    
    let keymaps = match db::get_keymaps_brief(&db_path) {
        Ok(km) => {
            info!("keymaps: loaded {} entries", km.len());
            km
        }
        Err(e) => {
            info!("keymaps: query failed: {}", e);
            Vec::new()
        }
    };
    
    // InfoPC logging (matching Node.js: infoPC is set by client POST /sendPCInfo)
    let info_pc_is_empty = match &info_pc {
        serde_json::Value::Object(m) => m.is_empty(),
        _ => true,
    };
    if info_pc_is_empty {
        info!("infoPC: no client has reported PC info yet");
    } else {
        info!("infoPC: has data");
    }
    
    // Return in Node.js compatible format
    // Using typed struct ensures serde_json serializes in a single pass,
    // avoiding double-escaping of \" in common/dialog string values.
    Json(ParaResponse {
        config: config_section,
        key_list,
        fonts: crate::server::font::get_system_fonts(),
        info_pc,
        data_setting,
        keymaps,
        network_ip,
    })
}

/// Matches Node.js setParaFun: saves config, keyList, dataSetting.
/// When config or keyList changes, pushes the new config to the client in-process.
pub async fn set_para(
    State(state): State<AppState>,
    Json(req): Json<SetParaRequest>,
) -> impl IntoResponse {
    info!("POST /setPara");

    let mut is_update = false;

    // Read current state
    let (desc_ini_path, user_ini_path, key_list_path, db_path, client_config_tx) = {
        let sg = state.read().await;
        (
            sg.desc_ini_path.clone(),
            sg.user_ini_path.clone(),
            sg.key_list_path.clone(),
            sg.db_path.clone(),
            sg.client_config_tx.clone(),
        )
    };

    // Load current config for change detection
    let current_config = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);

    // 1. Save keyList to file (key : value format, one per line)
    if let Some(ref key_list) = req.key_list {
        if let Some(obj) = key_list.as_object() {
            let new_key_list_str = serde_json::to_string(key_list).unwrap_or_default();
            // Compare with current file content
            let old_content = std::fs::read_to_string(&key_list_path).unwrap_or_default();
            if old_content.trim() != new_key_list_str.trim() {
                let lines: Vec<String> = obj.iter()
                    // Node: k + ' : ' + data.keyList[k]（任意类型做字符串拼接）
                    .map(|(k, v)| format!("{} : {}", k, js_val_to_string(v)))
                    .collect();
                let _ = std::fs::write(&key_list_path, lines.join("\n"));
                is_update = true;
                info!("keyList changed, saved to {:?}", key_list_path);
            }
        }
    }

    // 2. Save config to ini file (reload fresh, merge, then save)
    if let Some(ref config_json) = req.config {
        let _new_config_str = serde_json::to_string(config_json).unwrap_or_default();
        // Build merged config to compare
        let mut new_config = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);

        if let Some(common) = config_json.get("common").and_then(|c| c.as_object()) {
            for (k, v) in common {
                let val = v.as_str().unwrap_or("").to_string();
                if k == "serverPort" {
                    if let Ok(port) = val.parse() {
                        new_config.port = port;
                    }
                }
                new_config.common.insert(k.clone(), val);
            }
        }
        if let Some(dialog) = config_json.get("dialog").and_then(|d| d.as_object()) {
            for (k, v) in dialog {
                new_config.dialog.insert(k.clone(), v.as_str().unwrap_or("").to_string());
            }
        }

        // Compare with current config
        let current_config_str = serde_json::to_string(&current_config.common).unwrap_or_default()
            + &serde_json::to_string(&current_config.dialog).unwrap_or_default();
        let new_cfg_str = serde_json::to_string(&new_config.common).unwrap_or_default()
            + &serde_json::to_string(&new_config.dialog).unwrap_or_default();

        if current_config_str != new_cfg_str {
            let _ = new_config.save(&user_ini_path);
            is_update = true;
            info!("config changed, saved to {:?}", user_ini_path);
        }
    }

    // 3. Save dataSetting to database
    // Node.js setDataSetting: 任意类型的值直接交给 sqlite3 绑定（bool→1/0，number→number），
    // 且保存前会 delete hash['mapDetail']（mapDetail 存于 keymaps 表，无需保存）。
    if let Some(ref data_setting) = req.data_setting {
        if let Some(obj) = data_setting.as_object() {
            let mut settings = std::collections::HashMap::new();
            for (k, v) in obj {
                if k == "mapDetail" {
                    continue; // Node: delete hash['mapDetail']
                }
                settings.insert(k.clone(), js_val_to_string(v));
            }
            let _ = db::set_data_setting(&db_path, &settings);
            info!("setDataSetting ({} entries)", settings.len());
        }
    }

    // 4. 通过进程内通道推送客户端
    if is_update {
        info!("Config/keyList changed, pushing config to client");
        let cfg = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);
        let map = serde_json::json!({
            "common": cfg.common,
            "dialog": cfg.dialog,
        });
        if let Some(tx) = client_config_tx {
            let _ = tx.try_send(map);
        }
    }

    Json(serde_json::json!({
        "code": 200
    }))
}

/// 客户端本地修改配置后进程内上报（如托盘/热键切换 needShowKey）：
/// 合并进用户 ini，保证服务端读到的配置与客户端一致。
pub async fn apply_client_config(state: &AppState, value: &serde_json::Value) {
    let (desc_ini_path, user_ini_path) = {
        let sg = state.read().await;
        (sg.desc_ini_path.clone(), sg.user_ini_path.clone())
    };
    let Some(config) = value.get("config") else {
        return;
    };
    if !config.is_object() {
        return;
    }
    // 合并进用户 ini：保证服务端 getPara 读到的值与客户端一致。
    // 注意：客户端上报前通常已自行写盘（write_ini_value），因此此处读到的 ini
    // 多数已是新值，touched 为 false；但即便如此也必须向下广播，校正 Web 端
    // 内存态——否则设置页开关永远不会跟随客户端本地的变化。
    let mut cfg = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);
    let mut touched = false;
    for (section, is_common) in [("common", true), ("dialog", false)] {
        let Some(obj) = config.get(section).and_then(|v| v.as_object()) else {
            continue;
        };
        for (k, v) in obj {
            let val = v.as_str().unwrap_or("").to_string();
            let slot = if is_common {
                if k == "serverPort" {
                    if let Ok(port) = val.parse() {
                        cfg.port = port;
                    }
                }
                cfg.common.entry(k.clone()).or_default()
            } else {
                cfg.dialog.entry(k.clone()).or_default()
            };
            if *slot != val {
                *slot = val.clone();
                touched = true;
            }
        }
    }
    if touched {
        let _ = cfg.save(&user_ini_path);
        info!("client config update merged into {:?}", user_ini_path);
    }
    // 广播客户端上报的变更给 Web 页面：设置页据此实时同步开关等控件。
    // 直接用上报的 config（而非仅变化项），即使 ini 已是新值，Web 内存态也需校正。
    let payload = serde_json::json!({
        "type": "ConfigUpdate",
        "config": config,
    })
    .to_string();
    let ws_tx = {
        let sg = state.read().await;
        sg.ws_tx.clone()
    };
    let _ = ws_tx.send((WEB_CLIENT_FLAG.to_string(), payload));
}

/// Matches Node.js exitFun: saves last data (saveLastData → insertDataFun),
/// then triggers graceful shutdown (server.close + process.exit equivalent).
pub async fn exit_server(State(state): State<AppState>) -> impl IntoResponse {
    info!("POST /exit - Server shutdown requested");

    // 1. Save last data before exit (matches Node.js saveLastData → insertDataFun)
    save_last_data(&state).await;

    // Trigger graceful shutdown (matches Node.js: wss.close() + server.close() + process.exit)
    // notify_waiters：服务本身与 WebSocket 长连接都在等待此信号
    state.read().await.shutdown_notify.notify_waiters();

    info!("Shutdown signal sent, server is shutting down...");
    Json(serde_json::json!({
        "success": true,
        "message": "Server exiting"
    }))
}

/// Matches Node.js insertMiniuteFun(records) in common.js:
/// processes records.MinuteRecords → statFreq/appFreq (with lastMinuteRecords /
/// lastFlagRecord merge), then deletes the MinuteRecords field from the record.
async fn insert_miniute_fun(state: &AppState, db_path: &str, records: &mut serde_json::Value) {
    // 先摘掉 MinuteRecords：广播给 Web / 回推给新连接的数据不含该字段。
    // 空数组也必须摘掉，否则前端会把它当成一个按键数据显示出来
    // （客户端无任何输入时上报的首帧就是空 MinuteRecords）。
    let minute_records = records
        .as_object_mut()
        .and_then(|obj| obj.remove("MinuteRecords"));
    let Some(mut arr) = minute_records.and_then(|v| v.as_array().cloned()) else {
        return;
    };
    if arr.is_empty() {
        return;
    }

    let last = arr.pop().unwrap(); // Node.js: MinuteRecords.pop() — 去掉最后一个

    let last_time = {
        let sg = state.read().await;
        sg.last_minute_record.get("Minute")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };

    let last_minute = last.get("Minute").and_then(|v| v.as_str()).unwrap_or("");
    if last_minute > last_time.as_str() {
        // 有新数据进来，可以插入数据；过滤已插入的（Minute > lastTime）
        let mut new_arr: Vec<serde_json::Value> = arr.into_iter().filter(|item| {
            item.get("Minute").and_then(|v| v.as_str()).unwrap_or("") > last_time.as_str()
        }).collect();

        // 合并上次的 lastFlagRecord 遗留数据（鼠标距离不能合并）
        let lfr = { state.read().await.last_flag_record.clone() };
        if !lfr.is_null() && !new_arr.is_empty() {
            let lfr_minute = lfr.get("Minute").and_then(|v| v.as_str()).unwrap_or("");
            let first_minute = new_arr[0].get("Minute").and_then(|v| v.as_str()).unwrap_or("");
            if first_minute == lfr_minute {
                if let Some(first_obj) = new_arr[0].as_object_mut() {
                    let lfr_key = lfr.get("KeyCount").and_then(|v| v.as_i64()).unwrap_or(0);
                    let lfr_mouse = lfr.get("MouseCount").and_then(|v| v.as_i64()).unwrap_or(0);
                    *first_obj.entry("KeyCount").or_insert(serde_json::json!(0)) =
                        serde_json::json!(first_obj.get("KeyCount").and_then(|v| v.as_i64()).unwrap_or(0) + lfr_key);
                    *first_obj.entry("MouseCount").or_insert(serde_json::json!(0)) =
                        serde_json::json!(first_obj.get("MouseCount").and_then(|v| v.as_i64()).unwrap_or(0) + lfr_mouse);
                }
                info!("merge lastFlagRecord");
            } else {
                new_arr.insert(0, lfr.clone()); // 插入到开头
            }
            state.write().await.last_flag_record = serde_json::Value::Null;
        }

        if !new_arr.is_empty() {
            if let Err(e) = db::insert_minute_records(db_path, &new_arr) {
                warn!("insertMinute error: {}", e);
            }
            let new_last = new_arr.pop().unwrap(); // 用保存的数据作为上次的最后一个
            state.write().await.last_minute_record = new_last;
        }
    }

    // 重新启动时（LastFlag == 1），更新的数据需要累计
    if last.get("LastFlag").and_then(|v| v.as_i64()) == Some(1) {
        info!("lastFlagRecord saved for merge");
        state.write().await.last_flag_record = last;
    }
}

/// Matches Node.js insertDataFun(records):
/// 1. 去掉 updateTime 字段（只用于 /uploadData 广播，不写 events 表）
/// 2. insertMiniuteFun(records)
/// 3. insertData(records) → events table
async fn insert_data_fun(state: &AppState, db_path: &str, records: &mut serde_json::Value) {
    // AHK/node 版把 updateTime 写到 updateTime.txt 供重启后恢复；现在 client 与
    // server 同进程、更新时间由内存 preData 与数据库承载，该文件不再需要
    if let Some(obj) = records.as_object_mut() {
        obj.remove("updateTime");
    }
    insert_miniute_fun(state, db_path, records).await;
    if let Err(e) = db::insert_key_records(db_path, records) {
        warn!("insertData error: {}", e);
    }
}

/// Matches Node.js saveLastData():
/// preData.tick > 0 时执行 insertDataFun(preData) 并把 tick 置 0。
/// 由 /exit 与 autoSave2Db 定时任务共用。
pub(crate) async fn save_last_data(state: &AppState) {
    let pre_data = {
        let sg = state.read().await;
        sg.pre_data.clone()
    };
    // Node.js: if (preData['tick'] > 0) { await insertDataFun(preData); preData['tick'] = 0 }
    let tick = pre_data.get("tick").and_then(|v| v.as_i64()).unwrap_or(0);
    if tick > 0 {
        info!("insertDataFun");
        let db_path = state.read().await.db_path.clone();
        let mut pre = pre_data.clone();
        insert_data_fun(state, &db_path, &mut pre).await;
        state.write().await.pre_data["tick"] = serde_json::json!(0);
    }
}

/// Matches Node.js dataFun: 
/// 1. insertMiniuteFun(data) — process MinuteRecords into statFreq/appFreq
/// 2. if preData.tick > 0 && data.tick > 0 && tick differs → insertDataFun(preData)
/// 3. preData = data
/// 4. broadcast JSON.stringify(data) to web clients
/// Response: plain text "OK".
pub async fn upload_data(
    State(state): State<AppState>,
    Json(data): Json<serde_json::Value>,
) -> impl IntoResponse {
    upload_data_core(&state, data).await;
    // Node.js: res.send('OK')
    "OK"
}

/// 进程内调用入口（合并后客户端直接调用，替代原 HTTP POST /data）。
pub async fn upload_data_core(state: &AppState, data: serde_json::Value) {
    info!("POST /data - tick: {:?}", data.get("tick").and_then(|v| v.as_i64()));

    let db_path = get_db_path(state).await;
    let mut data = data;

    // 1. Node.js: await insertMiniuteFun(data)
    insert_miniute_fun(state, &db_path, &mut data).await;

    // 2. tick 变化时保存上一份 preData
    let mut to_save: Option<serde_json::Value> = None;
    {
        let mut sg = state.write().await;
        let pre_tick = sg.pre_data.get("tick").and_then(|v| v.as_i64()).unwrap_or(0);
        let cur_tick = data.get("tick").and_then(|v| v.as_i64()).unwrap_or(0);
        if pre_tick > 0 && cur_tick > 0 && cur_tick != pre_tick {
            info!("preTick,tick: {}, {}", pre_tick, cur_tick);
            to_save = Some(sg.pre_data.clone());
        }
        // 3. preData = data
        sg.pre_data = data.clone();
        // 保留一份带有效 tick 的快照，供 WebSocket 新连接回推（preData 会被归档置零）
        sg.last_data = data.clone();
    }
    if let Some(mut pre) = to_save {
        insert_data_fun(state, &db_path, &mut pre).await;
    }

    // Node.js: insertData 之后 setTimeout(doCleanData, 3000) —— 通知后台任务延迟整理旧数据
    state.read().await.clean_notify.notify_one();

    // 4. broadcast to web clients (matches Node.js: JSON.stringify(data))
    let payload = serde_json::to_string(&data).unwrap_or_default();
    {
        let sg = state.read().await;
        let _ = sg.ws_tx.send((WEB_CLIENT_FLAG.to_string(), payload));
    }
}

pub async fn send_pc_info(
    State(state): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> impl IntoResponse {
    send_pc_info_core(&state, req).await;
    Json(serde_json::json!({
        "code": 200
    }))
}

/// 进程内调用入口（合并后客户端直接调用，替代原 HTTP POST /sendPCInfo）。
pub async fn send_pc_info_core(state: &AppState, req: serde_json::Value) {
    info!("POST /sendPCInfo");

    // 先把 flag 取出来（Node.js: let flag = data.flag ?? 0; delete data.flag;）
    let flag = req.get("flag").and_then(|v| v.as_i64()).unwrap_or(0);

    // Store infoPC in state (minus flag field, matching Node.js behavior)
    let mut state_guard = state.write().await;
    let mut info = req.clone();
    if let Some(obj) = info.as_object_mut() {
        obj.remove("flag");
    }
    info!("infoPC: {:?}", info);
    state_guard.info_pc = info;
    drop(state_guard);

    // 客户端首次启动通知服务器（flag == 0）时触发 autoBackup（Node.js common.js: if (flag == 0) autoBackup();）
    if flag == 0 {
        tasks::auto_backup(state.clone()).await;
    }
}

/// Matches Node.js getRecords(begin, end, newDbName).
/// Queries `events` table for today, `stat` table for historical data.
/// Returns a flat JSON array: [{keyname, keycount, date, tick}, ...].
pub async fn history_data(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    // Extract params with optional chaining like Node.js req.body?.beginDate
    let begin = body.as_ref()
        .and_then(|b| b.get("beginDate"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let end = body.as_ref()
        .and_then(|b| b.get("endDate"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    info!("POST /historyData - begin: {:?}, end: {:?}, db: {:?}", begin, end, db_name);

    // Resolve DB path (Node.js getDbObj)
    let state_guard = state.read().await;
    let default_db_path = state_guard.db_path.clone();
    let data_dir = state_guard.data_dir.clone();
    drop(state_guard);

    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);

    // Node.js: if (null == db) return []
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    // Node.js: if (begin > end) return [] (string comparison)
    if !begin.is_empty() && !end.is_empty() && begin > end {
        return Json(serde_json::json!([]));
    }

    match db::get_records(&db_path, begin, end) {
        Ok(records) => Json(serde_json::Value::Array(
            records.into_iter().map(|r| serde_json::to_value(r).unwrap_or(serde_json::Value::Null)).collect(),
        )),
        Err(_e) => {
            info!("historyData query error: {}", _e);
            Json(serde_json::json!([]))
        }
    }
}

pub async fn minute_data(
    State(state): State<AppState>,
    Json(req): Json<MinuteDataRequest>,
) -> impl IntoResponse {
    let freq_type = match req.freq_type {
        Some(serde_json::Value::Number(ref n)) => n.as_i64().unwrap_or(0) as i32,
        Some(serde_json::Value::String(ref s)) => s.parse::<i32>().unwrap_or(0),
        _ => 0,
    };
    let is_app = req.is_app.unwrap_or(false);
    info!("POST /minuteData - freqType: {}, isApp: {}, db: {:?}", freq_type, is_app, req.db);

    // Resolve database path: if req.db is provided, look in <data_dir>/dbs/<db>.db
    let state_guard = state.read().await;
    let default_db_path = state_guard.db_path.clone();
    let data_dir = state_guard.data_dir.clone();
    drop(state_guard);

    let db_path = resolve_minute_db(&req.db, &default_db_path, &data_dir);

    // Node.js: if (null == db) return []
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    match db::get_minute_records(
        &db_path,
        req.begin_date.as_deref(),
        req.end_date.as_deref(),
        freq_type,
        is_app,
    ) {
        Ok(records) => Json(serde_json::Value::Array(records)),
        Err(_e) => {
            info!("minute_data query error: {}", _e);
            Json(serde_json::json!([]))
        }
    }
}

/// Resolve database path for minute_data matching Node.js getDbObj().
/// 外部数据库位于用户数据目录下的 dbs/（%USERPROFILE%\Documents\ShowKeyBoard\dbs）
fn resolve_minute_db(db_name: &Option<String>, default_db: &str, data_dir: &str) -> String {
    let dbn = match db_name {
        Some(name) => name.trim().to_string(),
        None => String::new(),
    };

    if dbn.is_empty() {
        // Use default database
        return default_db.to_string();
    }

    // Node.js: dbpath = path.join(dbsPath, newDbName + '.db')
    let dbpath = std::path::Path::new(data_dir).join("dbs").join(format!("{}.db", dbn));
    if dbpath.exists() {
        info!("minute_data: using external db: {}", dbpath.display());
        dbpath.to_string_lossy().to_string()
    } else {
        info!("minute_data: external db not found: {}", dbpath.display());
        String::new()
    }
}

pub async fn opt_keymap(
    State(_state): State<AppState>,
    Json(req): Json<KeymapRequest>,
) -> impl IntoResponse {
    info!("POST /optKeymap - flag: {:?}, mapName: {:?}", req.flag, req.map_name);
    
    let db_path = get_db_path(&_state).await;
    let map_name = req.map_name.as_deref().unwrap_or("");
    
    // Node.js: if mapName.toLowerCase() == 'default', skip
    if map_name.to_lowercase() == "default" {
        return Json(serde_json::json!({ "success": true }));
    }
    
    match req.flag.unwrap_or(0) {
        0 => {
            // Delete by mapName
            match db::delete_keymap(&db_path, map_name) {
                Ok(_) => Json(serde_json::json!({ "success": true })),
                Err(e) => Json(serde_json::json!({ "success": false, "error": e })),
            }
        }
        1 => {
            // Insert
            let detail = req.map_detail.as_deref().unwrap_or("");
            match db::insert_keymap(&db_path, map_name, detail) {
                Ok(_) => Json(serde_json::json!({ "success": true })),
                Err(e) => Json(serde_json::json!({ "success": false, "error": e })),
            }
        }
        2 => {
            // Update by mapName
            let detail = req.map_detail.as_deref().unwrap_or("");
            match db::update_keymap(&db_path, map_name, detail) {
                Ok(_) => Json(serde_json::json!({ "success": true })),
                Err(e) => Json(serde_json::json!({ "success": false, "error": e })),
            }
        }
        _ => {
            // Default: list all keymaps (matching Node.js getKeymaps)
            match db::get_keymaps(&db_path) {
                Ok(keymaps) => Json(serde_json::json!({ "success": true, "data": keymaps })),
                Err(e) => Json(serde_json::json!({ "success": false, "error": e })),
            }
        }
    }
}

/// Matches Node.js getHistoryDate: query stat table for all distinct dates.
/// Returns a flat JSON array like ["2025-01-15","2025-01-14",...].
pub async fn get_history_date(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    info!("POST /getHistoryDate");

    let state_guard = state.read().await;
    let default_db_path = state_guard.db_path.clone();
    let data_dir = state_guard.data_dir.clone();
    drop(state_guard);

    // Node.js: req.body?.db — optional db name, look in dbs/<name>.db if provided
    let db_name = body
        .as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);

    // Node.js: if (null == db) return []
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    match db::get_history_dates(&db_path) {
        Ok(dates) => Json(serde_json::Value::Array(
            dates.into_iter().map(serde_json::Value::String).collect(),
        )),
        Err(_e) => {
            info!("getHistoryDate query error: {}", _e);
            Json(serde_json::json!([]))
        }
    }
}

/// Matches Node.js statData(begin, end, newDbName):
/// 4 parallel queries on `stat` table, returns 4-element array.
pub async fn stat_data(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let begin = body.as_ref()
        .and_then(|b| b.get("beginDate"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let end = body.as_ref()
        .and_then(|b| b.get("endDate"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    info!("POST /statData - begin: {:?}, end: {:?}, db: {:?}", begin, end, db_name);

    let state_guard = state.read().await;
    let default_db_path = state_guard.db_path.clone();
    let data_dir = state_guard.data_dir.clone();
    drop(state_guard);

    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    // Matches Node.js: globalTopN = dataSetting.topN ?? 10, globalAppTopN = dataSetting.appTopN ?? 10
    let settings = db::get_data_setting(&db_path).unwrap_or_default();
    let top_n = settings
        .get("topN")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(10);
    let app_top_n = settings
        .get("appTopN")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(10);
    info!("statData: begin={}, end={}, topN={}, appTopN={}", begin, end, top_n, app_top_n);

    match db::stat_data(&db_path, begin, end, top_n, app_top_n) {
        Ok(results) => Json(serde_json::Value::Array(
            results.into_iter().map(|v| serde_json::Value::Array(v)).collect(),
        )),
        Err(_e) => {
            info!("statData query error: {}", _e);
            Json(serde_json::json!([]))
        }
    }
}

/// Matches Node.js deleteDataFun: body { flag: number, date: [array] }.
/// flag == 0: delete events by tick; flag == 1: delete stat/statFreq/appFreq by date.
/// Response: { code: 200 } on success, { code: 10 } on invalid params or error.
pub async fn delete_data(
    State(state): State<AppState>,
    Json(req): Json<DeleteDataRequest>,
) -> impl IntoResponse {
    info!("POST /deleteData - flag: {:?}, date: {:?}", req.flag, req.date);

    let db_path = get_db_path(&state).await;

    // Node.js: typeof data.flag == 'number' && data.date instanceof Array
    match (req.flag, req.date) {
        (Some(flag), Some(dates)) if !dates.is_empty() => {
            match db::delete_data(&db_path, &dates, flag) {
                Ok(_) => Json(serde_json::json!({ "code": 200 })),
                Err(e) => {
                    info!("deleteData error: {}", e);
                    Json(serde_json::json!({ "code": 10 }))
                }
            }
        }
        _ => Json(serde_json::json!({ "code": 10 })),
    }
}

/// Convert a number to base36 string (matches Node.js Number.prototype.toString(36)).
fn to_base36(mut n: u64) -> String {
    const CHARS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(CHARS[(n % 36) as usize]);
        n /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).unwrap_or_default()
}

fn now_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Matches Node.js zipDownload: packs showKeyBoard.ini + keyList.txt + records.db
/// into a zip (DEFLATE level 5), returns as octet-stream attachment.
pub async fn zip_download(
    State(state): State<AppState>,
) -> axum::response::Response {
    info!("GET /zipDownload");

    let (user_ini_path, key_list_path, db_path) = {
        let sg = state.read().await;
        (sg.user_ini_path.clone(), sg.key_list_path.clone(), sg.db_path.clone())
    };

    // Collect files: zip entry name = file basename (matches Node.js zip.file)
    let files: Vec<String> = vec![user_ini_path, key_list_path, db_path];

    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut zipw = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(5)); // Node.js JSZip compressionOptions level 5

        for path in &files {
            let p = std::path::Path::new(path);
            let name = p.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match std::fs::read(p) {
                Ok(data) => {
                    if let Err(e) = zipw.start_file(&name, opts)
                        .and_then(|_| zipw.write_all(&data).map_err(zip::result::ZipError::Io))
                    {
                        warn!("zipDownload: failed to add {}: {}", name, e);
                    }
                }
                Err(e) => warn!("zipDownload: skip missing file {}: {}", path, e),
            }
        }
        if let Err(e) = zipw.finish() {
            warn!("zipDownload: finish failed: {}", e);
        }
    }
    let content = buf.into_inner();

    // Node.js: fileName = new Date().getTime().toString(36)
    let file_name = format!("showkeyboard-{}.zip", to_base36(now_millis() as u64));

    (
        [
            (axum::http::header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", file_name),
            ),
        ],
        content,
    )
        .into_response()
}

/// Matches Node.js clearUpload: deletes files in uploads/ older than 3 minutes
/// (timestamp-named files, string comparison like Node.js).
fn clear_uploads(dir: &std::path::Path) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let min_name = format!("{}.zip", now_millis() - 3 * 60 * 1000);
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name < min_name {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Unzip and overwrite target files via mapping (matches Node.js unZipCore + configHash).
/// Known entries: showKeyBoard.ini / keyList.txt / records.db. Unknown entries are skipped.
fn unzip_apply(zip_path: &str, mapping: &std::collections::HashMap<String, String>, msg: &mut Vec<String>) -> Result<(), String> {
    use std::io::Read;

    let f = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if file.is_dir() {
            continue; // Node.js: filter out directories
        }
        let name = file.name().to_string();
        match mapping.get(&name) {
            Some(dest) => {
                let mut data = Vec::new();
                file.read_to_end(&mut data).map_err(|e| e.to_string())?;
                std::fs::write(dest, &data).map_err(|e| e.to_string())?;
                msg.push(format!("{} Ok", name));
                info!("zipUpload: extracted {} -> {}", name, dest);
            }
            None => {
                msg.push(format!("{} Skip", name));
                warn!("zipUpload: unknown entry {}, skipped", name);
            }
        }
    }
    Ok(())
}

/// Matches Node.js zipUpload: saves uploaded zip to uploads/<timestamp>.<ext>,
/// clears uploads older than 3 minutes, then unzips and overwrites
/// showKeyBoard.ini / keyList.txt / records.db.
/// Response: { oriName, path, msg: [...], code } — code 200 on success, 1 on failure.
pub async fn zip_upload(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    info!("POST /zipUpload");

    let (user_ini_path, key_list_path, db_path, data_dir) = {
        let sg = state.read().await;
        (
            sg.user_ini_path.clone(),
            sg.key_list_path.clone(),
            sg.db_path.clone(),
            sg.data_dir.clone(),
        )
    };

    let mut ori_name = String::new();
    let mut saved_path = String::new();
    let mut msg: Vec<String> = vec!["Upload Success".to_string()];

    // Node.js multer storage: uploads/<timestamp><ext>, single file field
    // uploads 目录位于用户数据目录下
    let uploads_dir = std::path::Path::new(&data_dir).join("uploads");
    if let Some(field) = multipart.next_field().await.ok().flatten() {
        ori_name = field.file_name().map(String::from).unwrap_or_default();
        match field.bytes().await {
            Ok(data) => {
                let _ = std::fs::create_dir_all(&uploads_dir);

                let ext = std::path::Path::new(&ori_name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("zip");
                let filepath = uploads_dir.join(format!("{}.{}", now_millis(), ext));

                match std::fs::File::create(&filepath).and_then(|mut f| f.write_all(&data)) {
                    Ok(_) => {
                        saved_path = filepath.to_string_lossy().to_string();
                        info!("zipUpload: saved to {}", saved_path);
                    }
                    Err(e) => warn!("zipUpload: failed to save file: {}", e),
                }
            }
            Err(e) => warn!("zipUpload: failed to read field: {}", e),
        }
    }

    // Node.js: clearUpload(hash) — clean old uploads first
    clear_uploads(&uploads_dir);

    // Node.js configHash: entry name -> target file path
    // keyList.txt 在 macOS（区分大小写）下实际文件名为 KeyList.txt，两种写法都接受
    let code = if !saved_path.is_empty() {
        let mapping = std::collections::HashMap::from([
            ("showKeyBoard.ini".to_string(), user_ini_path),
            ("keyList.txt".to_string(), key_list_path.clone()),
            ("KeyList.txt".to_string(), key_list_path),
            ("records.db".to_string(), db_path.clone()),
        ]);

        // 覆盖 records.db 前必须先从全局缓存里移除旧 Connection，
        // 否则 Windows 上 SQLite 独占文件锁会导致 std::fs::write 失败 (ERROR_SHARING_VIOLATION)；
        // 移除后下一次查询会自动 shared_conn 重新 open 新文件。
        crate::server::db::close_conn(&db_path);

        match unzip_apply(&saved_path, &mapping, &mut msg) {
            Ok(_) => 200i64,
            Err(e) => {
                msg.push(format!("解压缩失败: {}", e));
                1i64
            }
        }
    } else {
        1i64
    };

    Json(serde_json::json!({
        "oriName": ori_name,
        "path": saved_path,
        "msg": msg,
        "code": code
    }))
}

pub async fn version(
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!("GET /version");
    
    let full_ver = env!("FULL_VERSION");
    let major = state.read().await.info_pc
        .get("majorVersion")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    
    Json(serde_json::json!({
        "msg": "showKeyBoardServer Version:",
        "ver": full_ver,
        "majorVersion": major
    }))
}

/// Matches Node.js getDbsFun: scan <data_dir>/dbs/ for .db files, return names without extension.
pub async fn get_dbs(
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!("POST /getDbs");

    let state_guard = state.read().await;
    let data_dir = state_guard.data_dir.clone();
    drop(state_guard);

    let dbs_dir = std::path::Path::new(&data_dir).join("dbs");

    match std::fs::read_dir(&dbs_dir) {
        Ok(entries) => {
            let mut db_files: Vec<String> = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext.to_ascii_lowercase() == "db" {
                            // basename without .db extension
                            if let Some(name) = path.file_stem().and_then(|n| n.to_str()) {
                                db_files.push(name.to_string());
                            }
                        }
                    }
                }
            }
            info!("getDbs: found {} db files in {:?}", db_files.len(), dbs_dir);
            Json(serde_json::json!({ "code": 200, "dbs": db_files }))
        }
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                info!("getDbs: directory not found: {:?}", dbs_dir);
                Json(serde_json::json!({
                    "code": 10,
                    "msg": format!("目录不存在: {}", dbs_dir.display())
                }))
            } else {
                info!("getDbs: error reading directory {:?}: {}", dbs_dir, e);
                Json(serde_json::json!({
                    "code": 10,
                    "msg": format!("获取文件时出错: {}", e)
                }))
            }
        }
    }
}

/// Matches Node.js route: POST /getAppMinute → getAppMinute(beginDate, endDate, isTotal, db)
/// Body: { beginDate, endDate, isTotal (0/1), db }
/// Response: raw JSON array (Node.js: res.send(JSON.stringify(arr)))
pub async fn get_app_minute(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let begin = body.as_ref()
        .and_then(|b| b.get("beginDate"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let end = body.as_ref()
        .and_then(|b| b.get("endDate"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    // Node.js: `if (isTotal)` — 0 / false / null / undefined 均为 false
    let is_total = body.as_ref()
        .and_then(|b| b.get("isTotal"))
        .map(|v| match v {
            serde_json::Value::Bool(b) => *b,
            serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
            serde_json::Value::String(s) => !s.is_empty() && s != "0",
            serde_json::Value::Null => false,
            _ => true,
        })
        .unwrap_or(false);

    info!("POST /getAppMinute - begin: {:?}, end: {:?}, isTotal: {}, db: {:?}",
        begin, end, is_total, db_name);

    let (default_db_path, data_dir) = {
        let sg = state.read().await;
        (sg.db_path.clone(), sg.data_dir.clone())
    };

    // Node.js getDbObj: invalid/unknown db name → null → return []
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    // Node.js: ~~globalAppTopN (dataSetting2.appTopN, default 10)
    let settings = db::get_data_setting(&db_path).unwrap_or_default();
    let app_top_n = settings
        .get("appTopN")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(10);

    // Node.js wraps each query in try/catch and returns whatever was collected (usually [])
    match db::get_app_minute(
        &db_path,
        begin.as_deref(),
        end.as_deref(),
        is_total,
        app_top_n,
    ) {
        Ok(rows) => Json(serde_json::Value::Array(rows)),
        Err(e) => {
            info!("getAppMinute query error: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

// ============== Manic Time Handlers ==============

/// 取 idle_threshold_ms：前端 body 有显式值就用前端值，否则从 dataSetting2 读 timelineIdleMinutes，再否则默认 180000 (3min)。
fn resolve_idle_ms(body: Option<&serde_json::Value>, db_path: &str) -> i64 {
    if let Some(v) = body.and_then(|b| b.get("idleThresholdMs")).and_then(|v| v.as_i64()) {
        return v.max(1000); // 最低 1 秒，防误配
    }
    // 从 dataSetting2 读 timelineIdleMinutes
    if let Ok(map) = db::get_data_setting(db_path) {
        if let Some(s) = map.get("timelineIdleMinutes") {
            if let Ok(min) = s.trim().parse::<f64>() {
                return (min * 60_000.0) as i64;
            }
        }
    }
    180_000 // 默认 3 分钟
}

/// 取 timeline 相关窗口（毫秒）：
/// - merge_window_ms：common 段 timelineMergeWindowSec（默认 10 秒，范围 1~60），活跃段最小持续时长；
/// - poll_ms：common 段 timelinePreventSleepPollSec（默认 40 秒，范围 15~90），
///   prevent_sleep 是轮询检测事件，真实阻止休眠起点 = ps 时间 - poll_ms。
async fn resolve_timeline_windows(state: &AppState) -> (i64, i64) {
    let (desc_ini_path, user_ini_path) = {
        let sg = state.read().await;
        (sg.desc_ini_path.clone(), sg.user_ini_path.clone())
    };
    let cfg = AppConfig::load_with_override(&desc_ini_path, &user_ini_path);
    let merge_sec = cfg.common.get("timelineMergeWindowSec")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(10)
        .clamp(1, 60);
    let poll_sec = cfg.common.get("timelinePreventSleepPollSec")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(40)
        .clamp(15, 90);
    (merge_sec * 1000, poll_sec * 1000)
}

/// POST /timeline — 按日期返回状态块列表（off/idle/active/boot/shutdown）
/// Body: { date: 'YYYY-MM-DD', idleThresholdMs?: 180000 }
pub async fn timeline(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let date = body.as_ref()
        .and_then(|b| b.get("date"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    // 数据源（空/缺省 = 本地主库；否则为 dbs/ 下的备份库名）
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if date.is_empty() {
        return Json(serde_json::json!([]));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    let idle_ms = resolve_idle_ms(body.as_deref(), &db_path);
    let (merge_window_ms, _) = resolve_timeline_windows(&state).await;
    let now_ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as i64);

    match db::compute_timeline(&db_path, date, idle_ms, merge_window_ms, now_ts) {
        Ok(segments) => Json(serde_json::Value::Array(segments)),
        Err(e) => {
            info!("timeline query error: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// POST /appSegments — 按日期返回 App 使用时间段列表
/// Body: { date, idleThresholdMs?: 180000 }
pub async fn app_segments(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let date = body.as_ref()
        .and_then(|b| b.get("date"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if date.is_empty() {
        return Json(serde_json::json!([]));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    let idle_ms = resolve_idle_ms(body.as_deref(), &db_path);
    let (merge_window_ms, poll_ms) = resolve_timeline_windows(&state).await;

    match db::compute_app_segments(&db_path, date, idle_ms, merge_window_ms, poll_ms) {
        Ok(segments) => Json(serde_json::Value::Array(segments)),
        Err(e) => {
            info!("appSegments query error: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// POST /rangeStats — 按日期区间统计关机 / 开机 / 空闲 / 活跃时间与各 App 占比
/// Body: { start: 'YYYY-MM-DD', end: 'YYYY-MM-DD', idleThresholdMs?: 180000, db?: '' }
pub async fn range_stats(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let start = body.as_ref()
        .and_then(|b| b.get("start"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let end = body.as_ref()
        .and_then(|b| b.get("end"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if start.is_empty() || end.is_empty() || end < start {
        return Json(serde_json::json!({"ok": false, "msg": "invalid date range"}));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "db not found"}));
    }

    let idle_ms = resolve_idle_ms(body.as_deref(), &db_path);
    let (merge_window_ms, poll_ms) = resolve_timeline_windows(&state).await;

    match db::compute_range_stats(&db_path, start, end, idle_ms, merge_window_ms, poll_ms) {
        Ok(stats) => Json(stats),
        Err(e) => {
            info!("rangeStats query error: {}", e);
            Json(serde_json::json!({"ok": false, "msg": e}))
        }
    }
}

/// POST /timelineDates — 返回所有存在 timeline 数据（system_event）的日期，新→旧
/// Body: { db?: '' }
pub async fn timeline_dates(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!([]));
    }

    match db::get_system_event_dates(&db_path) {
        Ok(dates) => Json(serde_json::Value::Array(
            dates.into_iter().map(serde_json::Value::String).collect(),
        )),
        Err(e) => {
            info!("timelineDates query error: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// POST /appDailyStats — 某个 App 在日期区间内每天的使用时长（旭日图按日期展开）
/// Body: { start: 'YYYY-MM-DD', end: 'YYYY-MM-DD', appPath, idleThresholdMs?: 180000, db?: '' }
pub async fn app_daily_stats(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let start = body.as_ref()
        .and_then(|b| b.get("start"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let end = body.as_ref()
        .and_then(|b| b.get("end"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let app_path = body.as_ref()
        .and_then(|b| b.get("appPath"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if start.is_empty() || end.is_empty() || end < start || app_path.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "invalid params"}));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "db not found"}));
    }

    let idle_ms = resolve_idle_ms(body.as_deref(), &db_path);
    let (merge_window_ms, poll_ms) = resolve_timeline_windows(&state).await;

    match db::compute_app_daily_stats(&db_path, start, end, app_path, idle_ms, merge_window_ms, poll_ms) {
        Ok(days) => Json(serde_json::json!({"ok": true, "days": days})),
        Err(e) => {
            info!("appDailyStats query error: {}", e);
            Json(serde_json::json!({"ok": false, "msg": e}))
        }
    }
}

/// POST /idleDailyStats — 日期区间内每天的空闲时长（旭日图点击空闲时间后按日期展开）
/// Body: { start: 'YYYY-MM-DD', end: 'YYYY-MM-DD', idleThresholdMs?: 180000, db?: '' }
pub async fn idle_daily_stats(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let start = body.as_ref()
        .and_then(|b| b.get("start"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let end = body.as_ref()
        .and_then(|b| b.get("end"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if start.is_empty() || end.is_empty() || end < start {
        return Json(serde_json::json!({"ok": false, "msg": "invalid date range"}));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "db not found"}));
    }

    let idle_ms = resolve_idle_ms(body.as_deref(), &db_path);
    let (merge_window_ms, _poll_ms) = resolve_timeline_windows(&state).await;

    match db::compute_idle_daily_stats(&db_path, start, end, idle_ms, merge_window_ms) {
        Ok(days) => Json(serde_json::json!({"ok": true, "days": days})),
        Err(e) => {
            info!("idleDailyStats query error: {}", e);
            Json(serde_json::json!({"ok": false, "msg": e}))
        }
    }
}

/// POST /systemEvents — 按日期查询原始 system_event 列表（调试用）
/// Body: { date, evt?: 'boot'|'shutdown'|'input'|'idle_start' }
pub async fn system_events(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let date = body.as_ref()
        .and_then(|b| b.get("date"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let evt = body.as_ref()
        .and_then(|b| b.get("evt"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let db_path = get_db_path(&state).await;
    if date.is_empty() {
        return Json(serde_json::json!([]));
    }

    match db::query_system_events(&db_path, date, evt.as_deref()) {
        Ok(events) => Json(serde_json::Value::Array(events)),
        Err(e) => {
            info!("systemEvents query error: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// POST /deleteTimeline — 删除指定日期的全部 system_event 记录
/// Body: { date: 'YYYY-MM-DD' }
pub async fn delete_timeline(
    State(state): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let date = body.as_ref()
        .and_then(|b| b.get("date"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let db_name = body.as_ref()
        .and_then(|b| b.get("db"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if date.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "empty date"}));
    }

    let (default_db_path, data_dir) = {
        let state_guard = state.read().await;
        (state_guard.db_path.clone(), state_guard.data_dir.clone())
    };
    let db_path = resolve_minute_db(&db_name, &default_db_path, &data_dir);
    if db_path.is_empty() {
        return Json(serde_json::json!({"ok": false, "msg": "db not found"}));
    }

    // 不允许删除今天的数据
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if date == today {
        return Json(serde_json::json!({"ok": false, "msg": "cannot delete today"}));
    }

    match db::delete_system_events_by_date(&db_path, date) {
        Ok(n) => Json(serde_json::json!({"ok": true, "deleted": n})),
        Err(e) => {
            info!("delete_timeline error: {}", e);
            Json(serde_json::json!({"ok": false, "msg": e}))
        }
    }
}

/// 进程内调用：客户端启动后写一条 boot event。
/// 写之前先检查 DB 尾部 —— 如果最后一条事件不是 shutdown，补一条 auto-repaired shutdown 再写本次 boot。
/// merge_window_sec: input 事件合并窗口（秒），默认 5
pub fn write_boot_event(db_path: &str, merge_window_sec: Option<i32>) {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let window_ms = (merge_window_sec.unwrap_or(5).max(1) as i64) * 1000;

    // --- repair: 尾部最后一条不是 shutdown 就补 shutdown ---
    let _ = db::repair_tail_shutdown(db_path, ts, window_ms);

    let note = format!("client_start @{}",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    let _ = db::write_system_event(db_path, ts, "boot", None, Some(&note), None);
}

/// 进程内调用：客户端退出前写一条 shutdown event
pub fn write_shutdown_event(db_path: &str, note: Option<&str>) {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let base = note.unwrap_or("normal");
    let note_str = format!("{} @{}", base,
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    let _ = db::write_system_event(db_path, ts, "shutdown", None, Some(&note_str), None);
}


