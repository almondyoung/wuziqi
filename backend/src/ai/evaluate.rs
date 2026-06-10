use crate::game::board::Board;
use crate::game::pattern::PatternLib;
use crate::game::stone::Stone;

/// 局面评估函数
pub struct Evaluator;

impl Evaluator {
    /// 评估棋盘得分：AI方得分 - 对手方得分 × 1.1（防守权重略高）
    /// 注意：使用浮点运算后转换为 i32
    pub fn evaluate(board: &Board, ai_stone: Stone) -> i32 {
        let opp = ai_stone.opponent();
        let ai_score = PatternLib::evaluate_board(board, ai_stone);
        let opp_score = PatternLib::evaluate_board(board, opp);
        ai_score - (opp_score as f64 * 1.1) as i32
    }

    /// 快速评估（仅评估候选点周围的局部区域，用于移动排序）
    pub fn evaluate_fast(board: &Board, r: usize, c: usize, stone: Stone) -> i32 {
        // 只评估落子点周围 2 格范围内的棋型
        let opp = stone.opponent();
        let mut score = 0;

        // 进攻
        let board_with = board.set(r, c, stone);
        let dirs = [(0, 1), (1, 0), (1, 1), (1, -1)];
        for &(dr, dc) in &dirs {
            if let Some(pt) = PatternLib::identify(&board_with, r, c, stone, dr, dc) {
                score += pt.score() * 2;
            }
        }

        // 防守
        let board_opp = board.set(r, c, opp);
        for &(dr, dc) in &dirs {
            if let Some(pt) = PatternLib::identify(&board_opp, r, c, opp, dr, dc) {
                score += pt.score();
            }
        }

        score
    }
}
