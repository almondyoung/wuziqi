import { ref } from 'vue';
import { Stone, GameOverReason, ForbiddenType, BOARD_SIZE } from '@/types';
import type { BoardSnapshot, GameMode, GamePhase, MoveRecord } from '@/types';
import { WsMsgType } from '@/types';
import { useGameStore } from '@/stores/game';

/// WebSocket 消息
interface WsMessage {
  type: WsMsgType;
  [key: string]: unknown;
}

// 模块级别的单例共享状态
const ws = ref<WebSocket | null>(null);
const connected = ref(false);
const reconnecting = ref(false);
const reconnectAttempt = ref(0);
const reconnectDelayMs = ref(0);
let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
let heartbeatTimer: ReturnType<typeof setInterval> | null = null;
let url: string = '';
let manuallyClosed = false;
let pendingReplayId: string | null = null;
let connectionSeq = 0;

const MAX_RECONNECT_ATTEMPTS = 5;
const RECONNECT_BASE_DELAY_MS = 1_000;
const RECONNECT_MAX_DELAY_MS = 16_000;

function toStone(value: unknown): Stone {
  if (value === Stone.Black || value === 'black' || value === 'Black') return Stone.Black;
  if (value === Stone.White || value === 'white' || value === 'White') return Stone.White;
  return Stone.Empty;
}

function toPhase(value: unknown): GamePhase {
  switch (value) {
    case 'Playing':
    case 'playing':
      return 'playing';
    case 'AiThinking':
    case 'ai_thinking':
      return 'ai_thinking';
    case 'Finished':
    case 'finished':
      return 'finished';
    case 'WaitingPlayers':
    case 'waiting':
    default:
      return 'waiting';
  }
}

function toForbidden(value: unknown): ForbiddenType | null {
  switch (value) {
    case 'DoubleThree':
    case 'double_three':
      return ForbiddenType.DoubleThree;
    case 'DoubleFour':
    case 'double_four':
      return ForbiddenType.DoubleFour;
    case 'Overline':
    case 'overline':
      return ForbiddenType.Overline;
    default:
      return null;
  }
}

function toGameOverReason(value: unknown): GameOverReason {
  switch (value) {
    case 'FiveInARow':
    case 'five_in_a_row':
      return GameOverReason.FiveInARow;
    case 'Draw':
    case 'draw':
      return GameOverReason.Draw;
    case 'Forbidden':
    case 'forbidden':
      return GameOverReason.Forbidden;
    case 'Disconnected':
    case 'disconnected':
      return GameOverReason.Disconnected;
    case 'Surrender':
    case 'surrender':
    default:
      return GameOverReason.Surrender;
  }
}

function toBoard(value: unknown): Stone[][] {
  return Array.from({ length: BOARD_SIZE }, (_, r) =>
    Array.from({ length: BOARD_SIZE }, (_, c) => {
      if (!Array.isArray(value)) return Stone.Empty;
      const row = value[r];
      if (!Array.isArray(row)) return Stone.Empty;
      return toStone(row[c]);
    }),
  );
}

function toMoveRecords(value: unknown): MoveRecord[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((item) => {
    if (!item || typeof item !== 'object') return [];
    const row = item as Record<string, unknown>;
    const r = Number(row.r);
    const c = Number(row.c);
    const moveNo = Number(row.move_no ?? row.moveNo);
    if (!Number.isInteger(r) || !Number.isInteger(c) || !Number.isInteger(moveNo)) {
      return [];
    }
    return [{
      r,
      c,
      stone: toStone(row.stone),
      moveNo,
    }];
  });
}

/// WebSocket 服务
export function useWebSocket() {
  function connect(serverUrl: string) {
    url = serverUrl;
    manuallyClosed = false;
    reconnectAttempt.value = 0;
    reconnectDelayMs.value = 0;
    clearReconnectTimer();
    if (ws.value?.readyState === WebSocket.OPEN && ws.value.url === serverUrl) {
      return;
    }
    closeCurrentSocket();
    doConnect();
  }

  function doConnect() {
    if (!url || manuallyClosed) return;
    const socketSeq = ++connectionSeq;
    try {
      const socket = new WebSocket(url);
      socket.onopen = () => {
        if (socketSeq !== connectionSeq) return;
        connected.value = true;
        reconnecting.value = false;
        reconnectAttempt.value = 0;
        reconnectDelayMs.value = 0;
        clearReconnectTimer();
        useGameStore().setError('');
        startHeartbeat();
      };
      socket.onclose = () => {
        if (socketSeq !== connectionSeq) return;
        connected.value = false;
        ws.value = null;
        stopHeartbeat();
        handleDisconnectedState();
        if (manuallyClosed) return;
        scheduleReconnect();
      };
      socket.onerror = () => {
        if (socketSeq !== connectionSeq) return;
        connected.value = false;
        stopHeartbeat();
      };
      socket.onmessage = (event) => {
        if (socketSeq !== connectionSeq) return;
        handleMessage(event.data);
      };
      ws.value = socket;
    } catch {
      scheduleReconnect();
    }
  }

  function scheduleReconnect() {
    if (reconnectTimer || manuallyClosed || !url) return;
    if (reconnectAttempt.value >= MAX_RECONNECT_ATTEMPTS) {
      reconnecting.value = false;
      reconnectDelayMs.value = 0;
      useGameStore().setError('连接失败，请检查后端服务后手动刷新页面重试。');
      return;
    }

    reconnectAttempt.value++;
    reconnectDelayMs.value = Math.min(
      RECONNECT_BASE_DELAY_MS * 2 ** (reconnectAttempt.value - 1),
      RECONNECT_MAX_DELAY_MS,
    );
    reconnecting.value = true;
    reconnectTimer = setTimeout(() => {
      reconnectTimer = null;
      doConnect();
    }, reconnectDelayMs.value);
  }

  function clearReconnectTimer() {
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
  }

  function closeCurrentSocket() {
    if (!ws.value) return;
    const socket = ws.value;
    socket.onopen = null;
    socket.onclose = null;
    socket.onerror = null;
    socket.onmessage = null;
    ws.value = null;
    socket.close();
  }

  function startHeartbeat() {
    stopHeartbeat();
    heartbeatTimer = setInterval(() => {
      send({ type: WsMsgType.Ping });
    }, 30_000);
  }

  function stopHeartbeat() {
    if (heartbeatTimer) {
      clearInterval(heartbeatTimer);
      heartbeatTimer = null;
    }
  }

  function send(msg: WsMessage) {
    if (ws.value?.readyState === WebSocket.OPEN) {
      ws.value.send(JSON.stringify(msg));
    }
  }

  function handleMessage(data: string) {
    let msg: WsMessage;
    try {
      msg = JSON.parse(data);
    } catch {
      useGameStore().setError('收到无法解析的服务器消息');
      return;
    }
    const store = useGameStore();

    switch (msg.type) {
      case WsMsgType.RoomJoined: {
        store.roomId = msg.room_id as string;
        store.playerId = msg.player_id as string;
        store.playerIndex = msg.player_index as number;
        store.opponentName = (msg.opponent as string) ?? null;
        break;
      }
      case WsMsgType.OpponentJoined: {
        store.opponentName = msg.opponent as string;
        break;
      }
      case WsMsgType.GameStart: {
        const rules = (msg.rules as { ai_enabled: boolean; difficulty?: number }) || { ai_enabled: false };
        const mode: GameMode = rules.ai_enabled ? 'pve' : 'pvp';
        let diff: 'easy' | 'medium' | 'hard' = 'medium';
        if (rules.difficulty === 1) diff = 'easy';
        else if (rules.difficulty === 2) diff = 'medium';
        else if (rules.difficulty === 3) diff = 'hard';
        
        store.startGame(mode, diff);
        break;
      }
      case WsMsgType.MoveConfirmed: {
        store.placeStone(
          msg.r as number,
          msg.c as number,
          toStone(msg.stone),
        );
        break;
      }
      case WsMsgType.MoveRejected: {
        store.setForbidden(toForbidden(msg.forbidden_type));
        break;
      }
      case WsMsgType.GameOver: {
        const replayMoves = toMoveRecords(msg.moves);
        store.setWinner(
          msg.winner == null ? null : toStone(msg.winner),
          toGameOverReason(msg.reason),
          replayMoves.length > 0 ? replayMoves : undefined,
          store.roomId ?? undefined,
        );
        break;
      }
      case WsMsgType.UndoApplied: {
        const rawSnap = msg.snapshot as Record<string, unknown> | undefined;
        if (rawSnap) {
          const snapshot: BoardSnapshot = {
            board: toBoard(rawSnap.board),
            currentTurn: toStone(rawSnap.current_turn),
            phase: toPhase(rawSnap.phase),
            moveCount: Number(rawSnap.move_count),
            winner: rawSnap.winner == null ? null : toStone(rawSnap.winner),
            forbiddenMove: toForbidden(rawSnap.forbidden_move),
          };
          store.applySnapshot(snapshot);
        }
        break;
      }
      case WsMsgType.UndoRequested: {
        const accepted = window.confirm('对手请求悔棋，是否同意？');
        undoResponse(accepted);
        break;
      }
      case WsMsgType.UndoRejected: {
        store.setError((msg.reason as string) || '对方拒绝了悔棋请求');
        break;
      }
      case WsMsgType.HintResult: {
        store.setHint(
          { r: msg.r as number, c: msg.c as number },
          msg.reason as string,
        );
        break;
      }
      case WsMsgType.ReplayData: {
        const replayMoves = toMoveRecords(msg.moves);
        store.saveExternalReplay({
          id: pendingReplayId ?? `server-${Date.now()}`,
          mode: msg.game_type === 'pve' ? 'pve' : 'pvp',
          winner: msg.winner == null ? null : toStone(msg.winner),
          reason: toGameOverReason(msg.reason),
          moves: replayMoves,
        });
        pendingReplayId = null;
        store.setError('服务端棋谱已加载到复盘列表');
        break;
      }
      case WsMsgType.Error: {
        store.setError(msg.message as string);
        break;
      }
      case WsMsgType.Pong: {
        // heartbeat response
        break;
      }
      default: {
        console.warn('Unknown message type:', msg.type);
      }
    }
  }

  function joinRoom(roomId: string) {
    send({ type: WsMsgType.JoinRoom, room_id: roomId });
  }

  function createRoom(aiEnabled: boolean, difficultyString?: string) {
    let difficulty = 2; // default medium
    if (difficultyString === 'easy') difficulty = 1;
    else if (difficultyString === 'medium') difficulty = 2;
    else if (difficultyString === 'hard') difficulty = 3;
    
    send({
      type: WsMsgType.CreateRoom,
      ai_enabled: aiEnabled,
      difficulty,
    });
  }

  function placeStone(r: number, c: number) {
    send({ type: WsMsgType.PlaceStone, r, c });
  }

  function undo() {
    send({ type: WsMsgType.Undo });
  }

  function undoResponse(accepted: boolean) {
    send({ type: WsMsgType.UndoResponse, accepted });
  }

  function surrender() {
    send({ type: WsMsgType.Surrender });
  }

  function requestHint() {
    send({ type: WsMsgType.RequestHint });
  }

  function chat(text: string) {
    send({ type: WsMsgType.Chat, text });
  }

  function getReplay(replayId: string) {
    pendingReplayId = replayId;
    send({ type: WsMsgType.GetReplay, replay_id: replayId });
  }

  function disconnect() {
    manuallyClosed = true;
    connectionSeq++;
    clearReconnectTimer();
    reconnecting.value = false;
    reconnectAttempt.value = 0;
    reconnectDelayMs.value = 0;
    stopHeartbeat();
    closeCurrentSocket();
    connected.value = false;
  }

  function handleDisconnectedState() {
    const store = useGameStore();
    if (!store.roomId) return;
    store.roomId = null;
    store.playerId = null;
    store.opponentName = null;
    store.setPhase('waiting');
    store.setError('连接已断开，联机房间已失效，请重新创建或加入。');
  }

  return {
    connected, reconnecting, reconnectAttempt, reconnectDelayMs,
    connect, disconnect,
    joinRoom, createRoom,
    placeStone, undo, surrender, requestHint, chat, getReplay,
  };
}
