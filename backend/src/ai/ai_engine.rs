use crate::ai::candidates::CandidateGenerator;
use crate::ai::minimax::Minimax;
use crate::ai::tt::{TranspositionTable, ZobristTable};
use crate::ai::vcf::VCFSearch;
use crate::game::board::Board;
use crate::game::rules::RuleEngine;
use crate::game::stone::Stone;

/// AI 难度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

/// 难度对应的搜索深度
const DEPTH_MAP: [(Difficulty, u8); 3] = [
    (Difficulty::Easy, 2),
    (Difficulty::Medium, 3),
    (Difficulty::Hard, 4),
];

/// AI 引擎
#[derive(Debug)]
pub struct AIEngine {
    pub ztable: ZobristTable,
    pub tt: TranspositionTable,
}

impl AIEngine {
    /// 创建新 AI 引擎
    pub fn new() -> Self {
        AIEngine {
            ztable: ZobristTable::new(),
            tt: TranspositionTable::new(20), // 2^20 = 1,048,576 条
        }
    }

    /// 清空置换表
    pub fn clear_tt(&mut self) {
        self.tt.clear();
    }

    /// 获取最佳落子位置
    pub fn get_best_move(
        &mut self,
        board: &Board,
        ai_stone: Stone,
        difficulty: Difficulty,
    ) -> Option<(usize, usize)> {
        let depth = DEPTH_MAP
            .iter()
            .find(|(d, _)| *d == difficulty)
            .map(|(_, d)| *d)
            .unwrap_or(3);

        let candidates = CandidateGenerator::get_candidates(board);
        let opp = ai_stone.opponent();

        if candidates.is_empty() {
            return None;
        }

        self.clear_tt();

        // 1. 优先：AI 立即获胜
        for c in &candidates {
            let nb = board.set(c.r, c.c, ai_stone);
            if RuleEngine::check_win(&nb, c.r, c.c, ai_stone) {
                return Some((c.r, c.c));
            }
        }

        // 2. 紧急：阻止对手立即获胜
        for c in &candidates {
            let nb = board.set(c.r, c.c, opp);
            if RuleEngine::check_win(&nb, c.r, c.c, opp) {
                return Some((c.r, c.c));
            }
        }

        // 3. VCF 必胜搜索（困难模式搜 4 层，中等搜 2 层）
        if difficulty == Difficulty::Hard || difficulty == Difficulty::Medium {
            let vcf_depth = if difficulty == Difficulty::Hard { 4 } else { 2 };
            let vcf_move = VCFSearch::search(board, ai_stone, vcf_depth);
            if let Some(mv) = vcf_move {
                return Some(mv);
            }
        }

        // 4. Minimax 搜索
        let sorted = CandidateGenerator::sort_candidates(&candidates, board, ai_stone);
        let mut best_move = None;
        let mut best_val = i32::MIN;

        // 计算当前棋盘的初始哈希值
        let root_hash = self.ztable.calculate_hash(board);

        for c in &sorted {
            let new_board = board.set(c.r, c.c, ai_stone);
            // 增量更新哈希值：放置 AI 棋子
            let new_hash = self
                .ztable
                .update_hash(root_hash, c.r, c.c, Stone::Empty, ai_stone);

            let val = Minimax::search(
                &new_board,
                depth - 1,
                i32::MIN,
                i32::MAX,
                false,
                ai_stone,
                &mut self.tt,
                new_hash,
                &self.ztable,
            );

            if val > best_val {
                best_val = val;
                best_move = Some((c.r, c.c));
            }
        }

        best_move
    }
}

impl Default for AIEngine {
    fn default() -> Self {
        Self::new()
    }
}
