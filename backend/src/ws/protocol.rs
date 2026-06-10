use serde::{Deserialize, Serialize};
use crate::game::stone::Stone;
use crate::game::game_state::GameSnapshot;
use crate::game::rules::ForbiddenMove;

/// 客户端发送给服务器的消息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    /// 加入房间
    JoinRoom {
        room_id: String,
    },
    /// 创建房间
    CreateRoom {
        ai_enabled: bool,
        difficulty: Option<u8>,
    },
    /// 落子
    PlaceStone {
        r: usize,
        c: usize,
    },
    /// 悔棋
    Undo,
    /// 回复对手悔棋请求
    UndoResponse {
        accepted: bool,
    },
    /// 投降
    Surrender,
    /// 聊天
    Chat {
        text: String,
    },
    /// 请求 AI 提示
    RequestHint,
    /// 设置 AI 难度
    SetDifficulty {
        level: u8,
    },
    /// 获取学习进度
    GetProgress,
    /// 获取棋谱
    GetReplay {
        replay_id: String,
    },
    /// 心跳
    Ping,
}

/// 服务器发送给客户端的消息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    /// 加入房间成功
    RoomJoined {
        room_id: String,
        player_id: String,
        player_index: u8,        // 0=黑, 1=白
        opponent: Option<String>,
        rules: RoomRules,
    },
    /// 对手加入
    OpponentJoined {
        opponent: String,
    },
    /// 游戏开始
    GameStart {
        stone: Stone,
        rules: RoomRules,
    },
    /// 落子确认
    MoveConfirmed {
        r: usize,
        c: usize,
        stone: Stone,
        move_no: u32,
    },
    /// 落子被拒绝（禁手）
    MoveRejected {
        reason: String,
        forbidden_type: Option<ForbiddenMove>,
    },
    /// 游戏结束
    GameOver {
        winner: Option<Stone>,
        reason: GameOverReason,
        moves: Vec<MoveRecord>,
    },
    /// 悔棋成功
    UndoApplied {
        snapshot: GameSnapshot,
    },
    /// 对手请求悔棋
    UndoRequested {
        requester: String,
    },
    /// 悔棋被拒绝
    UndoRejected {
        reason: String,
    },
    /// AI 提示
    HintResult {
        r: usize,
        c: usize,
        reason: String,
    },
    /// 对手悔棋
    OpponentUndo {
        board: Vec<Vec<Stone>>,
    },
    /// 对手投降
    OpponentSurrendered,
    /// 聊天消息
    ChatMessage {
        from: String,
        text: String,
    },
    /// 学习进度
    ProgressData {
        chapters: Vec<ChapterProgress>,
    },
    /// 棋谱数据
    ReplayData {
        moves: Vec<MoveRecord>,
        game_type: String,
        winner: Option<Stone>,
        reason: GameOverReason,
    },
    /// 错误
    Error {
        code: String,
        message: String,
    },
    /// 心跳响应
    Pong,
}

/// 房间规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomRules {
    pub forbidden_enabled: bool,
    pub ai_enabled: bool,
    pub difficulty: Option<u8>,
}

/// 游戏结束原因
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameOverReason {
    FiveInARow,   // 五连获胜
    Draw,         // 平局
    Surrender,    // 投降
    Forbidden,    // 禁手
    Disconnected, // 断线
}

/// 落子记录（序列化版）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveRecord {
    pub r: usize,
    pub c: usize,
    pub stone: Stone,
    pub move_no: u32,
}

/// 章节进度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterProgress {
    pub chapter_id: String,
    pub completed: bool,
    pub puzzles_done: Vec<String>,
}
