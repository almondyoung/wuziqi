use crate::ai::candidates::CandidateGenerator;
use crate::game::board::Board;
use crate::game::pattern::PatternLib;
use crate::game::rules::RuleEngine;
use crate::game::stone::Stone;

/// VCF（Victory by Continuous Fours）必胜搜索
pub struct VCFSearch;

impl VCFSearch {
    /// 搜索是否存在连续冲四/活四序列直接获胜
    /// max_depth: 最大搜索层数（每层 = 一次冲四 + 对手防守）
    pub fn search(board: &Board, stone: Stone, max_depth: u8) -> Option<(usize, usize)> {
        if max_depth == 0 {
            return None;
        }

        let opp = stone.opponent();
        let candidates = CandidateGenerator::get_candidates(board);
        let dirs = [(0, 1), (1, 0), (1, 1), (1, -1)];

        for c in &candidates {
            let nb = board.set(c.r, c.c, stone);

            // 直接五连
            if RuleEngine::check_win(&nb, c.r, c.c, stone) {
                return Some((c.r, c.c));
            }

            // 检查是否形成冲四、活四或跳冲四
            let mut is_four = false;
            for &(dr, dc) in &dirs {
                let pt = PatternLib::identify(&nb, c.r, c.c, stone, dr, dc);
                if let Some(p) = pt {
                    if p.is_four() {
                        is_four = true;
                        break;
                    }
                }
            }

            if !is_four {
                continue;
            }

            // 对手必须防守
            let def_moves = CandidateGenerator::get_defense_moves(&nb, stone);
            if def_moves.is_empty() {
                // 对手无法防守，直接获胜
                return Some((c.r, c.c));
            }

            // 对手每个防守位置都递归检查
            let mut all_win = true;
            for &(dr, dc) in &def_moves {
                let nb2 = nb.set(dr, dc, opp);
                let result = Self::search(&nb2, stone, max_depth - 1);
                if result.is_none() {
                    all_win = false;
                    break;
                }
            }

            if all_win {
                return Some((c.r, c.c));
            }
        }

        None
    }
}
