use crate::game::stone::Stone;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 棋盘大小
pub const BOARD_SIZE: usize = 15;

/// 棋盘数据结构 — 使用扁平数组提升缓存效率
#[derive(Debug, Clone)]
pub struct Board {
    /// 扁平数组: cells[r * BOARD_SIZE + c]
    cells: [Stone; BOARD_SIZE * BOARD_SIZE],
}

// 手动实现 Serialize/Deserialize 因为 serde 不支持 >32 元素的固定数组
impl Serialize for Board {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(self.cells.len()))?;
        for cell in &self.cells {
            seq.serialize_element(cell)?;
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for Board {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BoardVisitor;
        impl<'de> serde::de::Visitor<'de> for BoardVisitor {
            type Value = Board;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a board with 225 cells")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Board, A::Error> {
                let mut cells = [Stone::Empty; BOARD_SIZE * BOARD_SIZE];
                for cell in cells.iter_mut() {
                    let val: Stone = seq.next_element()?.unwrap_or(Stone::Empty);
                    *cell = val;
                }
                Ok(Board { cells })
            }
        }
        deserializer.deserialize_seq(BoardVisitor)
    }
}

impl Board {
    /// 创建空棋盘
    pub fn new() -> Self {
        Board {
            cells: [Stone::Empty; BOARD_SIZE * BOARD_SIZE],
        }
    }

    /// 获取 (r,c) 位置的棋子
    pub fn get(&self, r: usize, c: usize) -> Stone {
        if r >= BOARD_SIZE || c >= BOARD_SIZE {
            return Stone::Empty;
        }
        self.cells[r * BOARD_SIZE + c]
    }

    /// 设置 (r,c) 位置的棋子（返回新棋盘，不可变风格）
    pub fn set(&self, r: usize, c: usize, stone: Stone) -> Self {
        let mut new_board = self.clone();
        if r < BOARD_SIZE && c < BOARD_SIZE {
            new_board.cells[r * BOARD_SIZE + c] = stone;
        }
        new_board
    }

    /// 设置 (r,c) 位置的棋子（可变风格，用于性能关键路径）
    pub fn set_mut(&mut self, r: usize, c: usize, stone: Stone) {
        if r < BOARD_SIZE && c < BOARD_SIZE {
            self.cells[r * BOARD_SIZE + c] = stone;
        }
    }

    /// 位置是否在棋盘范围内
    pub fn is_in_bounds(r: i32, c: i32) -> bool {
        r >= 0 && r < BOARD_SIZE as i32 && c >= 0 && c < BOARD_SIZE as i32
    }

    /// 位置是否为空
    pub fn is_empty(&self, r: usize, c: usize) -> bool {
        self.get(r, c) == Stone::Empty
    }

    /// 棋盘是否已满（平局）
    pub fn is_full(&self) -> bool {
        self.cells.iter().all(|&s| s != Stone::Empty)
    }

    /// 序列化为二维数组（用于 API 输出）
    pub fn to_vec(&self) -> Vec<Vec<Stone>> {
        (0..BOARD_SIZE)
            .map(|r| (0..BOARD_SIZE).map(|c| self.get(r, c)).collect())
            .collect()
    }

    /// 快速 Zobrist 键更新：只更新变化位置
    /// 返回 (old_key ^ new_key) 的增量
    pub fn zobrist_update(
        old_key: u64,
        r: usize,
        c: usize,
        old_stone: Stone,
        new_stone: Stone,
        zobrist_table: &[[u64; 3]; BOARD_SIZE * BOARD_SIZE],
    ) -> u64 {
        let idx = r * BOARD_SIZE + c;
        let old_z = zobrist_table[idx][old_stone as usize];
        let new_z = zobrist_table[idx][new_stone as usize];
        old_key ^ old_z ^ new_z
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}
