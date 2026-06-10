use criterion::{Criterion, criterion_group, criterion_main};
use wuziqi_backend::game::board::Board;
use wuziqi_backend::game::stone::Stone;
use wuziqi_backend::ai::ai_engine::{AIEngine, Difficulty};

fn bench_ai_easy(c: &mut Criterion) {
    let mut board = Board::new();
    board.set_mut(7, 5, Stone::Black);
    board.set_mut(8, 6, Stone::White);

    c.bench_function("AI easy depth=2", |b| {
        let mut ai = AIEngine::new();
        b.iter(|| {
            ai.get_best_move(&board, Stone::Black, Difficulty::Easy);
        });
    });
}

fn bench_ai_medium(c: &mut Criterion) {
    let mut board = Board::new();
    board.set_mut(7, 5, Stone::Black);
    board.set_mut(8, 6, Stone::White);
    board.set_mut(7, 6, Stone::Black);
    board.set_mut(8, 5, Stone::White);

    c.bench_function("AI medium depth=3", |b| {
        let mut ai = AIEngine::new();
        b.iter(|| {
            ai.get_best_move(&board, Stone::Black, Difficulty::Medium);
        });
    });
}

criterion_group!(benches, bench_ai_easy, bench_ai_medium);
criterion_main!(benches);
