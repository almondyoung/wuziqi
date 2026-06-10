use serde::{Deserialize, Serialize};
use crate::game::board::Board;
use crate::game::pattern::PatternLib;
use crate::game::stone::Stone;

/// 禁手类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForbiddenMove {
    /// 三三禁手：一步形成两个活三
    DoubleThree,
    /// 四四禁手：一步形成两个四（冲四/活四）
    DoubleFour,
    /// 长连禁手：形成六子或以上连线
    Overline,
}

/// 落子结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveResult {
    /// 合法落子，游戏继续
    Valid,
    /// 非法落子（越界、位置已占用、阶段或回合错误）
    Invalid(String),
    /// 获胜（五连）
    Win(Stone),
    /// 平局（棋盘满）
    Draw,
    /// 禁手（仅对黑方）
    Forbidden(ForbiddenMove),
}

/// 规则引擎
pub struct RuleEngine;

impl RuleEngine {
    /// 统计从 (r,c) 出发，沿 (dr,dc) 方向连续同色棋子数（不含起点）
    fn count_direction(
        board: &Board,
        r: usize,
        c: usize,
        stone: Stone,
        dr: i32,
        dc: i32,
    ) -> usize {
        let mut count = 0;
        let mut nr = r as i32 + dr;
        let mut nc = c as i32 + dc;
        while Board::is_in_bounds(nr, nc) && board.get(nr as usize, nc as usize) == stone {
            count += 1;
            nr += dr;
            nc += dc;
        }
        count
    }

    /// 检查 (r,c) 落子后是否形成五连
    pub fn check_win(board: &Board, r: usize, c: usize, stone: Stone) -> bool {
        let directions: [(i32, i32); 4] = [(0, 1), (1, 0), (1, -1), (1, 1)];
        for &(dr, dc) in &directions {
            let count = Self::count_direction(board, r, c, stone, dr, dc)
                + Self::count_direction(board, r, c, stone, -dr, -dc)
                + 1; // 加上起点本身
            if count >= 5 {
                return true;
            }
        }
        false
    }

    /// 检查棋盘是否已满（平局）
    pub fn check_draw(board: &Board) -> bool {
        board.is_full()
    }

    /// 禁手检测（仅对黑方）
    /// 返回禁手类型或 None
    pub fn check_forbidden(board: &Board, r: usize, c: usize) -> Option<ForbiddenMove> {
        let stone = board.get(r, c);
        if stone != Stone::Black {
            return None; // 禁手只对黑方
        }

        // 先检查是否形成五连 — 五连优先于禁手
        if Self::check_win(board, r, c, Stone::Black) {
            return None; // 五连获胜，不算禁手
        }

        let directions: [(i32, i32); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];

        // 长连禁手：六子或以上
        for &(dr, dc) in &directions {
            let count = Self::count_direction(board, r, c, Stone::Black, dr, dc)
                + Self::count_direction(board, r, c, Stone::Black, -dr, -dc)
                + 1;
            if count >= 6 {
                return Some(ForbiddenMove::Overline);
            }
        }

        // 统计活三和四的数量
        let mut open_three_count = 0;
        let mut four_count = 0; // 冲四 + 活四 + 跳冲四

        for &(dr, dc) in &directions {
            let pt = PatternLib::identify(board, r, c, Stone::Black, dr, dc);
            match pt {
                Some(p) if p.is_open_three() => open_three_count += 1,
                Some(p) if p.is_four() => four_count += 1,
                _ => {}
            }
        }

        // 双四禁手：两个或以上的四
        if four_count >= 2 {
            return Some(ForbiddenMove::DoubleFour);
        }

        // 三三禁手：两个或以上的活三
        if open_three_count >= 2 {
            return Some(ForbiddenMove::DoubleThree);
        }

        None
    }

    /// 完整落子判定：检查禁手 → 获胜 → 平局
    pub fn judge_move(board: &Board, r: usize, c: usize, stone: Stone) -> MoveResult {
        // 禁手检测（仅黑方）
        if stone == Stone::Black {
            if let Some(forbidden) = Self::check_forbidden(board, r, c) {
                return MoveResult::Forbidden(forbidden);
            }
        }

        // 获胜检测
        if Self::check_win(board, r, c, stone) {
            return MoveResult::Win(stone);
        }

        // 平局检测
        if Self::check_draw(board) {
            return MoveResult::Draw;
        }

        MoveResult::Valid
    }
}
