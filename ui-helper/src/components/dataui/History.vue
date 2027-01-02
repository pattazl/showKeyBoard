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
        <n-anchor-link :title="contentText.intro166" href="#intro166" />
        <n-anchor-link :title="contentText.intro167" href="#intro167" />
        <n-anchor-link :title="contentText.intro170" href="#intro170" />
        <n-anchor-link :title="contentText.intro171" href="#intro171" />
      </n-anchor>
    </div>
    <n-space vertical class="fixedSelect">
      <n-space style="font-size:16px" :class="store.myTheme == 'dark' ? 'mydark' : 'mylight'">
        <span id="fixedSpan">{{ contentText.intro112 }}</span>
        <n-date-picker type="date" v-model:value="beginDate" :is-date-disabled="dateDisabled"
          @update:value="handleUpdateValue" />
        <n-switch :round="false" :rail-style="railStyle" v-model:value="showEndDate"
          @update:value="endDate = beginDate">
          <template #unchecked>
            {{ contentText.intro159 }}
          </template>
          <template #checked>
            {{ contentText.intro160 }}
          </template>
        </n-switch>
        <n-date-picker type="date" v-show="showEndDate" v-model:value="endDate" :is-date-disabled="dateDisabled"
          @update:value="handleUpdateValue" />
        {{ contentText.intro209 }}
        <n-select v-model:value="selectedDbs" multiple max-tag-count="3" :collapse-tags="true" @update:value="changeDb" :options="dbsOption" style="max-width:320px" :render-option="renderDbOption" />
      </n-space>
      <n-card id="intro86" :title="contentText.intro86">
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
      <n-card id="intro218" :title="contentText.intro218 + contentText.intro234">
        <template #header-extra>
          <n-select v-model:value="mouseFinger" :options="[
            { label: contentText.intro231, value: 0 },
            { label: contentText.intro232, value: 1 },
            { label: contentText.intro233, value: 2 }
          ]" @update:value="onMouseFingerChange" />
        </template>
        <div class="cards-grid">
          <div class="card-col">
            <div id="main8" class="chart"></div>
          </div>
          <div class="card-col">
            <div id="main9" class="chart"></div>
          </div>
          <div class="card-col">
            <div id="main10" class="chart"></div>
          </div>
          <div class="card-col">
            <div id="main11" class="chart"></div>
          </div>
        </div>

      </n-card>
      <n-card id="intro87" :title="contentText.intro87">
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
      <n-card id="intro97" :title="contentText.intro97">
        <n-data-table :columns="columns0" :data="mouseTable" />
      </n-card>
      <n-card id="intro149" :title="contentText.intro149">
        <div id="main2" style="height: 300px; min-width: 800px;width:95%;"></div>
      </n-card>
      <n-card id="intro149_" :title="contentText.intro182">
        <n-data-table :columns="columns2" :data="appListData" />
      </n-card>
      <n-card id="intro165"
        :title="contentText.intro165 + ',' + contentText.intro169 + ':' + store.data.dataSetting?.minuteKeepDays">
        <div id="main3" style="height: 500px; min-width: 800px;width:95%;"></div>
      </n-card>
      <n-card id="intro166" :title="contentText.intro166">
        <div id="main4" style="height: 500px; min-width: 800px;width:95%;"></div>
      </n-card>
      <n-card id="intro167" :title="contentText.intro167">
        <n-slider v-model:value="appRanger" range :step="1" :min="1" :max="maxAppLen" @update:value="slideApp"
          :marks="appMarks" />
        <div id="main5" style="height: 500px; min-width: 800px;width:95%;"></div>
      </n-card>
      <n-card id="intro170"
        :title="contentText.intro170 + ',' + contentText.intro169 + ':' + store.data.dataSetting?.minuteKeepDays + contentText.intro168">
        <div id="main6" style="height: 250px; min-width: 800px;width:95%;"></div>
      </n-card>
      <n-card id="intro171" :title="contentText.intro171">
        <div id="main7" style="height: 250px; min-width: 800px;width:95%;"></div>
      </n-card>
    </n-space>
  </div>
</template>

<script lang="ts">
import { useAustinStore } from '../../App.vue'
import dayjs from 'dayjs'
import { defineComponent, onMounted, onUnmounted, PropType, ref, computed, h, watch, nextTick } from 'vue'
import { useMessage, NTag, NTooltip } from 'naive-ui'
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
  DataZoomComponent,
} from 'echarts/components';
// 标签自动布局、全局过渡动画等特性
import { LabelLayout, UniversalTransition } from 'echarts/features';
import { MinuteType } from '../../myType.d'
// 引入 Canvas 渲染器，注意引入 CanvasRenderer 或者 SVGRenderer 是必须的一步
import { CanvasRenderer } from 'echarts/renderers';
import {
  arrRemove, getHistory, ajax, ajaxMulti, mergeKeyCountByTick, mergeDateArrays, showLeftKey, railStyle, showAppChart, appPath2Name, deepCopy, dateFormat, addExtListener, removeExtListener, getDbs, setDbSel, exportToText
  , showFinger, fingerOption, setLangContent, buildImageKeyboardRender, applyImageRange, heatColorRange
  , heatScaleValue, heatValueFormatter
  , scrollToModule
} from '@/common';
import content from '../../content.js';
import { setMinuteEcharts, getMinuteOption, appInfoList, showAppDuration } from './Minute';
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
  DataZoomComponent,
  BarChart,
  PieChart,
]);

// prettier-ignore
let hashTxtData = {}; // 按键上显示的内容
let hashOriData = {}; // 原始定义的内容，提示框上显示
let hashPercentData = {}; // 每个按键的占比（相同按键跨位置归并后计算）
let hashCountData = {}; // 每个单元格的真实次数（对数模式下 data 中保存的是换算值，提示框仍显示真实次数）
let historyData = []
let keyData = [];
let appNameListMap = {};
let totalKeyCount = 0; // 键盘显示中所有按键的次数总和

var option = {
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
export default defineComponent({
  name: 'History',
  props: {
    lang: {
      type: String as PropType<'en-US' | 'zh-CN'>,
      default: 'zh-CN'
    },
  },
  setup(props) {
    // reset
    hashTxtData = {}; // 按键上显示的内容
    hashOriData = {}; // 原始定义的内容，提示框上显示
    hashPercentData = {}; // 每个按键的占比（相同按键跨位置归并后计算）
    hashCountData = {}; // 每个单元格的真实次数
    historyData = []

    const contentText = computed(() => { setLangContent(content[props.lang]); return content[props.lang] })
    const store = useAustinStore();
    const keyList = (<any>store.preData).keyList;
    keyData = JSON.parse((<any>store.preData).dataSetting.mapDetail);
    appNameListMap = JSON.parse((<any>store.preData).dataSetting.appNameList);
    let optionArr = [], myChartArr: Array<echarts.ECharts> = [], chartDomArr = [];
    let domNameArr = ['main1', 'main2', 'main3', 'main4', 'main5', 'main6', 'main7'
      , 'main8', 'main9', 'main10', 'main11'
    ] // ,'mai86','main7'
    let strLeftKeyVal = ref('');
    let dataTable = ref([])
    let mouseTable = ref([])
    const columns = ref([]);
    const columns0 = ref([]);
    const historyDate = ref([]);
    const beginDate = ref(0);
    const endDate = ref(0);
    const columns2 = ref([]);
    const appListData = ref([]);
    const showEndDate = ref(0);
    const dbsOption = ref([]);
    // 下拉选项 hover 显示完整名称
    const renderDbOption = ({ node, option }: any) =>
      h(NTooltip, { trigger: 'hover', showDelay: 300 }, { trigger: () => node, default: () => option.label })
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
        showFinger(myChartArr, optionArr, [7, 8, 9, 10], lastAllKey, LastKeyStatHash, keyData, mouseFinger.value);
      }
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
    const selectedDbs = ref<string[]>([''])
    async function handleUpdateValue(value) {
      // console.log(value, beginDate.value, endDate.value)
      let b = beginDate.value, e = b;
      if (showEndDate.value) {
        if (beginDate.value > endDate.value) {
          if (value == endDate.value) {
            endDate.value = beginDate.value
          } else {
            beginDate.value = endDate.value
          }
        }
        b = beginDate.value
        e = endDate.value
      }
      let bs = dayjs(b).format(dateFormat)
      let es = dayjs(e).format(dateFormat)
      let data = { beginDate: bs, endDate: es }
      // 多数据源合并 historyData
      const results = await Promise.all(
        selectedDbs.value.map(db => ajax('historyData', { ...data, db }))
      )
      historyData = results.length === 1 ? results[0] : mergeKeyCountByTick(results)
      let keyStatHash = getHash('')
      showHash(keyStatHash)
      updateMinuteData()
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
      // 色带范围默认是 0 ~ 最大值：每次查询后复位，不沿用上一次选择的区间
      const upper = imageKeyboard.value.max
      imgRange.value = { min: 0, max: upper }
      // tick 和 mouseDistance 不属于按键，排除
      arrRemove(allKey, 'tick');
      arrRemove(allKey, 'mouseDistance');
      // 显示 chart2 应用数据，并且剥离掉 APP数据
      appListData.value = showAppChart(allKey, keyStatHash, option2, myChartArr[1]
        , store.data.dataSetting.mergeAppName ? appNameListMap : null);
      // 剩余按键信息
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
          val = getKeyVal(key, keyMap, keyStatHash, leftKey/**in , out */) // 修改 leftKey 值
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
      if (myChartArr[0]) {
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
      //leftKey.sort((a, b) => keyStatHash[b] - keyStatHash[a])  // 排序
      //let leftKeyVal = []
      //leftKey.forEach(k => leftKeyVal.push(k + ' : ' + keyStatHash[k]))
      //strLeftKeyVal.value = leftKeyVal.join('\n')
      lastLeftKey = leftKey, LastKeyStatHash = keyStatHash, lastAllKey = allKey;
      dataTable.value = showLeftKey(leftAllKeySwitch.value, leftKeySwitch.value, leftKey, allKey, keyStatHash)
      // 手指使用统计图表展示，传入4个图表索引
      showFinger(myChartArr, optionArr, [7, 8, 9, 10], allKey, keyStatHash, keyData, mouseFinger.value);

      // 需要添加2个，鼠标屏幕移动距离和鼠标物理移动距离 ，每英寸为25.4mm,约 0.0254米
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
    }
    function showLeftKeyRef() {
      dataTable.value = showLeftKey(leftAllKeySwitch.value, leftKeySwitch.value, lastLeftKey, lastAllKey, LastKeyStatHash)
    }
    async function updateMinuteData() {
      let b = beginDate.value, e = endDate.value;
      if (beginDate.value > endDate.value) {
        b = beginDate.value
        e = beginDate.value
      }
      let bs = dayjs(b).format(dateFormat)
      let es = dayjs(e).format(dateFormat)
      // 需要渲染 main1 图表（传入多数据源数组）
      setMinuteEcharts(bs, es, MinuteType.ByMinute, [myChartArr[2]], appNameListMap, selectedDbs.value) // main3
      setMinuteEcharts(bs, es, MinuteType.ByHour, [myChartArr[3]], appNameListMap, selectedDbs.value) // main4
      await setMinuteEcharts(bs, es, MinuteType.Duration, [myChartArr[4], myChartArr[5], myChartArr[6]], appNameListMap, selectedDbs.value) // main5 6
      updateAppLenInfo()
    }
    async function changeDb(dbs: string[]) {
      selectedDbs.value = dbs
      setDbSel(dbs);
      // 多数据源合并可用日期
      const results = await Promise.all(dbs.map(db => ajax('getHistoryDate', { db })))
      const dateArr = mergeDateArrays(results.filter(r => Array.isArray(r)))
      historyDate.value = dateArr.map((x) => {
        return { label: x, value: x }
      })
      if (dateArr.length > 0) {
        beginDate.value = dayjs(dateArr[0], dateFormat).valueOf();// 设置选择第一个
        handleUpdateValue(dateArr[0])
      }
    }
    onMounted(async () => {
      myChartArr = []
      chartDomArr = []
      domNameArr.forEach(x => {
        let chartDom = document.getElementById(x);
        let myChart = echarts.init(chartDom, store.myTheme);
        chartDomArr.push(chartDom)
        myChartArr.push(myChart)
      })
      let arr: Array<any> = getMinuteOption([MinuteType.ByMinute, MinuteType.Duration, MinuteType.AppByMinute])
      optionArr = [option, option2, ...arr,
        null, null/**5,6都是空值 updateMinuteData 中专门设定 */, ...fingerOption]; // 
      addExtListener(myChartArr);
      // 进入页面后默认定位到第一个子模块（键盘热力图），不沿用上个页面的滚动位置
      nextTick(() => setTimeout(() => scrollToModule('intro86'), 100))
      // 需要增加多个数据源的选择
      let dbs = [{ label: contentText.value.intro210, value: '' }]
      await getDbs(dbs)
      dbsOption.value = dbs
      selectedDbs.value = ['']
      changeDb([''])
    })
    onUnmounted(() => {
      // 页面切换时释放图表实例与全局引用，避免 resize 访问已销毁实例、内存持续增长
      myChartArr.forEach(c => c.dispose())
      myChartArr = []
      removeExtListener()
    })
    // let myTheme = ref()  
    watch(() => store.myTheme, (newValue, oldValue) => {
      domNameArr.forEach((x, i) => {
        let dom = chartDomArr[i]
        myChartArr[i].dispose()
        myChartArr[i] = echarts.init(dom, newValue);
        let opt = optionArr[i]
        // 此处进行通用设置
        if (opt != null) myChartArr[i].setOption(opt);
      })
      // 分数数据专门设定
      updateMinuteData()
    });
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
    function dateDisabled(ts: number) {
      const date = dayjs(ts).format(dateFormat)
      return !historyDate.value.some(x => {
        return x.value == date
      })
    }
    return {
      renderDbOption,
      slideApp,
      appRanger,
      appMarks,
      maxAppLen,
      strLeftKeyVal,
      columns,
      columns0,
      columns2,
      dataTable,
      contentText,
      historyDate,
      beginDate,
      endDate,
      handleUpdateValue,
      mouseTable,
      leftKeySwitch,
      leftAllKeySwitch,
      showLeftKeyRef,
      railStyle,
      appListData,
      showEndDate,
      store,
      dateDisabled,
      dbsOption,
      changeDb,
      exportToText,
      selectedDbs,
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
