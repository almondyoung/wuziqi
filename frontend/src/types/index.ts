// ============================================================
// 五子棋核心类型定义
// ============================================================

/// 棋子类型
export enum Stone {
  Empty = 0,
  Black = 1,
  White = 2,
}

/// 对手棋子
export function opponent(s: Stone): Stone {
  switch (s) {
    case Stone.Black: return Stone.White;
    case Stone.White: return Stone.Black;
    default: return Stone.Empty;
  }
}

/// 游戏模式
export type GameMode = 'pvp' | 'pve';

/// AI 难度
export type Difficulty = 'easy' | 'medium' | 'hard';

/// 游戏阶段
export type GamePhase = 'waiting' | 'playing' | 'ai_thinking' | 'finished';

/// 游戏结束原因
export enum GameOverReason {
  FiveInARow = 'five_in_a_row',
  Draw = 'draw',
  Surrender = 'surrender',
  Forbidden = 'forbidden',
  Disconnected = 'disconnected',
}

/// 禁手类型
export enum ForbiddenType {
  DoubleThree = 'double_three',
  DoubleFour = 'double_four',
  Overline = 'overline',
}

/// 棋型枚举
export enum Pattern {
  Five = 'five',
  OpenFour = 'open_four',
  Four = 'four',
  OpenThree = 'open_three',
  Three = 'three',
  DoubleFour = 'double_four',
  DoubleThree = 'double_three',
  Two = 'two',
  JumpFour = 'jump_four',
  JumpThree = 'jump_three',
}

/// 棋型分值
export const PatternScore: Record<Pattern, number> = {
  [Pattern.Five]: 100_000,
  [Pattern.OpenFour]: 10_000,
  [Pattern.Four]: 1_000,
  [Pattern.OpenThree]: 500,
  [Pattern.Three]: 100,
  [Pattern.DoubleFour]: 50_000,
  [Pattern.DoubleThree]: 5_000,
  [Pattern.Two]: 10,
  [Pattern.JumpFour]: 800,
  [Pattern.JumpThree]: 300,
};

/// 位置
export interface Position {
  r: number;
  c: number;
}

/// 落子记录
export interface MoveRecord {
  r: number;
  c: number;
  stone: Stone;
  moveNo: number;
}

/// 棋盘快照
export interface BoardSnapshot {
  board: Stone[][];
  currentTurn: Stone;
  phase: GamePhase;
  moveCount: number;
  winner: Stone | null;
  forbiddenMove: ForbiddenType | null;
}

/// 房间规则（服务端 WebSocket wire shape）
export interface RoomRules {
  forbidden_enabled: boolean;
  ai_enabled: boolean;
  difficulty: 1 | 2 | 3 | null;
}

/// 章节
export interface Chapter {
  id: string;
  titleZh: string;
  titleEn: string;
  contentZh: string;
  contentEn?: string; // 可选
  puzzles: Puzzle[];
  order: number;
}

/// 练习题
export interface Puzzle {
  id: string;
  descZh: string;
  descEn: string;
  setup: SetupStone[];
  correctMoves: Position[];
  explanationZh: string;
  explanationEn: string;
  playerStone?: Stone;
  isForbiddenPuzzle?: boolean;
}

/// 初始棋子布置
export interface SetupStone {
  r: number;
  c: number;
  stone: Stone;
}

/// WS 消息类型
export enum WsMsgType {
  // 客户端 → 服务器
  JoinRoom = 'JoinRoom',
  CreateRoom = 'CreateRoom',
  PlaceStone = 'PlaceStone',
  Undo = 'Undo',
  UndoResponse = 'UndoResponse',
  Surrender = 'Surrender',
  Chat = 'Chat',
  RequestHint = 'RequestHint',
  SetDifficulty = 'SetDifficulty',
  GetProgress = 'GetProgress',
  GetReplay = 'GetReplay',
  Ping = 'Ping',
  // 服务器 → 客户端
  RoomJoined = 'RoomJoined',
  OpponentJoined = 'OpponentJoined',
  GameStart = 'GameStart',
  MoveConfirmed = 'MoveConfirmed',
  MoveRejected = 'MoveRejected',
  GameOver = 'GameOver',
  UndoApplied = 'UndoApplied',
  UndoRequested = 'UndoRequested',
  UndoRejected = 'UndoRejected',
  HintResult = 'HintResult',
  OpponentUndo = 'OpponentUndo',
  OpponentSurrendered = 'OpponentSurrendered',
  ChatMessage = 'ChatMessage',
  ProgressData = 'ProgressData',
  ReplayData = 'ReplayData',
  Error = 'Error',
  Pong = 'Pong',
}

/// 语言
export type Lang = 'zh' | 'en';

/// 存储键名
export const STORAGE_KEYS = {
  LANG: 'wuziqi_lang',
  PROGRESS_CHAPTERS: 'wuziqi_chapters',
  PROGRESS_PUZZLES: 'wuziqi_puzzles',
  THEME: 'wuziqi_theme',
  SESSION: 'wuziqi_session',
};

/// 棋盘尺寸
export const BOARD_SIZE = 15;
