use crate::game::board::BOARD_SIZE;
use crate::game::stone::Stone;
use rand::Rng;

/// Zobrist Hashing 置换表
/// 每个位置 × 每种棋子颜色（空/黑/白）对应一个随机数
#[derive(Debug)]
pub struct ZobristTable {
    /// table[pos_index][stone_index] = random u64
    pub table: [[u64; 3]; BOARD_SIZE * BOARD_SIZE],
}

impl ZobristTable {
    /// 初始化随机数表
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let mut table = [[0u64; 3]; BOARD_SIZE * BOARD_SIZE];
        for row in &mut table {
            for cell in row {
                *cell = rng.gen::<u64>();
            }
        }
        ZobristTable { table }
    }

    /// 计算任意棋盘的哈希值
    pub fn calculate_hash(&self, board: &crate::game::board::Board) -> u64 {
        let mut hash = 0u64;
        for r in 0..BOARD_SIZE {
            for c in 0..BOARD_SIZE {
                let stone = board.get(r, c);
                if stone != Stone::Empty {
                    let idx = r * BOARD_SIZE + c;
                    hash ^= self.table[idx][stone as usize];
                }
            }
        }
        hash
    }

    /// 计算空棋盘的初始哈希值
    pub fn initial_hash(&self) -> u64 {
        // 空棋盘：所有格子都是 Empty，索引为 0
        // 但标准做法是空棋盘哈希为 0
        0
    }

    /// 增量更新哈希值
    pub fn update_hash(
        &self,
        old_hash: u64,
        r: usize,
        c: usize,
        old_stone: Stone,
        new_stone: Stone,
    ) -> u64 {
        let idx = r * BOARD_SIZE + c;
        let old_z = self.table[idx][old_stone as usize];
        let new_z = self.table[idx][new_stone as usize];
        old_hash ^ old_z ^ new_z
    }
}

impl Default for ZobristTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 置换表条目
#[derive(Debug, Clone, Copy)]
pub struct TTEntry {
    pub hash: u64,
    pub depth: u8,
    pub value: i32,
    /// 最佳落子（如果有）
    pub best_r: Option<usize>,
    pub best_c: Option<usize>,
    /// 节点类型：精确值/上界/下界
    pub node_type: TTNodeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TTNodeType {
    Exact,      // 精确值
    LowerBound, // 下界（Beta 剪枝）
    UpperBound, // 上界（Alpha 剪枝）
}

/// 置换表（Transposition Table）
#[derive(Debug)]
pub struct TranspositionTable {
    pub entries: Vec<Option<TTEntry>>,
    pub size: usize,
    pub mask: u64,
}

impl TranspositionTable {
    /// 创建大小为 2^N 的置换表
    pub fn new(power: usize) -> Self {
        let size = 1 << power;
        let mask = (size - 1) as u64;
        TranspositionTable {
            entries: vec![None; size],
            size,
            mask,
        }
    }

    /// 查找条目
    pub fn get(&self, hash: u64) -> Option<&TTEntry> {
        let idx = (hash & self.mask) as usize;
        self.entries[idx]
            .as_ref()
            .and_then(|e| if e.hash == hash { Some(e) } else { None })
    }

    /// 插入条目
    pub fn set(&mut self, hash: u64, entry: TTEntry) {
        let idx = (hash & self.mask) as usize;
        self.entries[idx] = Some(entry);
    }

    /// 清空
    pub fn clear(&mut self) {
        for slot in &mut self.entries {
            *slot = None;
        }
    }
}
