use crate::ai::ai_engine::AIEngine;
use crate::game::game_state::GameState;
use crate::game::stone::Stone;
use crate::ws::protocol::{RoomRules, ServerMessage};
use std::collections::HashMap;
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

/// 玩家会话
#[derive(Debug, Clone)]
pub struct PlayerSession {
    pub player_id: Uuid,
    pub stone: Stone,
    pub tx: UnboundedSender<ServerMessage>,
}

/// 房间
#[derive(Debug)]
pub struct Room {
    pub id: Uuid,
    pub game: GameState,
    pub players: HashMap<Uuid, PlayerSession>,
    pub ai_enabled: bool,
    pub ai_engine: Option<AIEngine>,
    pub pending_undo: Option<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Room {
    /// 创建新房间
    pub fn new(ai_enabled: bool) -> Self {
        let mut game = GameState::new();
        game.rules.ai_enabled = ai_enabled;
        Room {
            id: Uuid::new_v4(),
            game,
            players: HashMap::new(),
            ai_enabled,
            ai_engine: if ai_enabled {
                Some(AIEngine::new())
            } else {
                None
            },
            pending_undo: None,
            created_at: chrono::Utc::now(),
        }
    }

    /// 添加玩家
    pub fn add_player(&mut self, player_id: Uuid, tx: UnboundedSender<ServerMessage>) -> Stone {
        let stone = if self.players.is_empty() {
            Stone::Black
        } else {
            Stone::White
        };
        self.players.insert(
            player_id,
            PlayerSession {
                player_id,
                stone,
                tx,
            },
        );

        if stone == Stone::Black {
            self.game.black_player = Some(player_id);
        } else {
            self.game.white_player = Some(player_id);
        }

        stone
    }

    /// 玩家数量
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// 广播消息给房间内的所有玩家
    pub fn broadcast(&self, msg: &ServerMessage) {
        for player in self.players.values() {
            let _ = player.tx.send(msg.clone());
        }
    }

    pub fn send_to(&self, player_id: Uuid, msg: &ServerMessage) {
        if let Some(player) = self.players.get(&player_id) {
            let _ = player.tx.send(msg.clone());
        }
    }

    pub fn opponent_of(&self, player_id: Uuid) -> Option<&PlayerSession> {
        self.players
            .iter()
            .find(|(id, _)| **id != player_id)
            .map(|(_, session)| session)
    }

    /// 开始游戏（两名玩家到齐或 PVE 单人）
    pub fn start(&mut self) {
        self.game.start_game(self.ai_enabled);

        // 广播游戏开始消息给所有玩家
        for player in self.players.values() {
            let rules = RoomRules {
                forbidden_enabled: self.game.rules.forbidden_enabled,
                ai_enabled: self.ai_enabled,
                difficulty: self.game.rules.difficulty,
            };
            let _ = player.tx.send(ServerMessage::GameStart {
                stone: player.stone,
                rules,
            });
        }
    }

    /// 处理 AI 落子
    pub fn ai_move(&mut self) -> Option<(usize, usize)> {
        if let Some(ref mut ai) = self.ai_engine {
            let stone = self.game.current_turn;
            if stone != Stone::Empty {
                let diff = match self.game.rules.difficulty {
                    Some(1) => crate::ai::ai_engine::Difficulty::Easy,
                    Some(2) => crate::ai::ai_engine::Difficulty::Medium,
                    Some(3) => crate::ai::ai_engine::Difficulty::Hard,
                    _ => crate::ai::ai_engine::Difficulty::Medium,
                };
                return ai.get_best_move(&self.game.board, stone, diff);
            }
        }
        None
    }
}

/// 房间管理器
#[derive(Debug)]
pub struct RoomManager {
    pub rooms: HashMap<Uuid, Room>,
}

impl RoomManager {
    pub fn new() -> Self {
        RoomManager {
            rooms: HashMap::new(),
        }
    }

    pub fn create_room(&mut self, ai_enabled: bool) -> Uuid {
        let room = Room::new(ai_enabled);
        let id = room.id;
        self.rooms.insert(id, room);
        id
    }

    pub fn get_room(&self, id: &Uuid) -> Option<&Room> {
        self.rooms.get(id)
    }

    pub fn get_room_mut(&mut self, id: &Uuid) -> Option<&mut Room> {
        self.rooms.get_mut(id)
    }

    pub fn len(&self) -> usize {
        self.rooms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rooms.is_empty()
    }

    pub fn remove_room(&mut self, id: &Uuid) {
        self.rooms.remove(id);
    }
}

impl Default for RoomManager {
    fn default() -> Self {
        Self::new()
    }
}
