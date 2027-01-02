<template>
  <div>
    <div style="height: 120px ;margin-right: 90px;float: right;">
      <n-anchor affix :top="80" style="z-index: 10; font-size: 18px; " :bound="50" :show-rail="false" :ignore-gap="true"
        type='block' position='fix'>
        <n-anchor-link :title="contentText?.menu?.setting1" @click.prevent="scrollTo('General')" href="#General" />
        <n-anchor-link :title="contentText?.menu?.setting2" @click.prevent="scrollTo('KeyUI')" href="#KeyUI" />
        <n-anchor-link :title="contentText?.menu?.setting3" @click.prevent="scrollTo('StatPara')" href="#StatPara" />
        <n-anchor-link :title="contentText?.menu?.setting6" @click.prevent="scrollTo('KeyConfig')" href="#KeyConfig" />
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
          </n-list>
        </n-card>
        <h2 id="KeyConfig">{{ contentText?.menu?.setting6 }}</h2>
        <n-card :style="myBorder.KeyConfig ? 'border:1px #18a058 solid' : ''">
          <div class="intro">{{ contentText.intro304 }}</div>
          <n-list hoverable>
            <n-list-item>{{ contentText.intro274 }}<span class="var-tag">heatKeyboardStyle</span>
              <div class="intro">{{ contentText.intro303 }}</div>
              <template #suffix>
                <n-select v-model:value="dataSetting.heatKeyboardStyle" :options="[
                  { label: contentText.intro275, value: 0 },
                  { label: contentText.intro276, value: 1 }]" />
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro277 }}<span class="var-tag">heatColorMode</span>
              <div class="intro">{{ contentText.intro305 }}</div>
              <template #suffix>
                <n-space align="center" :wrap="true">
                  <n-select v-model:value="dataSetting.heatColorMode" style="width: 120px" :options="[
                    { label: contentText.intro279, value: 1 },
                    { label: contentText.intro278, value: 0 }]" />
                  <n-color-picker v-model:value="dataSetting.heatColorFrom" :modes="['hex']" :show-alpha="false"
                    style="width: 120px" />
                  <n-color-picker v-if="isParamColorGradient" v-model:value="dataSetting.heatColorMid" :modes="['hex']"
                    :show-alpha="false" style="width: 120px" />
                  <n-color-picker v-if="isParamColorGradient" v-model:value="dataSetting.heatColorTo" :modes="['hex']"
                    :show-alpha="false" style="width: 120px" />
                  <div class="heat-color-bar" :style="{ background: heatColorBarCss }"></div>
                </n-space>
              </template>
            </n-list-item>
            <n-list-item>{{ contentText.intro323 }}<span class="var-tag">heatValueMode</span>
              <div class="intro">{{ contentText.intro324 }}</div>
              <template #suffix>
                <n-select v-model:value="dataSetting.heatValueMode" style="width: 120px" :options="[
                  { label: contentText.intro325, value: 0 },
                  { label: contentText.intro326, value: 1 }]" />
              </template>
            </n-list-item>
            <!-- 参数键盘：数据统计键盘 -->
            <div v-show="!isImageKeyboardStyle">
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
            </div>
            <!-- 图片键盘 -->
            <div v-if="isImageKeyboardStyle" class="img-keyboard-editor">
              <!-- 基准宽度、基准高度、是否显示按键：各占一行，位于选择图片上方 -->
              <div class="img-param-row">
                <span class="var-tag">baseWidth</span>
                <span class="intro">{{ contentText.intro310 }}</span>
                <n-input-number v-model:value="imageCfg.baseWidth" :min="1" :max="500" :step="1" size="small"
                  style="width: 120px" />
              </div>
              <div class="img-param-row">
                <span class="var-tag">baseHeight</span>
                <span class="intro">{{ contentText.intro311 }}</span>
                <n-input-number v-model:value="imageCfg.baseHeight" :min="1" :max="500" :step="1" size="small"
                  style="width: 120px" />
              </div>
              <div class="img-param-row">
                <span class="var-tag">showKeyLabel</span>
                <span class="intro">{{ contentText.intro312 }}：{{ contentText.intro313 }}</span>
                <n-switch v-model:value="imageCfg.showKeyLabel" :round="false" />
              </div>
              <div class="img-param-row">
                <span class="var-tag">blurEffect</span>
                <span class="intro">{{ contentText.intro315 }}</span>
                <n-select :value="imageCfg.blurEffect" size="small" style="width: 160px" :options="blurEffectOptions"
                  @update:value="onBlurEffectChange" />
              </div>
              <div class="img-param-row">
                <span class="var-tag">blurValue</span>
                <span class="intro">{{ contentText.intro316 }}</span>
                <n-input-number v-model:value="imageCfg.blurValue" :min="0" :max="120" :step="1" size="small"
                  style="width: 120px" />
              </div>
              <n-space align="center" :wrap="true">
                <n-button type="info" size="small" @click="pickImage">{{ contentText.intro282 }}</n-button>
                <!-- 内置模板：一键套用内置键盘图片与按键坐标 -->
                <span class="intro">{{ contentText.intro319 }}</span>
                <n-button v-for="tpl in demoTemplates" :key="tpl.id" size="small"
                  @click="applyDemoTemplate(tpl)">{{ tpl.name }}</n-button>
                <n-button v-if="imageCfg.image" size="small" @click="clearImage">{{ contentText.intro283 }}</n-button>
                <span v-if="imageCfg.image" class="intro">{{ imageCfg.imageName }} ({{ imageSizeText }})</span>
                <input ref="fileInputRef" type="file" accept="image/*" style="display: none" @change="onFileChange" />
              </n-space>
              <div v-if="!imageCfg.image" class="error" style="margin-top: 8px;">{{ contentText.intro284 }}</div>
              <template v-else>
                <div class="img-editor-flex">
                  <div class="img-stage" ref="stageRef" @dragover.prevent @drop.prevent="onDropKey">
                    <img ref="imgRef" :src="imageCfg.image" class="img-stage-img" draggable="false"
                      @click="selectedKeys = []" />
                    <div v-for="(k, i) in imageCfg.keys" :key="k.key"
                      :class="['img-key-bar', selectedKeys.indexOf(k.key) > -1 ? 'img-key-bar-active' : '']"
                      :style="editorBarStyle(k)" :title="keyBarTip(k)" @mousedown="startMoveKey(i, $event)">
                      <span class="img-key-bar-txt">{{ k.key }}</span>
                    </div>
                  </div>
                  <div class="img-key-list">
                    <div class="intro">{{ contentText.intro285 }}</div>
                    <n-input v-model:value="keySearch" size="small" clearable :placeholder="contentText.intro306"
                      style="width: 100%; margin: 6px 0;" />
                    <div class="key-chip-list">
                      <div v-for="k in filteredKeyList" :key="k" class="key-chip" draggable="true"
                        @dragstart="onKeyDragStart($event, k)">{{ k }}</div>
                    </div>
                  </div>
                </div>
                <div class="img-key-config">
                  <template v-if="imageCfg.keys.length > 0">
                    <div class="intro">{{ contentText.intro289 }}</div>
                    <!-- 仅显示当前选中的按键，未选中时给出提示；JSON 中始终保留全部按键 -->
                    <template v-if="selectedKeyRows.length > 0">
                      <div class="img-key-row img-key-head">
                        <span>Key</span><span>{{ contentText.intro290 }}</span><span>{{ contentText.intro291 }}</span>
                        <span>{{ contentText.intro292 }}</span><span>{{ contentText.intro293 }}</span>
                        <span>{{ contentText.intro294 }}</span><span>{{ contentText.intro298 }}</span><span></span>
                      </div>
                      <div v-for="item in selectedKeyRows" :key="item.k.key" class="img-key-row">
                        <span class="img-key-name">{{ item.k.key }}</span>
                        <n-input-number v-model:value="item.k.x" :precision="1" :show-button="false" size="tiny" />
                        <n-input-number v-model:value="item.k.y" :precision="1" :show-button="false" size="tiny" />
                        <n-input-number v-model:value="item.k.wMul" :min="0.1" :max="20" :step="0.25" size="tiny" />
                        <n-input-number v-model:value="item.k.hMul" :min="0.1" :max="20" :step="0.25" size="tiny" />
                        <n-input-number v-model:value="item.k.value" :min="0" :max="100" :step="1" size="tiny" />
                        <n-input-number v-model:value="item.k.blur" :min="0" :max="120" :step="1" size="tiny" />
                        <n-button size="tiny" type="error" quaternary :title="contentText.intro307"
                          @click="removeKey(item.index)">×</n-button>
                      </div>
                    </template>
                    <div v-else class="intro">{{ contentText.intro314 }}</div>
                  </template>
                  <!-- 已放置按键的数据内容：与上方 UI 双向同步 -->
                  <div style="margin-top: 8px;">
                    <span class="var-tag">baseWidth / baseHeight / blurEffect / blurValue / keys</span>
                    <span class="intro" style="margin-left: 6px;">{{ contentText.intro308 }}</span>
                    <!-- 下载 AI 生成按键 JSON 的说明文档（醒目按钮） -->
                    <n-button type="primary" size="small" style="margin-left: 8px;" @click="downloadSkillMd">
                      <template #icon>
                        <n-icon :component="DownloadOutline" />
                      </template>
                      {{ contentText.intro322 }}
                    </n-button>
                    <n-input v-model:value="imageKeysJsonRef" type="textarea" show-count size="medium" rows="8"
                      style="width: 100%; margin-top: 4px;" @focus="imageKeysEditing = true"
                      @blur="onImageKeysJsonBlur" />
                    <div class="error" v-if="imageKeysJsonError">{{ imageKeysJsonError }}</div>
                  </div>
                </div>
              </template>
            </div>
            <!-- 手指按键映射，与键盘配置分开 -->
            <div class="setting-group finger-map-group">
              <div style="display: flex; flex-direction: row; gap: 20px; flex-wrap: wrap;">
                <div>
                  <n-list-item>{{ contentText?.intro235 }}<span class="var-tag">fingerKeyMap</span></n-list-item>
                  <n-input v-model:value="fingerKeyMapRef" type="textarea" placeholder="fingerKeyMap JSON" show-count
                    size="medium" rows="8" style="min-width: 450px" />
                </div>
                <div>
                  <n-list-item>{{ contentText?.intro236 }}<span class="var-tag">mouseKeyMap</span></n-list-item>
                  <n-input v-model:value="mouseKeyMapRef" type="textarea" placeholder="mouseKeyMap JSON" show-count
                    size="medium" rows="8" style="min-width: 300px" />
                </div>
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
import { defineComponent, onMounted, onUnmounted, PropType, ref, computed, watch, Ref, nextTick } from 'vue'
import { useMessage, useDialog } from 'naive-ui';
import content from '../../content.js';
import mapping from '../../mapping.js';
import { setLangText, initContain, updateWinOpt, changeContainSize } from '@/../public/showAnimateUI.js';
import { storeToRefs } from 'pinia'
import { useAustinStore } from '../../App.vue'
import {
  deepCopy, ajax, str2Type, splitArr, updateFingerMap, updateMouseMap
  , defaultFingerKeyNames, defaultMouseKeyNames, defaultFingerKeyMap, defaultMouseKeyMap
  , standardKeyNames, parseImageKeyboard, heatColorRange, heatBarColor, heatValueRatio, defaultBlurValue, imageBarStyle
  , HEAT_COLOR_FROM, HEAT_COLOR_MID, HEAT_COLOR_TO, HEAT_COLOR_EMPTY
} from '@/common.ts'
import CodeDiff from './CodeDiff.vue'
import { DownloadOutline } from '@vicons/ionicons5'
// 内置图片键盘模板：图片与按键 JSON 一并打包进静态资源
import macDemoImg from '@/res/demo/mac.webp'
import macDemoJson from '@/res/demo/mac-keyboard-1200.json'
import fullDemoImg from '@/res/demo/full.webp'
import fullDemoJson from '@/res/demo/full-keyboard.json'
// AI 生成按键 JSON 的说明文档（提供下载）
import skillMdText from '@/res/demo/skill.md?raw'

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

// 新建空的图片键盘配置
function createEmptyImageCfg() {
  return {
    image: '',
    imageName: '',
    imgW: 0,
    imgH: 0,
    origW: 0,
    origH: 0,
    baseWidth: 30,
    baseHeight: 30,
    showKeyLabel: false,
    blurEffect: 'gauss',
    blurValue: defaultBlurValue(30, 'gauss'),
    keys: [] as any[]
  }
}
// 按键坐标基准尺寸：优先使用原图真实尺寸（图片可能被压缩保存）
function imageRefSize(cfg: any) {
  return {
    w: Number(cfg.origW) > 0 ? Number(cfg.origW) : Number(cfg.imgW) || 0,
    h: Number(cfg.origH) > 0 ? Number(cfg.origH) : Number(cfg.imgH) || 0
  }
}

// 图片键盘差异摘要：差异对比中不展示图片内容本身，但保留按键数据便于对比
function imageKeyboardSummary(val: any) {
  const cfg = parseImageKeyboard(val)
  if (cfg == null) return ''
  const keyDesc = cfg.keys.map(k => `${k.key} x:${k.x} y:${k.y} w:${k.wMul} h:${k.hMul} v:${k.value}`
    + (k.blur > 0 ? ` blur:${k.blur}` : '')).join('; ')
  return `${cfg.imageName || '-'} ${cfg.imgW}x${cfg.imgH} base:${cfg.baseWidth}x${cfg.baseHeight} label:${cfg.showKeyLabel ? 1 : 0}`
    + ` blur:${cfg.blurEffect}/${cfg.blurValue}`
    + (keyDesc ? ` | ${keyDesc}` : '')
}

// 规范并校验已放置按键的数据内容，返回 null 表示格式不合法
function normalizeImageKeys(arr: any[]) {
  const keys: any[] = []
  const seen = new Set<string>()
  for (const item of arr) {
    if (!item || typeof item !== 'object' || item.key == null || String(item.key) === '') {
      return null
    }
    const key = String(item.key)
    if (seen.has(key)) {
      return null
    }
    seen.add(key)
    keys.push({
      key,
      x: Number(item.x) || 0,
      y: Number(item.y) || 0,
      wMul: Number(item.wMul) > 0 ? Number(item.wMul) : 1,
      hMul: Number(item.hMul) > 0 ? Number(item.hMul) : 1,
      value: Math.max(0, Math.min(100, Number(item.value) || 0)),
      blur: Number(item.blur) > 0 ? Number(item.blur) : 0
    })
  }
  return keys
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
    // 图片键盘编辑器状态
    const imageCfg = ref<any>(createEmptyImageCfg())
    const selectedKeys = ref<string[]>([])   // 当前选中的按键（Shift 可多选，选中后可一起拖动或用方向键微调）
    const keySearch = ref('')
    const imageKeysJsonRef = ref('[]')      // 已放置按键的数据内容
    const imageKeysEditing = ref(false)     // 数据内容是否正在编辑
    const imageKeysJsonError = ref('')
    const fileInputRef = ref<HTMLInputElement | null>(null)
    const stageRef = ref<HTMLDivElement | null>(null)
    const imgRef = ref<HTMLImageElement | null>(null)

    let IPlinks = []   // IP地址清单

    // ==================== 键盘配置（参数键盘 / 图片键盘）====================
    // 是否使用图片键盘
    const isImageKeyboardStyle = computed(() => Number(dataSetting.value.heatKeyboardStyle) === 1)
    // 是否使用彩色渐变（否则为单色）
    const isParamColorGradient = computed(() => Number(dataSetting.value.heatColorMode) !== 0)
    // 颜色条预览
    const heatColorBarCss = computed(() => {
      const from = dataSetting.value.heatColorFrom || HEAT_COLOR_FROM
      const mid = dataSetting.value.heatColorMid || HEAT_COLOR_MID
      const to = dataSetting.value.heatColorTo || HEAT_COLOR_TO
      if (!isParamColorGradient.value) {
        return `linear-gradient(90deg, ${HEAT_COLOR_EMPTY}, ${from})`
      }
      return `linear-gradient(90deg, ${from}, ${mid}, ${to})`
    })
    // 图片尺寸说明：图片被压缩保存时同时展示原图尺寸（按键坐标的原图基准）
    const imageSizeText = computed(() => {
      const cfg = imageCfg.value
      if (!cfg.origW || !cfg.origH || (cfg.origW === cfg.imgW && cfg.origH === cfg.imgH)) {
        return `${cfg.imgW}×${cfg.imgH}`
      }
      return `${cfg.origW}×${cfg.origH} → ${cfg.imgW}×${cfg.imgH}`
    })
    // 已放置按键配置列表：只列出当前选中的按键（JSON 中始终保留全部按键）
    const selectedKeyRows = computed(() => {
      const set = selectedKeys.value
      return imageCfg.value.keys
        .map((k: any, index: number) => ({ k, index }))
        .filter((item: any) => set.indexOf(item.k.key) > -1)
    })
    // 内置图片键盘模板（图片 + 按键 JSON 打包在静态资源中）
    const demoTemplates = computed(() => [
      { id: 'mac', imageName: 'mac.webp', name: contentText.value.intro320, src: macDemoImg, data: macDemoJson },
      { id: 'full', imageName: 'full.webp', name: contentText.value.intro321, src: fullDemoImg, data: fullDemoJson }
    ])
    // 模糊特效下拉选项
    const blurEffectOptions = computed(() => [
      { label: contentText.value.intro317, value: 'gauss' },
      { label: contentText.value.intro318, value: 'radial' }
    ])
    // 切换模糊特效：模糊度回到该特效的默认值（高斯 = baseWidth/10，径向 = baseWidth/2）
    function onBlurEffectChange(effect: string) {
      imageCfg.value.blurEffect = effect
      imageCfg.value.blurValue = defaultBlurValue(imageCfg.value.baseWidth, effect)
    }
    // 可放置的按键清单：已放置的按键从清单中移除
    const filteredKeyList = computed(() => {
      const placed = new Set<string>(imageCfg.value.keys.map((k: any) => k.key))
      const search = keySearch.value.trim().toLowerCase()
      return standardKeyNames.filter(k => !placed.has(k)
        && (search === '' || k.toLowerCase().indexOf(search) > -1))
    })
    // 鼠标悬停按键时显示的坐标信息，数值与下方配置表格、按键数据 JSON 保持一致
    function keyBarTip(k: any) {
      return `${k.key}  x:${k.x} y:${k.y} wMul:${k.wMul} hMul:${k.hMul}`
    }
    // 设置界面中图片上热力条的预览样式
    function editorBarStyle(k: any) {
      const cfg = imageCfg.value
      const ref = imageRefSize(cfg)
      if (!ref.w || !ref.h) {
        return {}
      }
      const value = Math.max(0, Math.min(100, Number(k.value) || 0))
      return imageBarStyle({ ...cfg, origW: ref.w, origH: ref.h }, k, heatBarColor(dataSetting.value, value, 100),
        heatValueRatio(dataSetting.value, value, 0, 100))
    }
    // 选择本地图片
    function pickImage() {
      fileInputRef.value?.click()
    }
    // 清除已选择的图片
    function clearImage() {
      myDialog.warning({
        title: contentText.value.intro283,
        content: contentText.value.intro300,
        positiveText: contentText.value.intro109,
        negativeText: contentText.value.intro110,
        onPositiveClick: () => {
          imageCfg.value = createEmptyImageCfg()
        }
      })
    }
    function onFileChange(ev: Event) {
      const input = ev.target as HTMLInputElement
      const file = input.files && input.files[0]
      input.value = ''  // 允许重复选择同一文件
      if (!file) return
      const doLoad = () => loadImageFile(file)
      if (imageCfg.value.image && imageCfg.value.keys.length > 0) {
        myDialog.warning({
          title: contentText.value.intro282,
          content: contentText.value.intro300,
          positiveText: contentText.value.intro109,
          negativeText: contentText.value.intro110,
          onPositiveClick: doLoad
        })
      } else {
        doLoad()
      }
    }
    // 把图片元素压缩为 dataURL 并写入配置（加载本地图片与内置模板共用）
    function loadImageElement(img: HTMLImageElement, imageName: string) {
      const maxW = 1200
      const scale = img.naturalWidth > maxW ? maxW / img.naturalWidth : 1
      const w = Math.max(1, Math.round(img.naturalWidth * scale))
      const h = Math.max(1, Math.round(img.naturalHeight * scale))
      const canvas = document.createElement('canvas')
      canvas.width = w
      canvas.height = h
      const ctx = canvas.getContext('2d')
      if (ctx == null) {
        message.error(contentText.value.intro302)
        return
      }
      ctx.drawImage(img, 0, 0, w, h)
      let dataUrl = canvas.toDataURL('image/webp', 0.88)
      if (dataUrl.indexOf('data:image/webp') !== 0) {
        dataUrl = canvas.toDataURL('image/png')
      }
      imageCfg.value = {
        image: dataUrl,
        imageName,
        imgW: w,
        imgH: h,
        // 按键坐标统一使用原图真实像素，展示时再按百分比换算到压缩后的图片上
        origW: img.naturalWidth,
        origH: img.naturalHeight,
        baseWidth: imageCfg.value.baseWidth || 30,
        baseHeight: imageCfg.value.baseHeight || 30,
        blurEffect: imageCfg.value.blurEffect || 'gauss',
        blurValue: imageCfg.value.blurValue || 0,
        keys: []
      }
    }
    // 读取本地图片并压缩为 dataURL，保存图片内容与基准尺寸
    function loadImageFile(file: File) {
      const reader = new FileReader()
      reader.onload = () => {
        const img = new Image()
        img.onload = () => loadImageElement(img, file.name)
        img.onerror = () => message.error(contentText.value.intro302)
        img.src = reader.result as string
      }
      reader.onerror = () => message.error(contentText.value.intro302)
      reader.readAsDataURL(file)
    }
    // 套用内置模板：载入内置图片并覆盖为模板的按键数据
    function applyDemoTemplate(tpl: any) {
      const doLoad = () => {
        const img = new Image()
        img.onload = () => {
          loadImageElement(img, tpl.imageName)
          const data: any = tpl.data || {}
          if (Number(data.baseWidth) > 0) {
            imageCfg.value.baseWidth = Number(data.baseWidth)
          }
          if (Number(data.baseHeight) > 0) {
            imageCfg.value.baseHeight = Number(data.baseHeight)
          }
          imageCfg.value.keys = normalizeImageKeys(data.keys) ?? []
          selectedKeys.value = []
        }
        img.onerror = () => message.error(contentText.value.intro302)
        img.src = tpl.src
      }
      if (imageCfg.value.image && imageCfg.value.keys.length > 0) {
        myDialog.warning({
          title: contentText.value.intro282,
          content: contentText.value.intro300,
          positiveText: contentText.value.intro109,
          negativeText: contentText.value.intro110,
          onPositiveClick: doLoad
        })
      } else {
        doLoad()
      }
    }
    // 下载 skill.md：说明可用 AI 按图片生成按键 JSON
    function downloadSkillMd() {
      const blob = new Blob([skillMdText], { type: 'text/markdown;charset=utf-8' })
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = 'skill.md'
      a.click()
      URL.revokeObjectURL(url)
    }
    // 拖拽按键开始
    function onKeyDragStart(ev: DragEvent, key: string) {
      ev.dataTransfer?.setData('text/plain', key)
      if (ev.dataTransfer) {
        ev.dataTransfer.effectAllowed = 'copy'
      }
    }
    // 拖拽按键到图片上放置，记录相对图片的坐标
    function onDropKey(ev: DragEvent) {
      const key = ev.dataTransfer?.getData('text/plain')
      // 坐标统一以图片左上角为 0,0 起点，使用图片自身矩形避免边框产生偏移
      const target = imgRef.value ?? stageRef.value
      if (!key || !target || standardKeyNames.indexOf(key) < 0) return
      if (imageCfg.value.keys.some((k: any) => k.key === key)) {
        message.warning(contentText.value.intro301)
        return
      }
      const cfg = imageCfg.value
      const rect = target.getBoundingClientRect()
      const ref = imageRefSize(cfg)
      if (!ref.w || !ref.h || rect.width <= 0 || rect.height <= 0) return
      // 鼠标位置换算成原图真实像素坐标
      const x = (ev.clientX - rect.left) / rect.width * ref.w
      const y = (ev.clientY - rect.top) / rect.height * ref.h
      cfg.keys.push({
        key,
        x: Math.round(Math.max(0, Math.min(ref.w, x)) * 10) / 10,
        y: Math.round(Math.max(0, Math.min(ref.h, y)) * 10) / 10,
        wMul: 1,
        hMul: 1,
        value: Math.floor(Math.random() * 70) + 20,  // 默认 20-90 随机热力值
        blur: 0
      })
      // 新放置的按键自动选中，可直接用方向键微调
      selectedKeys.value = [key]
    }
    // 拖动已放置的按键调整位置：Shift+点击可多选，选中多个时一起移动
    function startMoveKey(index: number, ev: MouseEvent) {
      ev.preventDefault()
      const target = imgRef.value ?? stageRef.value
      const cfg = imageCfg.value
      const ref = imageRefSize(cfg)
      if (!target || !ref.w || !ref.h) return
      const k = cfg.keys[index]
      if (k == null) return
      // Shift+点击：在该按键上增减选中状态；普通点击：未选中时改为只选它
      if (ev.shiftKey) {
        if (selectedKeys.value.indexOf(k.key) > -1) {
          selectedKeys.value = selectedKeys.value.filter(item => item !== k.key)
          return  // 取消选中时不触发拖动
        }
        selectedKeys.value = [...selectedKeys.value, k.key]
      } else if (selectedKeys.value.indexOf(k.key) < 0) {
        selectedKeys.value = [k.key]
      }
      // 结束输入框焦点，避免方向键被输入框占用
      const active = document.activeElement as HTMLElement | null
      if (active && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA')) {
        active.blur()
      }
      const rect = target.getBoundingClientRect()
      if (rect.width <= 0 || rect.height <= 0) return
      const startX = ev.clientX, startY = ev.clientY
      // 参与拖动的按键及其起始坐标（多选时整组一起移动）
      const moving = cfg.keys.filter((item: any) => selectedKeys.value.indexOf(item.key) > -1)
        .map((item: any) => ({ key: item, x: Number(item.x) || 0, y: Number(item.y) || 0 }))
      // 显示尺寸换算到原图真实像素
      const sx = ref.w / rect.width
      const sy = ref.h / rect.height
      const onMove = (e: MouseEvent) => {
        const dx = (e.clientX - startX) * sx
        const dy = (e.clientY - startY) * sy
        moving.forEach(p => {
          p.key.x = Math.round(Math.max(0, Math.min(ref.w, p.x + dx)) * 10) / 10
          p.key.y = Math.round(Math.max(0, Math.min(ref.h, p.y + dy)) * 10) / 10
        })
      }
      const onUp = () => {
        window.removeEventListener('mousemove', onMove)
        window.removeEventListener('mouseup', onUp)
      }
      window.addEventListener('mousemove', onMove)
      window.addEventListener('mouseup', onUp)
    }
    // 移除已放置的按键
    function removeKey(index: number) {
      const k = imageCfg.value.keys[index]
      if (k != null) {
        selectedKeys.value = selectedKeys.value.filter(item => item !== k.key)
      }
      imageCfg.value.keys.splice(index, 1)
    }
    // 选中按键的方向键微调：方向键移动 1px，按住 Shift 移动 10px（单位为原图像素），多选时一起移动
    function onImageKeyKeydown(e: KeyboardEvent) {
      if (selectedKeys.value.length === 0) return
      if (e.key === 'Escape') {
        selectedKeys.value = []
        return
      }
      const dirs: Record<string, number[]> = {
        ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1]
      }
      const dir = dirs[e.key]
      if (dir == null) return
      // 输入框内的方向键用于编辑数值，不参与按键位置移动
      const el = e.target as HTMLElement | null
      if (el != null && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable)) return
      const moving = imageCfg.value.keys.filter((item: any) => selectedKeys.value.indexOf(item.key) > -1)
      if (moving.length === 0) return
      const size = imageRefSize(imageCfg.value)
      if (!size.w || !size.h) return
      e.preventDefault()
      const step = e.shiftKey ? 10 : 1
      moving.forEach((k: any) => {
        k.x = Math.round(Math.max(0, Math.min(size.w, Number(k.x) + dir[0] * step)) * 10) / 10
        k.y = Math.round(Math.max(0, Math.min(size.h, Number(k.y) + dir[1] * step)) * 10) / 10
      })
    }
    // 序列化图片键盘配置：未选择图片时返回空串，避免产生无意义的差异
    function serializeImageCfg() {
      const v = imageCfg.value
      if (!v.image && (!v.keys || v.keys.length === 0)) {
        return ''
      }
      return JSON.stringify(v)
    }
    // 图片键盘配置变化时同步到 dataSetting，保存时写入数据库
    watch(imageCfg, () => {
      if (dataSetting.value == null) return
      const str = serializeImageCfg()
      if (str !== (dataSetting.value.heatImageKeyboard ?? '')) {
        dataSetting.value.heatImageKeyboard = str
      }
    }, { deep: true })
    // 按键数据内容：基准宽度、基准高度、模糊特效与按键数组一并输出，与保存的配置结构一致
    function serializeKeysJson() {
      return JSON.stringify({
        baseWidth: imageCfg.value.baseWidth,
        baseHeight: imageCfg.value.baseHeight,
        blurEffect: imageCfg.value.blurEffect,
        blurValue: imageCfg.value.blurValue,
        keys: imageCfg.value.keys
      }, null, 2)
    }
    // 已放置按键的数据内容 <-> UI 双向同步：UI 改动刷新数据内容
    watch(() => [imageCfg.value.baseWidth, imageCfg.value.baseHeight, imageCfg.value.blurEffect,
    imageCfg.value.blurValue, imageCfg.value.keys], () => {
      if (imageKeysEditing.value) return  // 正在编辑数据内容时不覆盖用户输入
      imageKeysJsonRef.value = serializeKeysJson()
    }, { deep: true, immediate: true })
    // 数据内容改动同步回 UI（失焦时规范化显示）
    watch(imageKeysJsonRef, (str) => {
      if (!imageKeysEditing.value) return
      try {
        const data = JSON.parse(str)
        // 兼容旧格式：仅按键数组时只更新按键
        const arr = Array.isArray(data) ? data : (data && Array.isArray(data.keys) ? data.keys : null)
        if (arr == null) {
          imageKeysJsonError.value = contentText.value.intro309
          return
        }
        const keys = normalizeImageKeys(arr)
        if (keys == null) {
          imageKeysJsonError.value = contentText.value.intro309
          return
        }
        imageKeysJsonError.value = ''
        imageCfg.value.keys = keys
        if (!Array.isArray(data)) {
          const bw = Number(data.baseWidth)
          const bh = Number(data.baseHeight)
          const bv = Number(data.blurValue)
          if (bw > 0) imageCfg.value.baseWidth = bw
          if (bh > 0) imageCfg.value.baseHeight = bh
          if (bv >= 0 && data.blurValue !== undefined) imageCfg.value.blurValue = bv
          if (data.blurEffect === 'gauss' || data.blurEffect === 'radial') {
            imageCfg.value.blurEffect = data.blurEffect
          }
        }
      } catch (e) {
        imageKeysJsonError.value = contentText.value.intro309 + ': ' + (e as Error).message
      }
    })
    // 数据内容失焦：结束编辑并用最新数据规范化显示
    function onImageKeysJsonBlur() {
      imageKeysEditing.value = false
      imageKeysJsonRef.value = serializeKeysJson()
    }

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
      // 加载图片键盘配置
      const imgCfg = parseImageKeyboard(data.dataSetting.heatImageKeyboard);
      imageCfg.value = imgCfg == null ? createEmptyImageCfg() : {
        image: imgCfg.image,
        imageName: imgCfg.imageName,
        imgW: imgCfg.imgW,
        imgH: imgCfg.imgH,
        origW: imgCfg.origW,
        origH: imgCfg.origH,
        baseWidth: imgCfg.baseWidth,
        baseHeight: imgCfg.baseHeight,
        showKeyLabel: imgCfg.showKeyLabel,
        blurEffect: imgCfg.blurEffect,
        blurValue: imgCfg.blurValue,
        keys: imgCfg.keys
      };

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
    // 键盘预览图表懒初始化：图片键盘模式下容器隐藏，切回参数键盘时再创建
    function initKeyboardChart() {      if (isImageKeyboardStyle.value) return
      chartDom = document.getElementById('main');
      if (chartDom == null) return
      if (myChart == null) {
        myChart = echarts.init(chartDom);
      } else {
        myChart.resize()
      }
      if (mapDetailRef.value) {
        handleUpdateDetail()
      }
    }
    // 热力颜色变化时刷新预览图表
    function applyHeatColorToChart() {
      option.visualMap.inRange = { color: heatColorRange(dataSetting.value) }
      if (myChart) {
        myChart.setOption(option)
      }
    }
    watch([() => dataSetting.value.heatColorMode, () => dataSetting.value.heatColorFrom,
      () => dataSetting.value.heatColorMid, () => dataSetting.value.heatColorTo], () => {
      applyHeatColorToChart()
    })
    watch(isImageKeyboardStyle, (val) => {
      if (!val) {
        nextTick(() => initKeyboardChart())
      }
    })
    onMounted(() => {
      // 选中按键后用方向键微调位置
      window.addEventListener('keydown', onImageKeyKeydown)
      // 参数键盘需要初始化预览图表；图片键盘模式稍后切回时再创建
      if (!isImageKeyboardStyle.value) {
        initKeyboardChart()
      }
      // 更新键盘图和数据（无图表时只更新文本定义）
      handleUpdateValue(store.data.dataSetting.keymap)
      // 进行屏幕界面模拟演示
      if (screenInfo.value.length > 1) {
        // 初始化需要延时下，便于界面布局完毕
        setTimeout(() => {
          initContain(screenInfo.value.slice(1), allConfig.value); // 从第二个取到最后
        }, 100);

      }
    })
    onUnmounted(() => {
      window.removeEventListener('keydown', onImageKeyKeydown)
    })
    //let preAnchor = null
    let myBorder = ref({
      General: true,
      KeyUI: false,
      StatPara: false,
      KeyConfig: false,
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
          // 同步图片键盘配置（图片位置、基准尺寸、按键坐标与倍数等）到 dataSetting
          dataSetting.value.heatImageKeyboard = serializeImageCfg();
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
      // dataSetting 中的热力键盘参数单独归入「键盘配置」，图片内容只展示摘要避免差异面板过大
      const heatKeys = ['heatKeyboardStyle', 'heatColorMode', 'heatColorFrom', 'heatColorMid', 'heatColorTo',
        'heatValueMode', 'heatImageKeyboard']
      const dsNow: any = {}, dsPre: any = {}
      for (const k in dataSetting.value) {
        if (heatKeys.indexOf(k) < 0) dsNow[k] = dataSetting.value[k]
      }
      for (const k in (predata.dataSetting ?? {})) {
        if (heatKeys.indexOf(k) < 0) dsPre[k] = predata.dataSetting[k]
      }
      const heatNow: any = {}, heatPre: any = {}
      heatKeys.forEach(k => {
        heatNow[k] = k === 'heatImageKeyboard' ? imageKeyboardSummary(dataSetting.value[k]) : dataSetting.value[k]
        heatPre[k] = k === 'heatImageKeyboard' ? imageKeyboardSummary(predata.dataSetting?.[k]) : predata.dataSetting?.[k]
      })
      getDiffHash(hash, dsNow, dsPre, contentText.value.menu?.setting3, contentText.value)
      getDiffHash(hash, heatNow, heatPre, contentText.value.menu?.setting6, contentText.value)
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
      // 热力颜色（参数键盘/图片键盘均生效）
      option.visualMap.inRange = { color: heatColorRange(dataSetting.value) }
      if (myChart) {
        myChart.setOption(option)
      }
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
      // 键盘配置（图片键盘）
      isImageKeyboardStyle,
      isParamColorGradient,
      heatColorBarCss,
      filteredKeyList,
      selectedKeyRows,
      blurEffectOptions,
      onBlurEffectChange,
      demoTemplates,
      applyDemoTemplate,
      downloadSkillMd,
      DownloadOutline,
      imageCfg,
      imageSizeText,
      selectedKeys,
      keySearch,
      imageKeysJsonRef,
      imageKeysEditing,
      imageKeysJsonError,
      fileInputRef,
      stageRef,
      imgRef,
      editorBarStyle,
      keyBarTip,
      pickImage,
      clearImage,
      onFileChange,
      onKeyDragStart,
      onDropKey,
      startMoveKey,
      removeKey,
      onImageKeysJsonBlur,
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

/* ===== 键盘配置：热力颜色条与图片键盘编辑器 ===== */
.heat-color-bar {
  width: 180px;
  height: 20px;
  border-radius: 4px;
  border: 1px solid rgba(128, 128, 128, 0.35);
}
.img-keyboard-editor {
  padding: 8px 0 4px 0;
}
/* 基准宽度、基准高度、是否显示按键：每项单独一行 */
.img-param-row {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 32px;
}
.img-editor-flex {
  display: flex;
  gap: 16px;
  align-items: flex-start;
  margin-top: 10px;
}
.img-stage {
  position: relative;
  flex: 0 0 auto;
  max-width: 62%;
  border: 1px dashed rgba(128, 128, 128, 0.45);
  border-radius: 6px;
  overflow: hidden;
  background: rgba(128, 128, 128, 0.06);
}
.img-stage-img {
  display: block;
  max-width: 100%;
  user-select: none;
  -webkit-user-drag: none;
}
.img-key-bar {
  position: absolute;
  transform: translate(-50%, -50%);
  border-radius: 2px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: move;
  overflow: hidden;
  min-width: 4px;
  min-height: 3px;
  box-sizing: border-box;
}
/* 选中的按键：高亮边框，Shift+点击可多选，可用方向键或拖动一起移动 */
.img-key-bar-active {
  z-index: 3;
  box-shadow: 0 0 0 2px #18a058, inset 0 0 0 1px rgba(255, 255, 255, 0.9);
}
.img-key-bar-txt {
  font-size: 10px;
  line-height: 1;
  color: #fff;
  text-shadow: 0 0 2px rgba(0, 0, 0, 0.9);
  pointer-events: none;
  white-space: nowrap;
}
.img-key-list {
  flex: 1 1 auto;
  min-width: 220px;
}
.key-chip-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-height: 320px;
  overflow: auto;
  padding: 4px;
  border: 1px solid rgba(128, 128, 128, 0.25);
  border-radius: 4px;
}
.key-chip {
  padding: 2px 8px;
  font-size: 13px;
  border: 1px solid rgba(128, 128, 128, 0.4);
  border-radius: 4px;
  cursor: grab;
  user-select: none;
  background: rgba(128, 128, 128, 0.08);
}
.key-chip:active {
  cursor: grabbing;
}
.img-key-config {
  margin-top: 12px;
}
.img-key-row {
  display: grid;
  grid-template-columns: 80px 78px 78px 90px 90px 120px 160px 40px;
  gap: 6px;
  align-items: center;
  padding: 3px 0;
  border-bottom: 1px dashed rgba(128, 128, 128, 0.2);
}
.img-key-head {
  font-size: 12px;
  color: #2080f0;
  border-bottom: 1px solid rgba(128, 128, 128, 0.35);
}
.img-key-name {
  font-family: ui-monospace, Consolas, monospace;
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.img-key-row .n-input-number,
.img-key-row .n-select {
  width: 100%;
}
.finger-map-group {
  margin-top: 16px;
  border-top: 1px solid rgba(128, 128, 128, 0.3);
  padding-top: 8px;
}
</style>
<style>
@import "@/../public/demo-screen.css";
</style>
