use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 棋子类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stone {
    Empty,
    Black,
    White,
}

impl Serialize for Stone {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u8(match self {
            Stone::Empty => 0,
            Stone::Black => 1,
            Stone::White => 2,
        })
    }
}

impl<'de> Deserialize<'de> for Stone {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let val = u8::deserialize(deserializer)?;
        match val {
            0 => Ok(Stone::Empty),
            1 => Ok(Stone::Black),
            2 => Ok(Stone::White),
            _ => Err(serde::de::Error::custom(format!(
                "invalid stone value: {}",
                val
            ))),
        }
    }
}

impl Stone {
    /// 对手棋子
    pub fn opponent(self) -> Stone {
        match self {
            Stone::Black => Stone::White,
            Stone::White => Stone::Black,
            Stone::Empty => Stone::Empty,
        }
    }

    /// 是否为有效棋子（非空）
    pub fn is_placed(self) -> bool {
        matches!(self, Stone::Black | Stone::White)
    }
}
