import { CSSProperties } from 'vue'
import dayjs from 'dayjs'
let contentText = {} // 语言包
function deepCopy(obj) {
  if (typeof obj !== 'object' || obj === null) {
    return obj;
  }
  const copy = Array.isArray(obj) ? [] : {};
  for (let key in obj) {
    if (Object.prototype.hasOwnProperty.call(obj, key)) {
      copy[key] = deepCopy(obj[key]);
    }
  }
  return copy;
}
function getHost() {
  let port = location.port
  if (port == '3000') {
    port = '9900' // 调试阶段
  }
  return `${location.hostname}:${port}`
}
function getServer() {
  return `http://${getHost()}/`
}
// ajax核心模块
async function ajax(path, data = null) {
  console.log('ajax')
  // 测试环境
  const headers = {
    "Content-Type": "application/json",
  };
  if (['getHistoryDate', 'minuteData', 'statData', 'getAppMinute'].includes(path)) {
    data = { ...data, db: getDbSel() }
  }
  if (data == null) {
    data = ''
  } else if (typeof data != 'string') {
    // 对于特定接口需要增加db参数
    data = JSON.stringify(data)
  }
  let rsp = await fetch(`${getServer()}${path}`, {
    method: "POST",
    headers: headers,
    body: data
  })
  let result = await rsp.json();
  return result
}
// 布尔类型清单,bool list
const boolArr = ['skipCtrlKey', 'recordMouseMove', 'needShowKey', 'needRecordKey', 'ctrlState', 'guiBgTrans',
  'guiTrans', 'guiEdge', 'guiDpiscale', 'hideInWinPwd', 'mergeControl', 'fillDate', 'statProcInfo',
  'mergeAppName', 'activeAppShow', 'preAppNameEnable', 'allKeySwitch', 'needTraytip'
  , 'showKeyOnlyWeb', 'mergeChar', 'timelineRecordEnabled', 'timelineRespectPreventSleep',
   'timelineMouseMoveActive','timelineMergeWindowStrict','timelineVirtualInput','guiPressStateShow']
// 转换字符串为数字或boolean
function str2Type(hash, flag) {
  for (const k in hash) {
    let val = hash[k];
    if (flag == 0) {  // 进行数据转换给界面
      // 如果不是字符串类型，证明之前已经处理过无需再处理
      if (typeof val !== 'string') {
        continue;
      }
      if (boolArr.indexOf(k) > -1) {
        hash[k] = (parseInt(val) == 1) as boolean
      } else if (/^-?(?!0\d)\d+$/.test(val)) { // 如果不是0，但是用0开头的数字，则为字符串，解决颜色的bug
        hash[k] = Number(val);
      }
    } else { // 界面转换给数据
      if (boolArr.indexOf(k) > -1) {
        hash[k] = val ? '1' : '0'
      } else if (typeof val !== 'string') {
        hash[k] = val.toString(); // 默认都是字符串
      }
    }
  }
}
function splitArr(str) {
  let arr = []
  if (str.length > 0) {
    arr = str.split('|')
  }
  return arr;
}

let socket = null
let wsCallbacks = [] // 统计数据回调（Today 等页面）
let wsRefs = 0       // 引用计数：多个页面共用一个连接
let wsConnected = false  // 当前是否已连上（供页面判断通讯状态，避免误报）
let wsReconnectTimer = null
const WS_RECONNECT_MS = 2000

// WebSocket 是否处于已连接状态
function isWSOpen() {
  return wsConnected && socket != null && socket.readyState === WebSocket.OPEN
}

function scheduleReconnect() {
  if (wsRefs <= 0 || wsReconnectTimer != null) {
    return
  }
  wsReconnectTimer = setTimeout(() => {
    wsReconnectTimer = null
    ensureSocket()
  }, WS_RECONNECT_MS)
}

function ensureSocket() {
  if (socket != null) {
    return
  }
  // 创建WebSocket对象并连接服务器
  socket = new WebSocket('ws://' + getHost());

  // 监听连接成功事件
  socket.onopen = () => {
    console.log('Connected to WebSocket server');
    wsConnected = true
    // 发送消息给服务器，服务端会回推最新的统计数据快照
    socket.send('Hello, Server!');
  };

  // 监听服务器发送的消息事件
  socket.onmessage = (event) => {
    const message = event.data;
    // 配置同步消息：客户端本地改配置后由服务端广播，单独派发事件，
    // 不能混入统计数据回调，否则会被当作 dataBody 解析
    if (typeof message === 'string' && message.indexOf('{"') === 0) {
      try {
        const msg = JSON.parse(message)
        if (msg && msg.type === 'ConfigUpdate') {
          window.dispatchEvent(new CustomEvent('skb-config-update', { detail: msg.config }))
          return
        }
      } catch (e) {
        // 非 JSON，按普通数据消息处理
      }
    }
    // 单个回调异常不能影响其它页面（例如已卸载页面的图表已 dispose）
    wsCallbacks.forEach(cb => {
      try {
        cb(message)
      } catch (e) {
        console.error('ws callback error:', e)
      }
    })
  };

  socket.onerror = () => {
    // 具体错误码没有参考价值，统一交给 onclose 触发重连
    if (socket != null) {
      try { socket.close() } catch (e) { }
    }
  };

  // 监听连接关闭事件：客户端重启 / 休眠唤醒 / 网络抖动都会走到这里，
  // 自动重连，避免页面一直停在“客户端通讯异常”。
  socket.onclose = () => {
    console.log('Disconnected from WebSocket server');
    wsConnected = false
    socket = null
    scheduleReconnect()
  };
}

function setWS(callback) {
  wsRefs++
  if (typeof callback === 'function' && wsCallbacks.indexOf(callback) === -1) {
    wsCallbacks.push(callback)
  }
  ensureSocket()
  // 连接可能已被其它页面建立（未新建），此时不会再触发 onopen，
  // 主动发一次握手让服务端回推最新快照，避免新页面一直等不到首帧数据。
  if (socket != null && socket.readyState === WebSocket.OPEN) {
    try { socket.send('Hello, Server!') } catch (e) { }
  }
}

// 只保活连接（用于监听配置同步事件，不消费统计数据）
function openWS() {
  wsRefs++
  ensureSocket()
}

function closeWS(callback = null) {
  if (typeof callback === 'function') {
    const i = wsCallbacks.indexOf(callback)
    if (i > -1) {
      wsCallbacks.splice(i, 1)
    }
  }
  wsRefs = Math.max(0, wsRefs - 1)
  if (wsRefs === 0) {
    // 页面全部卸载：结束重连并关闭连接
    if (wsReconnectTimer != null) {
      clearTimeout(wsReconnectTimer)
      wsReconnectTimer = null
    }
    if (socket != null) {
      socket.close()
      socket = null
    }
    wsConnected = false
    wsCallbacks = []
  }
}
// 从数组中删除指定数据 , key 可能是数组或字符串
function arrRemove(arr /*out */, key) {
  let keylist = []
  if (typeof key == 'string') {
    keylist.push(key)
  } else {
    keylist = key
  }
  keylist.forEach(v => {
    let index = arr.indexOf(v);  // 查找指定的字符串在数组中的位置
    if (index !== -1) {  // 如果找到了
      arr.splice(index, 1);  // 从数组中删除该元素
    }
  })
}
// 控制应用图形显示,将 leftKey 中 App-开头的按键剥离出去
function showAppChart(leftKey/**out */, keyStatHash, opt, chart, mergeApp) {
  let appArr = leftKey.filter(x => x.indexOf('App-') > -1)
  arrRemove(leftKey, appArr) // 清除应用信息
  // 所有应用的数组清单
  //let newSet = new Set<string>(); let nameList = Array.from(newSet)
  let myList = [] /**用于过滤唯一应用名 */, myHash = [] /**用于图形 */, retArr = [] /**用于表格 */;
  let appSet = new Set<string>(); // 保存唯一APP名
  appArr.forEach(x => {
    let appName = x.replace(/^(App-Mouse-|App-Key-)/, '');
    appSet.add(appName)
  })
  appSet.forEach(appName => {
    let mouse = keyStatHash['App-Mouse-' + appName] ?? 0
    let key = keyStatHash['App-Key-' + appName] ?? 0
    let total = mouse + key
    // 如果能找到且需要合并名称
    if (mergeApp != null) {
      appName = getMatchAppname(appName, mergeApp)
    }
    if (myList.indexOf(appName) == -1) {
      // 不存在就插入，并找对应的鼠标和键盘信息
      myList.push(appName)
      retArr.push({ appPath: appName, keyType: 'Keyboard', keyCount: key })
      retArr.push({ appPath: appName, keyType: 'Mouse', keyCount: mouse })
      // 如果没有预先匹配则取文件名
      // let appPath = appName.replace(/^App-/,'')
      myHash.push({ appName, mouse, key, total })
    } else {
      // 需要叠加数据
      retArr.find(x => x.appPath == appName && x.keyType == 'Keyboard').keyCount += key
      retArr.find(x => x.appPath == appName && x.keyType == 'Mouse').keyCount += mouse
      let obj = myHash.find(x => x.appName == appName)
      obj.mouse += mouse
      obj.key += key
      obj.total += total
    }
  })
  // 对 myHash 进行排序
  myHash.sort((a, b) => {
    if (a.total > b.total) {
      return -1;
    } else {
      return 1;
    }
  });
  // console.log(nameArr,mouseArr,keyArr)
  opt.xAxis[0].data = myHash.map(x => x.appName)
  // 鼠标
  opt.series[0].data = myHash.map(x => x.mouse)
  // 键盘
  opt.series[1].data = myHash.map(x => x.key)
  chart.setOption(opt);
  return retArr;
}
let dbSels: string[] = [''] // 当前选择的数据源（多选，空串 = 主库）
function setDbSel(dbs: string | string[]) {
  if (Array.isArray(dbs)) {
    dbSels = dbs.length > 0 ? dbs : ['']
  } else {
    dbSels = [dbs]
  }
}
// 兼容旧代码：取第一个选择
function getDbSel(): string {
  return dbSels.length > 0 ? dbSels[0] : ''
}
// 获取历史时间
async function getHistory(beginDate, endDate) {
  let res = [];
  // format(dateFormat)
  if (/^\d{4}-\d{2}-\d{2}$/.test(beginDate) && /^\d{4}-\d{2}-\d{2}$/.test(endDate) && endDate >= beginDate) {
    res = await ajax('historyData', { beginDate, endDate, db: getDbSel() })
  }
  //console.log('getHistory',res)
  return res
}

// ============ 多数据源合并函数 ============

/**
 * 并行请求多个数据源并合并结果。
 * @param path  API 路径
 * @param data  请求参数（不含 db 字段）
 * @returns 合并后的结果
 */
async function ajaxMulti(path: string, data: any = null): Promise<any> {
  // 如果只选了一个数据源，走普通 ajax（兼容后端对空串 db 的主库识别）
  if (dbSels.length <= 1) {
    const singleDb = dbSels.length === 1 ? dbSels[0] : ''
    const payload = data ? { ...data, db: singleDb } : { db: singleDb }
    return ajax(path, payload)
  }

  // 多选：并行请求每个数据源
  const payloadBase = data ? { ...data } : {}
  const promises = dbSels.map(db => {
    const payload = { ...payloadBase, db }
    return ajax(path, payload).catch(e => {
      console.error('ajaxMulti', path, 'db=' + db, 'error:', e)
      return null
    })
  })
  const results = await Promise.all(promises)
  const valid = results.filter(r => r != null)

  if (valid.length === 0) return []

  // 根据接口类型选择合并策略
  switch (path) {
    case 'getHistoryDate':
      return mergeDateArrays(valid)
    case 'historyData':
      return mergeKeyCountByTick(valid)
    case 'statData':
      return mergeStatData(valid)
    case 'getAppMinute':
      return mergeAppMinute(valid)
    case 'minuteData':
      return mergeKeyCountByTick(valid)
    default:
      return valid[0]
  }
}

/**
 * 合并日期字符串数组（getHistoryDate 接口）：简单去重排序
 * 输入: [ ['2025-01-01','2025-01-02'], ['2025-01-02','2025-01-03'] ]
 * 输出: ['2025-01-01','2025-01-02','2025-01-03']
 */
function mergeDateArrays(results: string[][]): string[] {
  const set = new Set<string>()
  results.forEach(arr => arr.forEach(d => set.add(d)))
  return Array.from(set).sort((a, b) => b.localeCompare(a)) // 降序（最新在前）
}

/**
 * 合并按键历史数据（historyData / minuteData 接口）
 * 输入: [ [{tick, keyname, keycount}, ...], [{tick, keyname, keycount}, ...] ]
 * 规则: 按 tick + keyname 唯一键，keycount 相加
 */
/**
 * 合并 historyData 接口返回的历史按键数据
 * 后端字段: keyname, keycount, date, tick (全小写)
 * 合并键: date + keyname + tick 三键组合，keycount 相加
 */
function mergeKeyCountByTick(results: any[][]): any[] {
  const hash = new Map<string, any>()
  results.forEach(arr => {
    arr.forEach(item => {
      const key = item.date + '|' + item.keyname + '|' + (item.tick ?? '')
      if (hash.has(key)) {
        hash.get(key).keycount += item.keycount
      } else {
        hash.set(key, { ...item })
      }
    })
  })
  return Array.from(hash.values())
}

/**
 * 合并 statData 接口返回的数组（每个元素也是数组）
 * statData 返回: [ mouseDistanceArr, mouseKeyboardArr, keyArr, appArr ]
 * 每个子数组里的元素形如: { date, keyname, keycount }
 * 规则: 按 date + keyname 唯一键，keycount 相加
 */
function mergeStatData(results: any[][][]): any[][][] {
  if (results.length === 0) return []
  const dim = results[0].length // 固定 4 维
  const merged: any[][][] = []
  for (let d = 0; d < dim; d++) {
    const subResults = results.map(r => r[d] || [])
    merged.push(mergeKeyCountByDate(subResults))
  }
  return merged
}

/**
 * 按 date + keyname 两键合并 statData 子数组，keycount 相加
 * 后端字段全小写: date, keyname, keycount
 */
function mergeKeyCountByDate(results: any[][]): any[] {
  const hash = new Map<string, any>()
  results.forEach(arr => {
    arr.forEach(item => {
      const key = item.date + '|' + item.keyname
      if (hash.has(key)) {
        hash.get(key).keycount += item.keycount
      } else {
        hash.set(key, { ...item })
      }
    })
  })
  return Array.from(hash.values())
}

/**
 * 合并 getAppMinute 接口
 * 返回: [{ Apps, Date, Minutes, AppCount? }, ...]
 * 规则: 按 Apps + Date 唯一键，Minutes 相加；AppCount 若存在则取 max
 */
function mergeAppMinute(results: any[][]): any[] {
  const hash = new Map<string, any>()
  results.forEach(arr => {
    arr.forEach(item => {
      const key = item.Apps + '|' + item.Date
      if (hash.has(key)) {
        hash.get(key).Minutes += item.Minutes
        if (item.AppCount != null && hash.get(key).AppCount != null) {
          hash.get(key).AppCount = Math.max(hash.get(key).AppCount, item.AppCount)
        }
      } else {
        hash.set(key, {
          Apps: item.Apps,
          Date: item.Date,
          Minutes: item.Minutes,
          ...(item.AppCount != null ? { AppCount: item.AppCount } : {})
        })
      }
    })
  })
  return Array.from(hash.values())
}

/**
 * 合并 minuteData 接口返回的分钟/小时数据
 * 后端字段: PascalCase — Date, Minute, Apps, KeyCount, MouseCount, Distance, Duration
 * 非 App 模式: 按 Date + Minute 双键，Distance/KeyCount/MouseCount 相加
 * App 模式:  按 Date + Apps + Minute 三键，Distance/KeyCount/MouseCount/Duration 相加
 */
function mergeMinuteData(results: any[][], isApp: boolean): any[] {
  const hash = new Map<string, any>()
  results.forEach(arr => {
    arr.forEach(item => {
      const key = isApp
        ? ((item.Date ?? '') + '|' + (item.Apps ?? '') + '|' + (item.Minute ?? ''))
        : ((item.Date ?? '') + '|' + (item.Minute ?? ''))
      if (hash.has(key)) {
        const exist = hash.get(key)
        if (item.KeyCount != null) exist.KeyCount = (exist.KeyCount ?? 0) + item.KeyCount
        if (item.MouseCount != null) exist.MouseCount = (exist.MouseCount ?? 0) + item.MouseCount
        if (item.Distance != null) exist.Distance = (exist.Distance ?? 0) + item.Distance
        if (item.Duration != null) exist.Duration = (exist.Duration ?? 0) + item.Duration
      } else {
        hash.set(key, { ...item })
      }
    })
  })
  return Array.from(hash.values())
}
// 根据键名缩写转换为说明
function getKeyDesc(keyName) {
  return keyName
    .replace(/<\+/g, 'LShift ')
    .replace(/>\+/g, 'RShift ')
    .replace(/\+/g, 'Shift ')
    .replace(/<!/g, 'LAlt ')
    .replace(/>!/g, 'RAlt ')
    .replace(/!/g, 'Alt ')
    .replace(/<\^/g, 'LCtrl ')
    .replace(/>\^/g, 'RCtrl ')
    .replace(/\^/g, 'Ctrl ')
    .replace(/<#/g, 'LWin ')
    .replace(/>#/g, 'RWin ')
    .replace(/#/g, 'Win ')
}
function showLeftKey(leftAll, switchVal, leftKey, allKey, keyStatHash) {
  // 需要合并 左右控制键
  let newArr = new Set<string>();
  let newItemHash = {};
  let keys = allKey
  if (leftAll == 0) {
    keys = leftKey
  }
  let tempLeftKey = keys;
  if (switchVal) { // 合并
    keys.forEach(function (item) {
      let newItem = item.replace(/[<>]/g, '')
      if (newItem != item) {
        if (newItemHash[newItem] == null) {
          newItemHash[newItem] = []
        }
        newItemHash[newItem].push(item)
      }
      newArr.add(newItem)
    })
    tempLeftKey = Array.from(newArr);
  }
  return tempLeftKey.map(function (item) {
    let count = 0
    if (newItemHash[item] != null) { // 经过替换，需要循环累加
      count = newItemHash[item].reduce((acc, curr) => acc + keyStatHash[curr], 0);
    } else {
      count = keyStatHash[item]
    }
    return { keyName: item, count, desc: getKeyDesc(item) }
  })
}
function railStyle({
  focused,
  checked
}: {
  focused: boolean
  checked: boolean
}) {
  const style: CSSProperties = {}
  if (checked) {
    style.background = '#d03050'
    if (focused) {
      style.boxShadow = '0 0 0 2px #d0305040'
    }
  } else {
    style.background = '#2080f0'
    if (focused) {
      style.boxShadow = '0 0 0 2px #2080f040'
    }
  }
  return style
}
// 如果 map中的名字以Reg:开头则为正则
function getMatchAppname(val, map) {
  // 循环获取 map 中是否有 Reg:开头的
  try {
    for (let key in map) {
      if (key.indexOf('Reg:') == 0) {
        let regStr = key.substring(4);
        let reg = new RegExp(regStr, 'i')
        if (reg.test(val)) {
          return map[key]
        }
      }
    }
  } catch (e) {
    console.log('getMatchAppname error', e)
  }
  return map[val] ?? val;
}
// 应用程序名转换为显示名
function appPath2Name(val, map) {
  let newName = getMatchAppname(val, map).split(/[\\\/]/).pop().replace(/\.exe$/i, '')
  if (newName.length > 20) {
    newName = newName.substring(0, 18) + '...'
  }
  return newName
}
const dateFormat = 'YYYY-MM-DD'
const timeFormat = 'YYYY-MM-DD HH:mm:ss.SSS'

// 额外window的绑定事件
function addExtListener(chartArr) {
  // 每次页面挂载重新计数，避免上一页无拖动元素时把重试次数用尽
  dragRetry = 0
  // 时间框可拖动
  addDragFixedSelect();
  // 调整窗口大小
  if (chartArr != null) {
    winResize(chartArr)
  }
}
// window 调整窗口
let lastChartArr = [] // 保存当前 echarts 清单
let resizeBound = false
function winResizeCore() {
  // 调用 ECharts 提供的 resize 方法，动态重绘图表
  lastChartArr?.forEach(x => {
    // 页面已卸载时图表可能已被 dispose，跳过避免报错
    if (x != null && (typeof x.isDisposed !== 'function' || !x.isDisposed())) {
      x.resize()
    }
  })
}
function winResize(chartArr) {
  // 全局 resize 只绑定一次，否则每次进入数据页都会重复注册
  if (!resizeBound) {
    window.addEventListener('resize', winResizeCore);
    resizeBound = true
  }
  lastChartArr = chartArr
}
// 页面卸载时调用：释放对已销毁图表/DOM 的引用，避免 resize 访问旧实例
function removeExtListener() {
  lastChartArr = []
  dragDiv = null
  isDragging = false
}
// 以下为拖动时间选项
var isDragging = false;
var offset = { x: 0, y: 0 };
var dragDiv: HTMLElement | null = null; // 当前页面的拖动容器，卸载时清空
var dragDocBound = false;
var dragRetry = 0;
function bindDragDoc() {
  if (dragDocBound) return;
  dragDocBound = true;
  document.addEventListener('mousemove', function (event: any) {
    if (!isDragging || dragDiv == null) return;
    dragDiv.style.left = (event.clientX - offset.x) + 'px';
    dragDiv.style.top = (event.clientY - offset.y) + 'px';
  });
  document.addEventListener('mouseup', function (event) {
    isDragging = false;
  });
}
function addDragFixedSelect() {
  var mySpan = document.querySelector('#fixedSpan') as HTMLElement;
  var myDiv = document.querySelector('.fixedSelect>div:first-child>div:first-child') as HTMLElement;
  if (mySpan == null || myDiv == null) {
    // 元素可能还没渲染完成，有限次重试；避免页面卸载后定时器一直跑
    if (dragRetry < 5) {
      dragRetry++
      setTimeout(addDragFixedSelect, 1000)
    }
    return;
  }
  dragRetry = 0
  dragDiv = myDiv
  bindDragDoc()
  // mousedown 绑定在当前页面的 span 上，节点随页面卸载被回收，不会累积
  mySpan.addEventListener('mousedown', function (event: any) {
    isDragging = true;
    offset.x = event.offsetX;
    offset.y = event.offsetY;
  });
}
// 获取备份数据源清单
async function getDbs(dbs) {
  let res = await ajax('getDbs')
  if (res.code == 200) {
    // [{ label: contentText.intro33, value: 'TL' }]
    res.dbs.forEach(x => {
      try {
        let labArr = x.split('_')
        let label = labArr[0] + ' ' + dayjs(parseInt(labArr[1]) * 1000).format('YYYY-MM-DD HH:mm:ss')
        let line = { label, value: x }
        dbs.push(line)
      } catch (error) { }
    })
  }
}
// 分钟数变小时数
function minute2Hour(minutes) {
  let hour = Math.floor(minutes / 60)
  let mins = minutes % 60;
  let minInt = Math.floor(mins)
  let minStr = String(minInt).padStart(2, '0')
  let sec = ((mins - minInt) * 60).toFixed(0).padStart(2, '0')
  if (minutes > 60) {
    return `[${hour}:${minStr}:${sec}]`;
  } else {
    return `[${minStr}:${sec}]`;
  }
}
// 导出为制表符分隔的文本
const exportToText = (columns, tableData, fileName?: string) => {
  // 1. 创建表头行
  const headerRow = columns.map(col => col.title).join('\t')

  // 2. 创建数据行
  const dataRows = tableData.map(row => {
    return columns.map(col => row[col.key]).join('\t')
  }).join('\n')

  // 3. 合并表头和数据
  const textContent = `${headerRow}\n${dataRows}`

  // 4. 创建Blob并下载
  const blob = new Blob([textContent], { type: 'text/plain;charset=utf-8' })
  const url = URL.createObjectURL(blob)

  // 创建下载链接
  const link = document.createElement('a')
  link.href = url
  link.download = fileName || 'Keys_' + new Date().toISOString().slice(0, 10) + '.txt'
  link.click()

  // 释放URL对象
  URL.revokeObjectURL(url)
}

let fingerOption = []; // 手指图表参数
let allCharts = []  // 全部图表对象
let fingerCharts = []  // 手指对象的列表
let fingerIndex = [] // 手指对象的序号
let rowKeyMap: Record<string, string[]> = {} // 当前键盘行按键映射
// 获取手指图表配置，根据当前语言动态生成
function getFingerOption() {
  const t = (key: string) => (contentText as any)[key] || key;
  return [
    {
      title: {
        text: t('intro219'),
      },
      tooltip: { trigger: 'item', formatter: '{b}: {c} ({d}%)' },
      series: [{
        type: 'pie',
        radius: ['45%', '70%'],
        data: [
          { value: 120, name: t('intro224'), itemStyle: { color: '#d03050' } }, // 红 右
          { value: 70, name: t('intro223'), itemStyle: { color: '#2080f0' } },  // 蓝 左
        ],
        itemStyle: { borderWidth: 5, borderColor: '#fff' },
        label: { show: true, position: 'outside', formatter: '{b}\n{c} ({d}%)' }
      }]
    },
    {
      title: { text: t('intro220') },
      tooltip: {
        trigger: 'axis', formatter: (params: any) => {
          const p = params[0];
          return `${p.name}${(contentText as any).intro230}<br/>${listRowKey(p.name)}<br/>${(contentText as any).intro115}: ${p.value}`;
        }
      },
      xAxis: { type: 'value' },
      yAxis: { type: 'category', data: [1, 2, 3, 4] },
      series: [{
        type: 'bar',
        data: [120, 200, 150, 80],
        label: { show: true, position: 'right' },
        itemStyle: { color: '#18a058', borderRadius: [0, 4, 4, 0] }
      }]
    },
    {
      title: { text: t('intro221') },
      xAxis: { type: 'value' },
      yAxis: { type: 'category', data: [t('intro225'), t('intro226'), t('intro227'), t('intro228')] },
      tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
      series: [
        {
          name: t('intro223'),
          type: 'bar',
          stack: 'total',
          data: [120, 200, 150, 80],
          label: { show: true, position: 'inside' },
          itemStyle: { color: '#2080f0' }
        },
        {
          name: t('intro224'),
          type: 'bar',
          stack: 'total',
          data: [80, 120, 100, 60],
          label: { show: true, position: 'inside' },
          itemStyle: { color: '#d03050' }
        }
      ]
    },
    {
      title: { text: t('intro222') },
      tooltip: {
        trigger: 'axis',
        axisPointer: { type: 'shadow' },
        formatter: (params: any) => {
          const p = params[0];
          return `${p.name} (${p.data.hand})<br/>${p.data.hand}: ${p.value}`;
        }
      },
      xAxis: {
        type: 'category',
        data: [t('intro225'), t('intro226'), t('intro227'), t('intro228'), t('intro229'), t('intro228'), t('intro227'), t('intro226'), t('intro225')],
        axisLabel: { rotate: 30 }
      },
      yAxis: { type: 'value' },
      series: [{
        type: 'bar',
        label: { show: true, position: 'top', formatter: '{c}' },
        data: [
          { value: 120, hand: t('intro223'), itemStyle: { color: '#2080f0' } },
          { value: 200, hand: t('intro223'), itemStyle: { color: '#2080f0' } },
          { value: 150, hand: t('intro223'), itemStyle: { color: '#2080f0' } },
          { value: 80, hand: t('intro223'), itemStyle: { color: '#2080f0' } },
          { value: 70, hand: t('intro229'), itemStyle: { color: '#18a058' } },
          { value: 70, hand: t('intro224'), itemStyle: { color: '#d03050' } },
          { value: 140, hand: t('intro224'), itemStyle: { color: '#d03050' } },
          { value: 190, hand: t('intro224'), itemStyle: { color: '#d03050' } },
          { value: 110, hand: t('intro224'), itemStyle: { color: '#d03050' } }
        ]
      }]
    }
  ];
}
// 默认值，可以从配置中读取更新
const defaultFingerKeyMap = {
  leftPinky: ['Q', 'A', 'Z', '1', '`', 'Tab', 'CapsLock', 'LControl', 'LShift', 'LAlt'],
  leftRing: ['W', 'S', 'X', '2'],
  leftMiddle: ['E', 'D', 'C', '3'],
  leftIndex: ['R', 'T', 'F', 'G', 'V', 'B', '4', '5'],
  rightIndex: ['Y', 'U', 'H', 'J', 'N', 'M', '6', '7'],
  rightMiddle: ['I', 'K', ',', '8'],
  rightRing: ['O', 'L', '.', '9'],
  rightPinky: ['P', ';', "'", '[', ']', '\\', '-', '=', '/', 'Backspace', 'Enter', '0', 'RControl', 'RShift', 'RAlt'],
  thumb: ['Space', 'LWin', 'RWin']
}
let fingerKeyMap = { ...defaultFingerKeyMap }
// 鼠标按键映射
const defaultMouseKeyMap = {
  // 右手左手鼠标
  thumb: ['XButton1', 'XButton2'],  // 拇指：侧键
  index: ['LButton'],      // 食指：左键 
  middle: ['RButton', 'WheelUp', 'WheelDown', 'MButton'], // 中指：右键 滚轮
}
let mouseKeyMap = { ...defaultMouseKeyMap }
// 默认的键名列表，动态从默认值获取
const defaultFingerKeyNames = Object.keys(defaultFingerKeyMap)
const defaultMouseKeyNames = Object.keys(defaultMouseKeyMap)

function matchKey(keyName, matchList) {
  const upperKey = keyName.toUpperCase()
  return matchList.some(k => k.toUpperCase() === upperKey)
}
// 获取所有鼠标按键名称
function getMouseKeys(): string[] {
  return [...new Set(Object.values(mouseKeyMap).flat())].map(k => k.toUpperCase());
}
// 根据keymap获取每一行的按键清单形成数组，去除重复的符号，keymap是二维数组
// [19, 1, '1', 'Numpad1 NumpadEnd'] ,第一列为列号，第二列为行号，第三列为按键，但当有第四列时，按键以第四列优先
// 第四列有可能有多个按键用空格分隔
// mouse == 0 时排除鼠标按键
// 返回: { 行号: [所有按键...] }
function getRowKeyMap(keyMap: any[], mouse: number = 1): Record<string, string[]> {
  const rowMap: Record<string, Set<string>> = {};
  const mouseKeys = mouse === 0 ? new Set(getMouseKeys()) : new Set<string>();
  keyMap.forEach(item => {
    if (!item || item.length < 3) return;
    const rowIndex = String(item[1] + 1); // 第二列为行号
    const keyName = item[2];
    const priorityKey = item[3];

    if (!rowMap[rowIndex]) {
      rowMap[rowIndex] = new Set();
    }
    // 有第四列优先使用，否则用第三列
    const addKeys = priorityKey
      ? priorityKey.split(' ').filter(k => k.trim())
      : (keyName ? [keyName.trim()] : []);

    addKeys.forEach(k => {
      if (!mouseKeys.has(k.toUpperCase())) {
        rowMap[rowIndex].add(k);
      }
    });
  });
  // 转换为数组，按行号排序，过滤空数组
  const result: Record<string, string[]> = {};
  Object.keys(rowMap).sort((a, b) => Number(a) - Number(b)).forEach(row => {
    const arr = Array.from(rowMap[row]);
    if (arr.length > 0) {
      result[row] = arr;
    }
  });
  return result;
}
// 根据行号返回该行的按键清单，每5个换行
function listRowKey(rowIndex: string): string {
  const keys = rowKeyMap[rowIndex] || [];
  if (keys.length === 0) return '';
  const grouped: string[] = [];
  for (let i = 0; i < keys.length; i += 5) {
    grouped.push(keys.slice(i, i + 5).join(', '));
  }
  return grouped.join('<br/>');
}
function calculateStats(allKey, keyStatHash, mouse, keyMap) {
  let fingerStats = {}, handStats = { left: 0, right: 0, thumb: 0 }
  let rowStats = {}, totalCount = 0

  // 复制 fingerKeyMap，不修改原对象
  const effectiveFingerMap: Record<string, string[]> = {};
  Object.keys(fingerKeyMap).forEach(finger => {
    effectiveFingerMap[finger] = [...fingerKeyMap[finger]];
  });

  // 鼠标 == 1 时，将鼠标按键添加到对应的手指
  if (mouse === 1) {
    effectiveFingerMap.thumb = [...effectiveFingerMap.thumb, ...mouseKeyMap.thumb];
    effectiveFingerMap.rightIndex = [...effectiveFingerMap.rightIndex, ...mouseKeyMap.index];
    effectiveFingerMap.rightMiddle = [...effectiveFingerMap.rightMiddle, ...mouseKeyMap.middle];
  } else if (mouse === 2) {
    effectiveFingerMap.thumb = [...effectiveFingerMap.thumb, ...mouseKeyMap.thumb];
    effectiveFingerMap.leftIndex = [...effectiveFingerMap.leftIndex, ...mouseKeyMap.index];
    effectiveFingerMap.leftMiddle = [...effectiveFingerMap.leftMiddle, ...mouseKeyMap.middle];
  }

  rowKeyMap = getRowKeyMap(keyMap, mouse) // 需要根据键盘计算
  Object.keys(effectiveFingerMap).forEach(finger => { fingerStats[finger] = 0 })
  Object.keys(rowKeyMap).forEach(row => { rowStats[row] = 0 })

  allKey.forEach(keyName => {
    let count = keyStatHash[keyName] || 0
    if (count === 0 || keyName.startsWith('App-')) return

    totalCount += count

    Object.keys(effectiveFingerMap).forEach(finger => {
      if (matchKey(keyName, effectiveFingerMap[finger])) {
        fingerStats[finger] += count
        if (finger.includes('left')) handStats.left += count
        else if (finger.includes('right')) handStats.right += count
        else handStats.thumb += count
      }
    })

    // 行统计：匹配到某一行后跳出，避免同一按键被统计到多行
    for (const row of Object.keys(rowKeyMap)) {
      if (matchKey(keyName, rowKeyMap[row])) {
        rowStats[row] += count
      }
    }
  })

  return { fingerStats, handStats, rowStats, totalCount }
}
function batchSetOption(myChartArr) {
  myChartArr.forEach((chart, i) => {
    chart.setOption(fingerOption[i])
  })
}
// 将父对象的全局变量重新赋值
function setFingerChart() {
  fingerCharts = fingerIndex.map((idx: number) => allCharts[idx])
}
function showFinger(myChartArr, optionArr, chartIndices, allKey, keyStatHash, keyMap, mouse) {
  if (!myChartArr || !optionArr || !allKey || !keyStatHash || !chartIndices) return
  if (chartIndices.length !== 4) return
  allCharts = myChartArr; // 指向对象
  fingerIndex = chartIndices; // 标记
  setFingerChart()

  const { fingerStats, handStats, rowStats, totalCount } = calculateStats(allKey, keyStatHash, mouse, keyMap)
  //fingerOption = getFingerOption()
  // console.log(fingerStats, handStats,rowStats,totalCount)
  chartIndices.forEach((chartIdx, i) => {
    if (chartIdx >= myChartArr.length) return
    let opt = fingerOption[i]
    if (i == 0) {
      opt.series[0].data[0].value = handStats.right
      opt.series[0].data[1].value = handStats.left
    } else if (i == 1) {
      const rowKeys = Object.keys(rowStats).sort((a, b) => Number(a) - Number(b));
      const rowValues = rowKeys.map(k => rowStats[k]);
      opt.yAxis.data = rowKeys
      opt.series[0].data = rowValues
    } else if (i == 2) {
      opt.series[0].data = [fingerStats['leftPinky'], fingerStats['leftRing']
        , fingerStats['leftMiddle'], fingerStats['leftIndex']] // 左边

      opt.series[1].data = [fingerStats['rightPinky'], fingerStats['rightRing']
        , fingerStats['rightMiddle'], fingerStats['rightIndex']]  // 右边
    } else if (i == 3) {
      opt.series[0].data[0].value = fingerStats['leftPinky']
      opt.series[0].data[1].value = fingerStats['leftRing']
      opt.series[0].data[2].value = fingerStats['leftMiddle']
      opt.series[0].data[3].value = fingerStats['leftIndex']
      opt.series[0].data[4].value = fingerStats['thumb']
      opt.series[0].data[5].value = fingerStats['rightIndex']
      opt.series[0].data[6].value = fingerStats['rightMiddle']
      opt.series[0].data[7].value = fingerStats['rightRing']
      opt.series[0].data[8].value = fingerStats['rightPinky']
    } else {

    }
    // 根据数据跳转 opt 的值
    optionArr[chartIdx] = opt // 替换全局option变量内的值
    fingerOption[i] = opt; // 本模块变量也一样要更新
  })
  // 批量设置数据
  batchSetOption(fingerCharts)
}

// 只更新 fingerOption 中的语言相关文本部分 和 getFingerOption 中的内容相匹配
function updateFingerOptionLang() {
  if (fingerOption.length === 0) return;
  const t = (key: string) => (contentText as any)[key] || key;
  setFingerChart()
  // 图表1：饼图
  if (fingerOption[0]) {
    fingerOption[0].title.text = t('intro219');
    fingerOption[0].series[0].data[0].name = t('intro224');
    fingerOption[0].series[0].data[1].name = t('intro223');
  }

  // 图表2：键盘行
  if (fingerOption[1]) {
    fingerOption[1].title.text = t('intro220');
  }

  // 图表3：手指对比
  if (fingerOption[2]) {
    fingerOption[2].title.text = t('intro221');
    fingerOption[2].yAxis.data = [t('intro225'), t('intro226'), t('intro227'), t('intro228')];
    fingerOption[2].series[0].name = t('intro223');
    fingerOption[2].series[1].name = t('intro224');
  }

  // 图表4：各手指
  if (fingerOption[3]) {
    fingerOption[3].title.text = t('intro222');
    const fingerData = [t('intro225'), t('intro226'), t('intro227'), t('intro228'), t('intro229'), t('intro228'), t('intro227'), t('intro226'), t('intro225')];
    fingerOption[3].xAxis.data = fingerData;
    fingerOption[3].series[0].data.forEach((d: any, i: number) => {
      if (i < 4) d.hand = t('intro223');
      else if (i === 4) d.hand = t('intro229');
      else d.hand = t('intro224');
    });
  }

  batchSetOption(fingerCharts);
}

function setLangContent(content: Object) {
  contentText = content;
  if (fingerOption.length == 0) {
    fingerOption = getFingerOption();
  }
  else {
    updateFingerOptionLang();
  }
}
// 更新 fingerKeyMap 配置
function updateFingerMap(config: String) {
  if (config) {
    try {
      const parsed = typeof config === 'string' ? JSON.parse(config) : config;
      Object.keys(parsed).forEach(key => {
        if (fingerKeyMap.hasOwnProperty(key) && Array.isArray(parsed[key])) {
          fingerKeyMap[key] = parsed[key];
        }
      });
    } catch (e) {
      console.error('Failed to parse fingerKeyMap:', e);
    }
  }
}
// 更新 mouseKeyMap 配置
function updateMouseMap(config: any) {
  if (config) {
    try {
      const parsed = typeof config === 'string' ? JSON.parse(config) : config;
      Object.keys(parsed).forEach(key => {
        if (mouseKeyMap.hasOwnProperty(key) && Array.isArray(parsed[key])) {
          mouseKeyMap[key] = parsed[key];
        }
      });
    } catch (e) {
      console.error('Failed to parse mouseKeyMap:', e);
    }
  }
}
// ==================== 热力键盘（参数键盘 / 图片键盘）====================
// 默认热力颜色：低/中/高三段，取 ECharts 默认渐变色（浅米黄 → 浅橙红 → 深红）
const HEAT_COLOR_FROM = '#f6efa6'
const HEAT_COLOR_MID = '#d88273'
const HEAT_COLOR_TO = '#bf444c'
const HEAT_COLOR_EMPTY = '#ffffff'   // 单色模式热力图的起点颜色
// 标准键盘按键清单：参考 client 底层 vk_name（AHK 命名）以及鼠标按键
const standardKeyNames: string[] = [
  ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split(''),
  ...'0123456789'.split(''),
  'Escape', 'Tab', 'CapsLock', 'LShift', 'LControl', 'LAlt', 'LWin', 'Space', 'RWin', 'RAlt',
  'RControl', 'RShift', 'Enter', 'Backspace', 'AppsKey', 'PrintScreen', 'ScrollLock', 'Pause',
  'Insert', 'Home', 'PgUp', 'Delete', 'End', 'PgDn',
  'Up', 'Left', 'Down', 'Right',
  '`', '-', '=', '[', ']', '\\', ';', "'", ',', '.', '/',
  ...Array.from({ length: 24 }, (_, i) => 'F' + (i + 1)),
  'NumLock', 'NumpadDiv', 'NumpadMult', 'NumpadSub', 'NumpadAdd', 'NumpadEnter',
  'Numpad0', 'Numpad1', 'Numpad2', 'Numpad3', 'Numpad4',
  'Numpad5', 'Numpad6', 'Numpad7', 'Numpad8', 'Numpad9', 'NumpadDot',
  'VolumeMute', 'VolumeDown', 'VolumeUp', 'MediaNext', 'MediaPrev', 'MediaStop', 'MediaPlayPause',
  'BrowserBack', 'BrowserForward', 'BrowserRefresh', 'BrowserStop', 'BrowserSearch',
  'BrowserFavorites', 'BrowserHome', 'LaunchMail', 'LaunchMedia', 'LaunchApp1', 'LaunchApp2',
  'Sleep', 'Help',
  'LButton', 'RButton', 'MButton', 'XButton1', 'XButton2',
  'WheelUp', 'WheelDown', 'WheelLeft', 'WheelRight'
]
// 图片键盘中单个按键热力条配置
interface ImageKeyCfg {
  key: string
  x: number           // 相对原图的 X 坐标（原图真实像素，热力条中心）
  y: number           // 相对原图的 Y 坐标
  wMul: number        // 基准宽度倍数
  hMul: number        // 基准高度倍数
  value: number       // 设置界面预览用的热力数值 0-100
  blur: number        // 周围高斯模糊程度(px)
}
// 图片键盘整体配置
interface ImageKeyboardCfg {
  image: string       // 图片内容(dataURL)或位置
  imageName: string   // 图片名称
  imgW: number        // 图片宽度(px，可能已被压缩)
  imgH: number        // 图片高度(px，可能已被压缩)
  origW: number       // 原图真实宽度(px)，按键坐标的基准，缺省时等于 imgW
  origH: number       // 原图真实高度(px)，按键坐标的基准，缺省时等于 imgH
  baseWidth: number   // 基准宽度(px，原图像素)，默认 30
  baseHeight: number  // 基准高度(px，原图像素)，默认 30
  showKeyLabel: boolean // 是否在按键坐标上显示对应字母
  blurEffect: string  // 模糊特效：gauss 高斯模糊 / radial 径向渐变
  blurValue: number   // 统一模糊度(px)，按键单独设置的模糊度优先
  keys: ImageKeyCfg[]
}
function hex2rgb(hex: string): [number, number, number] {
  let h = String(hex || '').replace('#', '').trim()
  if (h.length === 3) {
    h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2]
  }
  if (h.length > 6) {
    h = h.substr(0, 6)
  }
  if (h.length !== 6) {
    return [80, 163, 186]
  }
  const r = parseInt(h.substr(0, 2), 16)
  const g = parseInt(h.substr(2, 2), 16)
  const b = parseInt(h.substr(4, 2), 16)
  if (isNaN(r) || isNaN(g) || isNaN(b)) {
    return [80, 163, 186]
  }
  return [r, g, b]
}
function rgb2hex(r: number, g: number, b: number): string {
  const to2 = (v: number) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')
  return '#' + to2(r) + to2(g) + to2(b)
}
// 两个颜色的线性插值
function heatMixColor(from: string, to: string, t: number): string {
  const rate = Math.max(0, Math.min(1, isNaN(t) ? 0 : t))
  const a = hex2rgb(from)
  const b = hex2rgb(to)
  return rgb2hex(a[0] + (b[0] - a[0]) * rate, a[1] + (b[1] - a[1]) * rate, a[2] + (b[2] - a[2]) * rate)
}
// 热力图颜色范围：低/中/高三段颜色，直接用于 ECharts visualMap.inRange
function heatColorRange(dataSetting: any): string[] {
  const from = dataSetting?.heatColorFrom || HEAT_COLOR_FROM
  const mid = dataSetting?.heatColorMid || HEAT_COLOR_MID
  const to = dataSetting?.heatColorTo || HEAT_COLOR_TO
  if (Number(dataSetting?.heatColorMode) === 0) {
    // 单色：从白色渐变到所选颜色，用深浅体现热力值
    return [HEAT_COLOR_EMPTY, from]
  }
  // 彩色：低 → 中 → 高，ECharts 在相邻两色之间自动插值
  return [from, mid, to]
}
// 按热力比例(0~1)计算热力条颜色，便于配合可拖动的取值区间使用
function heatBarColorByRatio(dataSetting: any, ratio: number): string {
  const from = dataSetting?.heatColorFrom || HEAT_COLOR_FROM
  const mid = dataSetting?.heatColorMid || HEAT_COLOR_MID
  const to = dataSetting?.heatColorTo || HEAT_COLOR_TO
  const t = Math.max(0, Math.min(1, isNaN(ratio) ? 0 : ratio))
  if (Number(dataSetting?.heatColorMode) === 0) {
    return heatMixColor(HEAT_COLOR_EMPTY, from, t)
  }
  // 彩色：0~0.5 由低到中，0.5~1 由中到高
  return t < 0.5 ? heatMixColor(from, mid, t * 2) : heatMixColor(mid, to, (t - 0.5) * 2)
}
// 按数值计算热力条颜色
function heatBarColor(dataSetting: any, value: number, max: number): string {
  return heatBarColorByRatio(dataSetting, heatValueRatio(dataSetting, value, 0, max))
}
// 热力值换算：对数模式先取 log(1+v)，让次数较少的按键颜色差异更明显
function heatScaleValue(dataSetting: any, value: any): number {
  const v = Math.max(0, Number(value) || 0)
  return Number(dataSetting?.heatValueMode) === 1 ? Math.log(1 + v) : v
}
// 热力比例(0~1)：value 在 [min,max] 区间中的位置，对数模式下按对数缩放
function heatValueRatio(dataSetting: any, value: any, min: any, max: any): number {
  const lo = heatScaleValue(dataSetting, min)
  const hi = heatScaleValue(dataSetting, max)
  const v = heatScaleValue(dataSetting, value)
  if (hi <= lo) {
    return v >= hi ? 1 : 0
  }
  return Math.max(0, Math.min(1, (v - lo) / (hi - lo)))
}
// visualMap 手柄标签格式化：对数模式下把换算后的值还原成真实次数
function heatValueFormatter(dataSetting: any) {
  const log = Number(dataSetting?.heatValueMode) === 1
  const fmt = (v: any) => {
    const n = Number(v) || 0
    return String(Math.max(0, Math.round(log ? Math.exp(n) - 1 : n)))
  }
  return (value: any, value2: any) => (value2 == null ? fmt(value) : fmt(value) + ' - ' + fmt(value2))
}
// 模糊度默认值：高斯模糊取 baseWidth/10，径向渐变取 baseWidth/2，均四舍五入取整
function defaultBlurValue(baseWidth: any, effect: any): number {
  const bw = Number(baseWidth) > 0 ? Number(baseWidth) : 30
  return Math.round(bw / (effect === 'radial' ? 2 : 10))
}
// 解析图片键盘配置，格式不合法或图片缺失返回 null
function parseImageKeyboard(json: any): ImageKeyboardCfg | null {
  if (json == null || json === '' || json === 'null') {
    return null
  }
  try {
    const o = typeof json === 'string' ? JSON.parse(json) : json
    if (!o || !o.image || !Array.isArray(o.keys)) {
      return null
    }
    const imgW = Number(o.imgW)
    const imgH = Number(o.imgH)
    if (!(imgW > 0) || !(imgH > 0)) {
      return null
    }
    // 按键坐标以原图真实像素为基准（图片保存时可能被压缩），缺省时按图片自身尺寸处理
    const origW = Number(o.origW) > 0 ? Number(o.origW) : imgW
    const origH = Number(o.origH) > 0 ? Number(o.origH) : imgH
    const keys: ImageKeyCfg[] = []
    o.keys.forEach((k: any) => {
      if (!k || k.key == null || k.key === '') return
      keys.push({
        key: String(k.key),
        x: Number(k.x) || 0,
        y: Number(k.y) || 0,
        wMul: Number(k.wMul) > 0 ? Number(k.wMul) : 1,
        hMul: Number(k.hMul) > 0 ? Number(k.hMul) : 1,
        value: Math.max(0, Math.min(100, Number(k.value) || 0)),
        blur: Number(k.blur) > 0 ? Number(k.blur) : 0
      })
    })
    return {
      image: String(o.image),
      imageName: o.imageName == null ? '' : String(o.imageName),
      imgW,
      imgH,
      origW,
      origH,
      baseWidth: Number(o.baseWidth) > 0 ? Number(o.baseWidth) : 30,
      baseHeight: Number(o.baseHeight) > 0 ? Number(o.baseHeight) : 30,
      showKeyLabel: o.showKeyLabel === true || o.showKeyLabel === 1 || o.showKeyLabel === '1',
      // 模糊特效：gauss 高斯模糊（默认，兼容旧配置）/ radial 径向渐变
      blurEffect: o.blurEffect === 'radial' ? 'radial' : 'gauss',
      blurValue: Number(o.blurValue) > 0 ? Number(o.blurValue) : 0,
      keys
    }
  } catch (e) {
    return null
  }
}
// 是否启用了「图片键盘」且配置有效
function isImageKeyboardActive(dataSetting: any): boolean {
  if (Number(dataSetting?.heatKeyboardStyle) !== 1) {
    return false
  }
  const cfg = parseImageKeyboard(dataSetting?.heatImageKeyboard)
  return cfg != null && cfg.keys.length > 0
}
// 给颜色附加透明度：支持 #hex 与 rgb()/rgba() 两种输入
function colorWithAlpha(color: string, alpha: number): string {
  const c = String(color || '')
  const m = c.match(/rgba?\(([^)]+)\)/)
  if (m != null) {
    const parts = m[1].split(',').map(s => s.trim())
    return `rgba(${parts[0]},${parts[1]},${parts[2]},${Math.max(0, Math.min(1, alpha)).toFixed(3)})`
  }
  const [r, g, b] = hex2rgb(c)
  return `rgba(${r},${g},${b},${Math.max(0, Math.min(1, alpha)).toFixed(3)})`
}
// 计算单个热力条的绝对定位样式（按图片百分比自适应缩放）
// 坐标以原图真实像素为基准，换算成百分比后与图片是否被压缩无关
// ratio 为当前热力值占最大值的比例，深浅（透明度）由热力值自动计算
// 模糊特效由整体配置决定（高斯模糊 / 径向渐变），按键的 blur 优先于统一模糊度
function imageBarStyle(cfg: ImageKeyboardCfg, k: ImageKeyCfg, color: string, ratio: number): any {
  const t = Math.max(0, Math.min(1, isNaN(ratio) ? 0 : ratio))
  const blur = Number(k.blur) > 0 ? Number(k.blur) : (Number(cfg.blurValue) || 0)
  const radial = cfg.blurEffect === 'radial' && blur > 0
  return {
    left: (k.x / cfg.origW * 100) + '%',
    top: (k.y / cfg.origH * 100) + '%',
    width: (cfg.baseWidth * k.wMul / cfg.origW * 100) + '%',
    height: (cfg.baseHeight * k.hMul / cfg.origH * 100) + '%',
    // 径向渐变：颜色从中心向外淡出，模糊度作为渐变半径
    background: radial
      ? `radial-gradient(circle ${blur}px at 50% 50%, ${colorWithAlpha(color, 1)}, ${colorWithAlpha(color, 0)})`
      : color,
    opacity: 0.35 + 0.6 * t,
    filter: (!radial && blur > 0) ? `blur(${blur}px)` : 'none'
  }
}
// 生成今日/历史页面图片键盘的渲染数据
function buildImageKeyboardRender(dataSetting: any, keyStatHash: any) {
  const result = { active: false, src: '', imgW: 0, imgH: 0, max: 0, range: { min: 0, max: 0 }, bars: [] as any[] }
  if (!isImageKeyboardActive(dataSetting)) {
    return result
  }
  const cfg = parseImageKeyboard(dataSetting.heatImageKeyboard) as ImageKeyboardCfg
  result.active = true
  result.src = cfg.image
  result.imgW = cfg.imgW
  result.imgH = cfg.imgH
  // 统计按键名与图片键盘按键名匹配时忽略大小写（字母尤其重要），
  // 同时合并统计中仅有大小写差异的同名按键，避免次数丢失
  const statCount: Record<string, number> = {}
  Object.keys(keyStatHash || {}).forEach((name: string) => {
    const v = Number((keyStatHash as any)[name])
    if (!isFinite(v) || v <= 0) return
    const lower = name.toLowerCase()
    statCount[lower] = (statCount[lower] ?? 0) + v
  })
  const counts = cfg.keys.map(k => statCount[String(k.key).toLowerCase()] ?? 0)
  // 色阶上限取实际最大次数，保证真实热力值差异能完整体现
  const max = Math.max(Math.max(...counts), 10)
  result.max = max
  result.range = { min: 0, max }
  let total = 0
  counts.forEach(v => { total += v })
  result.bars = cfg.keys.map((k, i) => {
    const count = counts[i]
    const percent = total > 0 ? (count / total * 100).toFixed(2) : '0.00'
    return {
      key: k.key,
      count,
      percent,
      // 开启「显示按键」时热力条上显示按键字母，否则显示真实次数；提示内容始终为次数与占比
      label: cfg.showKeyLabel ? k.key : '', //count 不显示次数,
      tip: `${k.key}: ${count} (${percent}%)`,
      style: imageBarStyle(cfg, k, heatBarColor(dataSetting, count, max), heatValueRatio(dataSetting, count, 0, max))
    }
  })
  return result
}
// 按可拖动的取值区间重算图片键盘热力条颜色：低于下限取最小颜色，高于上限取最大颜色
function applyImageRange(result: any, dataSetting: any, min: number, max: number) {
  if (result == null || !Array.isArray(result.bars)) {
    return
  }
  const cfg = parseImageKeyboard(dataSetting?.heatImageKeyboard)
  if (cfg == null) {
    return
  }
  const keyCfg: Record<string, ImageKeyCfg> = {}
  cfg.keys.forEach(k => { keyCfg[String(k.key).toLowerCase()] = k })
  const lo = Math.max(0, Number(min) || 0)
  const hi = Number(max) || 0
  result.range = { min: lo, max: hi }
  result.bars.forEach((b: any) => {
    const k = keyCfg[String(b.key).toLowerCase()]
    if (k == null) {
      return
    }
    const count = Number(b.count) || 0
    const t = heatValueRatio(dataSetting, count, lo, hi)
    b.style = imageBarStyle(cfg, k, heatBarColorByRatio(dataSetting, t), t)
  })
}


// 进入页面后定位到指定子模块：各统计页共用同一个滚动容器，需主动复位滚动位置
// offset 为固定选择栏预留的高度，避免子模块被顶部固定区域遮挡
function scrollToModule(id: string, offset = 60) {
  const el = document.getElementById(id)
  if (el == null) {
    return
  }
  let parent = el.parentElement
  while (parent != null) {
    const style = window.getComputedStyle(parent)
    if (/(auto|scroll)/.test(style.overflowY) && parent.scrollHeight > parent.clientHeight + 4) {
      break
    }
    parent = parent.parentElement
  }
  if (parent == null) {
    el.scrollIntoView({ block: 'start' })
    return
  }
  const delta = el.getBoundingClientRect().top - parent.getBoundingClientRect().top - offset
  parent.scrollTop = Math.max(0, parent.scrollTop + delta)
}

export {
  deepCopy, ajax, splitArr, str2Type, setWS, openWS, closeWS, isWSOpen, arrRemove, getHistory, getServer,
  ajaxMulti, setDbSel, getDbSel, mergeMinuteData, mergeDateArrays, mergeStatData, mergeAppMinute, mergeKeyCountByTick,
  getKeyDesc, showLeftKey, railStyle, showAppChart, appPath2Name,
  dateFormat, timeFormat, addExtListener, removeExtListener, getDbs, minute2Hour, exportToText,
  showFinger, fingerOption, setLangContent, updateFingerMap, updateMouseMap,
  defaultFingerKeyNames, defaultMouseKeyNames, fingerKeyMap, mouseKeyMap,defaultFingerKeyMap, defaultMouseKeyMap,
  dbSels,
  HEAT_COLOR_FROM, HEAT_COLOR_MID, HEAT_COLOR_TO, HEAT_COLOR_EMPTY, standardKeyNames,
  parseImageKeyboard, isImageKeyboardActive, buildImageKeyboardRender, applyImageRange,
  heatColorRange, heatBarColor, heatBarColorByRatio, heatScaleValue, heatValueRatio, heatValueFormatter,
  heatMixColor, defaultBlurValue, imageBarStyle, scrollToModule
}