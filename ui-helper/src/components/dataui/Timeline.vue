<template>
  <div>
    <!-- 右侧导航：浮动 + 吸附，自身占 120px 宽度，左侧内容按此宽度缩进 -->
    <div style="margin-right: 100px;float: right; ">
      <n-anchor affix :top="80" style="z-index: 10; font-size: 18px; " :bound="50" :show-rail="false"
        :ignore-gap="true" type='block' position='fix'>
        <n-anchor-link :title="txt.navDay" href="#timeline-day" />
        <n-anchor-link :title="txt.navRange" href="#timeline-range" />
      </n-anchor>
    </div>
    <div style="margin-right: 100px;">
    <!-- 一、按天查看 -->
    <div id="timeline-day">
      <!-- 顶部工具栏 -->
    <div style="margin-bottom: 4px;">
      <n-space style="font-size:14px" :class="store.myTheme == 'dark' ? 'mydark' : 'mylight'">
        <span>{{ dateLabel }}</span>
        <n-button size="small" @click="shiftDate(-1)">◀</n-button>
        <n-date-picker v-model:value="curDate" type="date" size="small"
          :default-value="defaultDate" :hide-absolute-panel="false" :is-date-disabled="disableDay" />
        <n-button size="small" @click="shiftDate(1)">▶</n-button>
        <n-button size="small" @click="shiftDate(0)">{{ txt.today }}</n-button>
        <span style="margin-left: 20px;">{{ contentText.intro209 }}</span>
        <n-select v-model:value="selectedDb" :options="dbsOption" size="small" style="width: 200px;"
          :render-option="renderDbOption" @update:value="onDbChange" />
        <span style="margin-left: 20px;">{{ txt.idleLabel }}</span>
        <n-input-number v-model:value="idleMinutes" size="small" :min="0.5" :max="60" :step="0.5"
          @update:value="refresh" style="width: 90px;" />
        <span>{{ txt.idleUnit }}</span>
        <span style="margin-left: 20px;" :title="isToday ? txt.todayForbid : ''">
          <n-button size="small" type="error" :disabled="isToday" @click="deleteData">
            {{ txt.deleteBtn }}
          </n-button>
        </span>
      </n-space>
    </div>

    <!-- 概览卡片 -->
    <div style="margin-bottom: 4px;">
      <n-space>
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#f5a623', border: '1px solid #f5a623' }">
          ⏱ {{ txt.runTag }} {{ formatDuration(runTotalMs) }}
        </n-tag>
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#18a058', border: '1px solid #18a058' }">
          🖱 {{ txt.activeTag }} {{ formatDuration(activeTotalMs) }}
        </n-tag>
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#6a5acd', border: '1px solid #6a5acd' }">
          💤 {{ txt.idleTag }} {{ formatDuration(idleTotalMs) }}
        </n-tag>
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#666', border: '1px solid #666' }">
          ⚫ {{ txt.offTag }} {{ formatDuration(offTotalMs) }}
        </n-tag>
      </n-space>
    </div>

    <!-- 合并图：上半活动时间轴（140px）+ 下半应用时间轴（≈93px = 2/3 × 140）-->
    <n-card :title="timelineTitle" style="margin-top: 4px;">
      <div style="position: relative;">
        <div ref="chartRef" :style="{ height: chartTotalHeight + 'px', width: '100%' }"></div>
        <!-- 红线旁当前时刻标签：DOM 绝对定位 snap，不参与动画避免闪烁 -->
        <div v-if="isToday && nowLabelPos"
          :style="{ position: 'absolute', left: nowLabelPos.x + 'px', top: nowLabelPos.y + 'px',
                   color: '#ff4d4f', fontSize: '11px', pointerEvents: 'none',
                   transform: 'translateY(-100%)', whiteSpace: 'nowrap', zIndex: 10 }">
          {{ nowLabelText }}
        </div>
      </div>
    </n-card>

    <!-- 活跃段详情：全部活跃汇总 + 各活跃节点明细（统一 accordion） -->
    <div v-if="activeSegments.length > 0" style="margin-top: 12px;">
      <n-collapse v-model:expanded-names="expandedNames" accordion>
        <!-- 全部活跃汇总（默认展开） -->
        <n-collapse-item name="merged-summary">
          <template #header>
            <n-space align="center">
              <n-tag type="info" round>{{ txt.mergedView }}</n-tag>
              <span style="color: #888; font-size: 12px;">({{ activeSegments.length }} {{ txt.activeBadge }}, {{ formatDuration(activeTotalMs) }})</span>
              <n-button size="tiny" type="primary" secondary @click.stop="exportMerged">
                {{ contentText.intro213 }}
              </n-button>
            </n-space>
          </template>
          <div style="width: 100%;">
            <n-data-table
              :columns="appColumns"
              :data="allActiveApps"
              size="small"
              :pagination="false"
              :bordered="false"
            />
          </div>
        </n-collapse-item>

        <!-- 各活跃节点明细 -->
        <n-collapse-item
          v-for="(seg, idx) in activeSegments"
          :key="idx"
          :name="'active-' + idx"
        >
          <template #header>
            <n-space align="center">
              <n-tag type="success" round>{{ txt.activeBadge }}</n-tag>
              <span>{{ formatTime(seg.start) }} — {{ formatTime(seg.end) }}</span>
              <span style="color: #999;">({{ formatDuration(seg.duration) }})</span>
              <n-button size="tiny" type="primary" secondary :disabled="getSegmentApps(seg).length === 0"
                @click.stop="exportSegment(seg)">
                {{ contentText.intro213 }}
              </n-button>
            </n-space>
          </template>
          <div v-if="getSegmentApps(seg).length > 0">
            <n-data-table
              :columns="appColumns"
              :data="getSegmentApps(seg)"
              size="small"
              :pagination="false"
              :bordered="false"
            />
          </div>
          <div v-else style="color: #888; padding: 10px 0;">{{ txt.noAppData }}</div>
        </n-collapse-item>
      </n-collapse>
      <div v-if="activeSegments.length === 0" style="color: #888; text-align: center; padding: 40px 0;">
        {{ txt.noActive }}
      </div>
    </div>
    </div>

    <!-- 二、时间段统计 -->
    <div id="timeline-range" style="margin-top: 24px;">
      <n-card :title="txt.rangeTitle">
        <n-space style="font-size:14px" :class="store.myTheme == 'dark' ? 'mydark' : 'mylight'" align="center">
          <span>{{ txt.rangeStart }}</span>
          <n-date-picker v-model:value="rangeStart" type="date" size="small" :is-date-disabled="disableStartDate" />
          <span>{{ txt.rangeEnd }}</span>
          <n-date-picker v-model:value="rangeEnd" type="date" size="small" :is-date-disabled="disableEndDate" />
          <n-button size="small" type="primary" :loading="rangeLoading" @click="refreshRange">
            {{ txt.rangeQuery }}
          </n-button>
        </n-space>
      </n-card>

      <!-- 旭日图：总共时间 → 关机/开机 → 空闲/活跃 → 各应用 -->
      <n-card :title="txt.rangeSunTitle" style="margin-top: 8px;">
        <div ref="sunRef" style="width: 100%; height: 480px;"></div>
        <!-- 旭日图层级导航 -->
        <n-breadcrumb style="margin-top: 8px;">
          <n-breadcrumb-item v-for="(item, i) in sunPathView" :key="item.id">
            <a v-if="i < sunPathView.length - 1" style="cursor: pointer;" @click="drillTo(item.id)">{{ item.name }}</a>
            <span v-else>{{ item.name }}</span>
          </n-breadcrumb-item>
        </n-breadcrumb>
        <div v-if="!rangeStats.totalMs" style="color: #888; text-align: center; padding: 10px 0;">
          {{ txt.rangeEmpty }}
        </div>
      </n-card>

      <!-- 各应用占比表格 -->
      <n-card :title="txt.rangeAppTitle" style="margin-top: 8px;">
        <div style="margin-bottom: 8px;">
          <n-button size="small" type="primary" secondary :disabled="rangeApps.length === 0" @click="exportRangeApps">
            {{ contentText.intro213 }}
          </n-button>
        </div>
        <n-data-table :columns="rangeColumns" :data="rangeApps" size="small" :pagination="false" :bordered="false" />
      </n-card>
    </div>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, ref, onMounted, onUnmounted, computed, watch, nextTick, h } from 'vue';
import { NCard, NSpace, NButton, NDatePicker, NInputNumber, NTag, NCollapse, NCollapseItem, NDataTable, NSelect, NTooltip, NBreadcrumb, NBreadcrumbItem, NAnchor, NAnchorLink, useMessage, useDialog } from 'naive-ui';
// 按需引入 ECharts，仅打包实际用到的图表与组件，显著减小产物体积
import * as echarts from 'echarts/core';
import type { EChartsType } from 'echarts/core';
import { CustomChart, SunburstChart } from 'echarts/charts';
import { GridComponent, TooltipComponent, DataZoomComponent, MarkLineComponent, MarkAreaComponent } from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';
import dayjs from 'dayjs';
import 'dayjs/locale/zh-cn';
import 'dayjs/locale/en';
import { ajax, appPath2Name, getDbs, setDbSel, setLangContent, exportToText } from '@/common.ts';
import { useAustinStore } from '@/App.vue';
import content from '@/content.js';

echarts.use([
  CustomChart,
  SunburstChart,
  GridComponent,
  TooltipComponent,
  DataZoomComponent,
  MarkLineComponent,
  MarkAreaComponent,
  CanvasRenderer,
]);

// 中英文文案
const i18n = {
  'zh-CN': {
    today: '今日',
    idleLabel: '空闲阈值',
    idleUnit: '分钟',
    runTag: '运行',
    activeTag: '活跃',
    idleTag: '空闲',
    offTag: '关机',
    timelineTitle: '活动时间轴/应用程序轴',
    tableApp: '应用',
    tablePath: '路径',
    tableStart: '开始',
    tableEnd: '结束',
    tableDuration: '时长',
    tablePercent: '占比',
    activeBadge: '活跃',
    noAppData: '该时间段无 App 活动数据',
    noActive: '当天无活跃操作记录（请确认客户端是否运行）',
    percent: '占比',
    timelineBadgeDuration: '时长',
    durH: '小时',
    durM: '分',
    durS: '秒',
    deleteBtn: '删除',
    confirmTitle: '确认删除',
    confirmMsg: '确定要删除 {date} 的活动时间线数据吗？此操作不可恢复。',
    delSuccess: '删除成功，已删除 {n} 条记录',
    delFail: '删除失败：{msg}',
    todayForbid: '当天数据不允许删除',
    nowLabel: '现在',
    mergedView: '全部活跃汇总',
    activeSegmentsTitle: '各活跃节点明细',
    timelineBadgeOff: '关机',
    timelineBadgeBoot: '启动',
    timelineBadgeActive: '活跃',
    timelineBadgeIdle: '空闲',
    timelineBadgeShutdown: '关闭',
    timelineEvtInput: '用户操作',
    timelineEvtPreventSleep: '阻止休眠',
    navDay: '按天查看',
    navRange: '时间段统计',
    rangeTitle: '时间段统计',
    rangeStart: '开始',
    rangeEnd: '结束',
    rangeQuery: '查询',
    rangeSunTitle: '时间分布',
    rangeAppTitle: '各应用占比',
    totalTime: '总共时间',
    totalOff: '总关机时间',
    totalRun: '总开机时间',
    idleTime: '空闲时间',
    activeTime: '活跃时间',
    rangeEmpty: '所选时间段内没有统计数据',
    rangeFail: '统计失败：',
  },
  'en-US': {
    today: 'Today',
    idleLabel: 'idle threshold ',
    idleUnit: 'min',
    runTag: 'Run',
    activeTag: 'Active',
    idleTag: 'Idle',
    offTag: 'Off',
    timelineTitle: 'Activity Timeline/App Timeline',
    tableApp: 'App',
    tablePath: 'Path',
    tableStart: 'Start',
    tableEnd: 'End',
    tableDuration: 'Duration',
    tablePercent: '%',
    activeBadge: 'ACTIVE',
    noAppData: 'No app activity in this segment',
    noActive: 'No active records today (is the client running?)',
    percent: '%',
    timelineBadgeDuration: 'Duration',
    durH: 'h',
    durM: 'm',
    durS: 's',
    deleteBtn: 'Delete',
    confirmTitle: 'Confirm delete',
    confirmMsg: 'Delete timeline data for {date}? This cannot be undone.',
    delSuccess: 'Deleted successfully, {n} records removed',
    delFail: 'Delete failed: {msg}',
    todayForbid: 'Today data cannot be deleted',
    nowLabel: 'Now',
    mergedView: 'All Active Summary',
    activeSegmentsTitle: 'Per Active Segment Details',
    timelineBadgeOff: 'Off',
    timelineBadgeBoot: 'Boot',
    timelineBadgeActive: 'Active',
    timelineBadgeIdle: 'Idle',
    timelineBadgeShutdown: 'Shutdown',
    timelineEvtInput: 'User Input',
    timelineEvtPreventSleep: 'Prevent Sleep',
    navDay: 'By Day',
    navRange: 'Range Stats',
    rangeTitle: 'Range Statistics',
    rangeStart: 'Start',
    rangeEnd: 'End',
    rangeQuery: 'Query',
    rangeSunTitle: 'Time Distribution',
    rangeAppTitle: 'App Share',
    totalTime: 'Total Time',
    totalOff: 'Shutdown Time',
    totalRun: 'Uptime',
    idleTime: 'Idle Time',
    activeTime: 'Active Time',
    rangeEmpty: 'No data in the selected range',
    rangeFail: 'Statistics failed: ',
  },
};

function dayjsToLang(lang: string) {
  return lang === 'zh-CN' ? 'zh-cn' : 'en';
}

// 10 种有区分度的颜色
const appColorPalette = ['#5470c6', '#91cc75', '#fac858', '#ee6666', '#73c0de', '#3ba272', '#fc8452', '#9a60b4', '#ea7ccc', '#ff9f40'];

export default defineComponent({
  name: 'Timeline',
  components: { NCard, NSpace, NButton, NDatePicker, NInputNumber, NTag, NCollapse, NCollapseItem, NDataTable, NSelect, NAnchor, NAnchorLink, NBreadcrumb, NBreadcrumbItem },
  setup() {
    const store = useAustinStore();
    const message = useMessage();
    const myDialog = useDialog();
    dayjs.locale(dayjsToLang(store.lang || 'zh-CN'));
    watch(() => store.lang, (l) => { dayjs.locale(dayjsToLang(l || 'zh-CN')); });
    const lang = computed(() => store.lang || 'zh-CN');
    const txt = computed(() => i18n[lang.value as keyof typeof i18n] || i18n['zh-CN']);
    // 复用 content.js 的多语言文本（数据源相关 intro209/intro210，避免本地 i18n 重复定义）
    const contentText = computed(() => { setLangContent(content[lang.value]); return content[lang.value]; });

    const chartRef = ref<HTMLElement | null>(null);
    let chart: EChartsType | null = null;

    // 红线旁标签位置（DOM snap，不参与动画避免闪烁）
    const nowLabelPos = ref<{ x: number; y: number } | null>(null);
    const nowLabelText = ref<string>('');

    // === 状态 ===
    const curDate = ref<number>(Date.now());
    // 有 timeline 数据的所有日期：选择器中无数据的日期置灰禁用
    const timelineDates = ref<string[]>([]);
    const idleMinutes = ref<number>(3);
    const timeline = ref<any[]>([]);
    const appSegments = ref<any[]>([]);
    const selectedActiveIdx = ref<number>(-1);
    // 应用轴过滤：点击某个 App 条目后只显示该 App，再次点击恢复显示全部
    const selectedAppPath = ref<string>('');
    const expandedNames = ref<string[]>(['merged-summary']);
    // 当前缩放窗口（x 轴百分比 0~100），刷新/轮询时保持不变
    let lastZoom = { start: 0, end: 100 };
    // 数据源（单选，默认本地 ''；其余为 dbs/ 下的备份库名，不做多源合并）
    const selectedDb = ref<string>('');
    const dbsOption = ref<any[]>([]);
    // 下拉选项 hover 显示完整名称（名字超长时截断，悬停查看全称，与其他模块一致）
    const renderDbOption = ({ node, option }: any) =>
      h(NTooltip, { trigger: 'hover', showDelay: 300 }, { trigger: () => node, default: () => option.label });

    // === 计算属性 ===
    const defaultDate = computed(() => Date.now());
    const dateStr = computed(() => dayjs(curDate.value).format('YYYY-MM-DD'));
    const dateLabel = computed(() => dayjs(curDate.value).format('YYYY-MM-DD dddd'));
    const isToday = computed(() => dateStr.value === dayjs().format('YYYY-MM-DD'));
    const timelineTitle = computed(() => `${dateStr.value} · ${txt.value.timelineTitle}`);
    const activeSegments = computed(() => timeline.value.filter(s => s.type === 'active'));

    // 主状态轴 140px，App 轴 2/3 × 140 ≈ 93px，加 grid padding + xAxis 文字 + 缩放滑块
    const chartTotalHeight = computed(() => {
      const stateH = 140;
      const appH = Math.round(stateH * 2 / 3);
      return stateH + appH + 70 + 28; // 70 = grid top(6) + bottom(30) + 两行间距；28 = 缩放滑块区
    });

    const runTotalMs = computed(() => timeline.value.filter(s => ['active', 'idle', 'boot', 'shutdown'].includes(s.type)).reduce((a, s) => a + (s.duration || 0), 0));
    const activeTotalMs = computed(() => timeline.value.filter(s => s.type === 'active').reduce((a, s) => a + (s.duration || 0), 0));
    const idleTotalMs = computed(() => timeline.value.filter(s => s.type === 'idle').reduce((a, s) => a + (s.duration || 0), 0));
    const offTotalMs = computed(() => timeline.value.filter(s => s.type === 'off').reduce((a, s) => a + (s.duration || 0), 0));

    // 全天 App → 颜色映射（图表和表格共用，相同 App 固定同色）
    const allAppColorMap = computed(() => {
      const dur: Record<string, number> = {};
      appSegments.value.forEach(s => { dur[s.appPath] = (dur[s.appPath] || 0) + (s.duration || 0); });
      const keys = Object.keys(dur).sort((a, b) => dur[b] - dur[a]);
      const map: Record<string, string> = {};
      keys.forEach((p, i) => { map[p] = appColorPalette[i % appColorPalette.length]; });
      return map;
    });

    // === 工具函数 ===
    function formatTime(ts: number) {
      if (ts == null) return '-';
      return dayjs(ts).format('HH:mm:ss');
    }
    function formatDuration(ms: number) {
      const t = txt.value;
      const totalSec = Math.floor(ms / 1000);
      const h = Math.floor(totalSec / 3600);
      const m = Math.floor((totalSec % 3600) / 60);
      const s = totalSec % 60;
      if (h > 0) return `${h}${t.durH} ${m}${t.durM} ${s}${t.durS}`;
      if (m > 0) return `${m}${t.durM} ${s}${t.durS}`;
      return `${s}${t.durS}`;
    }
    function shiftDate(dir: number) {
      if (dir === 0) curDate.value = Date.now();
      else curDate.value = dayjs(curDate.value).add(dir, 'day').valueOf();
    }

    // 拉取所有有 timeline 数据的日期（无数据的日期在选择器中禁用）
    async function loadTimelineDates() {
      try {
        const r: any = await ajax('timelineDates', { db: selectedDb.value });
        timelineDates.value = Array.isArray(r) ? r : [];
      } catch (e) {
        console.error('timelineDates error', e);
        timelineDates.value = [];
      }
    }
    // 日期选择器：没有 timeline 数据的日期禁用
    function disableDay(ts: number) {
      return !timelineDates.value.includes(dayjs(ts).format('YYYY-MM-DD'));
    }

    const typeColor: Record<string, string | string[]> = {
      off: '#4a4a4a',
      boot: '#18a058',
      active: ['#18a058', '#2fc25b', '#32c397', '#73d13d'],
      idle: '#6a5acd',
      shutdown: '#9d9d9d',
    };

    // === 合并图：上半状态轴 + 下半 App 轴 ===
    function renderChart() {
      if (!chartRef.value) return;
      if (!chart) chart = echarts.init(chartRef.value, store.myTheme === 'dark' ? 'dark' : undefined);

      const dayStart = dayjs(curDate.value).startOf('day').valueOf();
      const dayEnd = dayjs(curDate.value).endOf('day').valueOf();
      const daySpan = dayEnd - dayStart;

      // 未来时间段边界
      const nowPct = Math.min(((Date.now() - dayStart) / daySpan) * 100, 100);

      // 计算红线标签的 DOM 像素位置（snap，不参与 ECharts 动画避免闪烁）
      if (isToday.value && chartRef.value) {
        const chartW = chartRef.value.clientWidth;
        const gridLeft = 34, gridRight = 34, gridTop = 6;
        const plotW = chartW - gridLeft - gridRight;
        const nowX = gridLeft + (plotW * nowPct / 100);
        nowLabelPos.value = { x: nowX + 4, y: gridTop + 2 };
        nowLabelText.value = dayjs(dayStart + (daySpan * nowPct / 100)).format('HH:mm');
      } else {
        nowLabelPos.value = null;
        nowLabelText.value = '';
      }

      // === 主 timeline series（y: 0 ~ 0.4）===
      let activeIdx = 0;
      const rawSegs = timeline.value.map((seg) => {
        const left = ((seg.start - dayStart) / daySpan) * 100;
        const width = ((seg.end - seg.start) / daySpan) * 100;
        let color: string;
        if (seg.type === 'active') {
          const palette = typeColor.active as string[];
          color = palette[activeIdx % palette.length];
          activeIdx++;
        } else {
          color = typeColor[seg.type] as string || '#888';
        }
        const curActiveIdx = seg.type === 'active' ? activeIdx - 1 : -1;
        return { left, width, color, seg, curActiveIdx };
      });
      const segColors = rawSegs.map(d => d.color);
      const segTypes = rawSegs.map(d => d.seg.type);
      const segAIdx = rawSegs.map(d => d.curActiveIdx);
      const segData = rawSegs.map(d => ({ value: [d.left, 0, d.width, 100] }));

      // === App timeline series（y: 0.55 ~ 1.0）===
      // 过滤：选中活跃段时只显示该段内的 App，否则显示全天
      let filteredApps = appSegments.value;
      let focusRange: { start: number; end: number } | null = null;
      if (selectedActiveIdx.value >= 0 && activeSegments.value[selectedActiveIdx.value]) {
        const seg = activeSegments.value[selectedActiveIdx.value];
        filteredApps = appSegments.value.filter(s => s.start >= seg.start && s.end <= seg.end);
        focusRange = {
          start: ((seg.start - dayStart) / daySpan) * 100,
          end: ((seg.end - dayStart) / daySpan) * 100,
        };
      }
      // 缩放窗口：选中活跃段时定位到该段，否则沿用用户当前的缩放状态
      const zoomRange = focusRange ?? { start: lastZoom.start, end: lastZoom.end };
      // 应用轴过滤：选中某个 App 后隐藏其他 App 的条目，再次点击同一 App 恢复全部。
      // 此时取全天该 App 的条目（不受活跃段范围限制），保证左右滚动时其他活跃段中的同一 App 正常显示。
      if (selectedAppPath.value) {
        filteredApps = appSegments.value.filter(s => s.appPath === selectedAppPath.value);
      }
      // App 颜色分配（10 种轮流，相同 App 固定同色 — 用全天 computed map）
      const appColorMap = allAppColorMap.value;

      const rawApps = filteredApps.map(seg => {
        const left = ((seg.start - dayStart) / daySpan) * 100;
        const width = ((seg.end - seg.start) / daySpan) * 100;
        return { left, width, color: appColorMap[seg.appPath] || '#888', seg };
      });
      const appColors = rawApps.map(r => r.color);
      const appData = rawApps.map(r => ({ value: [r.left, 0, r.width, 100] }));

      const option: any = {
        animationDuration: 3000,
        animationDurationUpdate: 3000,
        animationEasingUpdate: 'linear',
        grid: { top: 6, bottom: 32, left: 34, right: 34, height: '80%' },
        tooltip: {
          trigger: 'item',
          formatter: (params: any) => {
            const idx = params.dataIndex ?? 0;
            if (params.seriesIndex === 0) {
              const seg = rawSegs[idx]?.seg;
              if (!seg) return '';
              const typeKeyMap: Record<string, keyof typeof txt.value> = {
                off: 'timelineBadgeOff', boot: 'timelineBadgeBoot',
                active: 'timelineBadgeActive', idle: 'timelineBadgeIdle',
                shutdown: 'timelineBadgeShutdown',
              };
              const typeLabel = txt.value[typeKeyMap[seg.type]] || seg.type;
              return `<b>${typeLabel}</b><br/>
                ${formatTime(seg.start)} — ${formatTime(seg.end)}<br/>
                ${txt.value.timelineBadgeDuration}：${formatDuration(seg.duration)}`;
            } else if (params.seriesIndex === 1) {
              const s = rawApps[idx]?.seg;
              if (!s) return '';
              const appName = appPath2Name(s.appPath, store.data?.dataSetting?.appNameList ?? '{}');
              const evtLabel = s.evt === 'prevent_sleep' ? txt.value.timelineEvtPreventSleep : txt.value.timelineEvtInput;
              const evtColor = s.evt === 'prevent_sleep' ? '#faad14' : '#18a058';
              return `<b>${appName}</b><br/>
                <span style="color:#999;font-size:11px">${s.appPath}</span><br/>
                <span style="color:${evtColor}">● ${evtLabel}</span><br/>
                ${formatTime(s.start)} — ${formatTime(s.end)}<br/>
                ${txt.value.timelineBadgeDuration}：${formatDuration(s.duration)}`;
            }
            return '';
          },
        },
        xAxis: {
          type: 'value',
          min: 0,
          max: 100,
          axisLabel: {
            formatter: (pct: number) => {
              const ts = dayStart + (daySpan * pct / 100);
              return dayjs(ts).format('HH:mm');
            },
            margin: 6,
            fontSize: 11,
          },
          axisTick: { show: true, length: 3 },
          axisLine: { show: false },
          splitLine: {
            show: true,
            interval: 0,
            lineStyle: {
              type: 'dashed',
              color: store.myTheme === 'dark' ? 'rgba(255,255,255,0.28)' : 'rgba(0,0,0,0.20)',
              width: 1,
            },
          },
        },
        dataZoom: [
          // 滚轮 / 双指缩放，拖拽平移
          {
            type: 'inside',
            xAxisIndex: 0,
            start: zoomRange.start,
            end: zoomRange.end,
            filterMode: 'none',
            zoomOnMouseWheel: true,
            moveOnMouseMove: true,
            moveOnMouseWheel: false,
          },
          // 底部缩放滚动条
          {
            type: 'slider',
            xAxisIndex: 0,
            start: zoomRange.start,
            end: zoomRange.end,
            filterMode: 'none',
            height: 16,
            bottom: 2,
            showDetail: false,
            brushSelect: false,
            showDataShadow: false,
            labelFormatter: (v: number) => dayjs(dayStart + (daySpan * v / 100)).format('HH:mm'),
          },
        ],
        yAxis: {
          type: 'value',
          min: 0,
          max: 1,
          show: false,
          axisLabel: { show: false },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { show: false },
        },
        series: [
          // Series 0 — 状态块（上方 0.55~1.0，y=1 是顶部）
          {
            type: 'custom',
            renderItem: (params: any, api: any) => {
              if (!params || !api) return null;
              const idx = params.dataIndex ?? 0;
              const leftPct = api.value(0);
              const widthPct = api.value(2);
              const [x0, topY] = api.coord([leftPct, 1.0]);
              const [x1, botY] = api.coord([leftPct + widthPct, 0.55]);
              const color = segColors[idx] || '#888';
              const segType = segTypes[idx];
              const aIdx = segAIdx[idx];
              const isSelected = aIdx === selectedActiveIdx.value && segType === 'active';
              let opacity = 1;
              if (selectedActiveIdx.value >= 0 && !isSelected && segType === 'active') opacity = 0.4;
              return {
                type: 'rect',
                shape: { x: x0, y: topY, width: Math.max(x1 - x0, 1), height: Math.max(botY - topY, 1) },
                style: {
                  fill: color, opacity,
                  stroke: isSelected ? '#fff' : null,
                  lineWidth: isSelected ? 2 : 0,
                },
              };
            },
            encode: { x: [0, 2], y: 1 },
            data: segData,
            name: 'state',
            // 未来时间段灰色半透明覆盖 + now 红色竖线
            ...(isToday.value ? {
              markArea: {
                silent: true,
                z: 100,
                itemStyle: {
                  color: 'rgba(180,180,180,0.14)',
                  borderColor: 'rgba(130,130,130,0.45)',
                  borderWidth: 1,
                  borderType: 'dashed',
                },
                data: [[
                  { xAxis: nowPct },
                  { xAxis: 100, yAxis: 1 },
                ]],
              },
              markLine: {
                silent: true,
                symbol: 'none',
                z: 90,
                lineStyle: {
                  type: 'solid',
                  color: '#ff4d4f',
                  width: 1.5,
                },label: {
                  formatter: () => `${nowPct.toFixed(2)}%`,
                  color: '#ff4d4f',
                  fontSize: 11,
                  // position: 'insideEndTop',
                },
                data: [{ xAxis: nowPct }],
              },
            } : {}),
          },
          // Series 1 — App 块（下方 0~0.42）
          {
            type: 'custom',
            renderItem: (params: any, api: any) => {
              if (!params || !api) return null;
              const idx = params.dataIndex ?? 0;
              const leftPct = api.value(0);
              const widthPct = api.value(2);
              const [x0] = api.coord([leftPct, 0]);
              const [x1, topY] = api.coord([leftPct + widthPct, 0.42]);
              const [, botY] = api.coord([0, 0]);
              const color = appColors[idx] || '#888';
              // 同一 App 的 input / prevent_sleep 保持完全相同的颜色，
              // 仅在 prevent_sleep 段左侧画一条主题色分隔线加以区分
              const isPreventSleep = rawApps[idx]?.seg?.evt === 'prevent_sleep';
              const barStart = x0 + 1;
              const barEnd = x1 - 1;
              const rect: any = {
                type: 'rect',
                shape: {
                  x: barStart,
                  y: topY + 1,
                  width: Math.max(barEnd - barStart, 1),
                  height: Math.max(botY - topY - 2, 1),
                  r: 2,
                },
                style: { fill: color, opacity: 0.92 },
              };
              if (!isPreventSleep) return rect;
              return {
                type: 'group',
                children: [
                  rect,
                  {
                    type: 'line',
                    silent: true,
                    shape: {
                      x1: barStart + 0.5,
                      y1: topY + 2,
                      x2: barStart + 0.5,
                      y2: botY - 2,
                    },
                    style: {
                      stroke: store.myTheme === 'dark' ? 'rgba(0,0,0,0.6)' : 'rgba(255,255,255,0.95)',
                      lineWidth: 1,
                    },
                  },
                ],
              };
            },
            encode: { x: [0, 2], y: 1 },
            data: appData,
            name: 'apps',
          },
        ],
      };

      chart.setOption(option, true);

      // 记录用户缩放窗口，刷新时复用（定位活跃段期间由联动逻辑接管）
      chart.off('datazoom');
      chart.on('datazoom', (e: any) => {
        if (selectedActiveIdx.value >= 0) return;
        const b = e?.batch?.[0] ?? e;
        if (b && typeof b.start === 'number' && typeof b.end === 'number') {
          lastZoom = { start: b.start, end: b.end };
          return;
        }
        const opt: any = chart?.getOption?.();
        const dz = opt?.dataZoom?.[0];
        if (dz && typeof dz.start === 'number' && typeof dz.end === 'number') {
          lastZoom = { start: dz.start, end: dz.end };
        }
      });

      // 点击联动 — 点状态块
      chart.off('click');
      chart.on('click', (params: any) => {
        const seriesIdx = params.seriesIndex;
        const idx = params.dataIndex;
        if (seriesIdx === 0) {
          const d = rawSegs[idx];
          if (!d) return;
          if (d.seg.type === 'active') {
            // 再次点击同一活跃段 → 折叠
            if (d.curActiveIdx === selectedActiveIdx.value) unfocusActiveSegment();
            else focusActiveSegment(d.curActiveIdx);
          } else {
            // 点击非活跃段 → 折叠
            if (selectedActiveIdx.value >= 0) unfocusActiveSegment();
          }
        } else if (seriesIdx === 1) {
          // 点 App 条目 → 只显示该 App（隐藏其他 App）；再次点同一 App → 恢复显示全部
          const appSeg = rawApps[idx]?.seg;
          if (!appSeg) return;
          selectedAppPath.value = selectedAppPath.value === appSeg.appPath ? '' : appSeg.appPath;
          nextTick(() => renderChart());
        }
      });
    }

    function focusActiveSegment(idx: number) {
      if (idx < 0) { unfocusActiveSegment(); return; }
      selectedActiveIdx.value = idx;
      expandedNames.value = ['active-' + idx];
      nextTick(() => { renderChart(); chart?.resize(); });
    }
    function unfocusActiveSegment() {
      if (selectedActiveIdx.value < 0) return;
      selectedActiveIdx.value = -1;
      expandedNames.value = activeSegments.value.length > 0 ? ['merged-summary'] : [];
      lastZoom = { start: 0, end: 100 };
      nextTick(() => { renderChart(); chart?.resize(); });
    }

    async function refresh() {
      if (refreshing) return;
      refreshing = true;
      const date = dateStr.value;
      const idleMs = Math.round(idleMinutes.value * 60_000);
      try {
        const [tl, apps] = await Promise.all([
          ajax('timeline', { date, idleThresholdMs: idleMs, db: selectedDb.value }),
          ajax('appSegments', { date, idleThresholdMs: idleMs, db: selectedDb.value }),
        ]);
        timeline.value = Array.isArray(tl) ? tl : [];
        appSegments.value = Array.isArray(apps) ? apps : [];
        if (selectedActiveIdx.value >= activeSegments.value.length) selectedActiveIdx.value = -1;
        renderChart();
      } catch (e) {
        console.error('timeline refresh error', e);
        timeline.value = [];
        appSegments.value = [];
        renderChart();
      } finally { refreshing = false; }
    }

    function onDbChange(v: string) {
      setDbSel(v);
      selectedAppPath.value = '';
      refresh();
      refreshRange();
      loadTimelineDates();
    }

    function deleteData() {
      if (isToday.value) { message.warning(txt.value.todayForbid); return; }
      const t = txt.value;
      myDialog.warning({
        title: t.confirmTitle,
        content: t.confirmMsg.replace('{date}', dateStr.value),
        positiveText: t.deleteBtn,
        positiveButtonProps: { type: 'error' },
        maskClosable: false,
        onPositiveClick: async () => {
          try {
            const r = await ajax('deleteTimeline', { date: dateStr.value, db: selectedDb.value });
            if (r && r.ok) { message.success(t.delSuccess.replace('{n}', String(r.deleted ?? 0))); await refresh(); loadTimelineDates(); }
            else message.error(t.delFail.replace('{msg}', (r && r.msg) || 'unknown'));
          } catch (e: any) { message.error(t.delFail.replace('{msg}', e?.message || 'error')); }
        },
      });
    }

    // 全部活跃汇总：合并所有 active 段的 app 数据（按 appPath 聚合）
    const allActiveApps = computed(() => {
      if (activeSegments.value.length === 0) return [];
      const segs = appSegments.value.filter(a =>
        activeSegments.value.some(seg => a.start >= seg.start && a.end <= seg.end)
      );
      if (segs.length === 0) return [];
      const agg: Record<string, { dur: number; start: number; end: number }> = {};
      segs.forEach(s => {
        const a = agg[s.appPath] || (agg[s.appPath] = { dur: 0, start: s.start, end: s.end });
        a.dur += s.duration || 0;
        if (s.start < a.start) a.start = s.start;
        if (s.end > a.end) a.end = s.end;
      });
      const total = Object.values(agg).reduce((a, b) => a + b.dur, 0);
      const toHMS = (ts: number) => {
        const d = new Date(ts);
        const pad = (n: number) => String(n).padStart(2, '0');
        return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
      };
      return Object.entries(agg)
        .map(([path, v]) => ({
          appPath: path,
          appName: appPath2Name(path, store.data?.dataSetting?.appNameList ?? '{}'),
          color: allAppColorMap.value[path] || '#888',
          duration: v.dur,
          durationText: formatDuration(v.dur),
          startTime: toHMS(v.start),
          endTime: toHMS(v.end),
          percent: total > 0 ? ((v.dur / total) * 100).toFixed(1) + '%' : '-',
        }))
        .sort((a, b) => b.duration - a.duration);
    });

    function getSegmentApps(seg: any) {
      const segs = appSegments.value.filter(a => a.start >= seg.start && a.end <= seg.end);
      if (segs.length === 0) return [];
      const agg: Record<string, { dur: number; start: number; end: number }> = {};
      segs.forEach(s => {
        const a = agg[s.appPath] || (agg[s.appPath] = { dur: 0, start: s.start, end: s.end });
        a.dur += s.duration || 0;
        if (s.start < a.start) a.start = s.start;
        if (s.end > a.end) a.end = s.end;
      });
      const total = Object.values(agg).reduce((a, b) => a + b.dur, 0);
      const toHMS = (ts: number) => {
        const d = new Date(ts);
        const pad = (n: number) => String(n).padStart(2, '0');
        return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
      };
      return Object.entries(agg)
        .map(([path, v]) => ({
          appPath: path,
          appName: appPath2Name(path, store.data?.dataSetting?.appNameList ?? '{}'),
          color: allAppColorMap.value[path] || '#888',
          duration: v.dur,
          durationText: formatDuration(v.dur),
          startTime: toHMS(v.start),
          endTime: toHMS(v.end),
          percent: total > 0 ? ((v.dur / total) * 100).toFixed(1) + '%' : '-',
        }))
        .sort((a, b) => b.duration - a.duration);
    }

    const appColumns = computed<any>(() => [
      {
        title: txt.value.tableApp,
        key: 'appName',
        width: 200,
        sorter: (a: any, b: any) => a.appName.localeCompare(b.appName),
        render: (row: any) => {
          const color = row.color || '#888';
          return h('span', { style: 'display:inline-flex;align-items:center;gap:6px' }, [
            h('span', { style: 'width:10px;height:10px;background:' + color + ';border-radius:2px;flex-shrink:0' }),
            row.appName,
          ]);
        },
      },
      { title: txt.value.tablePath, key: 'appPath', ellipsis: { tooltip: true }, sorter: (a: any, b: any) => a.appPath.localeCompare(b.appPath) },
      { title: txt.value.tableStart, key: 'startTime', width: 80, sorter: (a: any, b: any) => a.startTime.localeCompare(b.startTime) },
      { title: txt.value.tableEnd, key: 'endTime', width: 80, sorter: (a: any, b: any) => a.endTime.localeCompare(b.endTime) },
      { title: txt.value.tableDuration, key: 'durationText', width: 140, sorter: (a: any, b: any) => a.duration - b.duration },
      { title: txt.value.tablePercent, key: 'percent', width: 80, sorter: (a: any, b: any) => parseFloat(a.percent) - parseFloat(b.percent) },
    ]);

    // 导出表格为 txt（制表符分隔），文件名带上日期与时间段便于区分
    function exportMerged() {
      if (allActiveApps.value.length === 0) return;
      exportToText(appColumns.value, allActiveApps.value,
        `Timeline_${dateStr.value}_${txt.value.mergedView}.txt`);
    }
    function exportSegment(seg: any) {
      const rows = getSegmentApps(seg);
      if (rows.length === 0) return;
      const range = `${dayjs(seg.start).format('HHmmss')}-${dayjs(seg.end).format('HHmmss')}`;
      exportToText(appColumns.value, rows, `Timeline_${dateStr.value}_${range}.txt`);
    }

    // =============== 时间段统计（后端聚合） ===============
    const sunRef = ref<HTMLElement | null>(null);
    let sunChart: EChartsType | null = null;
    const rangeStart = ref<number>(dayjs().subtract(6, 'day').startOf('day').valueOf());
    const rangeEnd = ref<number>(Date.now());
    const rangeLoading = ref(false);
    const emptyRange = () => ({ totalMs: 0, offMs: 0, runMs: 0, idleMs: 0, activeMs: 0, appTotalMs: 0, apps: [] as any[] });
    const rangeStats = ref<any>(emptyRange());
    // 旭日图当前钻取路径（节点 id），用于下方层级导航
    const sunPath = ref<string[]>(['total']);
    // 已加载的应用逐日使用时长（appPath → [{date, duration}]），点击应用后按日期展开
    const appDaily = ref<Record<string, { date: string; duration: number }[]>>({});
    // 已加载的空闲逐日时长（点击空闲时间后按日期展开）
    const idleDaily = ref<{ date: string; duration: number }[]>([]);
    // 正在拉取逐日数据的节点（防止重复点击并发请求）
    const dailyLoadingPath = ref<string>('');
    let rangeRefreshing = false;

    // 日期选择限制：不能选择未来日期，结束日期不能早于开始日期
    const disableStartDate = (ts: number) => ts > Date.now() || ts > (rangeEnd.value ?? Date.now());
    const disableEndDate = (ts: number) => ts > Date.now() || ts < (rangeStart.value ?? 0);

    const rangeApps = computed<any[]>(() => {
      const list = (rangeStats.value.apps || []) as any[];
      return list.map((a, i) => ({
        appPath: a.appPath,
        appName: appPath2Name(a.appPath, store.data?.dataSetting?.appNameList ?? '{}'),
        color: appColorPalette[i % appColorPalette.length],
        duration: a.duration || 0,
        durationText: formatDuration(a.duration || 0),
        percent: a.percent ?? 0,
        percentText: (a.percent ?? 0).toFixed(1) + '%',
      }));
    });

    const rangeColumns = computed<any>(() => [
      {
        title: txt.value.tableApp,
        key: 'appName',
        width: 220,
        sorter: (a: any, b: any) => a.appName.localeCompare(b.appName),
        render: (row: any) => h('span', { style: 'display:inline-flex;align-items:center;gap:6px' }, [
          h('span', { style: 'width:10px;height:10px;background:' + (row.color || '#888') + ';border-radius:2px;flex-shrink:0' }),
          row.appName,
        ]),
      },
      { title: txt.value.tablePath, key: 'appPath', ellipsis: { tooltip: true }, sorter: (a: any, b: any) => a.appPath.localeCompare(b.appPath) },
      { title: txt.value.tableDuration, key: 'durationText', width: 160, sorter: (a: any, b: any) => a.duration - b.duration },
      { title: txt.value.tablePercent, key: 'percentText', width: 100, sorter: (a: any, b: any) => a.percent - b.percent },
    ]);

    // 旭日图数据：总共时间 → 关机/开机 → 空闲/活跃 → 各应用 →（展开后）各日期
    const rangeTree = computed<any>(() => {
      const s = rangeStats.value;
      const appNodes = rangeApps.value.map((a, i) => {
        const color = appColorPalette[i % appColorPalette.length];
        const daily = appDaily.value[a.appPath] || [];
        return {
          id: 'app-' + i,
          name: a.appName,
          value: a.duration,
          appPath: a.appPath,
          itemStyle: { color },
          // 已加载逐日数据的应用，挂上「各日期」子层，实现点击应用后按日期展开
          ...(daily.length > 0 ? {
            children: daily.map(d => ({
              id: 'day-' + i + '-' + d.date,
              name: d.date,
              value: d.duration,
              itemStyle: { color },
            })),
          } : {}),
        };
      });
      return {
        id: 'total',
        name: txt.value.totalTime,
        value: s.totalMs || 0,
        itemStyle: { color: store.myTheme === 'dark' ? '#4a4a4a' : '#bfbfbf' },
        children: [
          { id: 'off', name: txt.value.totalOff, value: s.offMs || 0, itemStyle: { color: '#8c8c8c' } },
          {
            id: 'run',
            name: txt.value.totalRun,
            value: s.runMs || 0,
            itemStyle: { color: '#5470c6' },
            children: [
              {
                id: 'idle',
                name: txt.value.idleTime,
                value: s.idleMs || 0,
                itemStyle: { color: '#6a5acd' },
                // 已加载逐日空闲数据的，挂上「各日期」子层，实现点击空闲时间后按日期展开
                ...(idleDaily.value.length > 0 ? {
                  children: idleDaily.value.map(d => ({
                    id: 'idle-day-' + d.date,
                    name: d.date,
                    value: d.duration,
                    itemStyle: { color: '#6a5acd' },
                  })),
                } : {}),
              },
              {
                id: 'active',
                name: txt.value.activeTime,
                value: s.activeMs || 0,
                itemStyle: { color: '#18a058' },
                children: appNodes,
              },
            ],
          },
        ],
      };
    });

    // 在旭日树中按 id 查找节点（含应用展开后的日期节点）
    function findNode(node: any, id: string): any {
      if (!node) return null;
      if (node.id === id) return node;
      for (const child of node.children || []) {
        const hit = findNode(child, id);
        if (hit) return hit;
      }
      return null;
    }

    // 节点 id → 从根到该节点的层级路径
    function findNodePath(node: any, id: string, trail: string[] = []): string[] | null {
      if (!node) return null;
      const cur = [...trail, node.id];
      if (node.id === id) return cur;
      for (const child of node.children || []) {
        const hit = findNodePath(child, id, cur);
        if (hit) return hit;
      }
      return null;
    }

    function sunNodeName(id: string) {
      return findNode(rangeTree.value, id)?.name ?? id;
    }
    const sunPathView = computed(() => sunPath.value.map(id => ({ id, name: sunNodeName(id) })));

    function renderSun() {
      if (!sunRef.value) return;
      if (!sunChart) sunChart = echarts.init(sunRef.value, store.myTheme === 'dark' ? 'dark' : undefined);
      // 是否有节点（应用 / 空闲）已展开逐日数据：决定环数与各环半径分配
      const hasDaily = Object.values(appDaily.value).some(v => (v || []).length > 0) || idleDaily.value.length > 0;
      const option: any = {
        tooltip: {
          trigger: 'item',
          formatter: (p: any) => {
            const val = p.value || 0;
            const info = p.treePathInfo || [];
            const parentVal = info.length > 1 ? (info[info.length - 2].value || 0) : val;
            const pct = parentVal > 0 ? ((val / parentVal) * 100).toFixed(1) + '%' : '-';
            return `<b>${p.name}</b><br/>${txt.value.timelineBadgeDuration}：${formatDuration(val)}<br/>${txt.value.percent}：${pct}`;
          },
        },
        series: [{
          type: 'sunburst',
          data: [rangeTree.value],
          radius: ['0%', '90%'],
          nodeClick: false,
          sort: (a: any, b: any) => (b.getValue?.() ?? 0) - (a.getValue?.() ?? 0),
          emphasis: { focus: 'ancestor' },
          itemStyle: {
            borderColor: store.myTheme === 'dark' ? '#1f1f1f' : '#fff',
            borderWidth: 1,
          },
          // 默认标签（应用层）：沿半径方向，放不下时截断
          label: {
            rotate: 'radial',
            fontSize: 11,
            minAngle: 10,
            overflow: 'truncate',
            formatter: (p: any) => p.name,
          },
          // 每层单独设置标签，避免内圈文字沿半径方向溢出互相叠压。
          // 注意 sunburst 的 levels[0] 对应内部虚拟根，真实数据从 levels[1] 开始。
          // 当有应用展开出「各日期」子层时，环数由 4 变 5，需重新分配半径以容纳新的最外圈。
          levels: hasDaily ? [
            // levels[0]：内部虚拟根（不可见），与第一层保持一致
            { r0: '0%', r: '10%', label: { show: false } },
            // 总共时间：环太窄，只靠 tooltip 展示名称与时长
            { r0: '0%', r: '10%', label: { show: false } },
            // 总关机时间 / 总开机时间
            {
              r0: '10%', r: '24%',
              label: {
                position: 'inside', rotate: 0, fontSize: 11,
                formatter: (p: any) => `${p.name}\n${formatDuration(p.value || 0)}`,
              },
            },
            // 空闲时间 / 活跃时间（角度过小的扇区隐藏标签，限制文字宽度防止溢出）
            {
              r0: '24%', r: '40%',
              label: {
                position: 'inside', rotate: 0, fontSize: 11, minAngle: 15,
                width: 90, overflow: 'truncate',
                formatter: (p: any) => `${p.name}\n${formatDuration(p.value || 0)}`,
              },
            },
            // 各应用
            {
              r0: '40%', r: '65%',
              label: {
                position: 'inside', rotate: 'radial', fontSize: 11, minAngle: 10,
                overflow: 'truncate', formatter: (p: any) => p.name,
              },
            },
            // 各日期（点击应用后展开）：标签显示 MM-DD，完整日期见 tooltip
            {
              r0: '65%', r: '90%',
              label: {
                position: 'inside', rotate: 'radial', fontSize: 10, minAngle: 8,
                overflow: 'truncate', formatter: (p: any) => String(p.name || '').slice(5),
              },
            },
          ] : [
            // levels[0]：内部虚拟根（不可见），与第一层保持一致
            {
              r0: '0%', r: '16%',
              label: { position: 'inside', rotate: 0, fontSize: 12, formatter: (p: any) => p.name },
            },
            // 总共时间（圆心只显示名称，避免文字撑出内圆与下一层重叠）
            {
              r0: '0%', r: '16%',
              label: { position: 'inside', rotate: 0, fontSize: 12, formatter: (p: any) => p.name },
            },
            // 总关机时间 / 总开机时间（水平居中，环内空间充足）
            {
              r0: '16%', r: '40%',
              label: {
                position: 'inside', rotate: 0, fontSize: 12,
                formatter: (p: any) => `${p.name}\n${formatDuration(p.value || 0)}`,
              },
            },
            // 空闲时间 / 活跃时间（角度过小的扇区隐藏标签，限制文字宽度防止溢出）
            {
              r0: '40%', r: '62%',
              label: {
                position: 'inside', rotate: 0, fontSize: 11, minAngle: 15,
                width: 110, overflow: 'truncate',
                formatter: (p: any) => `${p.name}\n${formatDuration(p.value || 0)}`,
              },
            },
            // 各应用（标签沿半径方向，放不下时截断）
            {
              r0: '62%', r: '90%',
              label: {
                position: 'inside', rotate: 'radial', fontSize: 11, minAngle: 10,
                overflow: 'truncate', formatter: (p: any) => p.name,
              },
            },
          ],
        }],
      };
      sunChart.setOption(option, true);
      sunChart.off('click');
      sunChart.on('click', (p: any) => {
        const data = p?.data;
        const id = data?.id;
        if (typeof id !== 'string') return;
        // 点击空闲时间：首次点击先按日期维度拉取空闲时长，再展开出「各日期」外环
        if (id === 'idle' && idleDaily.value.length === 0) {
          loadIdleDaily(id);
          return;
        }
        // 点击应用：首次点击先按日期维度拉取该应用使用时长，再展开出「各日期」外环
        if (id.startsWith('app-') && typeof data.appPath === 'string' && !appDaily.value[data.appPath]) {
          loadAppDaily(data.appPath, id);
          return;
        }
        drillTo(id);
      });
    }

    // 按当前选择的日期范围，拉取某个应用逐日的使用时长，并展开到该应用节点
    async function loadAppDaily(appPath: string, appId: string) {
      if (dailyLoadingPath.value) return;
      dailyLoadingPath.value = appPath;
      try {
        let s = dayjs(rangeStart.value).format('YYYY-MM-DD');
        let e = dayjs(rangeEnd.value).format('YYYY-MM-DD');
        if (s > e) { const t = s; s = e; e = t; }
        const r: any = await ajax('appDailyStats', {
          start: s, end: e,
          appPath,
          idleThresholdMs: Math.round(idleMinutes.value * 60_000),
          db: selectedDb.value,
        });
        if (r && r.ok === false) {
          message.error(txt.value.rangeFail + (r.msg || ''));
          return;
        }
        appDaily.value = { ...appDaily.value, [appPath]: Array.isArray(r?.days) ? r.days : [] };
        if (!appDaily.value[appPath].length) {
          message.warning(txt.value.rangeEmpty);
          return;
        }
        await nextTick();
        renderSun();
        const path = findNodePath(rangeTree.value, appId);
        if (path) sunPath.value = path;
        sunChart?.dispatchAction({ type: 'sunburstRootToNode', targetNodeId: appId });
      } catch (e: any) {
        console.error('appDailyStats error', e);
        message.error(txt.value.rangeFail + (e?.message || 'error'));
      } finally {
        dailyLoadingPath.value = '';
      }
    }

    // 按当前选择的日期范围，拉取逐日空闲时长，并展开到空闲时间节点
    async function loadIdleDaily(nodeId: string) {
      if (dailyLoadingPath.value) return;
      dailyLoadingPath.value = 'idle';
      try {
        let s = dayjs(rangeStart.value).format('YYYY-MM-DD');
        let e = dayjs(rangeEnd.value).format('YYYY-MM-DD');
        if (s > e) { const t = s; s = e; e = t; }
        const r: any = await ajax('idleDailyStats', {
          start: s, end: e,
          idleThresholdMs: Math.round(idleMinutes.value * 60_000),
          db: selectedDb.value,
        });
        if (r && r.ok === false) {
          message.error(txt.value.rangeFail + (r.msg || ''));
          return;
        }
        idleDaily.value = Array.isArray(r?.days) ? r.days : [];
        if (!idleDaily.value.length) {
          message.warning(txt.value.rangeEmpty);
          return;
        }
        await nextTick();
        renderSun();
        const path = findNodePath(rangeTree.value, nodeId);
        if (path) sunPath.value = path;
        sunChart?.dispatchAction({ type: 'sunburstRootToNode', targetNodeId: nodeId });
      } catch (e: any) {
        console.error('idleDailyStats error', e);
        message.error(txt.value.rangeFail + (e?.message || 'error'));
      } finally {
        dailyLoadingPath.value = '';
      }
    }

    // 钻取到指定层级，并同步下方层级导航
    function drillTo(id: string) {
      const path = findNodePath(rangeTree.value, id);
      if (!path) return;
      if (path.join('/') === sunPath.value.join('/')) return;
      sunPath.value = path;
      sunChart?.dispatchAction({ type: 'sunburstRootToNode', targetNodeId: id });
    }

    async function refreshRange() {
      if (rangeRefreshing) return;
      rangeRefreshing = true;
      rangeLoading.value = true;
      // 日期范围变化后，之前按日期展开的应用 / 空闲数据已失效，清空重来
      appDaily.value = {};
      idleDaily.value = [];
      try {
        let s = dayjs(rangeStart.value).format('YYYY-MM-DD');
        let e = dayjs(rangeEnd.value).format('YYYY-MM-DD');
        if (s > e) { const t = s; s = e; e = t; }
        const r = await ajax('rangeStats', {
          start: s, end: e,
          idleThresholdMs: Math.round(idleMinutes.value * 60_000),
          db: selectedDb.value,
        });
        if (r && r.ok === false) {
          message.error(txt.value.rangeFail + (r.msg || ''));
          rangeStats.value = emptyRange();
        } else {
          rangeStats.value = Object.assign(emptyRange(), r || {});
        }
        sunPath.value = ['total'];
        nextTick(() => { renderSun(); sunChart?.resize(); });
      } catch (e: any) {
        console.error('rangeStats refresh error', e);
        rangeStats.value = emptyRange();
        nextTick(() => renderSun());
      } finally {
        rangeRefreshing = false;
        rangeLoading.value = false;
      }
    }

    function exportRangeApps() {
      if (rangeApps.value.length === 0) return;
      const cols = [
        { title: txt.value.tableApp, key: 'appName' },
        { title: txt.value.tablePath, key: 'appPath' },
        { title: txt.value.tableDuration, key: 'durationText' },
        { title: txt.value.tablePercent, key: 'percentText' },
      ];
      exportToText(cols, rangeApps.value,
        `Timeline_${dayjs(rangeStart.value).format('YYYYMMDD')}-${dayjs(rangeEnd.value).format('YYYYMMDD')}_${txt.value.rangeAppTitle}.txt`);
    }

    let resizeObserver: ResizeObserver | null = null;
    let pollTimer: ReturnType<typeof setInterval> | null = null;
    let refreshing = false;
    const startPoll = () => {
      if (pollTimer) return;
      pollTimer = setInterval(() => { if (!refreshing && isToday.value) refresh(); }, 60_000);
    };
    const stopPoll = () => { if (pollTimer) { clearInterval(pollTimer); pollTimer = null; } };

    onMounted(() => {
      refresh();
      refreshRange();
      loadTimelineDates();
      // 异步加载可选数据源（默认本地 ''），单选，不做多源合并
      (async () => {
        try {
          const dbs: any[] = [{ label: contentText.value.intro210, value: '' }];
          await getDbs(dbs);
          dbsOption.value = dbs;
        } catch { }
      })();
      nextTick(() => {
        resizeObserver = new ResizeObserver(() => { chart?.resize(); sunChart?.resize(); });
        if (chartRef.value) resizeObserver.observe(chartRef.value);
        if (sunRef.value) resizeObserver.observe(sunRef.value);
      });
      if (isToday.value) startPoll();
    });
    onUnmounted(() => {
      stopPoll();
      resizeObserver?.disconnect();
      chart?.dispose();
      chart = null;
      sunChart?.dispose();
      sunChart = null;
    });
    watch(() => dateStr.value, () => {
      lastZoom = { start: 0, end: 100 };
      selectedAppPath.value = '';
      refresh(); selectedActiveIdx.value = -1;
      if (isToday.value) startPoll(); else stopPoll();
    });
    watch(idleMinutes, () => { refresh(); refreshRange(); });
    // 时间段变化后自动重新统计；语言切换后重绘旭日图文字
    watch([rangeStart, rangeEnd], () => refreshRange());
    watch(lang, () => { sunPath.value = ['total']; nextTick(() => renderSun()); });

    return {
      store, chartRef, curDate, idleMinutes, defaultDate,
      timeline, appSegments,
      dateLabel, dateStr, timelineTitle, activeSegments, isToday,
      runTotalMs, activeTotalMs, idleTotalMs, offTotalMs,
      shiftDate, refresh, deleteData, formatTime, formatDuration,
      disableDay,
      getSegmentApps, appColumns, expandedNames, chartTotalHeight,
      allActiveApps,
      selectedDb, dbsOption, onDbChange, renderDbOption,
      nowLabelPos, nowLabelText,
      exportMerged, exportSegment,
      // 时间段统计
      sunRef, rangeStart, rangeEnd, rangeLoading, rangeStats, rangeApps,
      rangeColumns, sunPathView, disableStartDate, disableEndDate,
      refreshRange, drillTo, exportRangeApps,
      txt, contentText,
    };
  },
});
</script>

<style scoped>
@import "@/res/common.css";
.mydark { color: #e6e6e6; }
.mylight { color: #333; }
</style>
