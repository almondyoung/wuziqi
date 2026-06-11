#[cfg(test)]
mod tests {
    use wuziqi_backend::game::board::Board;
    use wuziqi_backend::game::rules::{ForbiddenMove, MoveResult, RuleEngine};
    use wuziqi_backend::game::stone::Stone;

    fn setup_board(stones: &[(usize, usize, Stone)]) -> Board {
        let mut board = Board::new();
        for &(r, c, s) in stones {
            board.set_mut(r, c, s);
        }
        board
    }

    #[test]
    fn test_win_horizontal() {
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
    fn test_win_vertical() {
        let board = setup_board(&[
            (3, 7, Stone::Black),
            (4, 7, Stone::Black),
            (5, 7, Stone::Black),
            (6, 7, Stone::Black),
            (7, 7, Stone::Black),
        ]);
        assert!(RuleEngine::check_win(&board, 5, 7, Stone::Black));
    }

    #[test]
    fn test_forbidden_double_three() {
        // 模拟黑方形成三三禁手
        // 横向活三 (7,5)-(7,6)-(7,7) + 纵向活三 (5,7)-(6,7)-(7,7)
        // 在 (7,7) 落子会同时形成两个活三
        let mut board = Board::new();
        board.set_mut(7, 5, Stone::Black);
        board.set_mut(7, 6, Stone::Black);
        board.set_mut(5, 7, Stone::Black);
        board.set_mut(6, 7, Stone::Black);
        // 在 (7,7) 落子
        board.set_mut(7, 7, Stone::Black);
        let forbidden = RuleEngine::check_forbidden(&board, 7, 7);
        assert!(forbidden.is_some());
        assert_eq!(forbidden.unwrap(), ForbiddenMove::DoubleThree);
    }

    #[test]
    fn test_win_overrides_forbidden() {
        // 形成五连 + 禁手 → 五连优先
        let mut board = Board::new();
        board.set_mut(7, 3, Stone::Black);
        board.set_mut(7, 4, Stone::Black);
        board.set_mut(7, 5, Stone::Black);
        board.set_mut(7, 6, Stone::Black);
        board.set_mut(7, 7, Stone::Black); // 五连
        let forbidden = RuleEngine::check_forbidden(&board, 7, 7);
        assert!(forbidden.is_none(), "五连优先于禁手");
    }

    #[test]
    fn test_judge_move_win() {
        let mut board = Board::new();
        board.set_mut(7, 3, Stone::Black);
        board.set_mut(7, 4, Stone::Black);
        board.set_mut(7, 5, Stone::Black);
        board.set_mut(7, 6, Stone::Black);
        board.set_mut(7, 7, Stone::Black);
        let result = RuleEngine::judge_move(&board, 7, 7, Stone::Black);
        assert_eq!(result, MoveResult::Win(Stone::Black));
    }

    #[test]
    fn test_no_forbidden_for_white() {
        // 白方不受禁手限制
        let mut board = Board::new();
        board.set_mut(7, 5, Stone::White);
        board.set_mut(7, 6, Stone::White);
        board.set_mut(5, 7, Stone::White);
        board.set_mut(6, 7, Stone::White);
        board.set_mut(7, 7, Stone::White);
        let forbidden = RuleEngine::check_forbidden(&board, 7, 7);
        assert!(forbidden.is_none(), "白方不应有禁手");
    }
}
