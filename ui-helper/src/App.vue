<template>
  <n-config-provider :theme="theme" :locale="lang" :date-locale="dateLang">
    <n-message-provider>
      <n-dialog-provider>
      <ServerPage />
      </n-dialog-provider>
    </n-message-provider>
  </n-config-provider>
</template>

<script lang="ts">
import { computed, defineComponent ,ref, watchEffect } from 'vue';
import { zhCN, enUS,dateZhCN,dateEnUS } from 'naive-ui'
import { defineStore ,storeToRefs } from 'pinia'
import {
  NMessageProvider,
  NConfigProvider,
  useOsTheme,
  darkTheme,
  lightTheme,
} from 'naive-ui';
import ServerPage from './components/ServerPage.vue';

export const useAustinStore = defineStore('austin', () => {
  // 从本地获取，默认为auto
  let themeSave = localStorage.getItem('theme') ?? 'auto';
  let theme = themeSave;
  if(themeSave==='auto'){
    theme = useOsTheme().value;
  }
  console.log('App.vue theme',theme)
  let myTheme = ref(theme);
  let data = <any>ref({})
  let preData = <any>ref({})
  let lang = ref('')
  //return { myTheme ,lang}
  return { themeSave/**界面配置的主题 */,myTheme/**真实展示的主题 */,data,preData,lang}
})
export default defineComponent({
  name: 'App',
  components: {
    ServerPage,
    NMessageProvider,
    NConfigProvider,
  },
  setup() {
    const store= useAustinStore();
    // 把当前主题同步成 <html> 上的类名，供全局 CSS（超链接、首页介绍等）区分深浅色
    watchEffect(() => {
      document.documentElement.classList.toggle('skb-dark', store.myTheme === 'dark');
    });
    //const { myTheme } = storeToRefs(store)
    return {
      theme: computed(() => (store.myTheme === 'dark' ? darkTheme : lightTheme)),
      lang: computed(() => (store.lang === 'zh-CN' ? zhCN : enUS)),
      dateLang: computed(() => (store.lang === 'zh-CN' ? dateZhCN : dateEnUS)),
    };
  },
});

//  强制修改滚动效果 
const __scrollIntoView = Element.prototype.scrollIntoView
Element.prototype.scrollIntoView = function () {
  __scrollIntoView.call(this, { behavior: "smooth" })
}
</script>

<style>
/* 主题相关的颜色变量：html.skb-dark 由 App.vue 根据当前主题动态切换 */
:root {
  --skb-link-color: #1f6feb;
  --skb-link-hover: #0a58ca;
  --skb-link-update: #d03050;
  --skb-text: #333;
  --skb-border: #d9d9d9;
  --skb-table-head-bg: #f5f5f5;
}

html.skb-dark {
  --skb-link-color: #70b8ff;
  --skb-link-hover: #9ccaff;
  --skb-link-update: #ff7b8a;
  --skb-text: rgba(255, 255, 255, 0.82);
  --skb-border: rgba(255, 255, 255, 0.22);
  --skb-table-head-bg: rgba(255, 255, 255, 0.08);
}

html,
body,
#app {
  margin: 0;
  padding: 0;
  height: 100%;
  min-width: 320px;
  --header-height: 50px;
  --content-width: 900px;
  --content-max-width: calc(100vw - 32px);
}

body {
  overflow: auto;
  -webkit-font-smoothing: antialiased;
}

/* 统一超链接样式：深浅主题各自取色，保证对比度 */
a {
  color: var(--skb-link-color);
  text-decoration: none;
  transition: color 0.2s;
}

a:hover {
  color: var(--skb-link-hover);
  text-decoration: underline;
}

/* 首页介绍（v-html 内容）：文字与表格跟随主题 */
.home-intro {
  color: var(--skb-text);
}

.home-intro table,
.home-intro th,
.home-intro td {
  border: 1px solid var(--skb-border);
}

.home-intro thead tr {
  background: var(--skb-table-head-bg);
}

.n-card.modal-card {
  width: calc(var(--content-width) + 32px);
  max-width: var(--content-max-width);
  margin-top: 32px;
  margin-bottom: 32px;
}
</style>
