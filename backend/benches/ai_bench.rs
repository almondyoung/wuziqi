use std::hint::black_box;
use std::time::Instant;
use wuziqi_backend::ai::ai_engine::{AIEngine, Difficulty};
use wuziqi_backend::game::board::Board;
use wuziqi_backend::game::stone::Stone;

fn main() {
    run_bench("AI easy depth=2", Difficulty::Easy, setup_easy_board(), 50);
    run_bench(
        "AI medium depth=3",
        Difficulty::Medium,
        setup_medium_board(),
        20,
    );
}

fn run_bench(name: &str, difficulty: Difficulty, board: Board, iterations: u32) {
    let started = Instant::now();
    for _ in 0..iterations {
        let mut ai = AIEngine::new();
        black_box(ai.get_best_move(black_box(&board), Stone::Black, difficulty));
    }
    let elapsed = started.elapsed();
    let avg = elapsed / iterations;
    println!("{name}: {iterations} iterations, avg {avg:?}, total {elapsed:?}");
}

fn setup_easy_board() -> Board {
    let mut board = Board::new();
    board.set_mut(7, 5, Stone::Black);
    board.set_mut(8, 6, Stone::White);
    board
}

fn setup_medium_board() -> Board {
    let mut board = setup_easy_board();
    board.set_mut(7, 6, Stone::Black);
    board.set_mut(8, 5, Stone::White);
    board
}
