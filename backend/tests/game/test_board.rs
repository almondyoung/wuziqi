#[cfg(test)]
mod tests {
    use wuziqi_backend::game::board::Board;
    use wuziqi_backend::game::stone::Stone;

    #[test]
    fn test_new_board_empty() {
        let board = Board::new();
        // 检查所有格子为空
        for r in 0..15 {
            for c in 0..15 {
                assert!(board.is_empty(r, c), "位置 ({},{}) 应为空", r, c);
            }
        }
    }

    #[test]
    fn test_set_and_get() {
        let board = Board::new();
        let board2 = board.set(7, 7, Stone::Black);
        assert!(board.is_empty(7, 7), "原棋盘不应被修改");
        assert_eq!(board2.get(7, 7), Stone::Black, "新棋盘应包含黑子");
    }

    #[test]
    fn test_is_full() {
        let mut board = Board::new();
        assert!(!board.is_full());
        // 填满棋盘
        for r in 0..15 {
            for c in 0..15 {
                board.set_mut(r, c, Stone::Black);
            }
        }
        assert!(board.is_full());
    }

    #[test]
    fn test_is_in_bounds() {
        assert!(Board::is_in_bounds(0, 0));
        assert!(Board::is_in_bounds(14, 14));
        assert!(!Board::is_in_bounds(-1, 0));
        assert!(!Board::is_in_bounds(0, 15));
    }
}
