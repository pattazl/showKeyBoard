<template>
  <div style="padding: 4px;">
    <!-- 顶部工具栏 -->
    <div style="margin-bottom: 4px;">
      <n-space style="font-size:14px" :class="store.myTheme == 'dark' ? 'mydark' : 'mylight'">
        <span>{{ dateLabel }}</span>
        <n-button size="small" @click="shiftDate(-1)">◀</n-button>
        <n-date-picker v-model:value="curDate" type="date" size="small"
          :default-value="defaultDate" :hide-absolute-panel="false" />
        <n-button size="small" @click="shiftDate(1)">▶</n-button>
        <n-button size="small" @click="shiftDate(0)">{{ txt.today }}</n-button>
        <span style="margin-left: 20px;">{{ txt.idleLabel }}</span>
        <n-input-number v-model:value="idleMinutes" size="small" :min="0.5" :max="60" :step="0.5"
          @update:value="refresh" />
        <span>{{ txt.idleUnit }}</span>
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
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#2080f0', border: '1px solid #2080f0' }">
          💤 {{ txt.idleTag }} {{ formatDuration(idleTotalMs) }}
        </n-tag>
        <n-tag :bordered="false" :style="{ background: 'transparent', color: '#666', border: '1px solid #666' }">
          ⚫ {{ txt.offTag }} {{ formatDuration(offTotalMs) }}
        </n-tag>
      </n-space>
    </div>

    <!-- 24h 时间轴 -->
    <n-card :title="timelineTitle" style="margin-top: 4px;">
      <div ref="chartRef" style="height: 140px; width: 100%;"></div>
    </n-card>

    <!-- ACTIVE 段详情：App 使用时间 -->
    <div style="margin-top: 12px;">
      <n-collapse :default-expanded-names="['active-0']" accordion>
        <n-collapse-item
          v-for="(seg, idx) in activeSegments"
          :key="idx"
          :name="'active-' + idx"
        >
          <template #header>
            <n-space>
              <n-tag type="success" round>{{ txt.activeBadge }}</n-tag>
              <span>{{ formatTime(seg.start) }} — {{ formatTime(seg.end) }}</span>
              <span style="color: #999;">({{ formatDuration(seg.duration) }})</span>
            </n-space>
          </template>
          <!-- 该时间段内 App 使用汇总 -->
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
</template>

<script lang="ts">
import { defineComponent, ref, onMounted, onUnmounted, computed, watch, h } from 'vue';
import { NCard, NSpace, NButton, NDatePicker, NInputNumber, NTag, NCollapse, NCollapseItem, NDataTable } from 'naive-ui';
import * as echarts from 'echarts';
import dayjs from 'dayjs';
import 'dayjs/locale/zh-cn';
import 'dayjs/locale/en';
import { ajax, appPath2Name } from '@/common.ts';
import { useAustinStore } from '@/App.vue';

// 中英文文案
const i18n = {
  'zh-CN': {
    today: '今日',
    idleLabel: '空闲阈值：',
    idleUnit: '分钟',
    runTag: '运行',
    activeTag: '活跃',
    idleTag: '空闲',
    offTag: '关机',
    timelineTitle: '活动时间轴',
    tableApp: '应用',
    tablePath: '路径',
    tableDuration: '时长',
    tablePercent: '占比',
    activeBadge: '活跃',
    noAppData: '该时间段无 App 活动数据',
    noActive: '当天无活跃操作记录（请确认客户端是否运行）',
    percent: '占比',
    timelineBadgeOff: '关机',
    timelineBadgeBoot: '启动',
    timelineBadgeActive: '活跃',
    timelineBadgeIdle: '空闲',
    timelineBadgeShutdown: '关闭',
    timelineBadgeDuration: '时长',
    durH: '小时',
    durM: '分',
    durS: '秒',
  },
  'en-US': {
    today: 'Today',
    idleLabel: 'idle threshold: ',
    idleUnit: 'min',
    runTag: 'Run',
    activeTag: 'Active',
    idleTag: 'Idle',
    offTag: 'Off',
    timelineTitle: 'Activity Timeline',
    tableApp: 'App',
    tablePath: 'Path',
    tableDuration: 'Duration',
    tablePercent: '%',
    activeBadge: 'ACTIVE',
    noAppData: 'No app activity in this segment',
    noActive: 'No active records today (is the client running?)',
    percent: '%',
    timelineBadgeOff: 'Off',
    timelineBadgeBoot: 'Boot',
    timelineBadgeActive: 'Active',
    timelineBadgeIdle: 'Idle',
    timelineBadgeShutdown: 'Shutdown',
    timelineBadgeDuration: 'Duration',
    durH: 'h',
    durM: 'm',
    durS: 's',
  },
};
const typeLabelKey: Record<string, keyof typeof i18n['zh-CN']> = {
  off: 'timelineBadgeOff',
  boot: 'timelineBadgeBoot',
  active: 'timelineBadgeActive',
  idle: 'timelineBadgeIdle',
  shutdown: 'timelineBadgeShutdown',
};

function dayjsToLang(lang: string) {
  return lang === 'zh-CN' ? 'zh-cn' : 'en';
}

export default defineComponent({
  name: 'Timeline',
  components: { NCard, NSpace, NButton, NDatePicker, NInputNumber, NTag, NCollapse, NCollapseItem, NDataTable },
  setup() {
    const store = useAustinStore();
    // 同步 dayjs locale
    dayjs.locale(dayjsToLang(store.lang || 'zh-CN'));
    watch(() => store.lang, (l) => {
      dayjs.locale(dayjsToLang(l || 'zh-CN'));
    });
    const lang = computed(() => store.lang || 'zh-CN');
    const txt = computed(() => i18n[lang.value as keyof typeof i18n] || i18n['zh-CN']);

    const chartRef = ref<HTMLElement | null>(null);
    let chart: echarts.ECharts | null = null;

    // === 状态 ===
    const curDate = ref<number>(Date.now()); // 毫秒时间戳
    const idleMinutes = ref<number>(3);

    const timeline = ref<any[]>([]);       // 状态块列表
    const appSegments = ref<any[]>([]);     // App 时间段列表

    // === 计算属性 ===
    const defaultDate = computed(() => Date.now());
    const dateStr = computed(() => dayjs(curDate.value).format('YYYY-MM-DD'));
    const dateLabel = computed(() => dayjs(curDate.value).format('YYYY-MM-DD dddd'));
    const timelineTitle = computed(() => `${dateStr.value} · ${txt.value.timelineTitle}`);

    const activeSegments = computed(() =>
      timeline.value.filter(s => s.type === 'active')
    );

    const runTotalMs = computed(() =>
      timeline.value.filter(s => ['active', 'idle', 'boot', 'shutdown'].includes(s.type))
        .reduce((a, s) => a + (s.duration || 0), 0)
    );
    const activeTotalMs = computed(() =>
      timeline.value.filter(s => s.type === 'active').reduce((a, s) => a + (s.duration || 0), 0)
    );
    const idleTotalMs = computed(() =>
      timeline.value.filter(s => s.type === 'idle').reduce((a, s) => a + (s.duration || 0), 0)
    );
    const offTotalMs = computed(() =>
      timeline.value.filter(s => s.type === 'off').reduce((a, s) => a + (s.duration || 0), 0)
    );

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
      if (dir === 0) {
        curDate.value = Date.now();
      } else {
        curDate.value = dayjs(curDate.value).add(dir, 'day').valueOf();
      }
    }

    // 颜色映射 — ACTIVE 段用 4 种绿色区分
    const typeColor: Record<string, string | string[]> = {
      off: '#4a4a4a',
      boot: '#18a058',
      active: ['#18a058', '#2fc25b', '#32c397', '#73d13d'], // 4 种绿色轮询
      idle: '#2080f0',
      shutdown: '#9d9d9d',
    };
    let _activeCounter = 0;
    const typeLabel = (t: string) => txt.value[typeLabelKey[t]] || t;

    // === ECharts 渲染 ===
    function renderChart() {
      if (!chartRef.value) return;
      if (!chart) chart = echarts.init(chartRef.value, store.myTheme === 'dark' ? 'dark' : undefined);

      const dayStart = dayjs(curDate.value).startOf('day').valueOf();
      const dayEnd = dayjs(curDate.value).endOf('day').valueOf();
      const daySpan = dayEnd - dayStart;

      // 构造 custom series 数据：每个 segment 对应一个矩形
      let activeIdx = 0;
      const data = timeline.value.map((seg) => {
        const left = ((seg.start - dayStart) / daySpan) * 100;   // 0-100 %
        const width = ((seg.end - seg.start) / daySpan) * 100;
        // ACTIVE 段 4 种绿色轮询
        let color: string;
        if (seg.type === 'active') {
          const palette = typeColor.active as string[];
          color = palette[activeIdx % palette.length];
          activeIdx++;
        } else {
          color = typeColor[seg.type] as string || '#888';
        }
        return {
          value: [left, 0, width, 100], // [x%, y, width%, height]
          itemStyle: { color },
          seg,
        };
      });

      const option: any = {
        grid: { top: 4, bottom: 30, left: 34, right: 34 },
        tooltip: {
          trigger: 'item',
          formatter: (params: any) => {
            const seg = params.data.seg;
            return `<b>${typeLabel(seg.type)}</b><br/>
              ${formatTime(seg.start)} — ${formatTime(seg.end)}<br/>
              ${txt.value.timelineBadgeDuration || 'Duration'}：${formatDuration(seg.duration)}`;
          }
        },
        xAxis: {
          type: 'value',
          min: 0, max: 100,
          axisLabel: {
            formatter: (pct: number) => {
              const ts = dayStart + (daySpan * pct / 100);
              return dayjs(ts).format('HH:mm');
            },
            interval: 25,
            margin: 6,
            fontSize: 11,
          },
          axisTick: { show: true, length: 3 },
          axisLine: { show: false },
          splitLine: { show: true, lineStyle: { type: 'dashed', opacity: 0.5 } },
        },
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
        series: [{
          type: 'custom',
          renderItem: (params: any, api: any) => {
            // 用 x% 坐标映射宽度，y 固定 0→1 占满 plot 区高度
            const leftPct = api.value(0);
            const widthPct = api.value(2);
            const [x0] = api.coord([leftPct, 0]);
            const [x1, topY] = api.coord([leftPct + widthPct, 1]);
            const [, botY] = api.coord([0, 0]);
            return {
              type: 'rect',
              shape: {
                x: x0,
                y: topY,
                width: Math.max(x1 - x0, 1),
                height: Math.max(botY - topY, 1),
              },
              style: api.style(),
            };
          },
          encode: { x: [0, 2], y: 1 },
          data,
        }],
      };

      chart.setOption(option, true);

      // 图例区域
      const legendHtml = ['off', 'boot', 'active', 'idle', 'shutdown']
        .map(t => `<span style="display:inline-block;margin-right:12px;">
          <span style="display:inline-block;width:14px;height:10px;background:${typeColor[t]};vertical-align:middle;margin-right:4px;border-radius:2px;"></span>
          ${typeLabel[t]}</span>`)
        .join('');
      // echarts 自带 legend 可能与 custom series 不兼容，用简单 DOM 提示
      // 不过已经在概览里用 tag 显示了，这里就简单点
    }

    function resizeChart() { chart?.resize(); }

    // === 数据获取 ===
    async function refresh() {
      if (refreshing) return;
      refreshing = true;
      const date = dateStr.value;
      const idleMs = Math.round(idleMinutes.value * 60_000);

      try {
        const [tl, apps] = await Promise.all([
          ajax('timeline', { date, idleThresholdMs: idleMs }),
          ajax('appSegments', { date, idleThresholdMs: idleMs }),
        ]);
        timeline.value = Array.isArray(tl) ? tl : [];
        appSegments.value = Array.isArray(apps) ? apps : [];
        renderChart();
      } catch (e) {
        console.error('timeline refresh error', e);
        timeline.value = [];
        appSegments.value = [];
        renderChart();
      } finally {
        refreshing = false;
      }
    }

    // === 某段活跃期间的 App 统计 ===
    function getSegmentApps(seg: any) {
      const segs = appSegments.value.filter(a =>
        a.start >= seg.start && a.end <= seg.end
      );
      if (segs.length === 0) return [];

      // 按 appPath 聚合 duration
      const agg: Record<string, number> = {};
      segs.forEach(s => {
        agg[s.appPath] = (agg[s.appPath] || 0) + (s.duration || 0);
      });
      const total = Object.values(agg).reduce((a, b) => a + b, 0);

      return Object.entries(agg)
        .map(([path, dur]) => ({
          appPath: path,
          appName: appPath2Name(path, store.data?.dataSetting?.appNameList ?? '{}'),
          duration: dur,
          durationText: formatDuration(dur),
          percent: total > 0 ? ((dur / total) * 100).toFixed(1) + '%' : '-',
        }))
        .sort((a, b) => b.duration - a.duration);
    }

    // App 详情表格列（语言相关）
    const appColumns = computed<any>(() => [
      { title: txt.value.tableApp, key: 'appName', width: 180 },
      { title: txt.value.tablePath, key: 'appPath', ellipsis: { tooltip: true } },
      { title: txt.value.tableDuration, key: 'durationText', width: 120, sorter: (a: any, b: any) => a.duration - b.duration },
      { title: txt.value.tablePercent, key: 'percent', width: 80 },
    ]);

    // === 生命周期 ===
    let resizeObserver: ResizeObserver | null = null;
    let pollTimer: ReturnType<typeof setInterval> | null = null;
    let refreshing = false;
    const isToday = () => dateStr.value === dayjs().format('YYYY-MM-DD');
    const startPoll = () => {
      if (pollTimer) return;
      pollTimer = setInterval(() => {
        if (!refreshing && isToday()) refresh();
      }, 60_000);
    };
    const stopPoll = () => {
      if (pollTimer) { clearInterval(pollTimer); pollTimer = null; }
    };
    onMounted(() => {
      refresh();
      resizeObserver = new ResizeObserver(resizeChart);
      if (chartRef.value) resizeObserver.observe(chartRef.value);
      if (isToday()) startPoll();
    });
    onUnmounted(() => {
      stopPoll();
      resizeObserver?.disconnect();
      chart?.dispose();
      chart = null;
    });
    watch(() => dateStr.value, () => {
      refresh();
      // 切换到当天 → 启动轮询；切到历史日期 → 停
      if (isToday()) startPoll(); else stopPoll();
    });
    watch(idleMinutes, () => refresh());

    return {
      store, chartRef,
      curDate, idleMinutes, defaultDate,
      timeline, appSegments,
      dateLabel, dateStr, timelineTitle,
      activeSegments,
      runTotalMs, activeTotalMs, idleTotalMs, offTotalMs,
      shiftDate, refresh,
      formatTime, formatDuration,
      getSegmentApps, appColumns,
      txt,
    };
  },
});
</script>

<style scoped>
.mydark { color: #e6e6e6; }
.mylight { color: #333; }
</style>
