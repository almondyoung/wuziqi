#[cfg(test)]
mod tests {
    use wuziqi_backend::ai::ai_engine::{AIEngine, Difficulty};
    use wuziqi_backend::ai::candidates::CandidateGenerator;
    use wuziqi_backend::ai::evaluate::Evaluator;
    use wuziqi_backend::ai::tt::{TTEntry, TTNodeType, TranspositionTable};
    use wuziqi_backend::ai::vcf::VCFSearch;
    use wuziqi_backend::game::board::Board;
    use wuziqi_backend::game::pattern::{Pattern, PatternLib};
    use wuziqi_backend::game::rules::RuleEngine;
    use wuziqi_backend::game::stone::Stone;

    fn setup_board(stones: &[(usize, usize, Stone)]) -> Board {
        let mut board = Board::new();
        for &(r, c, s) in stones {
            board.set_mut(r, c, s);
        }
        board
    }

    // ========== AI 引擎基础 ==========

    #[test]
    fn test_ai_win_immediate() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
            (7, 9, Stone::White),
        ]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Easy);
        assert!(mv.is_some());
        let (r, c) = mv.unwrap();
        let nb = board.set(r, c, Stone::Black);
        assert!(RuleEngine::check_win(&nb, r, c, Stone::Black));
    }

    #[test]
    fn test_ai_block_opponent() {
        let board = setup_board(&[
            (7, 2, Stone::Black),
            (7, 3, Stone::White),
            (7, 4, Stone::White),
            (7, 5, Stone::White),
            (7, 6, Stone::White),
        ]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Easy);
        assert!(mv.is_some());
        let (r, c) = mv.unwrap();
        assert_eq!((r, c), (7, 7));
    }

    #[test]
    fn test_ai_center_first_move() {
        let board = Board::new();
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Easy);
        assert!(mv.is_some());
        let (r, c) = mv.unwrap();
        assert_eq!(r, 7);
        assert_eq!(c, 7);
    }

    // ========== AI 引擎各难度 ==========

    #[test]
    fn test_ai_easy_difficulty() {
        let board = setup_board(&[(7, 5, Stone::Black), (7, 6, Stone::White)]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Easy);
        assert!(mv.is_some(), "Easy 模式应返回落子");
        let (r, c) = mv.unwrap();
        assert!(board.is_empty(r, c), "落子位置必须为空");
    }

    #[test]
    fn test_ai_medium_difficulty() {
        let board = setup_board(&[
            (7, 5, Stone::Black),
            (7, 6, Stone::White),
            (8, 5, Stone::Black),
        ]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Medium);
        assert!(mv.is_some(), "Medium 模式应返回落子");
        let (r, c) = mv.unwrap();
        assert!(board.is_empty(r, c), "落子位置必须为空");
    }

    #[test]
    fn test_ai_hard_difficulty() {
        let board = setup_board(&[
            (7, 4, Stone::Black),
            (7, 5, Stone::White),
            (8, 4, Stone::Black),
            (8, 5, Stone::White),
        ]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Hard);
        assert!(mv.is_some(), "Hard 模式应返回落子");
        let (r, c) = mv.unwrap();
        assert!(board.is_empty(r, c), "落子位置必须为空");
    }

    #[test]
    fn test_ai_white_stone() {
        let board = setup_board(&[
            (7, 5, Stone::Black),
            (7, 6, Stone::White),
            (7, 7, Stone::Black),
        ]);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::White, Difficulty::Easy);
        assert!(mv.is_some(), "AI 应为白方选择落子");
        let (r, c) = mv.unwrap();
        assert!(board.is_empty(r, c));
    }

    #[test]
    fn test_ai_near_full_board() {
        let mut stones = Vec::new();
        for i in 0..5 {
            for j in 0..5 {
                let s = if (i + j) % 2 == 0 {
                    Stone::Black
                } else {
                    Stone::White
                };
                stones.push((i + 5, j + 5, s));
            }
        }
        let board = setup_board(&stones);
        let mut ai = AIEngine::new();
        let mv = ai.get_best_move(&board, Stone::Black, Difficulty::Medium);
        assert!(mv.is_some(), "局部拥挤时 AI 仍应找到空位");
    }

    #[test]
    fn test_ai_all_difficulties_return_move() {
        let board = setup_board(&[(3, 3, Stone::Black), (3, 4, Stone::White)]);
        let mut ai = AIEngine::new();
        for diff in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            let mv = ai.get_best_move(&board, Stone::Black, diff);
            assert!(mv.is_some(), "难度 {:?} 应返回落子", diff);
        }
    }

    // ========== 候选点生成 ==========

    #[test]
    fn test_candidates_basic() {
        let board = setup_board(&[(7, 7, Stone::Black)]);
        let candidates = CandidateGenerator::get_candidates(&board);
        assert!(!candidates.is_empty(), "有棋子时应有候选点");
        for c in &candidates {
            assert!(board.is_empty(c.r, c.c), "候选点 ({},{}) 已被占", c.r, c.c);
        }
    }

    #[test]
    fn test_candidates_empty_board() {
        let board = Board::new();
        let candidates = CandidateGenerator::get_candidates(&board);
        assert!(!candidates.is_empty(), "空棋盘应有候选点");
        assert_eq!(candidates[0].r, 7);
        assert_eq!(candidates[0].c, 7);
    }

    #[test]
    fn test_candidates_near_stones() {
        let board = setup_board(&[(0, 0, Stone::Black), (14, 14, Stone::White)]);
        let candidates = CandidateGenerator::get_candidates(&board);
        assert!(!candidates.is_empty());
        let near_corner = candidates.iter().any(|c| c.r <= 2 && c.c <= 2);
        assert!(near_corner, "候选点应靠近角落棋子");
    }

    #[test]
    fn test_candidates_limit() {
        let board = setup_board(&[
            (7, 7, Stone::Black),
            (7, 8, Stone::White),
            (8, 7, Stone::Black),
        ]);
        let candidates = CandidateGenerator::get_candidates(&board);
        assert!(
            candidates.len() <= 40,
            "候选点应被剪枝到合理数量，实际 {}",
            candidates.len()
        );
    }

    #[test]
    fn test_sort_candidates() {
        let board = setup_board(&[(7, 7, Stone::Black), (7, 8, Stone::White)]);
        let candidates = CandidateGenerator::get_candidates(&board);
        let sorted = CandidateGenerator::sort_candidates(&candidates, &board, Stone::Black);
        assert!(!sorted.is_empty());
        assert!(!sorted[0].score.is_negative(), "最优候选点应有正分");
    }

    #[test]
    fn test_get_defense_moves() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
        ]);
        let def = CandidateGenerator::get_defense_moves(&board, Stone::Black);
        assert!(!def.is_empty(), "四连局面应有防守点");
        assert!(def.contains(&(7, 7)), "防守点应包含 (7, 7)");
        assert!(def.contains(&(7, 2)), "防守点应包含 (7, 2)");
    }

    // ========== 评估函数 ==========

    #[test]
    fn test_evaluate_symmetric() {
        let board = setup_board(&[
            (7, 5, Stone::Black),
            (7, 6, Stone::White),
            (8, 5, Stone::Black),
            (8, 6, Stone::White),
        ]);
        let score_black = Evaluator::evaluate(&board, Stone::Black);
        let score_white = Evaluator::evaluate(&board, Stone::White);
        assert!(
            (score_black - score_white).abs() < 5000,
            "对称局面评分差异过大: black={}, white={}",
            score_black,
            score_white
        );
    }

    #[test]
    fn test_evaluate_winning_position() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
        ]);
        let score = Evaluator::evaluate(&board, Stone::Black);
        assert!(score > 9000, "四连局面评分应较高，实际 {}", score);
    }

    #[test]
    fn test_evaluate_empty_board() {
        let board = Board::new();
        let score_black = Evaluator::evaluate(&board, Stone::Black);
        let score_white = Evaluator::evaluate(&board, Stone::White);
        assert_eq!(score_black, score_white, "空棋盘黑白评分应相等");
    }

    #[test]
    fn test_score_move() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::White),
        ]);
        let score = PatternLib::score_move(&board, 7, 4, Stone::Black);
        assert!(score > 0, "形成三连应有正分，实际 {}", score);
    }

    #[test]
    fn test_evaluate_board() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
        ]);
        let score = PatternLib::evaluate_board(&board, Stone::Black);
        assert!(score > 0, "三连棋型应有正分，实际 {}", score);
    }

    #[test]
    fn test_identify_patterns() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
            (7, 7, Stone::Black),
        ]);
        let patterns = PatternLib::identify_all_directions(&board, 7, 5, Stone::Black);
        let has_five = patterns.iter().any(|p| matches!(p, Some(Pattern::Five)));
        assert!(has_five, "五连方向应识别为五连（含起点）");
    }

    // ========== VCF 搜索 ==========

    #[test]
    fn test_vcf_simple_win() {
        let board = setup_board(&[
            (3, 3, Stone::Black),
            (3, 4, Stone::Black),
            (3, 5, Stone::Black),
            (3, 6, Stone::Black),
        ]);
        let result = VCFSearch::search(&board, Stone::Black, 2);
        assert!(result.is_some(), "冲四局面 VCF 应找到杀棋");
    }

    #[test]
    fn test_vcf_no_win() {
        let board = setup_board(&[
            (3, 3, Stone::Black),
            (5, 5, Stone::Black),
            (7, 7, Stone::Black),
        ]);
        let result = VCFSearch::search(&board, Stone::Black, 2);
        assert!(result.is_none(), "分散局面 VCF 不应找到杀棋");
    }

    // ========== 置换表 ==========

    #[test]
    fn test_tt_store_and_get() {
        let mut tt = TranspositionTable::new(20);
        let ztable = wuziqi_backend::ai::tt::ZobristTable::new();
        let key = ztable.initial_hash();
        tt.set(
            key,
            TTEntry {
                hash: key,
                depth: 1,
                value: 1000,
                best_r: None,
                best_c: None,
                node_type: TTNodeType::Exact,
            },
        );
        let result = tt.get(key);
        assert!(result.is_some());
        assert_eq!(result.unwrap().value, 1000);
    }

    #[test]
    fn test_tt_miss() {
        let mut tt = TranspositionTable::new(20);
        let ztable = wuziqi_backend::ai::tt::ZobristTable::new();
        let key = ztable.initial_hash();
        tt.set(
            key,
            TTEntry {
                hash: key,
                depth: 1,
                value: 500,
                best_r: None,
                best_c: None,
                node_type: TTNodeType::Exact,
            },
        );
        // 不同 key 查询应 miss
        let result = tt.get(key ^ 0xFF);
        assert!(result.is_none(), "不同 hash 应返回 None");
    }

    #[test]
    fn test_tt_overwrite() {
        let mut tt = TranspositionTable::new(20);
        let ztable = wuziqi_backend::ai::tt::ZobristTable::new();
        let key = ztable.initial_hash();
        tt.set(
            key,
            TTEntry {
                hash: key,
                depth: 1,
                value: 100,
                best_r: None,
                best_c: None,
                node_type: TTNodeType::Exact,
            },
        );
        tt.set(
            key,
            TTEntry {
                hash: key,
                depth: 1,
                value: 200,
                best_r: None,
                best_c: None,
                node_type: TTNodeType::Exact,
            },
        );
        let result = tt.get(key);
        assert!(result.is_some());
        assert_eq!(result.unwrap().value, 200, "相同 hash 应覆盖");
    }

    // ========== Pattern 棋型 ==========

    #[test]
    fn test_pattern_five_score() {
        assert_eq!(Pattern::Five.score(), 100_000, "五连应为最高分");
    }

    #[test]
    fn test_pattern_open_four_score() {
        assert!(Pattern::OpenFour.score() > 0, "活四应有正分");
    }

    #[test]
    fn test_pattern_is_four() {
        assert!(Pattern::OpenFour.is_four());
        assert!(Pattern::Four.is_four());
        assert!(Pattern::JumpFour.is_four());
        assert!(!Pattern::OpenThree.is_four());
    }

    #[test]
    fn test_pattern_is_open_three() {
        assert!(Pattern::OpenThree.is_open_three());
        assert!(!Pattern::Five.is_open_three());
    }

    // ========== Board 操作 ==========

    #[test]
    fn test_board_clone_and_independence() {
        let mut board = Board::new();
        board.set_mut(7, 7, Stone::Black);
        let cloned = board.clone();
        assert!(!cloned.is_empty(7, 7), "clone 应保留棋子");
        // clone 修改不应影响原 board
        cloned.set(7, 8, Stone::White);
        assert!(board.is_empty(7, 8), "原 board 不应受 clone 影响");
    }

    #[test]
    fn test_board_get() {
        let board = setup_board(&[(7, 7, Stone::Black)]);
        assert_eq!(board.get(7, 7), Stone::Black);
        assert_eq!(board.get(0, 0), Stone::Empty);
    }

    #[test]
    fn test_board_is_full() {
        let mut board = Board::new();
        for r in 0..15 {
            for c in 0..15 {
                board.set_mut(r, c, Stone::Black);
            }
        }
        assert!(board.is_full());
    }

    #[test]
    fn test_board_to_vec() {
        let board = setup_board(&[(0, 0, Stone::Black)]);
        let vec = board.to_vec();
        assert_eq!(vec.len(), 15);
        assert_eq!(vec[0][0], Stone::Black);
        assert_eq!(vec[1][0], Stone::Empty);
    }

    // ========== 规则引擎 ==========

    #[test]
    fn test_check_win_horizontal() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
            (7, 7, Stone::Black),
        ]);
        assert!(RuleEngine::check_win(&board, 7, 5, Stone::Black));
    }

    #[test]
    fn test_check_win_vertical() {
        let board = setup_board(&[
            (3, 7, Stone::White),
            (4, 7, Stone::White),
            (5, 7, Stone::White),
            (6, 7, Stone::White),
            (7, 7, Stone::White),
        ]);
        assert!(RuleEngine::check_win(&board, 5, 7, Stone::White));
    }

    #[test]
    fn test_check_win_diagonal() {
        let board = setup_board(&[
            (3, 3, Stone::Black),
            (4, 4, Stone::Black),
            (5, 5, Stone::Black),
            (6, 6, Stone::Black),
            (7, 7, Stone::Black),
        ]);
        assert!(RuleEngine::check_win(&board, 5, 5, Stone::Black));
    }

    #[test]
    fn test_check_win_anti_diagonal() {
        let board = setup_board(&[
            (3, 7, Stone::White),
            (4, 6, Stone::White),
            (5, 5, Stone::White),
            (6, 4, Stone::White),
            (7, 3, Stone::White),
        ]);
        assert!(RuleEngine::check_win(&board, 5, 5, Stone::White));
    }

    #[test]
    fn test_check_no_win() {
        let board = setup_board(&[
            (7, 3, Stone::Black),
            (7, 4, Stone::Black),
            (7, 5, Stone::Black),
            (7, 6, Stone::Black),
        ]);
        assert!(!RuleEngine::check_win(&board, 7, 5, Stone::Black));
    }

    #[test]
    fn test_check_win_six_in_a_row() {
        let board = setup_board(&[
            (3, 7, Stone::White),
            (4, 7, Stone::White),
            (5, 7, Stone::White),
            (6, 7, Stone::White),
            (7, 7, Stone::White),
            (8, 7, Stone::White),
        ]);
        assert!(RuleEngine::check_win(&board, 5, 7, Stone::White));
    }

    #[test]
    fn test_opponent_stone() {
        assert_eq!(Stone::Black.opponent(), Stone::White);
        assert_eq!(Stone::White.opponent(), Stone::Black);
    }
}
