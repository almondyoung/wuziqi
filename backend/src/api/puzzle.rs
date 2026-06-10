use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuzzleData {
    pub id: String,
    pub desc_zh: String,
    pub desc_en: String,
    pub setup: Vec<PuzzleStone>,
    pub correct_moves: Vec<PuzzlePos>,
    pub explanation_zh: String,
    pub explanation_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuzzleStone {
    pub r: usize,
    pub c: usize,
    pub stone: String, // "black" | "white"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuzzlePos {
    pub r: usize,
    pub c: usize,
}
