<template>
  <div class="replay-container">
    <!-- 左侧：已存对局列表 -->
    <div class="replay-list-section">
      <h3 class="section-title">🎬 历史对局 ({{ replays.length }})</h3>
      <div class="server-replay-loader">
        <input
          v-model="serverReplayId"
          class="server-replay-input"
          placeholder="输入服务端棋谱/房间 ID"
        />
        <button
          class="btn-load-server"
          :disabled="!serverReplayId.trim()"
          @click="loadServerReplay"
        >
          加载
        </button>
        <button
          class="btn-load-server secondary"
          @click="loadServerReplayList"
        >
          同步
        </button>
      </div>
      <div v-if="serverReplays.length > 0" class="server-replay-list">
        <div
          v-for="replay in serverReplays"
          :key="replay.id"
          class="server-replay-item"
        >
          <button class="server-replay-link" @click="loadServerReplayById(replay.id)">
            {{ replay.id.substring(0, 8) }} · {{ formatMode(replay.game_type) }} · {{ replay.move_count }} 步
          </button>
          <button class="server-replay-delete" @click="deleteServerReplay(replay.id)">删除</button>
        </div>
      </div>
      
      <div v-if="replays.length === 0" class="empty-replays">
        <p class="placeholder-text">暂无已保存的对局</p>
        <p class="desc-text">在游戏模式中玩一局，结束后将自动记录在此处。</p>
      </div>

      <div v-else class="replay-list">
        <div
          v-for="replay in replays"
          :key="replay.id"
          class="replay-item"
          :class="{ active: selectedReplay?.id === replay.id }"
          @click="selectReplay(replay)"
        >
          <div class="replay-item-header">
            <span class="mode-badge" :class="replay.mode">
              {{ formatMode(replay.mode, replay.subMode, replay.difficulty) }}
            </span>
            <span class="date-text">{{ formatDate(replay.date) }}</span>
          </div>
          <div class="replay-item-body">
            <span class="winner-text" :class="getWinnerClass(replay.winner)">
              {{ formatWinner(replay.winner, replay.reason) }}
            </span>
            <span class="moves-text">共 {{ replay.moveCount }} 步</span>
          </div>
          <div class="replay-item-footer">
            <button class="btn-delete" @click.stop="deleteReplay(replay.id)">
              🗑️ 删除
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- 右侧：复盘展示与控制 -->
    <div class="replay-board-section">
      <div v-if="!selectedReplay" class="no-selection">
        <div class="glow-box">
          <p class="no-selection-text">🔍 选择左侧对局开启复盘</p>
        </div>
      </div>

      <div v-else class="replay-active-content">
        <!-- 复盘标题与信息 -->
        <div class="active-header">
          <div class="active-title">
            <h4>正在复盘：{{ formatMode(selectedReplay.mode, selectedReplay.subMode, selectedReplay.difficulty) }}</h4>
            <p class="winner-summary">{{ formatWinner(selectedReplay.winner, selectedReplay.reason) }} · 共 {{ selectedReplay.moveCount }} 步</p>
          </div>
          <div class="toggle-numbers-group">
            <label class="switch">
              <input type="checkbox" v-model="showNumbers" @change="drawBoard" />
              <span class="slider round"></span>
            </label>
            <span class="switch-label">显示下子步数</span>
          </div>
        </div>

        <!-- Canvas 棋盘 -->
        <div class="replay-board-wrapper">
          <canvas ref="canvasEl" class="replay-canvas" />
        </div>

        <!-- 步骤和进度 -->
        <div class="playback-progress">
          <span class="step-label">当前步数: {{ currentStep }} / {{ selectedReplay.moveCount }}</span>
          <input
            type="range"
            min="0"
            :max="selectedReplay.moveCount"
            v-model.number="currentStep"
            class="progress-slider"
            @input="handleSliderChange"
          />
        </div>

        <!-- 播放控制栏 -->
        <div class="control-toolbar">
          <button class="btn-ctrl" @click="goToStep(0)" title="回到起点" :disabled="currentStep === 0">
            ⏮ 第一步
          </button>
          <button class="btn-ctrl" @click="stepPrev" title="上一步" :disabled="currentStep === 0">
            ◀ 上一步
          </button>
          
          <button class="btn-ctrl play-pause" :class="{ playing: isPlaying }" @click="togglePlay" title="播放/暂停">
            {{ isPlaying ? '⏸ 暂停' : '▶️ 播放' }}
          </button>

          <button class="btn-ctrl" @click="stepNext" title="下一步" :disabled="currentStep === selectedReplay.moveCount">
            下一步 ▶
          </button>
          <button class="btn-ctrl" @click="goToStep(selectedReplay.moveCount)" title="回到终点" :disabled="currentStep === selectedReplay.moveCount">
            最后一步 ⏭
          </button>
        </div>

        <!-- 播放速度选择 -->
        <div class="speed-control">
          <span class="speed-label">播放间隔:</span>
          <div class="speed-options">
            <button
              v-for="speed in [500, 1000, 1500, 2000]"
              :key="speed"
              class="speed-btn"
              :class="{ active: playSpeed === speed }"
              @click="setPlaySpeed(speed)"
            >
              {{ speed / 1000 }}秒
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch, computed } from 'vue';
import { useCanvasRenderer } from '@/composables/useCanvasRenderer';
import { useWebSocket } from '@/services/websocket';
import { Stone, type MoveRecord } from '@/types';
import dayjs from 'dayjs';

interface SavedReplay {
  id: string;
  date: string;
  mode: 'pvp' | 'pve';
  subMode?: 'local' | 'online';
  difficulty?: 'easy' | 'medium' | 'hard';
  winner: Stone | null;
  reason: string;
  moveHistory: MoveRecord[];
  moveCount: number;
}

interface ServerReplaySummary {
  id: string;
  game_type: 'pvp' | 'pve';
  winner: Stone | null;
  reason: string;
  move_count: number;
  created_at: string;
}

interface ServerReplay {
  id: string;
  moves: Array<{ r: number; c: number; stone: Stone; move_no: number }>;
  game_type: 'pvp' | 'pve';
  winner: Stone | null;
  reason: string;
  created_at: string;
}

const replays = ref<SavedReplay[]>([]);
const selectedReplay = ref<SavedReplay | null>(null);
const currentStep = ref(0);
const isPlaying = ref(false);
const playSpeed = ref(1000); // 默认 1000ms 播放一次
const showNumbers = ref(true); // 默认显示数字
const canvasEl = ref<HTMLCanvasElement | null>(null);
const serverReplayId = ref('');
const serverReplays = ref<ServerReplaySummary[]>([]);
const ws = useWebSocket();

// 使用小尺寸棋盘以获得更好的侧边栏排版
const REPLAY_THEME = {
  cellSize: 26,
  padding: 18,
  bgColor: '#151525',
  lineColor: '#3d3d63',
  blackColor: '#0a0a1a',
  whiteColor: '#e8e8f0',
  starColor: '#7ec8e3',
  lastMoveColor: '#ff6b6b',
  hintColor: '#ffd93d',
};

let renderer: ReturnType<typeof useCanvasRenderer> | null = null;
let playIntervalTimer: ReturnType<typeof setInterval> | null = null;

// 从 localStorage 加载所有保存的复盘
function loadReplays() {
  try {
    const raw = localStorage.getItem('wuziqi_replays');
    replays.value = raw ? JSON.parse(raw) : [];
  } catch (e) {
    console.error('Failed to parse replays:', e);
  }
}

// 删除某盘对局
function deleteReplay(id: string) {
  if (!confirm('确定要删除这盘对局吗？')) return;
  removeLocalReplay(id);
}

function removeLocalReplay(id: string) {
  replays.value = replays.value.filter((r) => r.id !== id);
  try {
    localStorage.setItem('wuziqi_replays', JSON.stringify(replays.value));
  } catch (e) {
    console.error(e);
  }

  if (selectedReplay.value?.id === id) {
    stopPlay();
    selectedReplay.value = null;
  }
}

function loadServerReplay() {
  const id = serverReplayId.value.trim();
  if (!id) return;
  loadServerReplayById(id);
}

async function loadServerReplayById(id: string) {
  try {
    const response = await fetch(`/api/replays/${encodeURIComponent(id)}`);
    if (!response.ok) throw new Error(await response.text());
    const replay = await response.json() as ServerReplay;
    saveServerReplayLocally(replay);
    loadReplays();
    serverReplayId.value = id;
  } catch (error) {
    console.error('Failed to load server replay:', error);
    ws.getReplay(id);
    setTimeout(loadReplays, 300);
  }
}

async function loadServerReplayList() {
  try {
    const response = await fetch('/api/replays');
    if (!response.ok) throw new Error(await response.text());
    serverReplays.value = await response.json() as ServerReplaySummary[];
  } catch (error) {
    console.error('Failed to load server replay list:', error);
  }
}

async function deleteServerReplay(id: string) {
  if (!confirm('确定要删除服务端这盘棋谱吗？')) return;
  const response = await fetch(`/api/replays/${encodeURIComponent(id)}`, {
    method: 'DELETE',
  });
  if (response.ok) {
    serverReplays.value = serverReplays.value.filter((replay) => replay.id !== id);
    removeLocalReplay(id);
  }
}

function saveServerReplayLocally(replay: ServerReplay) {
  const savedReplay: SavedReplay = {
    id: replay.id,
    date: replay.created_at,
    mode: replay.game_type,
    subMode: replay.game_type === 'pvp' ? 'online' : 'local',
    winner: replay.winner,
    reason: replay.reason,
    moveHistory: replay.moves.map((move) => ({
      r: move.r,
      c: move.c,
      stone: move.stone,
      moveNo: move.move_no,
    })),
    moveCount: replay.moves.length,
  };

  const existingIndex = replays.value.findIndex((item) => item.id === replay.id);
  if (existingIndex >= 0) {
    replays.value.splice(existingIndex, 1);
  }
  replays.value.unshift(savedReplay);
  if (replays.value.length > 20) replays.value.pop();
  localStorage.setItem('wuziqi_replays', JSON.stringify(replays.value));
}

// 选择对局
function selectReplay(replay: SavedReplay) {
  stopPlay();
  selectedReplay.value = replay;
  currentStep.value = replay.moveCount; // 默认展示完棋局
}

// 格式化文本
function formatMode(mode: string, sub?: string, diff?: string): string {
  if (mode === 'pve') {
    const diffMap: Record<string, string> = { easy: '简单', medium: '中等', hard: '困难' };
    return `AI对战 (${diffMap[diff || 'medium']})`;
  }
  return sub === 'online' ? '在线联机' : '本地双人';
}

function formatDate(dateStr: string): string {
  return dayjs(dateStr).format('MM-DD HH:mm');
}

function formatWinner(winner: Stone | null, reason: string): string {
  let winnerText = '🤝 平局';
  if (winner === 1) winnerText = '⚫ 黑方胜';
  else if (winner === 2) winnerText = '⚪ 白方胜';
  
  const reasonMap: Record<string, string> = {
    five_in_a_row: '五连',
    draw: '平局',
    surrender: '投降',
    forbidden: '禁手',
    disconnected: '对手断线',
  };

  return `${winnerText} (${reasonMap[reason] || reason})`;
}

function getWinnerClass(winner: Stone | null): string {
  if (winner === 1) return 'black-winner';
  if (winner === 2) return 'white-winner';
  return 'draw-winner';
}

// 重构棋盘状态
const boardStateAtCurrentStep = computed(() => {
  const board = Array.from({ length: 15 }, () =>
    Array.from({ length: 15 }, () => 0 as Stone),
  );
  if (!selectedReplay.value) return board;

  const steps = selectedReplay.value.moveHistory.slice(0, currentStep.value);
  for (const step of steps) {
    board[step.r][step.c] = step.stone;
  }
  return board;
});

const lastMoveAtCurrentStep = computed(() => {
  if (!selectedReplay.value || currentStep.value === 0) return undefined;
  return selectedReplay.value.moveHistory[currentStep.value - 1];
});

// 重绘棋盘
function drawBoard() {
  if (!renderer || !selectedReplay.value) return;
  const history = selectedReplay.value.moveHistory.slice(0, currentStep.value);
  renderer.render(
    boardStateAtCurrentStep.value,
    lastMoveAtCurrentStep.value,
    undefined,
    history,
    showNumbers.value,
  );
}

// 步骤跳转
function goToStep(step: number) {
  if (!selectedReplay.value) return;
  const bound = Math.max(0, Math.min(selectedReplay.value.moveCount, step));
  currentStep.value = bound;
  drawBoard();
}

function stepPrev() {
  goToStep(currentStep.value - 1);
}

function stepNext() {
  if (selectedReplay.value && currentStep.value >= selectedReplay.value.moveCount) {
    stopPlay();
    return;
  }
  goToStep(currentStep.value + 1);
}

function handleSliderChange() {
  drawBoard();
}

// 自动播放逻辑
function togglePlay() {
  if (isPlaying.value) {
    stopPlay();
  } else {
    if (selectedReplay.value && currentStep.value === selectedReplay.value.moveCount) {
      currentStep.value = 0; // 如果已经到最后一手，从头播放
    }
    startPlay();
  }
}

function startPlay() {
  isPlaying.value = true;
  drawBoard();
  playIntervalTimer = setInterval(() => {
    stepNext();
  }, playSpeed.value);
}

function stopPlay() {
  isPlaying.value = false;
  if (playIntervalTimer) {
    clearInterval(playIntervalTimer);
    playIntervalTimer = null;
  }
}

function setPlaySpeed(ms: number) {
  playSpeed.value = ms;
  if (isPlaying.value) {
    stopPlay();
    startPlay();
  }
}

// 监听当前步骤和选择的对局，渲染画布
watch(currentStep, () => {
  drawBoard();
});

watch(selectedReplay, () => {
  if (selectedReplay.value) {
    // 渲染延迟，确保 Canvas 挂载完成
    setTimeout(() => {
      if (canvasEl.value) {
        renderer = useCanvasRenderer(canvasEl.value, REPLAY_THEME);
        renderer.init();
        drawBoard();
      }
    }, 50);
  }
});

onMounted(() => {
  loadReplays();
});

onUnmounted(() => {
  stopPlay();
});
</script>

<style scoped>
.replay-container {
  display: flex;
  gap: 24px;
  width: 100%;
  max-width: 900px;
  margin: 0 auto;
  align-items: stretch;
  flex-wrap: wrap;
  justify-content: center;
}

/* ===== 左侧列表 ===== */
.replay-list-section {
  flex: 1;
  min-width: 300px;
  max-width: 360px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 16px;
  display: flex;
  flex-direction: column;
  max-height: 580px;
  box-shadow: var(--shadow);
}

.section-title {
  font-size: 1rem;
  color: var(--accent);
  margin-bottom: 12px;
  letter-spacing: 1px;
}

.server-replay-loader {
  display: flex;
  gap: 6px;
  margin-bottom: 12px;
}

.server-replay-input {
  min-width: 0;
  flex: 1;
  padding: 7px 8px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 0.8rem;
}

.btn-load-server {
  padding: 7px 10px;
  background: var(--accent);
  color: var(--bg-primary);
  border: none;
  border-radius: 4px;
  font-size: 0.8rem;
  font-weight: bold;
  cursor: pointer;
}

.btn-load-server.secondary {
  background: transparent;
  color: var(--accent);
  border: 1px solid var(--accent);
}

.btn-load-server.secondary:hover {
  background: rgba(126, 200, 227, 0.12);
}

.btn-load-server:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.server-replay-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-bottom: 12px;
  padding: 8px;
  background: rgba(0, 0, 0, 0.12);
  border: 1px solid var(--border);
  border-radius: 6px;
}

.server-replay-item {
  display: flex;
  align-items: center;
  gap: 6px;
}

.server-replay-link {
  flex: 1;
  min-width: 0;
  padding: 6px 8px;
  overflow: hidden;
  border: 1px solid transparent;
  border-radius: 4px;
  background: var(--bg-tertiary);
  color: var(--text-primary);
  cursor: pointer;
  font-size: 0.75rem;
  text-align: left;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.server-replay-link:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.server-replay-delete {
  flex: 0 0 auto;
  padding: 6px 8px;
  border: 1px solid rgba(255, 107, 107, 0.35);
  border-radius: 4px;
  background: transparent;
  color: var(--danger);
  cursor: pointer;
  font-size: 0.75rem;
}

.server-replay-delete:hover {
  background: rgba(255, 107, 107, 0.1);
}

.empty-replays {
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  text-align: center;
  padding: 40px 10px;
  color: var(--text-secondary);
}
.placeholder-text {
  font-size: 1rem;
  font-weight: bold;
  margin-bottom: 6px;
}
.desc-text {
  font-size: 0.8rem;
  opacity: 0.7;
  line-height: 1.4;
}

.replay-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-right: 4px;
}

.replay-item {
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 10px;
  cursor: pointer;
  transition: all 0.2s ease;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.replay-item:hover {
  border-color: var(--accent);
  transform: translateY(-2px);
}
.replay-item.active {
  border-color: var(--accent-warm);
  background: rgba(126, 200, 227, 0.05);
  box-shadow: 0 0 10px rgba(255, 217, 61, 0.1);
}

.replay-item-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 0.75rem;
}
.mode-badge {
  padding: 2px 6px;
  border-radius: 4px;
  font-weight: bold;
  background: #3d3d63;
  color: #c0c0e0;
}
.mode-badge.pve {
  background: rgba(126, 200, 227, 0.2);
  color: var(--accent);
}
.date-text {
  color: var(--text-secondary);
  opacity: 0.8;
}

.replay-item-body {
  display: flex;
  justify-content: space-between;
  font-size: 0.85rem;
}
.winner-text {
  font-weight: bold;
}
.black-winner { color: #8a8a9a; }
.white-winner { color: #ffffff; text-shadow: 0 0 4px rgba(255,255,255,0.3); }
.draw-winner { color: var(--accent-warm); }
.moves-text {
  color: var(--text-secondary);
}

.replay-item-footer {
  display: flex;
  justify-content: flex-end;
  border-top: 1px dashed rgba(255,255,255,0.05);
  padding-top: 6px;
  margin-top: 2px;
}
.btn-delete {
  background: transparent;
  border: none;
  color: var(--danger);
  font-size: 0.75rem;
  cursor: pointer;
  padding: 2px 6px;
  border-radius: 4px;
}
.btn-delete:hover {
  background: rgba(255, 107, 107, 0.1);
}

/* ===== 右侧画板与控制 ===== */
.replay-board-section {
  flex: 1.2;
  min-width: 380px;
  max-width: 480px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 16px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  box-shadow: var(--shadow);
}

.no-selection {
  width: 100%;
  height: 350px;
  display: flex;
  justify-content: center;
  align-items: center;
}
.glow-box {
  padding: 20px;
  border: 1px dashed var(--border);
  border-radius: 8px;
  color: var(--text-secondary);
  text-align: center;
}
.no-selection-text {
  font-size: 1rem;
}

.replay-active-content {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
}

.active-header {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 1px solid var(--border);
  padding-bottom: 8px;
}
.active-title h4 {
  font-size: 0.95rem;
  color: var(--text-primary);
  margin-bottom: 2px;
}
.winner-summary {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.toggle-numbers-group {
  display: flex;
  align-items: center;
  gap: 6px;
}
.switch-label {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

/* Switch 按钮样式 */
.switch {
  position: relative;
  display: inline-block;
  width: 34px;
  height: 20px;
}
.switch input {
  opacity: 0;
  width: 0;
  height: 0;
}
.slider {
  position: absolute;
  cursor: pointer;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: #3d3d63;
  transition: .4s;
}
.slider:before {
  position: absolute;
  content: "";
  height: 14px;
  width: 14px;
  left: 3px;
  bottom: 3px;
  background-color: white;
  transition: .4s;
}
input:checked + .slider {
  background-color: var(--accent);
}
input:checked + .slider:before {
  transform: translateX(14px);
}
.slider.round {
  border-radius: 20px;
}
.slider.round:before {
  border-radius: 50%;
}

/* Canvas board container */
.replay-board-wrapper {
  background: #151525;
  border-radius: 8px;
  box-shadow: inset 0 0 10px rgba(0,0,0,0.5);
  padding: 4px;
}
.replay-canvas {
  display: block;
}

/* Progress bar */
.playback-progress {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.step-label {
  font-size: 0.8rem;
  color: var(--text-secondary);
  font-weight: bold;
}
.progress-slider {
  width: 100%;
  height: 5px;
  border-radius: 5px;
  background: #3d3d63;
  outline: none;
  cursor: pointer;
  accent-color: var(--accent);
}

/* Controls */
.control-toolbar {
  width: 100%;
  display: flex;
  gap: 6px;
  justify-content: space-between;
}
.btn-ctrl {
  flex: 1;
  padding: 6px 4px;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: var(--bg-tertiary);
  color: var(--text-primary);
  font-size: 0.8rem;
  cursor: pointer;
  transition: all 0.2s;
  text-align: center;
}
.btn-ctrl:hover:not(:disabled) {
  background: #3a3a5a;
  border-color: var(--accent);
}
.btn-ctrl:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}
.btn-ctrl.play-pause {
  background: rgba(126, 200, 227, 0.15);
  border-color: var(--accent);
  color: var(--accent);
  font-weight: bold;
}
.btn-ctrl.play-pause:hover {
  background: var(--accent);
  color: var(--bg-primary);
}
.btn-ctrl.play-pause.playing {
  background: rgba(255, 217, 61, 0.15);
  border-color: var(--accent-warm);
  color: var(--accent-warm);
}
.btn-ctrl.play-pause.playing:hover {
  background: var(--accent-warm);
  color: var(--bg-primary);
}

/* Speed selectors */
.speed-control {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  justify-content: flex-start;
  margin-top: 4px;
}
.speed-label {
  font-size: 0.75rem;
  color: var(--text-secondary);
}
.speed-options {
  display: flex;
  gap: 4px;
}
.speed-btn {
  padding: 2px 8px;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.75rem;
  cursor: pointer;
}
.speed-btn:hover {
  color: var(--text-primary);
  border-color: var(--text-secondary);
}
.speed-btn.active {
  background: var(--accent);
  color: var(--bg-primary);
  border-color: var(--accent);
  font-weight: bold;
}
</style>
