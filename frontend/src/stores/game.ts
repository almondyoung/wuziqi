import { defineStore } from 'pinia';
import { ref, reactive, computed } from 'vue';
import type {
  Stone, BoardSnapshot, MoveRecord, Position,
  GameMode, Difficulty, GamePhase, ForbiddenType, GameOverReason,
} from '@/types';
import { BOARD_SIZE, opponent } from '@/types';

interface StoredReplay {
  moveCount: number;
  moveHistory: MoveRecord[];
}

/// 游戏状态 Store
export const useGameStore = defineStore('game', () => {
  // ========== 核心状态 ==========
  const board = reactive<Stone[][]>(
    Array.from({ length: BOARD_SIZE }, () =>
      Array.from({ length: BOARD_SIZE }, () => 0 as Stone),
    ),
  );

  const currentTurn = ref<Stone>(0 as Stone);
  const phase = ref<GamePhase>('waiting' as GamePhase);
  const mode = ref<GameMode>('pvp' as GameMode);
  const difficulty = ref<Difficulty>('medium' as Difficulty);
  const moveCount = ref(0);
  const winner = ref<Stone | null>(null);
  const forbiddenMove = ref<ForbiddenType | null>(null);
  const gameOverReason = ref<GameOverReason | null>(null);
  const moveHistory = ref<MoveRecord[]>([]);
  const roomId = ref<string | null>(null);
  const playerId = ref<string | null>(null);
  const playerIndex = ref<number>(0);
  const opponentName = ref<string | null>(null);
  const hintMove = ref<Position | null>(null);
  const hintReason = ref<string>('');
  const error = ref<string>('');
  const lastMove = ref<MoveRecord | null>(null);

  // ========== 计算属性 ==========
  const isMyTurn = computed(() => {
    const myStone = playerIndex.value === 0 ? 1 : 2;
    return currentTurn.value === myStone && phase.value === 'playing';
  });

  const isGameOver = computed(() => phase.value === 'finished');
  const isAiThinking = computed(() => phase.value === 'ai_thinking');

  // ========== Actions ==========
  function initBoard() {
    for (let r = 0; r < BOARD_SIZE; r++) {
      for (let c = 0; c < BOARD_SIZE; c++) {
        board[r][c] = 0;
      }
    }
  }

  function placeStone(r: number, c: number, stone: Stone) {
    board[r][c] = stone;
    moveCount.value++;
    moveHistory.value.push({ r, c, stone, moveNo: moveCount.value });
    currentTurn.value = opponent(stone);
    lastMove.value = { r, c, stone, moveNo: moveCount.value };
  }

  function applySnapshot(snapshot: BoardSnapshot) {
    for (let r = 0; r < BOARD_SIZE; r++) {
      for (let c = 0; c < BOARD_SIZE; c++) {
        board[r][c] = snapshot.board[r][c];
      }
    }
    currentTurn.value = snapshot.currentTurn;
    phase.value = snapshot.phase;
    moveCount.value = snapshot.moveCount;
    winner.value = snapshot.winner;
    forbiddenMove.value = snapshot.forbiddenMove;
    gameOverReason.value = null;
    
    // 同步截断 moveHistory，并恢复 lastMove 标记
    if (moveHistory.value.length > snapshot.moveCount) {
      moveHistory.value.splice(snapshot.moveCount);
    }
    lastMove.value = moveHistory.value[moveHistory.value.length - 1] ?? null;
  }

  function setPhase(p: GamePhase) {
    phase.value = p;
  }

  function setWinner(
    w: Stone | null,
    reason: GameOverReason,
    replayMoves?: MoveRecord[],
    replayId?: string,
  ) {
    winner.value = w;
    gameOverReason.value = reason;
    phase.value = 'finished';
    saveGameReplay(replayMoves, replayId);
  }

  function saveGameReplay(replayMoves?: MoveRecord[], replayId?: string) {
    try {
      const replaysRaw = localStorage.getItem('wuziqi_replays');
      const replays = replaysRaw ? JSON.parse(replaysRaw) : [];
      const moves = replayMoves ?? [...moveHistory.value];
      
      const newReplay = {
        id: replayId ?? (crypto.randomUUID ? crypto.randomUUID() : Date.now().toString()),
        date: new Date().toISOString(),
        mode: mode.value,
        subMode: mode.value === 'pvp' ? (roomId.value ? 'online' : 'local') : 'local',
        difficulty: mode.value === 'pve' ? difficulty.value : undefined,
        winner: winner.value,
        reason: gameOverReason.value,
        moveHistory: moves,
        moveCount: moves.length,
      };

      if (newReplay.moveCount === 0) return;

      const isDuplicate = replays.some((r: StoredReplay) => 
        r.moveCount === newReplay.moveCount && 
        JSON.stringify(r.moveHistory) === JSON.stringify(newReplay.moveHistory)
      );
      if (isDuplicate) return;

      replays.unshift(newReplay);
      if (replays.length > 20) {
        replays.pop();
      }
      localStorage.setItem('wuziqi_replays', JSON.stringify(replays));
    } catch (e) {
      console.error('Failed to save replay:', e);
    }
  }

  function saveExternalReplay(params: {
    id: string;
    mode: GameMode;
    winner: Stone | null;
    reason: GameOverReason;
    moves: MoveRecord[];
  }) {
    try {
      const replaysRaw = localStorage.getItem('wuziqi_replays');
      const replays = replaysRaw ? JSON.parse(replaysRaw) : [];
      if (params.moves.length === 0) return;

      const newReplay = {
        id: params.id,
        date: new Date().toISOString(),
        mode: params.mode,
        subMode: params.mode === 'pvp' ? 'online' : 'local',
        winner: params.winner,
        reason: params.reason,
        moveHistory: params.moves,
        moveCount: params.moves.length,
      };

      const existingIndex = replays.findIndex((r: { id?: string }) => r.id === params.id);
      if (existingIndex >= 0) {
        replays.splice(existingIndex, 1);
      }

      replays.unshift(newReplay);
      if (replays.length > 20) {
        replays.pop();
      }
      localStorage.setItem('wuziqi_replays', JSON.stringify(replays));
    } catch (e) {
      console.error('Failed to save external replay:', e);
    }
  }

  function setForbidden(f: ForbiddenType | null) {
    forbiddenMove.value = f;
  }

  function setHint(pos: Position | null, reason: string = '') {
    hintMove.value = pos;
    hintReason.value = reason;
  }

  function setError(msg: string) {
    error.value = msg;
  }

  function reset() {
    initBoard();
    currentTurn.value = 1;
    phase.value = 'waiting';
    moveCount.value = 0;
    winner.value = null;
    forbiddenMove.value = null;
    gameOverReason.value = null;
    moveHistory.value.length = 0;
    roomId.value = null;
    playerId.value = null;
    playerIndex.value = 0;
    opponentName.value = null;
    hintMove.value = null;
    hintReason.value = '';
    error.value = '';
    lastMove.value = null;
  }

  function startGame(m: GameMode, d: Difficulty) {
    mode.value = m;
    difficulty.value = d;
    initBoard();
    currentTurn.value = 1;
    phase.value = 'playing';
    moveCount.value = 0;
    winner.value = null;
    forbiddenMove.value = null;
    gameOverReason.value = null;
    moveHistory.value.length = 0;
    lastMove.value = null;
  }

  return {
    board, currentTurn, phase, mode, difficulty,
    moveCount, winner, forbiddenMove, gameOverReason,
    moveHistory, roomId, playerId, playerIndex, opponentName,
    hintMove, hintReason, error, lastMove,
    isMyTurn, isGameOver, isAiThinking,
    initBoard, placeStone, applySnapshot,
    setPhase, setWinner, setForbidden, setHint, setError,
    reset, startGame, saveExternalReplay,
  };
});
