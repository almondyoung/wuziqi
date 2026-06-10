<template>
  <div class="control-panel">
    <!-- 状态显示 -->
    <div class="status-display" :class="statusClass">
      {{ statusText }}
    </div>

    <!-- 游戏模式选择 -->
    <div class="panel-section">
      <h3>{{ t('mode') }}</h3>
      <div class="btn-group">
        <button
          :class="{ active: store.mode === 'pvp' }"
          @click="setMode('pvp')"
        >
          {{ t('pvp') }}
        </button>
        <button
          :class="{ active: store.mode === 'pve' }"
          @click="setMode('pve')"
        >
          {{ t('pve') }}
        </button>
      </div>
    </div>

    <!-- PVP 联机/本地选择 -->
    <div class="panel-section" v-if="store.mode === 'pvp'">
      <h3>对局类型</h3>
      <div class="btn-group mb-2">
        <button
          :class="{ active: pvpSubMode === 'local' }"
          @click="pvpSubMode = 'local'; store.reset()"
        >
          本地双人
        </button>
        <button
          :class="{ active: pvpSubMode === 'online' }"
          @click="pvpSubMode = 'online'; store.reset()"
          :disabled="!ws.connected.value"
        >
          联机大厅
        </button>
      </div>

      <!-- 联机房间管理器 -->
      <div class="online-lobby-panel" v-if="pvpSubMode === 'online'">
        <div v-if="!store.roomId" class="lobby-actions">
          <button class="btn-action primary" @click="handleCreateOnlineRoom">
            ➕ 创建联机房间
          </button>
          <div class="join-input-group">
            <input
              v-model="inputRoomId"
              placeholder="输入好友房间号..."
              class="lobby-input"
            />
            <button class="btn-lobby-join" @click="handleJoinOnlineRoom">
              加入
            </button>
          </div>
        </div>
        <div v-else class="room-status">
          <div class="room-id-box">
            <span class="room-id-label">房间号:</span>
            <span class="room-id-value">{{ store.roomId.substring(0, 8) }}...</span>
            <button class="btn-copy" @click="copyRoomId" title="复制完整房间号">📋</button>
          </div>
          <div class="matching-status">
            {{ store.opponentName ? '⚔️ 正在对局中' : '⌛ 等待对手加入...' }}
          </div>
        </div>
      </div>
    </div>

    <!-- AI 难度 -->
    <div class="panel-section" v-if="store.mode === 'pve'">
      <h3>{{ t('difficulty') }}</h3>
      <div class="btn-group">
        <button
          :class="{ active: store.difficulty === 'easy' }"
          @click="setDifficulty('easy')"
        >
          {{ t('easy') }}
        </button>
        <button
          :class="{ active: store.difficulty === 'medium' }"
          @click="setDifficulty('medium')"
        >
          {{ t('medium') }}
        </button>
        <button
          :class="{ active: store.difficulty === 'hard' }"
          @click="setDifficulty('hard')"
        >
          {{ t('hard') }}
        </button>
      </div>
    </div>

    <!-- 操作按钮 -->
    <div class="panel-section">
      <h3>{{ t('actions') }}</h3>
      <div class="action-buttons">
        <button class="btn-action" @click="handleNewGame">
          🔄 {{ t('new_game') }}
        </button>
        <button class="btn-action" @click="handleUndo" :disabled="store.moveCount === 0">
          ↩ {{ t('undo') }}
        </button>
        <button class="btn-action" @click="handleHint" :disabled="store.isAiThinking">
          💡 {{ t('hint') }}
        </button>
        <button class="btn-action danger" @click="handleSurrender">
          🏳️ {{ t('surrender') }}
        </button>
      </div>
    </div>

    <!-- 游戏信息 -->
    <div class="panel-section info">
      <div class="info-row">
        <span>{{ t('move_count') }}:</span>
        <span class="value">{{ store.moveCount }}</span>
      </div>
      <div class="info-row" v-if="store.opponentName">
        <span>{{ t('opponent') }}:</span>
        <span class="value">{{ store.opponentName }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue';
import { useGameStore } from '@/stores/game';
import { useWebSocket } from '@/services/websocket';
import { Stone, BOARD_SIZE, GameOverReason, opponent } from '@/types';
import type { GameMode, Difficulty } from '@/types';

const store = useGameStore();
const ws = useWebSocket();

// 本地棋盘评分辅助函数（与 GameBoard 共享相同逻辑）
function countDirection(r: number, c: number, stone: Stone, dr: number, dc: number): number {
  let total = 0;
  let nr = r + dr;
  let nc = c + dc;
  while (
    nr >= 0 && nr < BOARD_SIZE
    && nc >= 0 && nc < BOARD_SIZE
    && store.board[nr][nc] === stone
  ) {
    total++;
    nr += dr;
    nc += dc;
  }
  return total;
}

const pvpSubMode = ref<'local' | 'online'>('local');
const inputRoomId = ref('');

const t = (key: string) => tText[key] ?? key;

const tText: Record<string, string> = {
  mode: '模式', pvp: '双人', pve: 'AI',
  difficulty: 'AI 难度', easy: '简单', medium: '中等', hard: '困难',
  actions: '操作', new_game: '新游戏', undo: '悔棋',
  hint: '提示', surrender: '投降',
  move_count: '步数', opponent: '对手',
};

const statusClass = computed(() => {
  if (store.phase === 'finished') return 'game-over';
  if (store.phase === 'ai_thinking') return 'ai-thinking';
  return store.currentTurn === 1 ? 'black-turn' : 'white-turn';
});

const statusText = computed(() => {
  if (store.phase === 'finished') {
    if (store.winner === 1) return '🏆 黑方胜';
    if (store.winner === 2) return '🏆 白方胜';
    return '🤝 平局';
  }
  if (store.phase === 'ai_thinking') return '🤔 AI 思考中...';
  if (store.currentTurn === 1) return '⚫ 黑方走棋';
  return '⚪ 白方走棋';
});

function setMode(mode: GameMode) {
  store.reset();
  store.mode = mode;
  if (mode === 'pve' && ws.connected.value) {
    // 自动为在线 PVE 创建房间
    ws.createRoom(true, store.difficulty);
  }
}

function setDifficulty(d: Difficulty) {
  store.difficulty = d;
  if (ws.connected.value && store.mode === 'pve') {
    // 重新创建房间以匹配难度
    ws.createRoom(true, d);
  }
}

function handleNewGame() {
  store.reset();
  if (ws.connected.value) {
    if (store.mode === 'pve') {
      ws.createRoom(true, store.difficulty);
    } else if (store.mode === 'pvp' && pvpSubMode.value === 'online') {
      ws.createRoom(false);
    }
  } else {
    // 离线模式启动
    store.startGame(store.mode, store.difficulty);
  }
}

function handleCreateOnlineRoom() {
  ws.createRoom(false);
}

function handleJoinOnlineRoom() {
  if (!inputRoomId.value.trim()) return;
  ws.joinRoom(inputRoomId.value.trim());
}

function copyRoomId() {
  if (store.roomId) {
    navigator.clipboard.writeText(store.roomId);
    alert('房间号已成功复制到剪贴板，发给好友加入吧！');
  }
}

function handleUndo() {
  if (ws.connected.value && store.roomId) {
    // 联机状态由后端同步悔棋
    ws.undo();
  } else {
    // 离线模式无损重建棋盘
    // PVP 模式弹 1 步（撤回自己的上一步），PVE 模式弹 2 步（撤回自己 + AI 的一步）
    const steps = store.mode === 'pvp' ? 1 : 2;
    if (store.moveHistory.length >= steps) {
      for (let i = 0; i < steps; i++) {
        store.moveHistory.pop();
      }
      store.moveCount -= steps;

      store.initBoard();
      store.moveHistory.forEach((m) => {
        store.board[m.r][m.c] = m.stone;
      });

      store.currentTurn = store.moveHistory.length % 2 === 0 ? 1 : 2;
      store.phase = 'playing';
      store.winner = null;
      store.gameOverReason = null;
      store.forbiddenMove = null;
      store.lastMove = store.moveHistory[store.moveHistory.length - 1] ?? null;
    }
  }
}

function handleHint() {
  if (ws.connected.value && store.roomId) {
    ws.requestHint();
  } else {
    // 离线模式：用本地评分选择最优落子点
    const board = store.board;
    const currentStone = store.currentTurn;
    let bestScore = -999999;
    let bestPos = { r: 7, c: 7 };

    for (let r = 0; r < BOARD_SIZE; r++) {
      for (let c = 0; c < BOARD_SIZE; c++) {
        if (board[r][c] !== Stone.Empty) continue;
        // 进攻分（当前方） + 防守分（对方）
        let score = 0;
        const dirs = [[1, 0], [0, 1], [1, 1], [1, -1]];
        for (const [dr, dc] of dirs) {
          const myCount = countDirection(r, c, currentStone, dr, dc)
            + countDirection(r, c, currentStone, -dr, -dc);
          const opCount = countDirection(r, c, opponent(currentStone), dr, dc)
            + countDirection(r, c, opponent(currentStone), -dr, -dc);
          // 活四及以上权重极高
          if (myCount >= 4) score += 100000;
          else if (myCount === 3) score += 5000;
          else if (myCount === 2) score += 200;
          if (opCount >= 4) score += 50000;   // 必须防守
          else if (opCount === 3) score += 2000;
          else if (opCount === 2) score += 100;
        }
        // 中心权重
        const center = Math.floor(BOARD_SIZE / 2);
        score += (7 - Math.abs(r - center) - Math.abs(c - center)) * 10;

        if (score > bestScore) {
          bestScore = score;
          bestPos = { r, c };
        }
      }
    }
    store.setHint(bestPos, `本地评分 ${bestScore}`);
  }
}

function handleSurrender() {
  if (confirm('确定要投降吗？')) {
    if (ws.connected.value && store.roomId) {
      ws.surrender();
    } else {
      store.setWinner(
        store.currentTurn === 1 ? 2 : 1,
        GameOverReason.Surrender,
      );
    }
  }
}
</script>

<style scoped>
.control-panel {
  width: 240px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.status-display {
  font-size: 1rem;
  font-weight: bold;
  text-align: center;
  padding: 10px;
  border-radius: 6px;
  background: #2a2a3e;
  color: #e0e0f0;
  transition: all 0.3s;
}
.status-display.black-turn { border-left: 4px solid #4a4a7a; }
.status-display.white-turn { border-right: 4px solid #e8e8f0; }
.status-display.game-over { background: #3a2a1a; color: #ffd93d; }
.status-display.ai-thinking { background: #1a2a3e; color: #7ec8e3; animation: pulse 1.5s infinite; }

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.6; }
}

.panel-section {
  background: #2a2a3e;
  border: 1px solid #3a3a5a;
  border-radius: 8px;
  padding: 12px;
}
.panel-section h3 {
  font-size: 0.8rem;
  color: #7ec8e3;
  margin-bottom: 8px;
  text-transform: uppercase;
  letter-spacing: 1px;
}

.mb-2 {
  margin-bottom: 8px;
}

.btn-group {
  display: flex;
  gap: 4px;
}
.btn-group button {
  flex: 1;
  padding: 6px 12px;
  border: 1px solid #4a4a7a;
  border-radius: 4px;
  background: transparent;
  color: #a0a0c0;
  cursor: pointer;
  font-size: 0.85rem;
  transition: all 0.2s;
}
.btn-group button:hover:not(:disabled) { background: #3a3a5a; color: #e0e0f0; }
.btn-group button.active { background: #7ec8e3; color: #1a1a2e; font-weight: bold; }
.btn-group button:disabled { opacity: 0.4; cursor: not-allowed; }

.online-lobby-panel {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  background: #1a1a2e;
  padding: 8px;
  border-radius: 6px;
  border: 1px dashed #4a4a7a;
}
.lobby-actions {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.join-input-group {
  display: flex;
  gap: 4px;
}
.lobby-input {
  flex: 1;
  padding: 6px;
  background: #2a2a3e;
  border: 1px solid #4a4a7a;
  border-radius: 4px;
  color: #e0e0f0;
  font-size: 0.8rem;
}
.btn-lobby-join {
  padding: 4px 10px;
  background: #7ec8e3;
  color: #1a1a2e;
  border: none;
  border-radius: 4px;
  font-size: 0.8rem;
  font-weight: bold;
  cursor: pointer;
}
.room-status {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 0.8rem;
}
.room-id-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: #2a2a3e;
  padding: 4px 6px;
  border-radius: 4px;
}
.room-id-label {
  color: #a0a0c0;
}
.room-id-value {
  font-weight: bold;
  color: #ffd93d;
}
.btn-copy {
  background: transparent;
  border: none;
  cursor: pointer;
  font-size: 0.95rem;
}
.matching-status {
  text-align: center;
  color: #7ec8e3;
  font-weight: bold;
  margin-top: 4px;
}

.action-buttons {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.btn-action {
  padding: 8px 16px;
  border: 1px solid #4a4a7a;
  border-radius: 6px;
  background: transparent;
  color: #e0e0f0;
  cursor: pointer;
  font-size: 0.9rem;
  transition: all 0.2s;
  text-align: center;
}
.btn-action:hover { background: #3a3a5a; }
.btn-action:disabled { opacity: 0.4; cursor: not-allowed; }
.btn-action.danger { border-color: #ff6b6b; color: #ff6b6b; }
.btn-action.danger:hover { background: #3a1a1a; }
.btn-action.primary { background: #7ec8e3; color: #1a1a2e; border: none; font-weight: bold; }

.info .info-row {
  display: flex;
  justify-content: space-between;
  padding: 4px 0;
  font-size: 0.85rem;
  color: #a0a0c0;
}
.info .info-row .value {
  color: #e0e0f0;
  font-weight: bold;
}
</style>
