use crate::game::board::{Board, BOARD_SIZE};
use crate::game::pattern::PatternLib;
use crate::game::stone::Stone;
use std::cmp::Reverse;

/// 候选落子点
#[derive(Debug, Clone, Copy)]
pub struct Candidate {
    pub r: usize,
    pub c: usize,
    pub score: i32,
}

/// 候选点生成器
pub struct CandidateGenerator;

impl CandidateGenerator {
    /// 生成候选落子点：已有棋子周围 2 格范围内的空格（去重）
    /// 若棋盘为空，返回中心点 {r:7, c:7}
    pub fn get_candidates(board: &Board) -> Vec<Candidate> {
        let mut candidates_set = std::collections::HashSet::new();
        let mut has_stone = false;

        for r in 0..BOARD_SIZE {
            for c in 0..BOARD_SIZE {
                if board.get(r, c) != Stone::Empty {
                    has_stone = true;
                    // 周围 2 格范围
                    let r_i32 = r as i32;
                    let c_i32 = c as i32;
                    for dr in -2..=2 {
                        for dc in -2..=2 {
                            if dr == 0 && dc == 0 {
                                continue;
                            }
                            let nr = r_i32 + dr;
                            let nc = c_i32 + dc;
                            if Board::is_in_bounds(nr, nc)
                                && board.is_empty(nr as usize, nc as usize)
                            {
                                candidates_set.insert((nr as usize, nc as usize));
                            }
                        }
                    }
                }
            }
        }

        if !has_stone {
            return vec![Candidate {
                r: 7,
                c: 7,
                score: 0,
            }];
        }

        candidates_set
            .into_iter()
            .map(|(r, c)| Candidate { r, c, score: 0 })
            .collect()
    }

    /// 按启发式分数降序排列候选点
    pub fn sort_candidates(
        candidates: &[Candidate],
        board: &Board,
        stone: Stone,
    ) -> Vec<Candidate> {
        let mut scored: Vec<Candidate> = candidates
            .iter()
            .map(|c| Candidate {
                r: c.r,
                c: c.c,
                score: PatternLib::score_move(board, c.r, c.c, stone),
            })
            .collect();

        scored.sort_by_key(|candidate| Reverse(candidate.score));
        scored
    }

    /// 获取对手必须防守的位置（阻止 stone 方五连）
    /// 用于 VCF 搜索
    pub fn get_defense_moves(board: &Board, stone: Stone) -> Vec<(usize, usize)> {
        let candidates = Self::get_candidates(board);
        let mut def_moves = Vec::new();

        for c in &candidates {
            let nb = board.set(c.r, c.c, stone);
            if crate::game::rules::RuleEngine::check_win(&nb, c.r, c.c, stone) {
                def_moves.push((c.r, c.c));
            }
        }

        def_moves
    }
}
