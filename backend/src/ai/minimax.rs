use crate::ai::candidates::CandidateGenerator;
use crate::ai::evaluate::Evaluator;
use crate::ai::tt::{TTEntry, TTNodeType, TranspositionTable};
use crate::game::board::Board;
use crate::game::rules::RuleEngine;
use crate::game::stone::Stone;

/// Minimax + Alpha-Beta 剪枝 + 置换表搜索
pub struct Minimax;

impl Minimax {
    /// 搜索最佳值
    /// depth: 剩余搜索深度
    /// is_maximizing: true = AI方（最大化），false = 对手方（最小化）
    #[allow(clippy::too_many_arguments)]
    pub fn search(
        board: &Board,
        depth: u8,
        alpha: i32,
        beta: i32,
        is_maximizing: bool,
        ai_stone: Stone,
        tt: &mut TranspositionTable,
        zobrist: u64,
        ztable: &crate::ai::tt::ZobristTable,
    ) -> i32 {
        let opp = ai_stone.opponent();
        let current_stone = if is_maximizing { ai_stone } else { opp };

        // 置换表查询
        let tt_key = zobrist ^ (depth as u64) ^ (if is_maximizing { 0x10000000000000 } else { 0 });
        if let Some(entry) = tt.get(tt_key) {
            if entry.depth >= depth {
                match entry.node_type {
                    TTNodeType::Exact => return entry.value,
                    TTNodeType::LowerBound if entry.value >= beta => return entry.value,
                    TTNodeType::UpperBound if entry.value <= alpha => return entry.value,
                    _ => {}
                }
            }
        }

        if depth == 0 {
            return Evaluator::evaluate(board, ai_stone);
        }

        let candidates = CandidateGenerator::get_candidates(board);
        if candidates.is_empty() {
            return Evaluator::evaluate(board, ai_stone);
        }

        // 移动排序
        let sorted = CandidateGenerator::sort_candidates(&candidates, board, current_stone);

        let mut alpha = alpha;
        let mut beta = beta;

        let result;
        let mut best_r = None;
        let mut best_c = None;

        if is_maximizing {
            let mut max_val = i32::MIN;
            for c in &sorted {
                let new_board = board.set(c.r, c.c, current_stone);

                // 立即获胜
                if RuleEngine::check_win(&new_board, c.r, c.c, current_stone) {
                    let val = 100_000 + (depth as i32) * 10; // 越快赢分越高
                                                             // 存储到置换表
                    tt.set(
                        tt_key,
                        TTEntry {
                            hash: tt_key,
                            depth,
                            value: val,
                            best_r: Some(c.r),
                            best_c: Some(c.c),
                            node_type: TTNodeType::Exact,
                        },
                    );
                    return val;
                }

                let next_zobrist =
                    ztable.update_hash(zobrist, c.r, c.c, Stone::Empty, current_stone);
                let val = Self::search(
                    &new_board,
                    depth - 1,
                    alpha,
                    beta,
                    false,
                    ai_stone,
                    tt,
                    next_zobrist,
                    ztable,
                );
                if val > max_val {
                    max_val = val;
                    best_r = Some(c.r);
                    best_c = Some(c.c);
                }
                alpha = alpha.max(val);
                if beta <= alpha {
                    break;
                }
            }
            result = max_val;
        } else {
            let mut min_val = i32::MAX;
            for c in &sorted {
                let new_board = board.set(c.r, c.c, current_stone);

                if RuleEngine::check_win(&new_board, c.r, c.c, current_stone) {
                    let val = -(100_000 + (depth as i32) * 10);
                    tt.set(
                        tt_key,
                        TTEntry {
                            hash: tt_key,
                            depth,
                            value: val,
                            best_r: Some(c.r),
                            best_c: Some(c.c),
                            node_type: TTNodeType::Exact,
                        },
                    );
                    return val;
                }

                let next_zobrist =
                    ztable.update_hash(zobrist, c.r, c.c, Stone::Empty, current_stone);
                let val = Self::search(
                    &new_board,
                    depth - 1,
                    alpha,
                    beta,
                    true,
                    ai_stone,
                    tt,
                    next_zobrist,
                    ztable,
                );
                if val < min_val {
                    min_val = val;
                    best_r = Some(c.r);
                    best_c = Some(c.c);
                }
                beta = beta.min(val);
                if beta <= alpha {
                    break;
                }
            }
            result = min_val;
        }

        // 存储到置换表
        let node_type = if result <= alpha {
            TTNodeType::UpperBound
        } else if result >= beta {
            TTNodeType::LowerBound
        } else {
            TTNodeType::Exact
        };

        tt.set(
            tt_key,
            TTEntry {
                hash: tt_key,
                depth,
                value: result,
                best_r,
                best_c,
                node_type,
            },
        );

        result
    }
}
