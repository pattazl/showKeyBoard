<template>
  <n-config-provider :theme-overrides="themeOverrides" >
    <n-layout embedded>
      <PageHead :lang="lang" @lang-change="setLang" />
      <n-layout has-sider >
        <n-layout-sider bordered collapse-mode="width" :collapsed-width="40" :width="180" :collapsed="collapsed"
          @collapse="collapsed = true" @expand="collapsed = false" show-trigger="bar">
          <n-menu style="min-height: calc(100vh - var(--header-height));" :options="menuOptions"
          @update:value="handleMenuSelect"  :default-expand-all="true" :watch-props="['defaultExpandedKeys']"/>
        </n-layout-sider>
        <n-layout
        :native-scrollbar="false"
          :position="'absolute'"
          style="min-width:320px; transition: all 0.3s;"
          :style="{ left: collapsed ? '40px' : '180px' }"
          content-style="min-height: calc(100vh - var(--header-height)); display: flex; flex-direction: column;"
        >
          <n-layout-content
          class="layout-content"
          style="border-radius: 0 16px 16px;padding: 10px 20px;"
          v-if="showMain"
        >
            <router-view v-slot="{ Component }">
              <component :is="Component" :key="$route.path" :lang="lang"/>
            </router-view>
          </n-layout-content>
          <div v-if="!showMain" class="page-loading">
            <div class="page-loading__spinner"></div>
          </div>
        </n-layout>
      </n-layout>
    </n-layout>
  </n-config-provider>
</template>

<script lang="ts">
import { defineComponent, ref,reactive,computed ,watch, onMounted, onUnmounted, toRef} from 'vue';
import { NLayout, NConfigProvider, GlobalThemeOverrides, zhCN,MenuInst } from 'naive-ui';
import PageHead from './PageHead.vue';
import { useRouter } from 'vue-router'
import { getQuery, updateQuery } from './utils';
import content from '../content.js';
import {setOpt} from '../leftmenu';
// import { useAustinStore } from '../App.vue'
import { useMessage } from 'naive-ui';
import { deepCopy,ajax,str2Type, openWS, closeWS
  ,fingerKeyMap,mouseKeyMap,updateFingerMap,updateMouseMap,
  HEAT_COLOR_FROM, HEAT_COLOR_MID, HEAT_COLOR_TO,
 } from '@/common.ts'
import { useAustinStore } from '@/App.vue'

export default defineComponent({
  name: 'ServerPage',
  components: {
    PageHead,
    NLayout,
    NConfigProvider,
  },
  setup: () => {
    const message = useMessage()
    const store= useAustinStore();
    const lang = ref<'en-US' | 'zh-CN'>('en-US'); // 最基础语言默认英文 ,之后取 defaultLang 的值;
    const contentText = computed(() => content[lang.value]).value;
    const menuOptions = ref([])
    const collapsed = ref(false)
    let showMain = ref(false)
    const setLang = (value: 'en-US' | 'zh-CN') => {
      lang.value = value;
      localStorage.setItem('lastLang', value); // 保存语言设置到 localStorage
      //console.log('setLang....',value)
      //updateQuery({ lang: value }); // 更新地址栏
      const ct = content[value];
      setTimeout(() => {
        updateMenu(ct.menu); // 需要延迟执行
      }, 1);
      // 需要改变 store的内容
      store.lang = value;
    };

    async function loadParaCore(){
      let data = <any>store.data;
      if (data.config == null) {
        const loading = message.loading(content[lang.value].intro73, { duration: 0 })
        // 每次路由跳转变量会重新初始化，需要保存起来
        try {
          data = await ajax('getPara')
          loading.destroy()
          message.success(content[lang.value].intro74)
          showMain.value = true
        } catch (error) {
          loading.destroy()
          message.error(content[lang.value].intro85)
          // getPara 失败时 data 仍是初始空对象，继续访问 data.config.common 会抛
          // "Cannot read properties of undefined" 导致整个页面白屏，故直接返回。
          return
        }
        // 对配置文件中 data.config 的数字字符串转换为数字
        str2Type(data.config.common, 0)
        str2Type(data.config.dialog, 0)
        str2Type(data.dataSetting,0)
        // 对于变量中初始值设置
        data.dataSetting.appNameList = data.dataSetting.appNameList??'{}'
        data.dataSetting.appTopN = data.dataSetting.appTopN??10
        data.dataSetting.allKeySwitch = data.dataSetting.allKeySwitch??false
        data.dataSetting.mergeControl = data.dataSetting.mergeControl??false
        data.dataSetting.fillDate = data.dataSetting.fillDate??false
        data.dataSetting.mergeAppName = data.dataSetting.mergeAppName??true
        data.dataSetting.refreshTodayMs = data.dataSetting.refreshTodayMs??1000
        data.dataSetting.afterClickTodayMs = data.dataSetting.afterClickTodayMs??10000
        data.dataSetting.autoBackupDays = data.dataSetting.autoBackupDays??3
        data.dataSetting.minuteKeepDays = data.dataSetting.minuteKeepDays??7
        data.dataSetting.timelineIdleMinutes = data.dataSetting.timelineIdleMinutes??3
        data.dataSetting.timelineMergeWindowSec = data.dataSetting.timelineMergeWindowSec??5
        data.dataSetting.fingerKeyMap = data.dataSetting.fingerKeyMap??JSON.stringify(fingerKeyMap,null,2)
        data.dataSetting.mouseKeyMap = data.dataSetting.mouseKeyMap??JSON.stringify(mouseKeyMap,null,2)
        // 热力键盘（参数键盘/图片键盘）相关默认值
        data.dataSetting.heatKeyboardStyle = data.dataSetting.heatKeyboardStyle??0
        data.dataSetting.heatColorMode = data.dataSetting.heatColorMode??1
        data.dataSetting.heatColorFrom = data.dataSetting.heatColorFrom??HEAT_COLOR_FROM
        data.dataSetting.heatColorMid = data.dataSetting.heatColorMid??HEAT_COLOR_MID
        data.dataSetting.heatColorTo = data.dataSetting.heatColorTo??HEAT_COLOR_TO
        data.dataSetting.heatValueMode = data.dataSetting.heatValueMode??0
        data.dataSetting.heatImageKeyboard = data.dataSetting.heatImageKeyboard??''
        updateFingerMap(data.dataSetting.fingerKeyMap)
        updateMouseMap(data.dataSetting.mouseKeyMap)

        data.config.common.defaultLang = data.config.common.defaultLang??'zh-CN'  // 配置文件默认中文

        store.data = data  // 在 setting中保留一份数据,进行页面切换后无需重新载入，除非页面整个刷新
        store.preData = deepCopy(data); // 
        let lastLang = localStorage.getItem('lastLang')
        if( lastLang==null)
        {
          setLang(data.config.common.defaultLang) // 如果没设置过语言，载入成功后设置默认语言
        }else{
          setLang(lastLang)
        }
      }
    }
    // 初始化时动态设置菜单内容
    // const param = getQuery();
    // let _lang = lang.value;
    // if (param?.lang) {
    //   _lang = param.lang
    // }
    // setLang(_lang);

    // // back, forward
    // window.addEventListener('popstate', () => lang.value = getQuery()?.lang || 'en-US')

    const themeOverrides: GlobalThemeOverrides = {
      common: {
        fontSize: '15px',
        fontSizeMedium: '15px',
        fontSizeLarge: '16px',
      },
      Card: {
        titleFontSizeMedium: '20px',
      },
      Form: {
        labelFontSizeTopLarge: '15px',
      },
    };
     // 修改菜单内容
    const updateMenu = (menu) => {
        menuOptions.value = setOpt(menu);
    };
    //const message = useMessage()
    const activeName = ref('/')
    const router = useRouter()
    const handleMenuSelect = (value: string) => {
			activeName.value = value
			router.push({
				path: value,
			})
		}
    loadParaCore();
    // 全局监听服务端广播的配置变更（客户端托盘/热键改动 needShowKey 等）。
    // 必须放在常驻的 ServerPage，而不是设置页：设置页只在挂载期间监听，
    // 停留在其他页面时到达的广播会丢失，切回设置页读到的仍是旧值。
    const onConfigUpdate = (e: Event) => {
      const cfg = <any>(e as CustomEvent).detail;
      const target = <any>store.data?.config;
      // 尚未完成 getPara 时忽略：挂载流程本身会读取最新 ini
      if (!cfg || target == null) {
        return;
      }
      ;['common', 'dialog'].forEach(sec => {
        const src = cfg[sec];
        if (src && target[sec]) {
          Object.assign(target[sec], src);
          str2Type(target[sec], 0); // 与 getPara 一致：字符串 → 数字/布尔
        }
      });
      // 同步 preData，避免「重置」后回退到旧值
      const pre = <any>store.preData?.config;
      if (pre) {
        ;['common', 'dialog'].forEach(sec => {
          if (cfg[sec] && pre[sec]) {
            Object.assign(pre[sec], cfg[sec]);
            str2Type(pre[sec], 0);
          }
        });
      }
    };
    openWS();
    window.addEventListener('skb-config-update', onConfigUpdate);
    onUnmounted(() => {
      window.removeEventListener('skb-config-update', onConfigUpdate);
      closeWS();
    });
     //watch(() => store.myTheme, (newValue, oldValue) => {
     //  console.log('属性发生变化', newValue, oldValue);
     //});
    return {
      collapsed,
      lang,
      themeOverrides,
      setLang,
      handleMenuSelect,
      menuOptions,
      contentText,
      showMain,
    };
  },
});
</script>

<style scoped>
/* 配置加载中的等待动画：纯 CSS 圆环旋转，代替原来的 loading.gif */
.page-loading {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: calc(100vh - var(--header-height));
}

.page-loading__spinner {
  width: 40px;
  height: 40px;
  border: 3px solid rgba(128, 128, 128, 0.25);
  border-top-color: #18a058;
  border-radius: 50%;
  animation: page-loading-spin 0.8s linear infinite;
}

@keyframes page-loading-spin {
  to {
    transform: rotate(360deg);
  }
}

.content-box {
  border:1px solid red;
  text-align: left;
  height: auto;
  margin: auto;
  width: var(--content-width);
  max-width: var(--content-max-width);
}

.content {
  margin-top: 24px;
}
</style>
