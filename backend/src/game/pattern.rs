use crate::game::board::{Board, BOARD_SIZE};
use crate::game::stone::Stone;

/// 棋型分值表
pub struct ScoreTable;

impl ScoreTable {
    pub const FIVE: i32 = 100_000;
    pub const OPEN_FOUR: i32 = 10_000;
    pub const FOUR: i32 = 1_000;
    pub const OPEN_THREE: i32 = 500;
    pub const THREE: i32 = 100;
    pub const DOUBLE_FOUR: i32 = 50_000;
    pub const DOUBLE_THREE: i32 = 5_000;
    pub const TWO: i32 = 10;
    pub const JUMP_FOUR: i32 = 800;
    pub const JUMP_THREE: i32 = 300;
}

/// 棋型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Five,
    OpenFour,
    Four,
    OpenThree,
    Three,
    DoubleFour,
    DoubleThree,
    Two,
    JumpFour,
    JumpThree,
}

impl Pattern {
    /// 返回棋型分值
    pub fn score(self) -> i32 {
        match self {
            Pattern::Five => ScoreTable::FIVE,
            Pattern::OpenFour => ScoreTable::OPEN_FOUR,
            Pattern::Four => ScoreTable::FOUR,
            Pattern::OpenThree => ScoreTable::OPEN_THREE,
            Pattern::Three => ScoreTable::THREE,
            Pattern::DoubleFour => ScoreTable::DOUBLE_FOUR,
            Pattern::DoubleThree => ScoreTable::DOUBLE_THREE,
            Pattern::Two => ScoreTable::TWO,
            Pattern::JumpFour => ScoreTable::JUMP_FOUR,
            Pattern::JumpThree => ScoreTable::JUMP_THREE,
        }
    }

    /// 是否是四连棋型（冲四、活四、跳冲四）
    pub fn is_four(self) -> bool {
        matches!(self, Pattern::OpenFour | Pattern::Four | Pattern::JumpFour)
    }

    /// 是否是活三棋型
    pub fn is_open_three(self) -> bool {
        matches!(self, Pattern::OpenThree)
    }
}

/// 方向向量
const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];

/// 棋型识别引擎
pub struct PatternLib;

impl PatternLib {
    /// 识别从 (r,c) 出发沿 (dr,dc) 方向的棋型
    /// 返回 (棋型, 方向编号) 或 None
    pub fn identify(
        board: &Board,
        r: usize,
        c: usize,
        stone: Stone,
        dr: i32,
        dc: i32,
    ) -> Option<Pattern> {
        let r_i32 = r as i32;
        let c_i32 = c as i32;

        // --- 正方向（沿 dr,dc）---
        let mut fwd = 0;
        let mut nr = r_i32 + dr;
        let mut nc = c_i32 + dc;
        while Board::is_in_bounds(nr, nc) && board.get(nr as usize, nc as usize) == stone {
            fwd += 1;
            nr += dr;
            nc += dc;
        }
        let fwd_open =
            Board::is_in_bounds(nr, nc) && board.get(nr as usize, nc as usize) == Stone::Empty;
        // 正方向跳一格
        let fwd_jump = fwd_open
            && Board::is_in_bounds(nr + dr, nc + dc)
            && board.get((nr + dr) as usize, (nc + dc) as usize) == stone;

        // --- 反方向（沿 -dr,-dc）---
        let mut bwd = 0;
        let mut pr = r_i32 - dr;
        let mut pc = c_i32 - dc;
        while Board::is_in_bounds(pr, pc) && board.get(pr as usize, pc as usize) == stone {
            bwd += 1;
            pr -= dr;
            pc -= dc;
        }
        let bwd_open =
            Board::is_in_bounds(pr, pc) && board.get(pr as usize, pc as usize) == Stone::Empty;
        // 反方向跳一格
        let bwd_jump = bwd_open
            && Board::is_in_bounds(pr - dr, pc - dc)
            && board.get((pr - dr) as usize, (pc - dc) as usize) == stone;

        let total = fwd + bwd + 1; // 含起点
        let open_ends = (if fwd_open { 1 } else { 0 }) + (if bwd_open { 1 } else { 0 });

        // --- 棋型判定 ---
        if total >= 5 {
            return Some(Pattern::Five);
        }

        if total == 4 {
            if open_ends == 2 {
                return Some(Pattern::OpenFour);
            }
            if open_ends == 1 {
                return Some(Pattern::Four);
            }
            return None;
        }

        if total == 3 {
            // 跳冲四：3连 + 一端空 + 跳一格有同色子 → 实际构成4子威胁
            if fwd_jump || bwd_jump {
                return Some(Pattern::JumpFour);
            }
            if open_ends == 2 {
                return Some(Pattern::OpenThree);
            }
            if open_ends == 1 {
                return Some(Pattern::Three);
            }
            return None;
        }

        if total == 2 {
            // 跳活三：2连 + 一端空 + 跳一格有同色子
            if fwd_jump || bwd_jump {
                return Some(Pattern::JumpThree);
            }
            if open_ends == 2 {
                return Some(Pattern::Two);
            }
            return None;
        }

        None
    }

    /// 计算棋盘上某方棋子的总评估分
    /// 注意：为避免重复计数，每个方向只从最"源头"的棋子检测
    /// 优化版：只检测每个方向上的"起点"棋子
    pub fn evaluate_board(board: &Board, stone: Stone) -> i32 {
        let mut total = 0;
        for r in 0..BOARD_SIZE {
            for c in 0..BOARD_SIZE {
                if board.get(r, c) != stone {
                    continue;
                }
                // 只检测四个方向
                for &(dr, dc) in &DIRECTIONS {
                    // 反向检查：如果反方向还有同色棋子，说明不是该方向的起点，跳过避免重复
                    let pr = r as i32 - dr;
                    let pc = c as i32 - dc;
                    if Board::is_in_bounds(pr, pc) && board.get(pr as usize, pc as usize) == stone {
                        continue; // 不是该方向的起点
                    }
                    if let Some(pt) = Self::identify(board, r, c, stone, dr, dc) {
                        total += pt.score();
                    }
                }
            }
        }
        total
    }

    /// 快速评估单个落子点的启发式分数（用于移动排序）
    /// 同时考虑进攻价值（×2）和防守价值
    pub fn score_move(board: &Board, r: usize, c: usize, stone: Stone) -> i32 {
        let opp = stone.opponent();
        let mut score = 0;

        // 进攻价值 ×2
        let board_with_stone = board.set(r, c, stone);
        for &(dr, dc) in &DIRECTIONS {
            if let Some(pt) = Self::identify(&board_with_stone, r, c, stone, dr, dc) {
                score += pt.score() * 2;
            }
        }

        // 防守价值 ×1
        let board_with_opp = board.set(r, c, opp);
        for &(dr, dc) in &DIRECTIONS {
            if let Some(pt) = Self::identify(&board_with_opp, r, c, opp, dr, dc) {
                score += pt.score();
            }
        }

        score
    }

    /// 检测 (r,c) 落子后，stone 方在四个方向上形成的棋型
    /// 返回每个方向上的棋型
    pub fn identify_all_directions(
        board: &Board,
        r: usize,
        c: usize,
        stone: Stone,
    ) -> [Option<Pattern>; 4] {
        let mut results: [Option<Pattern>; 4] = [None, None, None, None];
        for (i, &(dr, dc)) in DIRECTIONS.iter().enumerate() {
            results[i] = Self::identify(board, r, c, stone, dr, dc);
        }
        results
    }

    /// 棋盘尺寸常量
    pub const fn board_size() -> usize {
        BOARD_SIZE
    }
}
