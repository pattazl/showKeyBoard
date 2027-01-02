<template>
  <div>
    <div style="height: 120px ;margin-right: 120px;float: right;">
      <n-anchor affix :top="80" style="z-index: 10; font-size: 18px; " :bound="50" :show-rail="false" :ignore-gap="true"
        type='block' position='fix'>
        <n-anchor-link :title="contentText.intro86" href="#intro86" />
        <n-anchor-link :title="contentText.intro218" href="#intro218" />
        <n-anchor-link :title="contentText.intro87" href="#intro87" />
        <n-anchor-link :title="contentText.intro97" href="#intro97" />
        <n-anchor-link :title="contentText.intro149" href="#intro149" />
        <n-anchor-link :title="contentText.intro182" href="#intro149_" />
        <n-anchor-link :title="contentText.intro165" href="#intro165" />
        <n-anchor-link :title="contentText.intro167" href="#intro167" />
        <n-anchor-link :title="contentText.intro170" href="#intro170" />
      </n-anchor>
    </div>
    <n-space vertical class="fixedSelect">
      <n-space style="font-size:16px" :class="store.myTheme == 'dark' ? 'mydark' : 'mylight'" v-if="beginDate != 0">
        <span id="fixedSpan">{{ contentText.intro92 }}</span>
        <n-select v-model:value="beginDate" :options="historyDate" @update:value="handleUpdateValue" /> {{
          contentText.intro93 }}
        <n-select v-model:value="endDate" :options="historyDate" @update:value="handleUpdateValue" />
      </n-space>
      <n-alert v-if="firstUpdate" type="warning">{{ contentText.intro178 }}</n-alert>
      <n-alert v-if="!firstUpdate && !wsOk" type="error">{{ contentText.intro177 }}</n-alert>
      <div @click="getClickTime">
        <n-card id="intro86" :title="contentText.intro86 + contentText.intro142 + updateTime">
          <div id="main1" v-show="!imageKeyboard.active" style="height: 500px; min-width: 800px;width:95%;"></div>
          <div v-if="imageKeyboard.active" class="img-keyboard-wrap">
            <div class="img-keyboard-stage">
              <img class="img-keyboard-bg" :src="imageKeyboard.src" alt="keyboard" />
              <div v-for="(bar, i) in imageKeyboard.bars" :key="i" class="img-keyboard-bar" :style="bar.style"
                :title="bar.tip"><span class="img-keyboard-bar-txt">{{ bar.label }}</span></div>
            </div>
            <ImageKeyboardLegend v-model:range="imgRange" :max="imageKeyboard.max" :background="heatLegendCss" />
          </div>
        </n-card>
        <n-card id="intro218" :title="contentText.intro218 + contentText.intro234 + contentText.intro142 + updateTime">
          <template #header-extra>
            <n-select v-model:value="mouseFinger" :options="[
              { label: contentText.intro231, value: 0 },
              { label: contentText.intro232, value: 1 },
              { label: contentText.intro233, value: 2 }
            ]" @update:value="onMouseFingerChange" />
          </template>
          <div class="cards-grid">
            <div class="card-col">
              <div id="main6" class="chart"></div>
            </div>
            <div class="card-col">
              <div id="main7" class="chart"></div>
            </div>
            <div class="card-col">
              <div id="main8" class="chart"></div>
            </div>
            <div class="card-col">
              <div id="main9" class="chart"></div>
            </div>
          </div>
        </n-card>
        <n-card id="intro87" :title="contentText.intro87 + contentText.intro142 + updateTime">
          <template #header-extra>
            <n-space>
              <n-switch :round="false" :rail-style="railStyle" v-model:value="leftAllKeySwitch"
                @update:value="showLeftKeyRef">
                <template #checked>
                  {{ contentText.intro180 }}
                </template>
                <template #unchecked>
                  {{ contentText.intro181 }}
                </template>
              </n-switch>
              <n-switch :round="false" :rail-style="railStyle" v-model:value="leftKeySwitch"
                @update:value="showLeftKeyRef">
                <template #checked>
                  {{ contentText.intro143 }}
                </template>
                <template #unchecked>
                  {{ contentText.intro144 }}
                </template>
              </n-switch>
              <n-button type="primary" @click="exportToText(columns, dataTable)">
                {{ contentText.intro213 }}
              </n-button>
            </n-space>
          </template>
          <n-data-table :columns="columns" :data="dataTable" />
        </n-card>
        <n-card id="intro193"
          :title="contentText.intro193 + '(' + store.data.config.common.recordHistoryMax + ')' + contentText.intro142 + updateTime">
          <n-input readonly="true" v-model:value="recordHistory" type="textarea" />
        </n-card>
        <n-card id="intro97" :title="contentText.intro97 + contentText.intro142 + updateTime">
          <n-data-table :columns="columns0" :data="mouseTable" />
        </n-card>
        <n-card id="intro149" :title="contentText.intro149 + contentText.intro142 + updateTime">
          <div id="main2" style="height: 300px; min-width: 800px;width:95%;"></div>
        </n-card>
        <n-card id="intro149_" :title="contentText.intro182 + contentText.intro142 + updateTime">
          <n-data-table :columns="columns2" :data="appListData" />
        </n-card>
        <n-card id="intro165" :title="contentText.intro165">
          <div id="main3" style="height: 500px; min-width: 800px;width:95%;"></div>
        </n-card>
        <n-card id="intro167" :title="contentText.intro167">
          <n-slider v-model:value="appRanger" range :step="1" :min="1" :max="maxAppLen" @update:value="slideApp"
            :marks="appMarks" />
          <div id="main4" style="height: 500px; min-width: 800px;width:95%;"></div>
        </n-card>
        <n-card id="intro170" :title="contentText.intro170 + contentText.intro168">
          <div id="main5" style="height: 250px; min-width: 800px;width:95%;"></div>
        </n-card>
      </div>
    </n-space>
  </div>
</template>

<script lang="ts">
import { useAustinStore } from '../../App.vue'
import { MinuteType } from '../../myType.d'
import dayjs from 'dayjs'
import { defineComponent, onMounted, PropType, ref, computed, h, watch, onUnmounted, nextTick } from 'vue'
import { useMessage, NTag, messageDark } from 'naive-ui'
// 引入 echarts 核心模块，核心模块提供了 echarts 使用必须要的接口。
import * as echarts from 'echarts/core';
// 引入柱状图图表，图表后缀都为 Chart
import { HeatmapChart, BarChart, PieChart } from 'echarts/charts';
// 引入提示框，标题，直角坐标系，数据集，内置数据转换器组件，组件后缀都为 Component
import {
  TitleComponent,
  TooltipComponent,
  GridComponent,
  DatasetComponent,
  TransformComponent,
  VisualMapComponent,
  LegendComponent,
} from 'echarts/components';
// 标签自动布局、全局过渡动画等特性
import { LabelLayout, UniversalTransition } from 'echarts/features';
// 引入 Canvas 渲染器，注意引入 CanvasRenderer 或者 SVGRenderer 是必须的一步
import { CanvasRenderer } from 'echarts/renderers';
import {
  setWS, arrRemove, getHistory, showLeftKey, railStyle, showAppChart, appPath2Name, closeWS, ajax, deepCopy, dateFormat, timeFormat, addExtListener, removeExtListener, exportToText
  , showFinger, fingerOption, setLangContent, isWSOpen, buildImageKeyboardRender, applyImageRange, heatColorRange
  , heatScaleValue, heatValueFormatter
  , scrollToModule
} from '@/common';
import content from '../../content.js';
import { setMinuteEcharts, getMinuteOption, appInfoList, showAppDuration } from './Minute';
import { Push } from '@vicons/ionicons5';
// 注册必须的组件
echarts.use([
  TitleComponent,
  TooltipComponent,
  GridComponent,
  DatasetComponent,
  TransformComponent,
  LabelLayout,
  UniversalTransition,
  CanvasRenderer,
  HeatmapChart,
  VisualMapComponent,
  BarChart,
  LegendComponent,
  PieChart,
]);

// prettier-ignore
let hashTxtData = {}; // 按键上显示的内容
let hashOriData = {}; // 原始定义的内容，提示框上显示
let hashPercentData = {}; // 每个按键的占比（相同按键跨位置归并后计算）
let hashCountData = {}; // 每个单元格的真实次数（对数模式下 data 中保存的是换算值，提示框仍显示真实次数）
let heatRangeMax = -1; // 上一次热力色带使用的数据上限，变化时把取值区间复位为 0~最大值
let currTick = 0; // 当前msg中的时间戳
let historyData = []
let tickSet = new Set();
let keyData = [];
let appNameListMap = {};
let totalKeyCount = 0; // 键盘显示中所有按键的次数总和

var option = {
  dark: true,
  textStyle: {
    fontSize: 16
  },
  tooltip: {
    position: 'top'
  },
  grid: {
    height: '80%',
    top: '0%',
  },
  xAxis: {
    type: 'category',
    show: true,
    splitArea: {
      show: true
    }
  },
  yAxis: {
    type: 'category',
    show: true,
    splitArea: {
      show: true
    }
  },
  visualMap: {
    min: 0,
    max: 100,
    calculable: true,
    orient: 'horizontal',
    left: 'center',
    bottom: '2%'
  },
  series: [
    {
      tooltip: {
        trigger: 'item',
        textStyle: {
          fontSize: 18
        },
        confine: true,
        formatter: (p) => {
          //自定义提示信息
          let dataCon = p.data;
          let key = dataCon[0] + ',' + dataCon[1]
          // 对数模式下 data 中保存的是换算值，提示框始终显示真实次数
          let count = hashCountData[key] ?? dataCon[2];
          // 占比在 showHash 中按「归并后的按键」统一计算，避免同一按键多位置重复计入
          let percent = hashPercentData[key] ?? '0.00';
          let txtCon = hashOriData[key] + '<hr> ' + count + ', ' + percent + '%';
          return txtCon;
        }
      },
      name: 'Keyboard',
      type: 'heatmap',
      data: {},
      label: {
        show: true,
        formatter: function (params) {
          let txt = hashTxtData[params.data[0] + ',' + params.data[1]]
          if (txt == null) {
            return 'N/A';
          } else {
            return txt;
          }
        }
      },
      emphasis: {
        itemStyle: {
          shadowBlur: 10,
          shadowColor: 'rgba(0, 0, 0, 0.5)'
        }
      }
    }
  ]
};

let option2 = {
  aria: {
    enabled: true,
    show: true,
    decal: {
      show: true,
      decals: {
        symbol: 'react'
      }
    }
  },
  tooltip: {
    trigger: 'axis',
    axisPointer: {
      type: 'cross'
    }
  },
  legend: {},
  grid: {
    left: '3%',
    right: '4%',
    bottom: '3%',
    containLabel: true
  },
  xAxis: [
    {
      type: 'category',
      data: ['Mon'],
      axisLabel: {
        interval: 0,
        rotate: 45,
        show: true,
        formatter: function (value) {
          return appPath2Name(value, appNameListMap)
          // return value.substr(-10); // 自定义标签格式化函数
        },
      }
    }
  ],
  yAxis: [
    {
      type: 'value'
    }
  ],
  dataZoom: [
    {
      show: true,
      startValue: 0,
      endValue: 14  // 前15个数据
    }
  ],
  series: [
    {
      name: 'Mouse',
      type: 'bar',
      stack: 'apps',
      emphasis: {
        focus: 'series'
      },
      data: [320]
    },
    {
      name: 'Keyboard',
      type: 'bar',
      stack: 'apps',
      emphasis: {
        focus: 'series'
      },
      data: [120]
    }
  ]
};
// 合并最匹配的键盘统计数据，并整理遗留的数据信息
function getKeyVal(key, mapkey, keyStatHash, leftKey) {
  let val, matchKey;
  do {
    if (mapkey != null) { // 需要支持多个key，用空格分割
      matchKey = mapkey.split(' ')
      let isMatch = false
      val = matchKey.reduce((accumulator, k) => {
        let v = keyStatHash[k];
        if (v != null) {
          isMatch = true;
        } else {
          v = 0
        }
        return accumulator + v
      }, 0)
      if (isMatch) break;
      val = null; //没有匹配上需要清空
    } else {
      // 尝试用 key 
      matchKey = key
      val = keyStatHash[matchKey]
      if (val != null) break;
    }
  } while (false)  // 只循环一次
  if (val != null) {
    arrRemove(leftKey, matchKey)
  } else {
    val = 0;    // 默认没有找到匹配，数据 0
  }
  return val
}
// 获取今天的全部启动次数信息
async function getTodayData(historyDate, contentText) {
  let str = dayjs(new Date()).format(dateFormat)
  historyData = await getHistory(str, str)
  historyData.forEach(x => tickSet.add(x.tick))
  let hasNow = false
  tickSet.forEach(x => {
    let mark = ''
    if (x == currTick) {
      mark = '(' + contentText.intro91 + ')'
      hasNow = true
    }
    historyDate.push({ label: dayjs(new Date(<number>x)).format(timeFormat) + mark, value: x })
  })
  // 如果数据中没有当前数据，需要强行插入一个
  if (!hasNow && currTick > 0) {
    historyDate.push({ label: dayjs(new Date(<number>currTick)).format(timeFormat) + '(' + contentText.intro91 + ')', value: currTick })
  }
}
// 获取对应时间的Hash
function getHash(tick) {
  let hash = {}
  for (let v of historyData) {
    if (v.tick == tick) {
      hash[v.keyname] = v.keycount
    }
  }
  return hash
}
// 合并 hash统计数据,返回 targetHash
function mergeHash(targetHash/**out */, srcHash) {
  for (let k in targetHash) {
    if (srcHash[k] != null) {
      //需要相加合并
      targetHash[k] += srcHash[k]
    }
  }
  // target 中不存在的
  for (let k in srcHash) {
    if (targetHash[k] == null) {
      targetHash[k] = srcHash[k]
    }
  }
}
// 根据选择的时间进行计算
function getRealStatHash(oriHash, begin, end) {
  if (begin > end || tickSet.size == 0) return oriHash; // 时间不对直接返回原始的
  let hash = oriHash
  tickSet.forEach(x => {
    if (x >= begin && x <= end) {
      if (x == oriHash.tick) {
        // 表示是当前的，直接跳过无需再次合并
      } else {
        // 进行数据合并
        mergeHash(hash, getHash(x))
      }
    }
  })
  return hash;
}

export default defineComponent({
  name: 'Today',
  props: {
    lang: {
      type: String as PropType<'en-US' | 'zh-CN'>,
      default: 'zh-CN'
    },
  },
  setup(props) {
    const message = useMessage()
    // reset
    hashTxtData = {}; // 按键上显示的内容
    hashOriData = {}; // 原始定义的内容，提示框上显示
    hashPercentData = {}; // 每个按键的占比（相同按键跨位置归并后计算）
    hashCountData = {}; // 每个单元格的真实次数
    heatRangeMax = -1; // 热力色带取值区间上限记录
    currTick = 0; // 当前msg中的时间戳
    historyData = []
    tickSet = new Set();

    const contentText = computed(() => { setLangContent(content[props.lang]); return content[props.lang] })
    const store = useAustinStore();
    const keyList = (<any>store.preData).keyList;
    keyData = JSON.parse((<any>store.preData).dataSetting.mapDetail);
    appNameListMap = JSON.parse((<any>store.preData).dataSetting.appNameList);
    let optionArr = [], myChartArr: Array<echarts.ECharts> = [], chartDomArr = [];
    let domNameArr = ['main1', 'main2', 'main3', 'main4', 'main5',
      'main6', 'main7', 'main8', 'main9'
    ] // ,'main4','main5'
    let updateFlag = null;
    let strLeftKeyVal = ref('');
    let dataTable = ref([])
    let recordHistory = ref('')
    let mouseTable = ref([])
    const columns = ref([]);
    const columns0 = ref([]);
    const columns2 = ref([]);
    const historyDate = ref([]);
    const beginDate = ref(0);
    const endDate = ref(0);
    const updateTime = ref('');
    const appListData = ref([]);
    const mouseFinger = ref(Number(localStorage.getItem('mouseFinger') || 1));
    // 图片键盘渲染数据（配置有效时替代参数键盘热力图）
    const imageKeyboard = ref<any>({ active: false, src: '', imgW: 0, imgH: 0, max: 0, range: { min: 0, max: 0 }, bars: [] });
    // 图片键盘热力值范围（可在下方热力条上拖动调节，超出范围的按最小/最大颜色显示）
    const imgRange = ref<{ min: number, max: number }>({ min: 0, max: 0 });
    // 图片键盘下方的热力值范围指示（与参数键盘 visualMap 配色一致）
    const heatLegendCss = computed(() => {
      const range = heatColorRange(store.data.dataSetting)
      return `linear-gradient(90deg, ${range.join(', ')})`
    })
    // 拖动热力值范围时重算热力条颜色
    watch(imgRange, (r) => {
      applyImageRange(imageKeyboard.value, store.data.dataSetting, r.min, r.max)
    })
    // 从图片键盘切回参数键盘时，重新计算图表尺寸（隐藏期间宽度为 0）
    watch(() => imageKeyboard.value.active, (active) => {
      if (!active && myChartArr[0]) {
        nextTick(() => myChartArr[0] && myChartArr[0].resize())
      }
    })
    // mouseFinger 变更事件
    function onMouseFingerChange(val: number) {
      localStorage.setItem('mouseFinger', String(val));
      if (lastAllKey.length > 0 && Object.keys(LastKeyStatHash).length > 0) {
        showFinger(myChartArr, optionArr, [5, 6, 7, 8], lastAllKey, LastKeyStatHash, keyData, mouseFinger.value);
      }
    }
    let firstUpdate = ref(true); // 用于控制第一次显示时没有延时，其他均有延时显示
    const wsOk = ref(true); // WebSocket 是否正常，只有真正断连才提示“通讯异常”
    let wsDownSince = 0, wsCheckInterval = null;
    // 连接状态巡检：断开超过 5 秒才报错，给自动重连留出时间，避免误报闪烁
    function startWsWatch() {
      wsCheckInterval = setInterval(function () {
        if (isWSOpen()) {
          wsDownSince = 0
          wsOk.value = true
        } else {
          if (wsDownSince == 0) wsDownSince = Date.now()
          wsOk.value = (Date.now() - wsDownSince) < 5000
        }
      }, 1000)
    }
    // 显示剩余按键
    const leftKeySwitch = ref(store.data.dataSetting.mergeControl);
    const leftAllKeySwitch = ref(store.data.dataSetting.allKeySwitch);
    // 获取屏幕像素对角线距离
    const sinfo = store.data.infoPC?.screen; // [{Left:0, Top:0, Right:100, Bottom:200},{Left:0, Top:0, Right:100, Bottom:200}]
    let screenPixlSize = 0;
    if (sinfo != null && sinfo.length > 0 && sinfo[0].Right != null) {
      screenPixlSize = Math.sqrt((sinfo[0].Right - sinfo[0].Left) ** 2 + (sinfo[0].Bottom - sinfo[0].Top) ** 2)
    }

    setColumn(props.lang)
    watch(() => store.lang, (newValue, oldValue) => {
      setColumn(newValue)
    });
    function setColumn(lang) {
      columns0.value = [
        {
          title: content[lang].intro88,
          key: 'keyName',
        },
        {
          title: content[lang].intro98,
          key: 'desc',
        },
        {
          title: content[lang].intro90,
          key: 'count',
          defaultSortOrder: 'descend',
          sorter: 'default',
        }
      ];
      columns.value = [
        {
          title: content[lang].intro88,
          key: 'keyName',
          sorter: 'default',
        },
        {
          title: content[lang].intro89,
          key: 'desc',
          render(row) {
            let arr = row.desc.split(' ');
            let lastChar = arr[arr.length - 1];
            if (lastChar.length == 1) {
              arr[arr.length - 1] = lastChar.toUpperCase()
            }
            const tags = arr.map((tagKey) => {
              return h(
                NTag,
                {
                  style: {
                    marginRight: '6px'
                  },
                  type: 'info',
                  bordered: false
                },
                {
                  default: () => tagKey
                }
              )
            })
            return tags
          }
        },
        {
          title: content[lang].intro90,
          key: 'count',
          defaultSortOrder: 'descend',
          sorter: 'default',
        }
      ];
      // 应用列表数据
      columns2.value = [
        {
          title: content[lang].intro156, // 'AppPath',
          key: 'appPath',
          sorter: 'default'
        },
        {
          title: content[lang].intro90, //'keyCount',
          key: 'keyCount',
          defaultSortOrder: 'descend',
          sorter: (row1, row2) => row1.keyCount - row2.keyCount
        },
        {
          title: content[lang].intro157, // 'keyType',
          key: 'keyType',
          defaultFilterOptionValues: ['Mouse', 'Keyboard'],
          filterOptions: [
            {
              label: 'Mouse',
              value: 'Mouse'
            },
            {
              label: 'Keyboard',
              value: 'Keyboard'
            }
          ],
          filter(value, row) {
            return row.keyType == value.toString()
          }
        }
      ]
    }
    function handleUpdateValue() {
      let keyStatHash = getRealStatHash({}, beginDate.value, endDate.value)
      showHash(keyStatHash)
    }
    let currMsg = ''
    function updateKeyData(msg) {
      // 只接受统计数据；握手/心跳等非数据消息不能参与解析，也不能用来切换“通讯中”状态
      if (typeof msg !== 'string' || msg.indexOf('{"') != 0) {
        return;
      }
      currMsg = msg; // 更新最新的数据
      // 不必每次都刷新数据，可以时间间隔可以为1秒
      let ms = store.data.dataSetting.refreshTodayMs;
      if (updateFlag == null && !firstUpdate.value && lefSecClick() < 0) {
        updateFlag = setTimeout(() => {
          updateKeyDataCore()
          updateFlag = null
        }, ms);  // refreshTodayMs
      }
      if (firstUpdate.value) {
        updateKeyDataCore() // 先立刻执行增强用户体验；拿到有效数据后才结束“通讯中”
      }
    }
    function updateKeyDataCore() {
      let msg = currMsg // 直接显示最新的数据，而不是之前的旧数据
      if (msg.indexOf('{"') != 0) {
        // 不是 JSON，直接退出
        return;
      }
      // 有手工选择
      if (endDate.value != currTick && currTick > 0) {
        // 为固定值，直接退出 WS的响应
        return;
      }
      let keyStatHash = JSON.parse(msg)
      // 设置下拉选择
      if (currTick == 0) {
        let tick = Number(keyStatHash.tick)
        if (!(tick > 0)) {
          // tick=0 表示服务端当前没有有效统计数据（例如刚归档），保持“通讯中”，不能当成通讯异常
          return
        }
        currTick = tick; // 更新当前的tick
        getTodayData(historyDate.value, contentText.value)
        beginDate.value = currTick
        endDate.value = currTick
      }
      firstUpdate.value = false
      keyStatHash = getRealStatHash(keyStatHash, beginDate.value, endDate.value)
      if (keyStatHash['updateTime'] != null) {
        try {
          updateTime.value = dayjs(keyStatHash['updateTime'], 'YYYYMMDDHHmmSS').format('YYYY-MM-DD HH:mm:ss')
        } catch (e) {
          console.log(e)
        }
        delete keyStatHash['updateTime']
      }
      showHash(keyStatHash)
    }
    let lastLeftKey = [], LastKeyStatHash = {}, lastAllKey = [];
    // 显示数据
    function showHash(keyStatHash) {
      let keyArr = []  // 已经统计的数据清单
      let allKey = Object.keys(keyStatHash)
      const ds = store.data.dataSetting
      // 热力图颜色（参数键盘/图片键盘均生效）
      option.visualMap.inRange = { color: heatColorRange(ds) }
      // 对数模式下 data 中保存的是换算值，手柄标签需还原成真实次数
      option.visualMap.formatter = heatValueFormatter(ds)
      // 图片键盘：配置有效时展示图片热力图
      imageKeyboard.value = buildImageKeyboardRender(store.data.dataSetting, keyStatHash)
      // 色带范围默认是 0 ~ 最大值：数据上限变化（或首次显示）时复位，不沿用上一次选择的区间
      const upper = imageKeyboard.value.max
      const extentChanged = heatRangeMax !== upper
      heatRangeMax = upper
      if (extentChanged || !(imgRange.value.max > 0)) {
        imgRange.value = { min: 0, max: upper }
      } else {
        applyImageRange(imageKeyboard.value, store.data.dataSetting, imgRange.value.min, imgRange.value.max)
      }
      // tick 和 mouseDistance 不属于按键，排除
      arrRemove(allKey, 'tick');
      arrRemove(allKey, 'mouseDistance');
      // 移除历史记录 
      arrRemove(allKey, 'recordHistory');
      // 显示 chart2 应用数据，并且剥离掉 APP数据
      appListData.value = showAppChart(allKey, keyStatHash, option2, myChartArr[1]
        , store.data.dataSetting.mergeAppName ? appNameListMap : null);
      let leftKey = [...allKey]  // 变量存储剩余的匹配清单，后续改变
      // 每个单元格实际匹配的按键集合标识：用于把「相同按键出现在不同位置」归并成一个按键统计
      let cellKeyIds: string[] = []
      let cellData = keyData.map(function (item) {
        let val: string | number = 0, key: string, keyMap;
        keyMap = item[3]
        if (item[2] == null) {
          val = '-'
        } else {
          key = item[2].toString()  // 界面显示的
          val = getKeyVal(key, keyMap, keyStatHash, leftKey)
        }
        // 归并标识：keyMap 里的多个键按排序去重拼接，相同按键（含多位置重复定义）得到同一标识
        if (item[2] == null) {
          cellKeyIds.push('')
        } else {
          let ids = keyMap != null ? String(keyMap).split(' ').filter(k => k !== '') : [key]
          cellKeyIds.push(Array.from(new Set(ids)).sort().join('\u0000'))
        }
        // 用于产生显示在界面的文字内容
        let strKeyMap = '' // 配置了匹配键的
        if (keyMap != null) strKeyMap = ' (' + keyMap + ')'
        hashTxtData[item[0] + ',' + item[1]] = keyList[key] ?? key
        hashOriData[item[0] + ',' + item[1]] = key + strKeyMap
        // 将val 数据全部放到数组中，同于统计 max值
        if (val != '-') {
          keyArr.push(val) // 排序时候要去掉 '-'
        }
        // 真实次数单独保存：提示框显示真实次数，热力图使用（对数模式）换算后的值
        hashCountData[item[0] + ',' + item[1]] = val
        return [item[0], item[1], val === '-' ? val : heatScaleValue(ds, val)];
      });
      option.series[0].data = cellData
      // 相同按键（不同位置）合并归一：总次数按「去重后的按键 id」统计，同一按键只计一次
      let matchedIds = new Set<string>()
      cellData.forEach(function (cell: any, i: number) {
        if (typeof cell[2] !== 'number') return
        cellKeyIds[i].split('\u0000').forEach(function (id) {
          if (id !== '') matchedIds.add(id)
        })
      })
      totalKeyCount = 0
      matchedIds.forEach(function (id: string) {
        totalKeyCount += Number(keyStatHash[id] ?? 0)
      })
      cellData.forEach(function (cell: any) {
        const realCount = hashCountData[cell[0] + ',' + cell[1]]
        hashPercentData[cell[0] + ',' + cell[1]] = (totalKeyCount > 0 && typeof realCount === 'number')
          ? (realCount / totalKeyCount * 100).toFixed(2)
          : '0.00'
      })
      if (keyArr.length > 5) {
        let arr = keyArr.sort((a, b) => b - a)
        option.visualMap.max = heatScaleValue(ds, Math.max(arr[3], 10)) // 第4个
      } else {
        // 数据较少时固定上限，避免沿用上一次（可能已按对数换算）的上限导致颜色失真
        option.visualMap.max = heatScaleValue(ds, 100)
      }
      option && myChartArr[0].setOption(option);
      if (extentChanged && myChartArr[0]) {
        // 参数键盘色带：默认复位为 0 ~ 最大值，避免记住上一次选择的区间
        myChartArr[0].setOption({ visualMap: { range: [0, option.visualMap.max] } })
      }
      // 图片键盘模式：剩余按键应排除图片键盘上真实展示的按键（不区分大小写）
      if (imageKeyboard.value.active) {
        const placed = new Set<string>(imageKeyboard.value.bars.map((b: any) => String(b.key).toUpperCase()))
        leftKey = allKey.filter((k: string) => !placed.has(String(k).toUpperCase()))
      }
      // 显示未统计进去的数据 leftKey
      //let leftHash = {};
      /**const appListData0 = [
        { appPath: 'c:/123',
          keyCount: 32,
          keyType: 'Mouse'} ] */
      //leftKey.sort((a, b) => keyStatHash[b] - keyStatHash[a])  // 排序
      //let leftKeyVal = []
      //leftKey.forEach(k => leftKeyVal.push(k + ' : ' + keyStatHash[k]))
      //strLeftKeyVal.value = leftKeyVal.join('\n')
      // 需要添加2个，鼠标屏幕移动距离和鼠标物理移动距离 ，每英寸为25.4mm,约 0.0254米
      lastLeftKey = leftKey, LastKeyStatHash = keyStatHash, lastAllKey = allKey;
      dataTable.value = showLeftKey(leftAllKeySwitch.value, leftKeySwitch.value, leftKey, allKey, keyStatHash)
      let tempArr = keyStatHash['recordHistory'] ?? [];
      if (Array.isArray(tempArr)) {
        recordHistory.value = tempArr.join('➡️');
      }
      mouseTable.value = []
      if (keyStatHash['mouseDistance'] > 0) {
        let pixel = keyStatHash['mouseDistance']; //获取像素移动距离
        mouseTable.value.push({ keyName: 'mouseDistance', count: Number(pixel), desc: contentText.value.intro94 })
        // 屏幕移动距离 mouseScreenDistance
        let realScreen = 0
        if (screenPixlSize > 0) {
          realScreen = pixel * (store.data.dataSetting.screenSize * 0.0254) / screenPixlSize;
        }
        mouseTable.value.push({ keyName: 'mouseScreenDistance', count: Number(realScreen.toFixed(4)), desc: contentText.value.intro95 })

        // 屏幕移动距离 mousePhysicalDistance
        let realPhysical = 0;
        if (store.data.dataSetting.mouseDPI > 0) {
          realPhysical = pixel * (0.0254) / store.data.dataSetting.mouseDPI;
        }
        mouseTable.value.push({ keyName: 'mousePhysicalDistance', count: Number(realPhysical.toFixed(4)), desc: contentText.value.intro96 })
      }
      // 手指使用统计图表展示，传入4个图表索引
      showFinger(myChartArr, optionArr, [5, 6, 7, 8], allKey, keyStatHash, keyData, mouseFinger.value);
    }
    function showLeftKeyRef() {
      dataTable.value = showLeftKey(leftAllKeySwitch.value, leftKeySwitch.value, lastLeftKey, lastAllKey, LastKeyStatHash)
    }
    let lastMinute = '', minuteDataInterval = null;
    function setupMinuteData() {
      minuteDataInterval = setInterval(function () {
        // 当分钟数不一样时进行数据获取和刷新
        let nowMinute = dayjs(new Date()).format('YYYY-MM-DD HH:mm')
        if (nowMinute != lastMinute && lefSecClick() < 0) {
          // ajax拉取数据
          updateMinuteData()
          lastMinute = nowMinute
        }
      }, 2000) // 不必过于频繁，2秒检查一次即可
    }
    async function updateMinuteData(noLoad: boolean = false) {
      let strDay = dayjs(new Date()).format(dateFormat)
      // 需要渲染 main1 图表
      setMinuteEcharts(strDay, strDay, MinuteType.ByMinute, [myChartArr[2]], appNameListMap, noLoad) // main3
      await setMinuteEcharts(strDay, strDay, MinuteType.Duration, [myChartArr[3], myChartArr[4]], appNameListMap, noLoad) // main4
      updateAppLenInfo()
    }
    onMounted(() => {
      myChartArr = []
      chartDomArr = []
      domNameArr.forEach(x => {
        let chartDom = document.getElementById(x);
        let myChart = echarts.init(chartDom, store.myTheme);
        chartDomArr.push(chartDom)
        myChartArr.push(myChart)
      })
      let arr: Array<any> = getMinuteOption([MinuteType.ByMinute, MinuteType.Duration, MinuteType.AppByMinute])
      optionArr = [option, option2, ...arr, ...fingerOption];
      // console.log(optionArr)
      setWS(updateKeyData)
      startWsWatch() // 监听连接状态，只有真正断连才提示通讯异常
      setupMinuteData() // 启动定时获取分钟信息
      detectClickMsg() //启动检查提示框显示
      addExtListener(myChartArr);
      // 进入页面后默认定位到第一个子模块（键盘热力图），不沿用上个页面的滚动位置
      nextTick(() => setTimeout(() => scrollToModule('intro86'), 100))
    })
    onUnmounted(() => {
      // 必须带上自己的回调：其它页面可能还持有连接，wsRefs 不归零时
      // 内部不会清空回调列表，不传就会留下陈旧回调继续接收消息。
      closeWS(updateKeyData)
      if (wsCheckInterval != null) {
        clearInterval(wsCheckInterval)
        wsCheckInterval = null;
      }
      if (minuteDataInterval != null) {
        clearInterval(minuteDataInterval)
        minuteDataInterval = null;
      }
      if (clickInterval != null) {
        clearInterval(clickInterval)
        messageReactive?.destroy()
      }
      // 延迟刷新的定时器不清理会在页面卸载后操作已销毁的图表
      if (updateFlag != null) {
        clearTimeout(updateFlag)
        updateFlag = null
      }
      // 释放图表与全局引用，避免页面切换后旧实例常驻内存
      myChartArr.forEach(c => c.dispose())
      myChartArr = []
      removeExtListener()
    })
    watch(() => store.myTheme, (newValue, oldValue) => {
      domNameArr.forEach((x, i) => {
        let dom = chartDomArr[i]
        myChartArr[i].dispose()
        myChartArr[i] = echarts.init(dom, newValue);
        let opt = optionArr[i]
        if (opt != null) myChartArr[i].setOption(opt);
      })
      updateMinuteData(true)
    });
    // 如下参数和点击操作后延时刷新有关
    let lastClickTime = 0, messageReactive = null, clickInterval = null;
    let afterClickTodayMs = parseInt(store.data.dataSetting.afterClickTodayMs, 10)
    function detectClickMsg() {
      clickInterval = setInterval(function () {
        // 检测点击提示按钮是否需要继续或关闭
        let sec = (afterClickTodayMs / 1000).toString()
        let leftSec = Math.floor(lefSecClick())
        let msg = contentText.value.intro173.replace(/\?/, leftSec + '/' + sec)
        if (!messageReactive) {
          if (leftSec > 0) { // 创建并显示
            messageReactive = message.info(msg, {
              duration: 0
            })
          }
        } else {
          if (leftSec < 0) {
            messageReactive.destroy()
            messageReactive = null
          } else {
            messageReactive.content = msg  // 更新提示数据
          }
        }
      }, 500)
    }
    // 获取点击的时间
    function getClickTime() {
      lastClickTime = new Date().getTime()
    }
    // 手工操作后剩余多少秒 
    function lefSecClick() {
      let res = (afterClickTodayMs - ((new Date()).getTime() - lastClickTime)) / 1000;
      // console.log(lastClickTime, res)
      return res
    }
    // 更新应用时间区间数据
    let appRanger = ref([]) // 获取的数据
    let appMarks = ref({})
    let maxAppLen = ref(0)
    function updateAppLenInfo() {
      maxAppLen.value = appInfoList.length
      appRanger.value = [1, maxAppLen.value];
      appMarks.value = {
        1: 'Top 1',
        [maxAppLen.value]: 'Top ' + maxAppLen.value
      }
    }
    function slideApp() {
      let arr = deepCopy(appRanger.value);
      if (arr[0] > arr[1]) {
        appRanger.value = [arr[1], arr[0]]
      }
      showAppDuration(appRanger.value)
    }
    return {
      slideApp,
      getClickTime,
      maxAppLen,
      appRanger,
      appMarks,
      strLeftKeyVal,
      columns,
      columns0,
      columns2,
      dataTable,
      recordHistory,
      contentText,
      historyDate,
      beginDate,
      endDate,
      handleUpdateValue,
      mouseTable,
      updateTime,
      leftKeySwitch,
      leftAllKeySwitch,
      showLeftKeyRef,
      railStyle,
      appListData,
      store,
      firstUpdate,
      wsOk,
      exportToText,
      mouseFinger,
      onMouseFingerChange,
      imageKeyboard,
      imgRange,
      heatLegendCss
    }
  },
})
</script>
<style scoped>
@import "@/res/common.css";
</style>