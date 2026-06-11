<template>
  <div class="app-container">
    <!-- 科技感顶部导航 -->
    <header class="app-header">
      <div class="header-left">
        <div class="logo">
          <span class="logo-icon">♟</span>
          <span class="logo-text">Gomoku<span class="logo-accent">AI</span></span>
        </div>
      </div>
      <div class="header-right">
        <div class="nav-tabs">
          <button
            :class="{ active: activeTab === 'game' }"
            @click="activeTab = 'game'"
          >
            🎮 {{ t('game') }}
          </button>
          <button
            :class="{ active: activeTab === 'learn' }"
            @click="activeTab = 'learn'"
          >
            📚 {{ t('learn') }}
          </button>
          <button
            :class="{ active: activeTab === 'replay' }"
            @click="activeTab = 'replay'"
          >
            📋 {{ t('replay') }}
          </button>
        </div>
        <button class="lang-toggle" @click="toggleLang">
          {{ store.lang === 'zh' ? 'EN' : '中文' }}
        </button>
      </div>
    </header>

    <!-- 主内容区 -->
    <main class="app-main">
      <!-- 游戏 Tab -->
      <div class="tab-content" v-show="activeTab === 'game'">
        <div class="game-layout">
          <GameBoard />
          <ControlPanel />
        </div>
      </div>

      <!-- 学习 Tab -->
      <div class="tab-content" v-show="activeTab === 'learn'">
        <LearningPanel />
      </div>

      <!-- 复盘 Tab -->
      <div class="tab-content" v-show="activeTab === 'replay'">
        <ReplayPanel />
      </div>
    </main>

    <!-- 底部状态栏 -->
    <footer class="app-footer">
      <div class="footer-left">
        <span class="status-indicator" :class="wsStatusClass" />
        <span>{{ wsStatusText }}</span>
      </div>
      <div class="footer-right">
        <span v-if="gameStore.error" class="error-msg">{{ gameStore.error }}</span>
      </div>
    </footer>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onBeforeUnmount, onMounted } from 'vue';
import { useGameStore } from '@/stores/game';
import { useLearningStore } from '@/stores/learning';
import { useWebSocket } from '@/services/websocket';
import GameBoard from '@/components/board/GameBoard.vue';
import ControlPanel from '@/components/board/ControlPanel.vue';
import LearningPanel from '@/components/learning/LearningPanel.vue';
import ReplayPanel from '@/components/replay/ReplayPanel.vue';

const gameStore = useGameStore();
const store = useLearningStore();
const activeTab = ref<'game' | 'learn' | 'replay'>('game');

const ws = useWebSocket();
const wsStatusClass = computed(() => {
  if (ws.connected.value) return 'online';
  if (ws.reconnecting.value) return 'reconnecting';
  return 'offline';
});
const wsStatusText = computed(() => {
  if (ws.connected.value) return '已连接';
  if (ws.reconnecting.value) {
    return `重连中 (${ws.reconnectAttempt.value}/5)`;
  }
  return '未连接';
});

const t = (key: string) => {
  const map: Record<string, string> = {
    game: '对局', learn: '学习', replay: '复盘',
  };
  return map[key] ?? key;
};

function toggleLang() {
  store.setLang(store.lang === 'zh' ? 'en' : 'zh');
}

onMounted(() => {
  store.loadProgress();
  ws.connect(resolveWsUrl());
});

onBeforeUnmount(() => {
  ws.disconnect();
});

function resolveWsUrl(): string {
  const configured = import.meta.env.VITE_WS_URL as string | undefined;
  if (configured) return configured;

  const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${protocol}//${window.location.host}/ws`;
}
</script>

<style>
/* ===== 全局重置 ===== */
*, *::before, *::after {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

:root {
  --bg-primary: #0a0a1a;
  --bg-secondary: #1a1a2e;
  --bg-tertiary: #2a2a3e;
  --accent: #7ec8e3;
  --accent-warm: #ffd93d;
  --danger: #ff6b6b;
  --text-primary: #e0e0f0;
  --text-secondary: #a0a0c0;
  --border: #3a3a5a;
  --radius: 8px;
  --shadow: 0 4px 24px rgba(0,0,0,0.4);
}

html {
  font-size: 16px;
}

body {
  font-family: 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif;
  background: var(--bg-primary);
  color: var(--text-primary);
  min-height: 100vh;
  overflow-x: hidden;
}

.app-container {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
}

/* ===== Header ===== */
.app-header {
  background: var(--bg-secondary);
  border-bottom: 1px solid var(--border);
  padding: 12px 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  position: sticky;
  top: 0;
  z-index: 100;
}

.logo {
  display: flex;
  align-items: center;
  gap: 8px;
}
.logo-icon {
  font-size: 1.5rem;
  color: var(--accent-warm);
}
.logo-text {
  font-size: 1.3rem;
  font-weight: bold;
  letter-spacing: 2px;
}
.logo-accent {
  color: var(--accent);
  font-size: 0.9rem;
  margin-left: 2px;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 16px;
}

.nav-tabs {
  display: flex;
  gap: 0;
}
.nav-tabs button {
  padding: 6px 20px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 0.9rem;
  transition: all 0.2s;
}
.nav-tabs button:first-child { border-radius: 6px 0 0 6px; }
.nav-tabs button:last-child { border-radius: 0 6px 6px 0; }
.nav-tabs button:hover { background: var(--bg-tertiary); color: var(--text-primary); }
.nav-tabs button.active { background: var(--accent); color: var(--bg-primary); font-weight: bold; }

.lang-toggle {
  padding: 4px 12px;
  border: 1px solid var(--accent);
  border-radius: 4px;
  background: transparent;
  color: var(--accent);
  cursor: pointer;
  font-size: 0.85rem;
}
.lang-toggle:hover { background: var(--accent); color: var(--bg-primary); }

/* ===== Main ===== */
.app-main {
  flex: 1;
  padding: 24px;
  display: flex;
  justify-content: center;
  align-items: flex-start;
}

.tab-content {
  width: 100%;
  display: flex;
  justify-content: center;
}

.game-layout {
  display: flex;
  gap: 24px;
  align-items: flex-start;
  flex-wrap: wrap;
  justify-content: center;
}

/* ===== Footer ===== */
.app-footer {
  background: var(--bg-secondary);
  border-top: 1px solid var(--border);
  padding: 8px 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.footer-left {
  display: flex;
  align-items: center;
  gap: 6px;
}
.status-indicator {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}
.status-indicator.online { background: #51cf66; }
.status-indicator.reconnecting {
  background: var(--accent-warm);
  box-shadow: 0 0 8px rgba(255, 217, 61, 0.55);
}
.status-indicator.offline { background: var(--danger); }

.error-msg { color: var(--danger); }

.placeholder {
  color: var(--text-secondary);
  font-size: 1.2rem;
  padding: 40px;
  text-align: center;
}

.replay-panel {
  width: 100%;
  max-width: 600px;
}
</style>
