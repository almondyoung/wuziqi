use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::game::board::{Board, BOARD_SIZE};
use crate::game::rules::{RuleEngine, MoveResult, ForbiddenMove};
use crate::game::stone::Stone;

/// 游戏阶段
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamePhase {
    /// 等待玩家加入
    #[serde(rename = "waiting")]
    WaitingPlayers,
    /// 对局中
    Playing,
    /// AI 思考中
    AiThinking,
    /// 已结束
    Finished,
}

/// 规则集
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSet {
    /// 是否启用禁手规则
    pub forbidden_enabled: bool,
    /// 是否启用 AI
    pub ai_enabled: bool,
    /// AI 难度 (1=Easy, 2=Medium, 3=Hard)
    pub difficulty: Option<u8>,
}

impl Default for RuleSet {
    fn default() -> Self {
        RuleSet {
            forbidden_enabled: true,
            ai_enabled: true,
            difficulty: Some(2), // 默认中等
        }
    }
}

/// 落子记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveRecord {
    pub r: usize,
    pub c: usize,
    pub stone: Stone,
    pub move_no: u32,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// 完整游戏状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    /// 棋盘
    pub board: Board,
    /// 当前轮到哪方
    pub current_turn: Stone,
    /// 游戏阶段
    pub phase: GamePhase,
    /// 规则集
    pub rules: RuleSet,
    /// 悔棋栈（存储棋盘快照）
    pub undo_stack: Vec<Board>,
    /// 落子历史
    pub move_history: Vec<MoveRecord>,
    /// 步数计数
    pub move_count: u32,
    /// 房间 ID（联机模式）
    pub room_id: Option<Uuid>,
    /// 黑方玩家 ID
    pub black_player: Option<Uuid>,
    /// 白方玩家 ID
    pub white_player: Option<Uuid>,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 获胜者
    pub winner: Option<Stone>,
    /// 禁手信息
    pub forbidden_move: Option<ForbiddenMove>,
}

impl GameState {
    /// 创建新游戏
    pub fn new() -> Self {
        GameState {
            board: Board::new(),
            current_turn: Stone::Black, // 黑方先手
            phase: GamePhase::WaitingPlayers,
            rules: RuleSet::default(),
            undo_stack: Vec::new(),
            move_history: Vec::new(),
            move_count: 0,
            room_id: None,
            black_player: None,
            white_player: None,
            created_at: chrono::Utc::now(),
            winner: None,
            forbidden_move: None,
        }
    }

    /// 落子
    /// 返回 (MoveResult, 落子后的新状态)
    pub fn place_stone(&mut self, r: usize, c: usize, stone: Stone) -> MoveResult {
        if r >= BOARD_SIZE || c >= BOARD_SIZE {
            return MoveResult::Invalid(format!("position out of bounds: ({},{})", r, c));
        }

        // 检查阶段
        if self.phase != GamePhase::Playing {
            return MoveResult::Invalid("game is not in playing phase".to_string());
        }

        // 检查轮次
        if stone != self.current_turn {
            return MoveResult::Invalid("not this stone's turn".to_string());
        }

        // 检查位置是否为空
        if !self.board.is_empty(r, c) {
            return MoveResult::Invalid("position is already occupied".to_string());
        }

        // 保存悔棋快照（落子前的棋盘）
        let previous_board = self.board.clone();
        self.undo_stack.push(previous_board.clone());

        // 落子
        self.board.set_mut(r, c, stone);
        self.move_count += 1;

        // 记录落子
        self.move_history.push(MoveRecord {
            r,
            c,
            stone,
            move_no: self.move_count,
            timestamp: chrono::Utc::now(),
        });

        // 判定结果
        let result = RuleEngine::judge_move(&self.board, r, c, stone);

        match &result {
            MoveResult::Win(s) => {
                self.phase = GamePhase::Finished;
                self.winner = Some(*s);
            }
            MoveResult::Draw => {
                self.phase = GamePhase::Finished;
                self.winner = None;
            }
            MoveResult::Forbidden(f) => {
                // 禁手：撤销落子，恢复悔棋栈
                self.undo_stack.pop();
                self.board = previous_board;
                self.move_count -= 1;
                self.move_history.pop();
                self.forbidden_move = Some(*f);
                return result;
            }
            MoveResult::Valid => {
                // 切换轮次
                self.current_turn = self.current_turn.opponent();
            }
            MoveResult::Invalid(_) => {}
        }

        result
    }

    /// 悔棋（撤回最后一步）
    pub fn undo(&mut self) -> Option<Board> {
        let snapshot = self.undo_stack.pop()?;
        self.board = snapshot;
        self.move_count -= 1;
        self.move_history.pop();
        self.current_turn = self.current_turn.opponent();
        self.phase = GamePhase::Playing;
        self.winner = None;
        self.forbidden_move = None;
        Some(self.board.clone())
    }

    /// 开始对局（初始化 PVP 或 PVE）
    pub fn start_game(&mut self, ai_enabled: bool) {
        self.phase = GamePhase::Playing;
        self.rules.ai_enabled = ai_enabled;
        self.current_turn = Stone::Black;
        self.board = Board::new();
        self.undo_stack.clear();
        self.move_history.clear();
        self.move_count = 0;
        self.winner = None;
        self.forbidden_move = None;
    }

    /// 设置 AI 难度（用于 AI 模式）
    pub fn set_difficulty(&mut self, difficulty: u8) {
        self.rules.difficulty = Some(difficulty);
    }

    /// 获取当前状态快照（用于序列化传输）
    pub fn snapshot(&self) -> GameSnapshot {
        GameSnapshot {
            board: self.board.to_vec(),
            current_turn: self.current_turn,
            phase: self.phase.clone(),
            move_count: self.move_count,
            winner: self.winner,
            forbidden_move: self.forbidden_move,
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

/// 游戏快照（轻量级，用于 WS 传输）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub board: Vec<Vec<Stone>>,
    pub current_turn: Stone,
    pub phase: GamePhase,
    pub move_count: u32,
    pub winner: Option<Stone>,
    pub forbidden_move: Option<ForbiddenMove>,
}
