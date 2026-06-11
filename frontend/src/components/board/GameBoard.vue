<template>
  <div class="game-board-wrapper">
    <canvas
      ref="canvasEl"
      class="game-board"
      @click="handleClick"
    />
    <div v-if="fallback" class="board-fallback">
      ⚠️ 您的浏览器不支持 Canvas，请使用现代浏览器。
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from 'vue';
import { useGameStore } from '@/stores/game';
import { useCanvasRenderer, DARK_THEME } from '@/composables/useCanvasRenderer';
import { useWebSocket } from '@/services/websocket';
import { BOARD_SIZE, GameOverReason, Stone, type Position } from '@/types';

const store = useGameStore();
const canvasEl = ref<HTMLCanvasElement | null>(null);
const fallback = ref(false);
const ws = useWebSocket();

const { init, render, pixelToBoard } = useCanvasRenderer(canvasEl, DARK_THEME);

onMounted(() => {
  if (!canvasEl.value) return;
  if (!canvasEl.value.getContext) {
    fallback.value = true;
    return;
  }
  init();
  render(store.board, undefined);
});

// 监听棋盘变化，重绘
watch(
  () => store.board,
  () => {
    render(
      store.board,
      store.lastMove ?? undefined,
      store.hintMove ?? undefined,
    );
  },
  { deep: true },
);

// 监听提示变化
watch(
  () => store.hintMove,
  (pos) => {
    render(store.board, store.lastMove ?? undefined, pos ?? undefined);
  },
);

function handleClick(event: MouseEvent) {
  if (store.phase !== 'playing') return;
  if (store.roomId && !ws.connected.value) {
    store.setError('联机连接已断开，请等待重连或重新创建房间。');
    return;
  }
  if (!store.isMyTurn && store.roomId) return; // 联机时不是自己的回合不能落子

  const pos = pixelToBoard(event.clientX, event.clientY);
  if (!pos) return;
  if (store.board[pos.r][pos.c] !== 0) return;

  if (ws.connected.value && store.roomId) {
    // 联机在线模式：交由后端进行规则判定与 AI 驱动
    ws.placeStone(pos.r, pos.c);
  } else {
    // 离线/单机模式：本地落子
    if (store.mode === 'pvp') {
      const stone = store.currentTurn === Stone.Black ? Stone.Black : Stone.White;
      store.placeStone(pos.r, pos.c, stone);
      settleLocalMove(stone);
    } else if (store.mode === 'pve') {
      if (store.currentTurn !== Stone.Black) return;
      store.placeStone(pos.r, pos.c, Stone.Black);
      if (settleLocalMove(Stone.Black)) return;

      store.setPhase('ai_thinking');
      window.setTimeout(() => {
        const aiMove = chooseLocalAiMove();
        if (!aiMove || store.phase !== 'ai_thinking') return;
        store.setPhase('playing');
        store.placeStone(aiMove.r, aiMove.c, Stone.White);
        settleLocalMove(Stone.White);
      }, 250);
    }
  }
}

function settleLocalMove(stone: Stone): boolean {
  const last = store.lastMove;
  if (!last) return false;
  if (hasFive(last.r, last.c, stone)) {
    store.setWinner(stone, GameOverReason.FiveInARow);
    return true;
  }
  if (isBoardFull()) {
    store.setWinner(null, GameOverReason.Draw);
    return true;
  }
  return false;
}

function chooseLocalAiMove(): Position | null {
  const winning = findTacticalMove(Stone.White);
  if (winning) return winning;

  const blocking = findTacticalMove(Stone.Black);
  if (blocking) return blocking;

  const center = Math.floor(BOARD_SIZE / 2);
  const candidates: Position[] = [];
  for (let r = 0; r < BOARD_SIZE; r++) {
    for (let c = 0; c < BOARD_SIZE; c++) {
      if (store.board[r][c] === Stone.Empty && hasNeighbor(r, c)) {
        candidates.push({ r, c });
      }
    }
  }

  const pool = candidates.length > 0 ? candidates : [{ r: center, c: center }];
  return pool
    .filter((p) => store.board[p.r][p.c] === Stone.Empty)
    .sort((a, b) => scoreMove(b) - scoreMove(a))[0] ?? null;
}

function findTacticalMove(stone: Stone): Position | null {
  for (let r = 0; r < BOARD_SIZE; r++) {
    for (let c = 0; c < BOARD_SIZE; c++) {
      if (store.board[r][c] !== Stone.Empty) continue;
      store.board[r][c] = stone;
      const wins = hasFive(r, c, stone);
      store.board[r][c] = Stone.Empty;
      if (wins) return { r, c };
    }
  }
  return null;
}

function scoreMove(pos: Position): number {
  const center = (BOARD_SIZE - 1) / 2;
  const centerScore = 20 - Math.abs(pos.r - center) - Math.abs(pos.c - center);
  return centerScore + linePotential(pos, Stone.White) * 2 + linePotential(pos, Stone.Black);
}

function linePotential(pos: Position, stone: Stone): number {
  const dirs = [[1, 0], [0, 1], [1, 1], [1, -1]];
  return dirs.reduce((best, [dr, dc]) => {
    const count = countDirection(pos.r, pos.c, stone, dr, dc)
      + countDirection(pos.r, pos.c, stone, -dr, -dc);
    return Math.max(best, count);
  }, 0);
}

function hasFive(r: number, c: number, stone: Stone): boolean {
  const dirs = [[1, 0], [0, 1], [1, 1], [1, -1]];
  return dirs.some(([dr, dc]) =>
    countDirection(r, c, stone, dr, dc) + countDirection(r, c, stone, -dr, -dc) + 1 >= 5,
  );
}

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

function hasNeighbor(r: number, c: number): boolean {
  for (let dr = -1; dr <= 1; dr++) {
    for (let dc = -1; dc <= 1; dc++) {
      if (dr === 0 && dc === 0) continue;
      const nr = r + dr;
      const nc = c + dc;
      if (
        nr >= 0 && nr < BOARD_SIZE
        && nc >= 0 && nc < BOARD_SIZE
        && store.board[nr][nc] !== Stone.Empty
      ) {
        return true;
      }
    }
  }
  return false;
}

function isBoardFull(): boolean {
  return store.board.every((row) => row.every((cell) => cell !== Stone.Empty));
}
</script>

<style scoped>
.game-board-wrapper {
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
}

.game-board {
  cursor: pointer;
  border-radius: 8px;
  box-shadow:
    0 0 20px rgba(126, 200, 227, 0.15),
    0 4px 24px rgba(0, 0, 0, 0.4);
  transition: box-shadow 0.3s;
}

.game-board:hover {
  box-shadow:
    0 0 30px rgba(126, 200, 227, 0.25),
    0 4px 32px rgba(0, 0, 0, 0.5);
}

.board-fallback {
  padding: 24px;
  background: #2a2a3e;
  border: 1px solid #ff6b6b;
  border-radius: 8px;
  color: #ff6b6b;
  text-align: center;
}
</style>
