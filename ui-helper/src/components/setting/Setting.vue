<template>
  <div>
    <div style="height: 120px ;margin-right: 90px;float: right;">
      <n-anchor affix :top="80" style="z-index: 10; font-size: 18px; " :bound="50" :show-rail="false" :ignore-gap="true"
        type='block' position='fix'>
        <n-anchor-link :title="contentText?.menu?.setting1" @click.prevent="scrollTo('General')" href="#General" />
        <n-anchor-link :title="contentText?.menu?.setting2" @click.prevent="scrollTo('KeyUI')" href="#KeyUI" />
        <n-anchor-link :title="contentText?.menu?.setting3" @click.prevent="scrollTo('StatPara')" href="#StatPara" />
        <n-anchor-link :title="contentText?.menu?.setting4" @click.prevent="scrollTo('KeyMap')" href="#KeyMap" />
        <div v-show="Object.keys(diffJsonList).length > 0" class="saveBlink">
          <n-anchor-link :title="contentText?.menu?.setting5" @click.prevent="scrollTo('Save')" href="#Save" />
        </div>
      </n-anchor>
    </div>
    <div>
      <n-space vertical>
        <h2 id="General">{{ contentText?.menu?.setting1 }}</h2>
        <n-card :style="myBorder.General ? 'border:1px #18a058 solid' : ''">
          {{ contentText.intro1 }}
          <n-list hoverable v-if="allConfig.common">
            <n-list-item>{{ contentText.intro162 }}<span class="var-tag">defaultLang</span>
              <template #suffix>
                <n-select v-model:value="allConfig.common.defaultLang"
                  :options="[{ label: '中文', value: 'zh-CN' }, { label: 'English', value: 'en-US' }]" />
              </template>
            </n-list-item>
            <n-list-item> {{ contentText.intro2 }}<span class="var-tag">skipRecord</span><n-dynamic-tags v-model:value="skipRecordRef" />
            </n-list-item>
            <n-list-item><span>{{ contentText.intro7 }}</span><span class="var-tag">needShowKey</span>
              <div class="error">{{ contentText.intro214 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.needShowKey" />
              </template>
            </n-list-item>
            <n-list-item v-show="allConfig.common.needShowKey">{{ contentText.intro215 }}<span class="var-tag">showKeyOnlyWeb</span>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.showKeyOnlyWeb" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro194 }}<span class="var-tag">needTraytip</span>
              <div class="intro">{{ contentText.intro15 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.needTraytip" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro195 }}<span class="var-tag">joyMethod</span>
              <div class="intro">{{ contentText.intro15 }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.common.joyMethod" :options="[
                  { label: contentText.intro196, value: 0 /* 不记录游戏手柄 */ },
                  { label: contentText.intro197, value: 1 /* 方案1，支持旧游戏手柄，手柄数量变化会重启客户端*/ },
                  { label: contentText.intro198, value: 2 /* 方案2，支持新手柄协议 win10以上，推荐*/ }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro268 }}<span class="var-tag">timelineVirtualInput</span>
              <div class="intro">{{ contentText.intro268_1 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.timelineVirtualInput" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro55 }}<span class="var-tag">skipShow</span>
              <n-dynamic-tags v-model:value="skipShowRef" />
            </n-list-item>
            <n-list-item>{{ contentText.intro9 }}<span class="var-tag">ctrlState</span>
              <div class="intro">{{ contentText.intro10 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.ctrlState" />
              </template>
            </n-list-item>
            <n-list-item>
              {{ contentText.intro3 }}<span class="var-tag">skipCtrlKey</span>
              <div class="intro">{{ contentText.intro4 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.skipCtrlKey" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro8 }}<span class="var-tag">needRecordKey</span>
              <div class="error">{{ contentText.intro214 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.needRecordKey" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro6 }}<span class="var-tag">recordMouseMove</span>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.recordMouseMove" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro5 }}<span class="var-tag">showMouseEvent</span>
              <template #suffix>
                <n-select v-model:value="allConfig.common.showMouseEvent" :options="[{ label: contentText.intro63, value: 0 /* 00 高位表示显示，低位表示记录 */ }, { label: contentText.intro64, value: 1 /*01*/ },
                { label: contentText.intro65, value: 2 /*10*/ }, { label: contentText.intro66, value: 3 /*10*/ }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro11 }}<span class="var-tag">serverPort</span>
              <div class="intro">{{ contentText.intro15 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.serverPort" :min="80" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro179 }}<span class="var-tag">monitorProc</span>
              <template #suffix>
                <n-input v-model:value="allConfig.common.monitorProc" type="text" :placeholder="contentText.intro13" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro12 }}<span class="var-tag">activeWindowProc</span>
              <template #suffix>
                <n-input v-model:value="allConfig.common.activeWindowProc" type="text"
                  :placeholder="contentText.intro13" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro14 }}<span class="var-tag">hotkey4Show</span>
              <div class="intro">{{ contentText.keyIntro }}</div>
              <template #suffix>
                <n-input v-model:value="allConfig.common.hotkey4Show" type="text" :placeholder="contentText.intro16" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro131 }}<span class="var-tag">maxKeypressCount</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.maxKeypressCount" :min="1" :max="500" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro132 }}<span class="var-tag">maxCtrlpressCount</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.maxCtrlpressCount" :min="1" :max="500" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro134 }}<span class="var-tag">remoteType</span>
              <div class="error" v-if="allConfig.common.remoteType != 0">{{ contentText.intro139 }}
                <div v-for="(link, index) in IPlinks" :key="index"> <a :href="link" target="blank">{{ link }}</a></div>
              </div>
              <template #suffix>
                <n-select v-model:value="allConfig.common.remoteType" :options="[{ label: contentText.intro135, value: 0 /* 00 高位表示显示，低位表示记录 */ }, { label: contentText.intro136, value: 1 /*01*/ },
                { label: contentText.intro137, value: 2 /*10*/ }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro133 }}<span class="var-tag">autoSave2Db</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.autoSave2Db" :min="10" :max="7200" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro140 }}<span class="var-tag">hideInWinPwd</span>
              <div class="intro">{{ contentText.intro141 }}</div>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.hideInWinPwd" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro155 }}<span class="var-tag">statProcInfo</span>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.common.statProcInfo" />
              </template>
            </n-list-item>
            <div v-if="allConfig.common.statProcInfo" class="setting-group">
              <div class="setting-subgroup">
                <n-list-item>{{ contentText.intro174 }}<span class="var-tag">activeAppShow</span>
                  <template #suffix>
                    <n-switch :round="false" v-model:value="allConfig.common.activeAppShow" />
                  </template>
                </n-list-item>
                <div v-show="allConfig.common.activeAppShow">
                  <n-list-item>{{ contentText.intro175 }}<span class="var-tag">activeAppShowX</span>
                    <template #suffix>
                      <n-input-number v-model:value="allConfig.dialog.activeAppShowX" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro176 }}<span class="var-tag">activeAppShowY</span>
                    <template #suffix>
                      <n-input-number v-model:value="allConfig.dialog.activeAppShowY" />
                    </template>
                  </n-list-item>
                </div>
              </div>
              <div class="setting-subgroup">
                <n-list-item>{{ contentText.intro184 }}<span class="var-tag">preAppNameEnable</span>
                  <template #suffix>
                    <n-switch v-model:value="allConfig.common.preAppNameEnable" :round="false" />
                  </template>
                </n-list-item>
                <n-list-item v-show="allConfig.common.preAppNameEnable">{{ contentText.intro148 }}<span class="var-tag">preAppNameList</span>
                  <n-dynamic-input v-model:value="preAppNameListRef" preset="pair" :key-placeholder="contentText.intro146"
                    :value-placeholder="contentText.intro185" />
                </n-list-item>
              </div>
              <div class="setting-subgroup">
                <n-list-item>{{ contentText.intro249 }}<span class="var-tag">timelineRecordEnabled</span><div class="intro">{{ contentText.intro250 }}</div>
                  <template #suffix>
                    <n-switch :round="false" v-model:value="allConfig.common.timelineRecordEnabled" />
                  </template>
                </n-list-item>
                <div v-if="allConfig.common.timelineRecordEnabled" class="setting-subgroup">
                  <n-list-item>{{ contentText.intro260 }}<span class="var-tag">timelineRespectPreventSleep</span><div class="intro">{{ contentText.intro261 }}</div>
                    <template #suffix>
                      <n-switch :round="false" v-model:value="allConfig.common.timelineRespectPreventSleep" />
                    </template>
                  </n-list-item>
                  <n-list-item v-if="allConfig.common.timelineRespectPreventSleep">{{ contentText.intro262 }}<span class="var-tag">timelinePreventSleepPollSec</span><div class="intro">{{ contentText.intro263 }}</div>
                    <template #suffix>
                      <n-input-number v-model:value="allConfig.common.timelinePreventSleepPollSec" :min="15" :max="Math.min(90, Math.max(2, (dataSetting.timelineIdleMinutes ?? 3) * 60 - 1))" :step="1" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro264 }}<span class="var-tag">timelineMouseMoveActive</span><div class="intro">{{ contentText.intro265 }}</div>
                    <template #suffix>
                      <n-switch :round="false" v-model:value="allConfig.common.timelineMouseMoveActive" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro243 }}<span class="var-tag">timelineIdleMinutes</span><div class="intro">{{ contentText.intro244 }}</div>
                    <template #suffix>
                      <n-input-number v-model:value="dataSetting.timelineIdleMinutes" :min="0.5" :max="60" :step="0.5" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro247 }}<span class="var-tag">timelineMergeWindowSec</span><div class="intro">{{ contentText.intro248 }}</div>
                    <template #suffix>
                      <n-input-number v-model:value="allConfig.common.timelineMergeWindowSec" :min="1" :max="60" :step="1" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro266 }}<span class="var-tag">timelineMergeWindowStrict</span><div class="intro">{{ contentText.intro267 }}</div>
                    <template #suffix>
                      <n-switch :round="false" v-model:value="allConfig.common.timelineMergeWindowStrict" />
                    </template>
                  </n-list-item>
                  <n-list-item>{{ contentText.intro269 }}<span class="var-tag">timelineRetentionDays</span><div class="intro">{{ contentText.intro269_1 }}</div>
                    <template #suffix>
                      <n-input-number v-model:value="allConfig.common.timelineRetentionDays" :min="0" :max="3650" :step="1" />
                    </template>
                  </n-list-item>
                </div>
              </div>
            </div>
            <n-list-item>{{ contentText.intro192 }}<span class="var-tag">recordHistoryMax</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.recordHistoryMax" :min="0" :max="200" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro207 }}<span class="var-tag">shareDbHour</span>
              <div class="intro">{{ contentText.intro207_1 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.common.shareDbHour" :min="0" :max="24" :step="0.5" />
              </template>
            </n-list-item>
            <div v-if="allConfig.common.shareDbHour > 0">
              <n-list-item>{{ contentText.intro205 }}<span class="var-tag">shareDbPath</span>
                <template #suffix>
                  <n-input v-model:value="allConfig.common.shareDbPath" style="min-width: 500px" type="text"
                    :placeholder="contentText.intro205_1" />
                </template>
              </n-list-item>
              <n-list-item>{{ contentText.intro206 }}<span class="var-tag">shareDbName</span>
                <template #suffix>
                  <n-input v-model:value="allConfig.common.shareDbName" type="text"
                    :placeholder="contentText.intro206_1" />
                </template>
              </n-list-item>
              <n-list-item>{{ contentText.intro208 }}<span class="var-tag">shareDbExec</span>
                <template #suffix>
                  <n-input v-model:value="allConfig.common.shareDbExec" style="min-width: 500px" type="text"
                    :placeholder="contentText.intro208_1" />
                </template>
              </n-list-item>
            </div>
          </n-list>
        </n-card>
        <h2 id="KeyUI">{{ contentText?.menu?.setting2 }}</h2>
        <n-card style="border:1px #18a058 solid;overflow: auto;">
          {{ contentText.intro186 }}
          <n-space>
            <n-button type="info" title="open new page" @click="openNewKeyPage">{{ contentText?.intro216 }}</n-button>
            <n-button type="info" title="smaller" @click="changeContainSize(-1)">-</n-button>
            <n-button type="info" title="reset" @click="changeContainSize(0)">0</n-button>
            <n-button type="info" title="bigger" @click="changeContainSize(1)">+</n-button>
          </n-space>
          <div class="demo-allContain" id="mainContain"></div>
        </n-card>
        <n-card :style="myBorder.KeyUI ? 'border:1px #18a058 solid' : ''">
          <h4>{{ contentText.intro17 }}</h4>
          <n-list hoverable v-if="allConfig.dialog">
            <n-list-item>{{ contentText.intro44 }}<span class="var-tag">guiMonitorNum</span><div :class="screenInfo.length > 0 ? 'intro' : 'error'">{{
              screenInfo.length > 0 ? contentText.intro45 : contentText.intro72 }}
                {{ screenInfo[allConfig.dialog.guiMonitorNum] }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.guiMonitorNum" :options="screenNum" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro18 }}<span class="var-tag">guiWidth</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiWidth" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro189 }}<span class="var-tag">guiRadius</span><div class="intro">{{ contentText.intro190 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiRadius" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro19 }}<span class="var-tag">guiHeigth</span><div class="intro">{{ contentText.intro20 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiHeigth" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro21 }}<span class="var-tag">guiBgcolor</span>
              <template #suffix>
                <n-color-picker v-model:value="guiBgcolorRef" :modes="['hex']"
                  @update:value="(newValue) => handleUpdateColor(newValue, 0)" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro188 }}<span class="var-tag">guiBgTrans</span>
              <template #suffix>
                <n-switch v-model:value="allConfig.dialog.guiBgTrans" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro22 }}<span class="var-tag">guiTrans</span><div class="intro">{{ contentText.intro23 }}</div>
              <template #suffix>
                <n-switch v-model:value="allConfig.dialog.guiTrans" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro24 }}<span class="var-tag">guiTextFont</span><div class="intro">{{ contentText.intro25 }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.guiTextFont" :options="allFontRef" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro26 }}<span class="var-tag">guiTextSize</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiTextSize" :min="1" :max="100" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro27 }}<span class="var-tag">guiTextWeight</span>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.guiTextWeight"
                  :options="[{ label: contentText.intro67, value: 'norm' }, { label: contentText.intro68, value: 'bold' }, { label: contentText.intro69, value: 'italic' },
                  { label: contentText.intro70, value: 'strike' }, { label: contentText.intro71, value: 'underline' }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro28 }}<span class="var-tag">guiTextColor</span>
              <template #suffix>
                <n-color-picker v-model:value="guiTextColorRef" :show-alpha="false" :modes="['hex']"
                  @update:value="(newValue) => handleUpdateColor(newValue, 2)" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro29 }}<span class="var-tag">guiLife</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiLife" :step="100" :min="10" :max="100000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro191 }}<span class="var-tag">guiFadeMs</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiFadeMs" :step="20" :min="0" :max="10000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro30 }}<span class="var-tag">guiInterval</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiInterval" :step="100" :min="10" :max="100000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro31 }}<span class="var-tag">guiPos</span><div class="intro">{{ contentText.intro32 }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.guiPos"
                  :options="[{ label: contentText.intro33, value: 'TL' }, { label: contentText.intro34, value: 'TR' }, { label: contentText.intro35, value: 'BL' }, { label: contentText.intro36, value: 'BR' }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro37 }}<span class="var-tag">guiPosXY</span><div class="intro">{{ contentText.intro38 }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.guiPosXY"
                  :options="[{ label: 'X', value: 'X' }, { label: 'Y', value: 'Y' }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro39 }}<span class="var-tag">guiPosOffsetX</span><div class="intro">{{ contentText.intro40 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiPosOffsetX" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro41 }}<span class="var-tag">guiPosOffsetY</span><div class="intro">{{ contentText.intro42 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiPosOffsetY" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro43 }}<span class="var-tag">guiDpiscale</span>
              <template #suffix>
                <n-switch v-model:value="allConfig.dialog.guiDpiscale" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro46 }}<span class="var-tag">guiMargin</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.guiMargin" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro272 }}<span class="var-tag">guiPressStateShow</span>
              <div class="intro">{{ contentText.intro273 }}</div>
              <template #suffix>
                <n-switch v-model:value="allConfig.dialog.guiPressStateShow" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro47 }}<span class="var-tag">guiEdge</span>
              <template #suffix>
                <n-switch v-model:value="allConfig.dialog.guiEdge" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro48 }}<span class="var-tag">txtSplit</span>
              <template #suffix>
                <n-input v-model:value="allConfig.dialog.txtSplit" type="text" :placeholder="contentText.intro49" />
              </template>
            </n-list-item>
            <n-list-item><span>{{ contentText.intro217 }}</span><span class="var-tag">mergeChar</span>
              <template #suffix>
                <n-switch :round="false" v-model:value="allConfig.dialog.mergeChar" />
              </template>
            </n-list-item>
            <h4>{{ contentText.intro50 }}</h4>
            <n-list-item>{{ contentText.intro51 }}<span class="var-tag">ctrlX</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlX" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro52 }}<span class="var-tag">ctrlY</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlY" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro18 }}<span class="var-tag">ctrlWidth</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlWidth" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro19 }}<span class="var-tag">ctrlHeight</span><div class="intro">{{ contentText.intro20 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlHeight" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro189 }}<span class="var-tag">ctrlRadius</span><div class="intro">{{ contentText.intro190 }}</div>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlRadius" :min="0" :max="65535" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro21 }}<span class="var-tag">ctrlBgcolor</span>
              <template #suffix>
                <n-color-picker v-model:value="ctrlBgcolorRef" :modes="['hex']"
                  @update:value="(newValue) => handleUpdateColor(newValue, 1)" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro24 }}<span class="var-tag">ctrlTextFont</span><div class="intro">{{ contentText.intro25 }}</div>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.ctrlTextFont" :options="allFontRef" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro53 }}<span class="var-tag">ctrlTextSize</span>
              <template #suffix>
                <n-input-number v-model:value="allConfig.dialog.ctrlTextSize" :min="1" :max="100" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro27 }}<span class="var-tag">ctrlTextWeight</span>
              <template #suffix>
                <n-select v-model:value="allConfig.dialog.ctrlTextWeight"
                  :options="[{ label: contentText.intro67, value: 'norm' }, { label: contentText.intro68, value: 'bold' }, { label: contentText.intro69, value: 'italic' },
                  { label: contentText.intro70, value: 'strike' }, { label: contentText.intro71, value: 'underline' }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro28 }}<span class="var-tag">ctrlTextColor</span>
              <template #suffix>
                <n-color-picker v-model:value="ctrlTextColorRef" :show-alpha="false" :modes="['hex']"
                  @update:value="(newValue) => handleUpdateColor(newValue, 3)" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro54 }}<span class="var-tag">ctrlList</span>
              <n-dynamic-tags v-model:value="ctrlListRef" />
            </n-list-item>
          </n-list>

        </n-card>
        <h2 id="StatPara">{{ contentText?.menu?.setting3 }}</h2>
        <n-card :style="myBorder.StatPara ? 'border:1px #18a058 solid' : ''">
          {{ contentText.intro56 }}
          <n-list hoverable>
            <n-list-item>{{ contentText.intro169 }}<span class="var-tag">minuteKeepDays</span>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.minuteKeepDays" :min="1" :max="30" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro163 }}<span class="var-tag">autoBackupDays</span><div class="intro">{{ contentText.intro164 }}</div>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.autoBackupDays" :min="0" :max="360" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro57 }}<span class="var-tag">screenSize</span><div class="intro">{{ contentText.intro58 }}</div>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.screenSize" :min="1" :max="1000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro59 }}<span class="var-tag">mouseDPI</span><div class="intro">{{ contentText.intro60 }}</div>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.mouseDPI" :step="100" :min="100" :max="100000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro161 }}<span class="var-tag">refreshTodayMs</span>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.refreshTodayMs" :step="1000" :min="100" :max="300000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro172 }}<span class="var-tag">afterClickTodayMs</span>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.afterClickTodayMs" :step="1000" :min="100" :max="300000" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro180 }}<span class="var-tag">allKeySwitch</span>
              <template #suffix>
                <n-switch v-model:value="dataSetting.allKeySwitch" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro143 }}<span class="var-tag">mergeControl</span>
              <template #suffix>
                <n-switch v-model:value="dataSetting.mergeControl" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro151 }}<span class="var-tag">fillDate</span>
              <template #suffix>
                <n-switch v-model:value="dataSetting.fillDate" :round="false" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro118 }}<span class="var-tag">topN</span>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.topN" :min="3" :max="200" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro145 }}<span class="var-tag">appTopN</span>
              <template #suffix>
                <n-input-number v-model:value="dataSetting.appTopN" :min="1" :max="200" />
              </template>
            </n-list-item>

            <n-list-item>{{ contentText.intro158 }}<span class="var-tag">mergeAppName</span>
              <template #suffix>
                <n-switch v-model:value="dataSetting.mergeAppName" :round="false" />
              </template>
            </n-list-item>
            <n-list-item v-show="dataSetting.mergeAppName">{{ contentText.intro148 }}<span class="var-tag">appNameList</span>
              <n-dynamic-input v-model:value="appNameListRef" preset="pair" :key-placeholder="contentText.intro146"
                :value-placeholder="contentText.intro147" />
            </n-list-item>
            <n-list-item>{{ contentText.intro99 }}<span class="var-tag">keymap</span><div class="intro" style="white-space: pre-line;">{{
              contentText.intro100 }}</div>
              <div class="error"> {{ keyboardDetail }} </div>
              <template #suffix>
                <n-select v-model:value="dataSetting.keymap" filterable tag :options="keymapsRef"
                  @update:value="handleUpdateValue" />
                <n-space>
                  <n-button type="warning" @click="keyboardApply">{{ contentText?.intro104 }}</n-button>
                  <n-button type="primary" :disabled="dataSetting.keymap == 'Default'" @click="keyboardSave">{{
                    keyboardSaveInfo }}</n-button>
                  <n-button type="error" :disabled="dataSetting.keymap == 'Default'" @click="keyboardDelete">{{
                    contentText?.intro106 }}</n-button>
                </n-space>
                <n-input v-model:value="mapDetailRef" :readonly="dataSetting.keymap == 'Default'" type="textarea"
                  placeholder="keymap detail" show-count size="medium" rows="10" @blur="handleUpdateDetail" />
              </template>
            </n-list-item>
            <div id="main" style="height: 500px; min-width: 800px;width:95%"></div>
            <div style="display: flex; flex-direction: row; gap: 20px;">
              <div>
                <n-list-item>{{ contentText?.intro235 }}</n-list-item>
                <n-input v-model:value="fingerKeyMapRef" type="textarea" placeholder="fingerKeyMap JSON" show-count
                  size="medium" rows="8" style="min-width: 450px" />
              </div>
              <div>
                <n-list-item>{{ contentText?.intro236 }}</n-list-item>
                <n-input v-model:value="mouseKeyMapRef" type="textarea" placeholder="mouseKeyMap JSON" show-count
                  size="medium" rows="8" style="min-width: 300px" />
              </div>
            </div>
          </n-list>
        </n-card>
        <h2 id="KeyMap">{{ contentText?.menu?.setting4 }}</h2>
        <n-card :style="myBorder.KeyMap ? 'border:1px #18a058 solid' : ''">
          <div class="intro">{{ contentText.keyIntro }}</div>
          <n-dynamic-input v-model:value="keyMappingRef" preset="pair" :key-placeholder="contentText.intro61"
            :value-placeholder="contentText.intro62" />
        </n-card>
        <h2 id="Save">{{ contentText?.menu?.setting5 }}</h2>
        <n-card :style="myBorder.Save ? 'border:1px #18a058 solid' : ''">
          <n-space>
            <n-button type="warning" @click="resetPara">{{ contentText?.intro81 }}</n-button>
            <n-button type="primary" @click="savePara">{{ contentText?.intro82 }}</n-button>
            <n-tag :type="Object.keys(diffJsonList).length > 0 ? 'error' : 'success'">{{
              Object.keys(diffJsonList).length
                > 0 ?
                contentText?.intro83 : contentText?.intro84 }}</n-tag>
          </n-space>
          <code-diff v-for="(item, key) in diffJsonList" :lang="lang" :key="key" :old-string="item['old']"
            :new-string="item['new']" :context="50" :file-name="key" output-format="side-by-side"
            :file-content-toggle="true" :render-nothing-when-empty="false" />
        </n-card>

      </n-space>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, onMounted, PropType, ref, computed, watch, Ref } from 'vue'
import { useMessage, useDialog } from 'naive-ui';
import content from '../../content.js';
import mapping from '../../mapping.js';
import { setLangText, initContain, updateWinOpt, changeContainSize } from '@/../public/showAnimateUI.js';
import { storeToRefs } from 'pinia'
import { useAustinStore } from '../../App.vue'
import {
  deepCopy, ajax, str2Type, splitArr, updateFingerMap, updateMouseMap
  , defaultFingerKeyNames, defaultMouseKeyNames, defaultFingerKeyMap, defaultMouseKeyMap
} from '@/common.ts'
import CodeDiff from './CodeDiff.vue'

import * as echarts from 'echarts/core';
// 引入柱状图图表，图表后缀都为 Chart
import { HeatmapChart } from 'echarts/charts';
// 引入提示框，标题，直角坐标系，数据集，内置数据转换器组件，组件后缀都为 Component
import {
  TitleComponent,
  TooltipComponent,
  GridComponent,
  DatasetComponent,
  TransformComponent,
  VisualMapComponent
} from 'echarts/components';
// 标签自动布局、全局过渡动画等特性
import { LabelLayout, UniversalTransition } from 'echarts/features';
// 引入 Canvas 渲染器，注意引入 CanvasRenderer 或者 SVGRenderer 是必须的一步
import { CanvasRenderer } from 'echarts/renderers';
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
  VisualMapComponent
]);

let hashTxtData = {}; // 按键上显示的内容
let hashOriData = {}; // 原始定义的内容，提示框上显示
var option = {
  textStyle: {
    fontSize: 16
  },
  tooltip: {
    position: 'top'
  },
  grid: {
    height: '90%',
    top: '5%',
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
    show: false,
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
          //console.log(p);
          let dataCon = p.data;
          let key = dataCon[0] + ',' + dataCon[1]
          let txtCon = hashOriData[key] + '<hr> ' + dataCon[2];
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
// 生成界面上select的数组
function toVSelectList(arr: Array<string | number>) {
  let resArr = [];
  for (let v of arr) {
    resArr.push({ label: v, value: v })
  }
  return resArr
}
// 生成界面上key,value数组
function toKVList(obj: {}) {
  let resArr = [];
  if (obj == null) {
    return resArr
  }
  for (let k in obj) {
    resArr.push({ key: k, value: obj[k] })
  }
  return resArr
}
// 功能和 toKVList 相反
function KVListTo(arr: Array<any>) {
  let keyList = {};
  for (let v of arr) {
    keyList[v.key] = v.value;
  }
  return keyList
}

// 获取不同节点的差异数据
function getDiffHash(hash/*out */, hash1, hash2, named, contentText) {
  let oldArr = []
  let newArr = []
  if (typeof hash1 == 'string') {
    if (hash1 != hash2) {
      hash[named] = { 'old': hash2, 'new': hash1 }
    }
  } else {
    for (let k in hash1) {
      let before = hash2[k]
      let after = hash1[k]
      let keyName = k + ' ' + (mapping[k] == null ? '' : (contentText[mapping[k]] ?? ''));// 可以增加额外描述，但变量名一直保留
      if (before != after) {
        oldArr.push(`${keyName}: ${before}`)
        newArr.push(`${keyName}: ${after}`)
      }
    }
    if (oldArr.length > 0) {
      hash[named] = { 'old': oldArr.join('\n'), 'new': newArr.join('\n') }
    }
  }
}
export default defineComponent({
  name: 'Setting',
  props: {
    lang: {
      type: String as PropType<'en-US' | 'zh-CN'>,
      default: 'zh-CN'
    },
  },
  setup(props) {
    const store = useAustinStore();  // 可通过 属性传递，也可通过pinia传递
    // const lang = computed(()=>store.lang) 
    const contentText = computed(() => {
      let newText = content[props.lang];
      setLangText(newText); // 有特殊的JS引用，所以需要单独处理
      return newText
    })
    const message = useMessage()
    const myDialog = useDialog()
    //watch(() => store.lang, (newValue, oldValue) => {
    //  console.log(` lang New value: ${newValue}, old value: ${oldValue}`);
    //});
    // 各类数据模拟
    const allConfig = ref<any>({})
    const allFontRef = ref([]) // 字体清单
    const keyMappingRef = ref([])  // 按键匹配清单
    const appNameListRef = ref([])  // 应用名称匹配清单
    const preAppNameListRef = ref([])  // 前置应用名称匹配清单
    const skipRecordRef = ref([])
    const ctrlListRef = ref([])
    const skipShowRef = ref([])
    const screenInfo = ref([])  // 屏幕数据
    const screenNum = ref([])  // 屏幕
    const dataSetting = ref<any>({})  // 屏幕
    const keymapsRef = ref([])  // 选择的键盘清单
    const mapDetailRef = ref('')  // 键盘详细定义
    const fingerKeyMapRef = ref('')  // 手指按键映射
    const mouseKeyMapRef = ref('')  // 鼠标按键映射
    const keyboardDetail = ref('')  // 键盘定义的相关说明和提示
    const keyboardSaveInfo = ref('')    // 键盘保存按钮
    const guiBgcolorRef = ref('')    // 颜色需要额外处理
    const guiTextColorRef = ref('')    // 颜色需要额外处理
    const ctrlBgcolorRef = ref('')    // 颜色需要额外处理
    const ctrlTextColorRef = ref('')    // 颜色需要额外处理

    let IPlinks = []   // IP地址清单

    let chartDom, myChart
    console.log('setup')
    setLangText(contentText.value)
    // const allData = { data: {}, preData: {} }; // 重新更新数据
    // 拉取数据
    function loadPara() {
      let data = <any>store.data;
      //allData.data = data;
      //allData.preData = store.preData;

      // 以下为输出
      allConfig.value = data.config;
      dataSetting.value = data.dataSetting;
      keymapsRef.value = data.keymaps.map(x => { return { label: x.mapName, value: x.mapName } });

      // 加载 fingerKeyMap 和 mouseKeyMap 配置
      fingerKeyMapRef.value = data.dataSetting.fingerKeyMap;
      mouseKeyMapRef.value = data.dataSetting.mouseKeyMap;

      let sinfo = data.infoPC?.screen; // [{Left:0, Top:0, Right:100, Bottom:200},{Left:0, Top:0, Right:100, Bottom:200}]
      if (sinfo == null) {
        sinfo = [{ Left: 0, Top: 0, Right: 400, Bottom: 300 }]  // 默认值
      }
      // 不能直接 unshift 修改 infoPC.screen，否则会污染 store 中的共享数据，
      // 导致 Today 等页面计算屏幕像素对角线时取到字符串而得到 0
      screenInfo.value = [contentText.value.intro183, ...sinfo]
      screenNum.value = toVSelectList([...Array(screenInfo.value.length).keys()])
      //console.log('data.config', data.config)
      allFontRef.value = toVSelectList(data.fonts.map(x => x.replace(/"/g, '')))
      keyMappingRef.value = toKVList(data.keyList)
      appNameListRef.value = toKVList(JSON.parse(data.dataSetting.appNameList))
      preAppNameListRef.value = toKVList(JSON.parse(allConfig.value.common.preAppNameList ?? '{}'))
      skipRecordRef.value = splitArr(allConfig.value.common.skipRecord)
      ctrlListRef.value = splitArr(allConfig.value.dialog.ctrlList)
      skipShowRef.value = splitArr(allConfig.value.dialog.skipShow)

      guiBgcolorRef.value = '#' + allConfig.value.dialog.guiBgcolor + parseInt(allConfig.value.dialog.guiOpacity, 10).toString(16)
      guiTextColorRef.value = '#' + allConfig.value.dialog.guiTextColor
      ctrlBgcolorRef.value = '#' + allConfig.value.dialog.ctrlBgcolor + parseInt(allConfig.value.dialog.ctrlOpacity, 10).toString(16)
      ctrlTextColorRef.value = '#' + allConfig.value.dialog.ctrlTextColor

      IPlinks = data.networkIP.map(x => location.origin.replace(location.host, x))
      //console.log(IPlinks)
    }
    loadPara();
    // 配置变更的 WS 监听已上移到常驻的 ServerPage（组件卸载期间也不会漏收），
    // 它直接更新 store.data.config，本页 allConfig 引用同一对象即可自动刷新。
    // 要监听的UI属性列表
    let watchedProps = ['guiWidth', 'guiHeigth', 'guiBgcolor', 'guiBgTrans', 'guiOpacity',
      'guiTextFont', 'guiTextSize', 'guiTextWeight', 'guiTextColor', 'guiLife', 'guiInterval',
      'guiPos', 'guiPosXY', 'guiPosOffsetX', 'guiPosOffsetY', 'guiDpiscale', 'guiMonitorNum',
      'guiMargin', 'guiEdge', 'txtSplit', 'ctrlX', 'ctrlY', 'activeAppShowX', 'activeAppShowY',
      'guiPressStateShow',
      'ctrlWidth', 'ctrlBgcolor', 'ctrlOpacity',
      'ctrlTextFont', 'ctrlTextSize', 'ctrlTextWeight', 'ctrlTextColor', 'ctrlRadius', 'guiRadius',
      'ctrlHeigth', 'guiFadeMs']
    watchedProps.forEach(prop => {
      watch(
        () => allConfig.value.dialog[prop],
        (newValue, oldValue) => {
          // console.log(`${prop} 发生变化，新值: ${newValue}，旧值: ${oldValue}`);
          updateWinOpt(allConfig.value)
        },
        { deep: false }
      );
    });
    // 要监听的COMMON属性列表
    let watchedCommonProps = ['needShowKey', 'activeAppShow', 'ctrlState', 'recordHistoryMax']
    watchedCommonProps.forEach(prop => {
      watch(
        () => allConfig.value.common[prop],
        (newValue, oldValue) => {
          console.log(`${prop} 发生变化，新值: ${newValue}，旧值: ${oldValue}`);
          updateWinOpt(allConfig.value)
        },
        { deep: false }
      );
    });
    // fingerKeyMap 和 mouseKeyMap 实时验证
    function validateFingerMouseMap() {
      // fingerKeyMap 验证
      if (fingerKeyMapRef.value) {
        try {
          const fingerMap = JSON.parse(fingerKeyMapRef.value)
          for (const key of Object.keys(fingerMap)) {
            if (!defaultFingerKeyNames.includes(key)) {
              message.warning(`${contentText.value.intro237}: ${defaultFingerKeyNames.join(', ')}`)
              return false
            }
            if (!Array.isArray(fingerMap[key])) {
              message.warning(`fingerKeyMap "${key}" ${contentText.value.intro102}`)
              return false
            }
          }
          // 验证通过，保存到 dataSetting
          dataSetting.value.fingerKeyMap = fingerKeyMapRef.value
          updateFingerMap(fingerKeyMapRef.value)
        } catch (e) {
          message.warning(`${contentText.value.intro238}: ${(e as Error).message}`)
          return false
        }
      }
      // mouseKeyMap 验证
      if (mouseKeyMapRef.value) {
        try {
          const mouseMap = JSON.parse(mouseKeyMapRef.value)
          for (const key of Object.keys(mouseMap)) {
            if (!defaultMouseKeyNames.includes(key)) {
              message.warning(`${contentText.value.intro239}: ${defaultMouseKeyNames.join(', ')}`)
              return false
            }
            if (!Array.isArray(mouseMap[key])) {
              message.warning(`mouseKeyMap "${key}" ${contentText.value.intro102}`)
              return false
            }
          }
          // 验证通过，保存到 dataSetting
          dataSetting.value.mouseKeyMap = mouseKeyMapRef.value
          updateMouseMap(mouseKeyMapRef.value)
        } catch (e) {
          message.warning(`${contentText.value.intro240}: ${(e as Error).message}`)
          return false
        }
      }
      return true
    }
    // fingerKeyMap 和 mouseKeyMap 变化时验证，为空时恢复默认值
    watch(fingerKeyMapRef, (newVal) => {
      if (newVal === '') {
        fingerKeyMapRef.value = JSON.stringify(defaultFingerKeyMap, null, 2)
        dataSetting.value.fingerKeyMap = fingerKeyMapRef.value
        updateFingerMap(fingerKeyMapRef.value)
        message.info(contentText.value.intro241)
      } else {
        validateFingerMouseMap()
      }
    })
    watch(mouseKeyMapRef, (newVal) => {
      if (newVal === '') {
        mouseKeyMapRef.value = JSON.stringify(defaultMouseKeyMap, null, 2)
        dataSetting.value.mouseKeyMap = mouseKeyMapRef.value
        updateMouseMap(mouseKeyMapRef.value)
        message.info(contentText.value.intro242)
      } else {
        validateFingerMouseMap()
      }
    })
    onMounted(() => {
      chartDom = document.getElementById('main');
      myChart = echarts.init(chartDom);
      // 更新键盘图和数据
      handleUpdateValue(store.data.dataSetting.keymap)
      // 进行屏幕界面模拟演示
      if (screenInfo.value.length > 1) {
        // 初始化需要延时下，便于界面布局完毕
        setTimeout(() => {
          initContain(screenInfo.value.slice(1), allConfig.value); // 从第二个取到最后
        }, 100);

      }
    })
    //let preAnchor = null
    let myBorder = ref({
      General: true,
      KeyUI: false,
      StatPara: false,
      KeyMap: false,
      Save: false,
    })
    const scrollTo = (href: string) => {
      for (let k in myBorder.value) {
        myBorder.value[k] = false;
      }
      myBorder.value[href] = true
      // 原始组件会自动滚动到目标位置，先还原回去
      // if(preAnchor!=null)
      // {
      //   document.getElementById(preAnchor).scrollIntoView()  // 先滚回原来的位置
      // }
      // document.getElementById(href).scrollIntoView({ behavior: 'smooth' })
      // console.log( href + '---')
      // preAnchor = href
    }
    // 更新颜色相关的变量
    function updateColor(dialogHash, colorVal, flag = 0) {
      let color = colorVal.replace(/#/, '')
      if (flag == 0) {
        // 按键背景颜色
        dialogHash.guiBgcolor = color.substr(0, 6);
        dialogHash.guiOpacity = parseInt(color.substr(6, 2), 16).toString()
        dialogHash.guiBgTrans = (dialogHash.guiOpacity == 0) ? true : false   // 仅仅是表示背景透明
      } else if (flag == 1) {
        // 控制模块显示 背景颜色
        dialogHash.ctrlBgcolor = color.substr(0, 6);
        dialogHash.ctrlOpacity = parseInt(color.substr(6, 2), 16).toString()
      } else if (flag == 2) {
        // 字体颜色
        dialogHash.guiTextColor = color.substr(0, 6);
      } else if (flag == 3) {
        // 控制字体颜色
        dialogHash.ctrlTextColor = color.substr(0, 6);
      }
    }
    // 还原数据
    function resetPara() {
      store.data = deepCopy(store.preData);
      loadPara()
    }
    // 将数据进行转换和保存 allConfig,keyMappingRef,skipRecordRef,ctrlListRef,skipShowRef
    async function savePara() {
      let config = deepCopy(allConfig.value); // config配置文件，包含common 和 dialog
      if (config?.common == null) {
        return
      }
      myDialog.warning({
        title: contentText.value.intro83,
        positiveText: contentText.value.intro109,
        negativeText: contentText.value.intro110,
        maskClosable: false,
        onPositiveClick: async () => {
          str2Type(config.common, 1)
          str2Type(config.dialog, 1)

          // 转换keyList
          let keyList = KVListTo(keyMappingRef.value);
          dataSetting.value.appNameList = JSON.stringify(KVListTo(appNameListRef.value), null, 2);
          config.common.preAppNameList = JSON.stringify(KVListTo(preAppNameListRef.value), null, 2);
          // 需要将数据保存给服务器
          console.log('setPara')
          const saving = message.loading(contentText.value.intro75, { duration: 0 })
          let res = await ajax('setPara', { config, keyList, 'dataSetting': dataSetting.value })
          saving.destroy()
          if (res.code == 200) {
            message.success(contentText.value.intro76)
          } else {
            message.error(contentText.value.intro130)
            return
          }
          // 设置变量为新的数据
          // config的数据需要做一个转换才可以保存到PreData中
          str2Type(config.common, 0)
          str2Type(config.dialog, 0)
          store.preData.config = deepCopy(config)
          store.preData.keyList = deepCopy(keyList)
          // 需要应用最新键盘
          let mapDetailArr = keyboardValid()
          if (mapDetailArr.length > 0) {
            dataSetting.value.mapDetail = JSON.stringify(mapDetailArr)
          }
          // 验证 fingerKeyMap 和 mouseKeyMap
          if (!fingerMouseKeyValid()) {
            return
          }
          // 保存 fingerKeyMap 和 mouseKeyMap
          if (fingerKeyMapRef.value) {
            dataSetting.value.fingerKeyMap = fingerKeyMapRef.value;
            updateFingerMap(fingerKeyMapRef.value);
          }
          if (mouseKeyMapRef.value) {
            dataSetting.value.mouseKeyMap = mouseKeyMapRef.value;
            updateMouseMap(mouseKeyMapRef.value);
          }
          store.preData.dataSetting = deepCopy(dataSetting.value)
        }
      })
    }
    // 计算中修改全局变量的值，不推荐，但暂时这么用
    function changeDataInComputed(data, appNameListRef, preAppNameListRef, skipRecordRef, ctrlListRef, skipShowRef) {
      dataSetting.value.appNameList = JSON.stringify(KVListTo(appNameListRef.value), null, 2);
      data.config.common.preAppNameList = JSON.stringify(KVListTo(preAppNameListRef.value), null, 2);
      // 转换数组为字符串
      data.config.common.skipRecord = skipRecordRef.value.join('|')
      data.config.dialog.ctrlList = ctrlListRef.value.join('|')
      data.config.dialog.skipShow = skipShowRef.value.join('|')
    }
    // 计算差异
    const diffJsonList = computed(() => {
      const predata = <any>store.preData
      const data = <any>store.data
      let hash = {}
      if (allConfig.value == null || predata.config == null) {
        return hash
      }
      let keyList = KVListTo(keyMappingRef.value);
      // 对 appNameListRef 进行空格清理
      // validAppNameList(appNameListRef)
      // validAppNameList(preAppNameListRef)
      changeDataInComputed(data, appNameListRef, preAppNameListRef, skipRecordRef, ctrlListRef, skipShowRef)
      /* */
      // 对比 config.common ，config.dialog ,store.preData.keyList
      getDiffHash(hash, data.config.common, predata.config.common, contentText.value.menu?.setting1, contentText.value)
      getDiffHash(hash, data.config.dialog, predata.config.dialog, contentText.value.menu?.setting2, contentText.value)
      getDiffHash(hash, dataSetting.value, predata.dataSetting, contentText.value.menu?.setting3, contentText.value)
      //getDiffHash(hash,config.common,predata.config.common,contentText.value.menu?.setting3)
      getDiffHash(hash, JSON.stringify(keyList, null, 2), JSON.stringify(predata.keyList, null, 2), contentText.value.menu?.setting4, contentText.value)
      return hash
    })
    // 根据选项显示文本
    function handleUpdateValue(value: string) {
      const data = <any>store.data
      let isNew = true
      for (let v of data.keymaps) {
        if (v.mapName == value) {
          mapDetailRef.value = v.mapDetail
          handleUpdateDetail()
          isNew = false;
          break
        }
      }
      if (isNew) {
        mapDetailRef.value = ''
        keyboardSaveInfo.value = contentText.value.intro105
      } else {
        keyboardSaveInfo.value = contentText.value.intro108
      }
    }
    // fingerKeyMap 和 mouseKeyMap 有效性检查
    function fingerMouseKeyValid(): boolean {
      // 验证 fingerKeyMap
      if (fingerKeyMapRef.value) {
        try {
          const fingerMap = JSON.parse(fingerKeyMapRef.value)
          for (const key of Object.keys(fingerMap)) {
            if (!defaultFingerKeyNames.includes(key)) {
              message.error(`fingerKeyMap 键名 "${key}" 不规范，必须是: ${defaultFingerKeyNames.join(', ')}`)
              return false
            }
            if (!Array.isArray(fingerMap[key])) {
              message.error(`fingerKeyMap 的 "${key}" 必须是数组`)
              return false
            }
          }
        } catch (e) {
          message.error('fingerKeyMap JSON 格式错误: ' + (e as Error).message)
          return false
        }
      }
      // 验证 mouseKeyMap
      if (mouseKeyMapRef.value) {
        try {
          const mouseMap = JSON.parse(mouseKeyMapRef.value)
          for (const key of Object.keys(mouseMap)) {
            if (!defaultMouseKeyNames.includes(key)) {
              message.error(`mouseKeyMap 键名 "${key}" 不规范，必须是: ${defaultMouseKeyNames.join(', ')}`)
              return false
            }
            if (!Array.isArray(mouseMap[key])) {
              message.error(`mouseKeyMap 的 "${key}" 必须是数组`)
              return false
            }
          }
        } catch (e) {
          message.error('mouseKeyMap JSON 格式错误: ' + (e as Error).message)
          return false
        }
      }
      return true
    }
    // 进行有效性检查
    function keyboardValid() {
      let mapDetailArr = []
      try {
        mapDetailArr = JSON.parse(mapDetailRef.value)
        for (let v of mapDetailArr) {
          if (!(v instanceof Array) || v.length < 2 || v.length > 4) {
            keyboardDetail.value = contentText.value.intro102 + v
            return []
          }
          if (isNaN(v[0]) || isNaN(v[1])) {
            keyboardDetail.value = contentText.value.intro103 + v
            return []
          }
        }
      } catch (e) {
        keyboardDetail.value = contentText.value.intro101
        return []
      }
      keyboardDetail.value = '';
      //需要对  mapDetailRef.value 的内容格式化，便于编辑
      // 对于键盘数组进行格式化，方便查看
      mapDetailRef.value = `[\n${mapDetailArr.map(x => JSON.stringify(x)).join(',\n')}\n]`
      return mapDetailArr
    }
    // 输入内容变化
    function handleUpdateDetail() {
      let mapDetailArr = keyboardValid()
      if (mapDetailArr.length == 0) return;
      option.series[0].data = mapDetailArr.map(function (item) {
        let val: string | number = 0, key: string, keyMap;
        keyMap = item[3]
        if (item[2] == null) {
          val = '-'
        } else {
          key = item[2].toString()  // 界面显示的
          val = 0
        }
        // 用于产生显示在界面的文字内容
        // 用于产生显示在界面的文字内容
        let strKeyMap = '' // 配置了匹配键的
        if (keyMap != null) strKeyMap = ' (' + keyMap + ')'
        hashTxtData[item[0] + ',' + item[1]] = store.data.keyList[key] ?? key
        hashOriData[item[0] + ',' + item[1]] = key + strKeyMap
        // 将val 数据全部放到数组中，同于统计 max值
        return [item[0], item[1], val];
      })
      option && myChart.setOption(option);
    }
    // 将当前键盘应用到统计中
    function keyboardApply() {
      let mapDetailArr = keyboardValid()
      if (mapDetailArr.length == 0) return;
      (<any>store.preData).dataSetting.mapDetail = JSON.stringify(mapDetailArr)
      message.success(contentText.value.intro107)
    }
    function keyboardOptDialog(mapDetail, flag, info) {
      let mapName = dataSetting.value.keymap
      myDialog.warning({
        title: info + ' [' + mapName + ']',
        positiveText: contentText.value.intro109,
        negativeText: contentText.value.intro110,
        maskClosable: false,
        onPositiveClick: async () => {
          await ajax('optKeymap', { mapName, mapDetail, flag })
          message.success(info + contentText.value.intro111)
          // 需要刷新数据
          let data = <any>store.data; // 修改 data.keymaps
          let index = data.keymaps.findIndex(x => x.mapName == mapName)
          switch (flag) {
            case 0: // 删除
              data.keymaps.splice(index, 1)
              break;
            case 1: // 新增
              data.keymaps.push({ mapName, mapDetail })
              break;
            case 2: // 修改
              data.keymaps.splice(index, 1, { mapName, mapDetail })
              break;
          }
          //console.log(data.keymaps)
          loadPara()
        }
      })
    }
    function keyboardSave() {
      let mapDetail = keyboardValid()
      if (mapDetail.length == 0) return;
      let flag = (keyboardSaveInfo.value == contentText.value.intro105) ? 1 : 2; // 0=删除 1=新增 2=更新
      keyboardOptDialog(JSON.stringify(mapDetail), flag, keyboardSaveInfo.value)
    }
    function keyboardDelete() {
      keyboardOptDialog('', 0, contentText.value.intro106)
    }
    // 颜色需要特殊方式修改
    function handleUpdateColor(value, flag) {
      updateColor(allConfig.value.dialog, value, flag)
    }
    // 去掉空格等
    // function validAppNameList(targetRef) {
    //   setTimeout( function(){
    //     targetRef.value.forEach(x => {
    //       x.key = x.key.trim()
    //     });
    //   },1000)
    // }
    function openNewKeyPage() {
      const newWindow = window.open('/showKey.html', '_blank');
      if (!newWindow) {
        alert('弹窗被拦截，请允许弹窗权限');
        return;
      }
      newWindow.addEventListener('load', () => {
        newWindow.postMessage({ 'screen': JSON.stringify(screenInfo.value.slice(1)), 'config': JSON.stringify(allConfig.value) });
      });
    }
    return {
      keyboardApply,
      myBorder,
      scrollTo,
      allConfig,
      dataSetting,
      skipRecordRef,
      contentText,
      ctrlListRef,
      skipShowRef,
      allFontRef,
      screenNum,
      keyMappingRef,
      appNameListRef,
      screenInfo,
      //allData,
      savePara,
      diffJsonList,
      resetPara,
      keymapsRef,
      handleUpdateValue,
      mapDetailRef,
      handleUpdateDetail,
      keyboardDetail,
      keyboardSave,
      keyboardSaveInfo,
      keyboardDelete,
      guiBgcolorRef,
      guiTextColorRef,
      ctrlBgcolorRef,
      ctrlTextColorRef,
      handleUpdateColor,
      IPlinks,
      preAppNameListRef,
      changeContainSize,
      openNewKeyPage,
      fingerKeyMapRef,
      mouseKeyMapRef,
    }
  },
})
</script>
<style scoped>
@import "@/res/setting.css";

/* 同层级设置项分组：外层大缩进 + 内层子分组带边框 */
.setting-group {
  margin: 4px 0 4px 0;
  padding: 4px 0 4px 14px;
  border-left: 2px solid rgba(24, 160, 88, 0.35);
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.setting-subgroup {
  padding: 2px 8px 2px 10px;
  border-left: 1px dashed rgba(128, 128, 128, 0.35);
  background: rgba(128, 128, 128, 0.05);
  border-radius: 3px;
}
/* 暗色主题下边框/背景更明显 */
:global(.dark) .setting-group {
  border-left-color: rgba(24, 160, 88, 0.55);
}
:global(.dark) .setting-subgroup {
  border-left-color: rgba(200, 200, 200, 0.4);
  background: rgba(255, 255, 255, 0.04);
}
</style>
<style>
@import "@/../public/demo-screen.css";
</style>
