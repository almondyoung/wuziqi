use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub title_zh: String,
    pub title_en: String,
    pub order: u32,
    pub puzzles: Vec<Puzzle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Puzzle {
    pub id: String,
    pub desc_zh: String,
    pub setup: Vec<SetupStone>,
    pub correct_moves: Vec<Position>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupStone {
    pub r: usize,
    pub c: usize,
    pub stone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub r: usize,
    pub c: usize,
}
