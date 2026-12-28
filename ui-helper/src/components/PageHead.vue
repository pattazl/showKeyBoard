<template>
  <n-layout-header bordered class="nav">
    <div class="nav-box">
      <n-text tag="div" class="ui-logo" :depth="1">
        <span>{{ contentText.title + strVersion }} {{ serverVer }}</span> &nbsp; <a :title="urlInfo"
            :style="{ color: urlColor, cursor: 'pointer', textDecoration: 'underline' }" @click="showDownload = true"> {{ majorVersion }} </a> 
      </n-text>
      <n-space justify="end">
        <n-button v-if="lang === 'zh-CN'" @click="onLangChange('en-US')">
          English</n-button>
        <n-button v-else @click="onLangChange('zh-CN')">
          中文</n-button>
        <n-button @click="changeTheme()">
          {{ themeSave === 'auto' ? contentText.theme0: themeSave === 'dark' ? contentText.theme1 : contentText.theme2 }}
        </n-button>
      </n-space>
    </div>
    <n-modal v-model:show="showDownload" preset="card" style="width: 360px" :title="contentText.intro270"
      :bordered="false" size="small">
      <n-space vertical :size="12">
        <span>{{ contentText.intro271 }}</span>
        <n-button block type="primary" @click="openRelease(githubUrl)">GitHub</n-button>
        <n-button block @click="openRelease(giteeUrl)">Gitee</n-button>
      </n-space>
    </n-modal>
  </n-layout-header>
</template>

<script lang="ts">
import { defineComponent, PropType, toRef, computed, onMounted, ref } from 'vue';
import { strVersion } from '@/version.ts';
import {
  NMenu, NLayoutHeader, NText, NButton, NSpace
  ,useOsTheme
} from 'naive-ui';
import { useAustinStore } from '../App.vue'
import content from '../content.js';
import { ajax } from '@/common';

type VersionInfoType = {
  latestVer: string;
  info: string;
};
// 下载站点：点击版本号后由用户选择
const GITHUB_RELEASE_URL = 'https://github.com/pattazl/showkeyboard/releases/latest'
const GITEE_RELEASE_URL = 'https://gitee.com/pattazl/showkeyboard/releases/latest'
export default defineComponent({
  name: 'PageHead',
  components: {
    NLayoutHeader,
    NText,
    // NMenu,
    NButton,
  },
  props: {
    lang: {
      type: String as PropType<'en-US' | 'zh-CN'>,
      default: 'zh-CN'
    },
    onLangChange: {
      type: Function,
      required: true
    }
  },
  setup: (props) => {
    const lang = toRef(props, 'lang');
    const contentText = computed(() => content[lang.value]);

    const store = useAustinStore();
    // const theme = toRef(store.myTheme)  // 修复默认主题异常
    let themeSave = toRef(store.themeSave)  // 修复默认主题异常
    function changeTheme() {
      let save = ''
      if (store.themeSave == 'dark') {
        store.myTheme = 'light'
        save = 'light'
      } else if (store.themeSave == 'light') {
        // 浅色变成auto
        store.myTheme = useOsTheme().value;
        // store.myTheme = 'auto'
        save = 'auto'
      } else {
        store.myTheme = 'dark'
        save = 'dark'
      }
      store.themeSave =  save
      themeSave.value =  save
      localStorage.setItem('theme',save)
    };
    // 获取 gitee 或github上的信息
    async function getGitLatestRelease() {
      // 循环访问
      let gitServer = ['https://api.github.com/repos/pattazl/showKeyBoard/releases/latest',
        'https://gitee.com/api/v5/repos/pattazl/showkeyboard/releases/latest']
      for (let index = 0; index < gitServer.length; index++) {
        const url = gitServer[index] + '?' +new Date().getTime(); // 增加参数避免缓存
        try{
          let rsp = await fetch(url, {
          method: "get",
          // 不能添加 headers 否则容易触发跨域拦截，通过增加query的方式避免
          // headers: {
          //   "Cache-Control": "no-store, no-cache, must-revalidate, proxy-revalidate",
          //   "Pragma": "no-cache", // 兼容旧版浏览器
          //   "Expires": "0" // 表示已过期
          // }
        })
        let result = await rsp.json();
        let latestVer = result?.tag_name
        if (typeof latestVer == 'string') {
          gitServerInfo = { latestVer, info: result?.body }
          break;
        }
        }catch(e){console.log('get latest version fail,url:'+url)}
      }
    }
    /**
 * 比较两个版本号的大小
 * @param {string} version1 第一个版本号
 * @param {string} version2 第二个版本号
 * @returns {number} 1: version1 > version2; -1: version1 < version2; 0: 相等
 */
    function compareVersions(version1, version2) {
      // console.log(version1, version2)
      // 将版本号拆分为数组并转换为数字
      const v1 = version1.split('.').map(Number);
      const v2 = version2.split('.').map(Number);

      // 取两个版本号中较长的长度进行比较
      const maxLength = Math.max(v1.length, v2.length);

      for (let i = 0; i < maxLength; i++) {
        // 对于长度不足的版本号，缺失部分视为 0
        const num1 = i < v1.length ? v1[i] : 0;
        const num2 = i < v2.length ? v2[i] : 0;

        if (num1 > num2) {
          return 1;
        } else if (num1 < num2) {
          return -1;
        }
      }

      // 所有部分都相等
      return 0;
    }
    let gitServerInfo: VersionInfoType = null;
    let serverVer = ref('');
    let urlColor = ref('var(--skb-link-color)');
    let urlInfo = ref('');
    let majorVersion = ref('');
    // 下载站点选择弹窗
    let showDownload = ref(false);
    function openRelease(url: string) {
      showDownload.value = false
      window.open(url, '_blank')
    }
    // ajax方式获取服务器端版本号
    onMounted(async () => {
      let res = await ajax('version')
      let ver = res?.ver
      if (ver != null) {
        serverVer.value = `(Server/Client ${ver})`
      }
      let mVer = res?.majorVersion
      if (mVer != null) {
        majorVersion.value = mVer
        // 尝试获取 git上的版本信息
        await getGitLatestRelease();
        // 判断版本号
        //console.log(gitServerInfo.latestVer,mVer)
        if (gitServerInfo != null) {
          // console.log('gitServerInfo')
          urlInfo.value = `Latest Version: ${gitServerInfo.latestVer} \r\n` + gitServerInfo.info
          // mVer = '1.47'
          if (compareVersions(gitServerInfo.latestVer, mVer) == 1) {
            urlColor.value = 'var(--skb-link-update)'
            majorVersion.value = mVer +' -> ' + gitServerInfo.latestVer
            // console.log('new')
          }
        }else{
          urlInfo.value = 'Get latest version fail! '
        }
      }
    })
    return {
      themeSave,
      changeTheme,
      contentText,
      strVersion,
      serverVer,
      majorVersion,
      urlColor,
      urlInfo,
      showDownload,
      openRelease,
      githubUrl: GITHUB_RELEASE_URL,
      giteeUrl: GITEE_RELEASE_URL,
    };
  },
});
</script>

<style scoped>
.nav {
  height: calc(var(--header-height) - 1px);
  display: flex;
  justify-content: center;
}

.nav-box {
  display: flex;
  justify-content: space-between;
  margin: auto;
  width: var(--content-width);
  max-width: var(--content-max-width);
}

.ui-logo {
  display: flex;
  align-items: center;
  font-size: 18px;
}
</style>
