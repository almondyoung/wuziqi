use crate::ai::ai_engine::{AIEngine, Difficulty};
use crate::api::replay::Replay;
use crate::game::game_state::GamePhase;
use crate::game::rules::MoveResult;
use crate::game::stone::Stone;
use crate::ws::protocol::{
    ClientMessage, GameOverReason, MoveRecord as MoveRecordMsg, RoomRules, ServerMessage,
};
use crate::AppState;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

/// 处理 WebSocket 消息，并返回发回当前连接的响应消息（若有）
pub async fn handle_ws_message(
    msg: ClientMessage,
    state: &Arc<AppState>,
    current_player_id: &mut Option<Uuid>,
    current_room_id: &mut Option<Uuid>,
    tx: &UnboundedSender<ServerMessage>,
) -> Option<ServerMessage> {
    match msg {
        ClientMessage::CreateRoom {
            ai_enabled,
            difficulty,
        } => {
            let mut rooms = state.rooms.write().await;
            let room_id = rooms.create_room(ai_enabled);
            let room = match rooms.get_room_mut(&room_id) {
                Some(room) => room,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_CREATE_FAILED".to_string(),
                        message: "房间创建失败".to_string(),
                    })
                }
            };

            // 设置难度
            let level = difficulty.unwrap_or(2); // 默认中等
            room.game.set_difficulty(level);

            let player_id = Uuid::new_v4();
            let stone = room.add_player(player_id, tx.clone());

            *current_player_id = Some(player_id);
            *current_room_id = Some(room_id);

            if !ai_enabled {
                // PVP 模式：等待第二个玩家
                Some(ServerMessage::RoomJoined {
                    room_id: room_id.to_string(),
                    player_id: player_id.to_string(),
                    player_index: if stone == Stone::Black { 0 } else { 1 },
                    opponent: None,
                    rules: RoomRules {
                        forbidden_enabled: true,
                        ai_enabled,
                        difficulty: Some(level),
                    },
                })
            } else {
                // PVE 模式：直接开始
                room.start();
                Some(ServerMessage::RoomJoined {
                    room_id: room_id.to_string(),
                    player_id: player_id.to_string(),
                    player_index: 0,
                    opponent: Some("AI".to_string()),
                    rules: RoomRules {
                        forbidden_enabled: true,
                        ai_enabled,
                        difficulty: Some(level),
                    },
                })
            }
        }

        ClientMessage::JoinRoom { room_id } => {
            let room_uuid = match Uuid::parse_str(&room_id) {
                Ok(id) => id,
                Err(_) => {
                    return Some(ServerMessage::Error {
                        code: "INVALID_ROOM".to_string(),
                        message: "无效的房间 ID".to_string(),
                    });
                }
            };

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_uuid) {
                Some(r) => r,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_NOT_FOUND".to_string(),
                        message: "房间不存在".to_string(),
                    });
                }
            };

            if room.player_count() >= 2 {
                return Some(ServerMessage::Error {
                    code: "ROOM_FULL".to_string(),
                    message: "房间已满".to_string(),
                });
            }

            let player_id = Uuid::new_v4();
            let stone = room.add_player(player_id, tx.clone());

            *current_player_id = Some(player_id);
            *current_room_id = Some(room_uuid);

            // 获取对手的名字
            let opponent_name = room
                .players
                .iter()
                .find(|(&pid, _)| pid != player_id)
                .map(|(_, sess)| {
                    if sess.stone == Stone::Black {
                        "黑方玩家"
                    } else {
                        "白方玩家"
                    }
                })
                .unwrap_or("对手")
                .to_string();

            // 通知房东有对手加入了
            room.broadcast(&ServerMessage::OpponentJoined {
                opponent: "对手已加入".to_string(),
            });

            room.start();

            Some(ServerMessage::RoomJoined {
                room_id: room_uuid.to_string(),
                player_id: player_id.to_string(),
                player_index: if stone == Stone::Black { 0 } else { 1 },
                opponent: Some(opponent_name),
                rules: RoomRules {
                    forbidden_enabled: true,
                    ai_enabled: false,
                    difficulty: room.game.rules.difficulty,
                },
            })
        }

        ClientMessage::PlaceStone { r, c } => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };
            let player_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let ai_job = {
                let mut rooms = state.rooms.write().await;
                let room = match rooms.get_room_mut(&room_id) {
                    Some(r) => r,
                    None => {
                        return Some(ServerMessage::Error {
                            code: "ROOM_NOT_FOUND".to_string(),
                            message: "房间不存在".to_string(),
                        })
                    }
                };

                let player_stone = match room.players.get(&player_id) {
                    Some(p) => p.stone,
                    None => {
                        return Some(ServerMessage::Error {
                            code: "NOT_IN_ROOM".to_string(),
                            message: "您不在该房间内".to_string(),
                        })
                    }
                };

                if room.game.current_turn != player_stone || room.game.phase != GamePhase::Playing {
                    return Some(ServerMessage::Error {
                        code: "NOT_YOUR_TURN".to_string(),
                        message: "不是您的回合，或游戏未处于对局中".to_string(),
                    });
                }

                let result = room.game.place_stone(r, c, player_stone);

                match result {
                    MoveResult::Invalid(reason) => {
                        return Some(ServerMessage::Error {
                            code: "INVALID_MOVE".to_string(),
                            message: reason,
                        });
                    }
                    MoveResult::Forbidden(f) => {
                        return Some(ServerMessage::MoveRejected {
                            reason: "触发禁手".to_string(),
                            forbidden_type: Some(f),
                        });
                    }
                    MoveResult::Valid | MoveResult::Win(_) | MoveResult::Draw => {
                        room.broadcast(&ServerMessage::MoveConfirmed {
                            r,
                            c,
                            stone: player_stone,
                            move_no: room.game.move_count,
                        });

                        if room.game.phase == GamePhase::Finished {
                            let reason = match result {
                                MoveResult::Win(_) => GameOverReason::FiveInARow,
                                MoveResult::Draw => GameOverReason::Draw,
                                _ => GameOverReason::FiveInARow,
                            };
                            let moves: Vec<MoveRecordMsg> = room
                                .game
                                .move_history
                                .iter()
                                .map(|m| MoveRecordMsg {
                                    r: m.r,
                                    c: m.c,
                                    stone: m.stone,
                                    move_no: m.move_no,
                                })
                                .collect();
                            save_replay(
                                state,
                                room.id.to_string(),
                                if room.ai_enabled { "pve" } else { "pvp" },
                                room.game.winner,
                                reason.clone(),
                                moves.clone(),
                            );

                            room.broadcast(&ServerMessage::GameOver {
                                winner: room.game.winner,
                                reason,
                                moves,
                            });
                            None
                        } else if room.ai_enabled {
                            let difficulty = match room.game.rules.difficulty {
                                Some(1) => Difficulty::Easy,
                                Some(2) => Difficulty::Medium,
                                Some(3) => Difficulty::Hard,
                                _ => Difficulty::Medium,
                            };
                            Some((room.game.board.clone(), room.game.move_count, difficulty))
                        } else {
                            None
                        }
                    }
                }
            };

            let (board, expected_move_count, difficulty) = ai_job?;

            let ai_move = tokio::task::spawn_blocking(move || {
                let mut ai = AIEngine::new();
                ai.get_best_move(&board, Stone::White, difficulty)
            })
            .await
            .ok()
            .flatten();

            let (ai_r, ai_c) = ai_move?;

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_id) {
                Some(r) => r,
                None => return None,
            };

            if !room.ai_enabled
                || room.game.phase != GamePhase::Playing
                || room.game.current_turn != Stone::White
                || room.game.move_count != expected_move_count
            {
                return None;
            }

            let ai_result = room.game.place_stone(ai_r, ai_c, Stone::White);
            match ai_result {
                MoveResult::Valid | MoveResult::Win(_) | MoveResult::Draw => {
                    room.broadcast(&ServerMessage::MoveConfirmed {
                        r: ai_r,
                        c: ai_c,
                        stone: Stone::White,
                        move_no: room.game.move_count,
                    });

                    if room.game.phase == GamePhase::Finished {
                        let reason = match ai_result {
                            MoveResult::Win(_) => GameOverReason::FiveInARow,
                            MoveResult::Draw => GameOverReason::Draw,
                            _ => GameOverReason::FiveInARow,
                        };
                        let moves: Vec<MoveRecordMsg> = room
                            .game
                            .move_history
                            .iter()
                            .map(|m| MoveRecordMsg {
                                r: m.r,
                                c: m.c,
                                stone: m.stone,
                                move_no: m.move_no,
                            })
                            .collect();
                        save_replay(
                            state,
                            room.id.to_string(),
                            if room.ai_enabled { "pve" } else { "pvp" },
                            room.game.winner,
                            reason.clone(),
                            moves.clone(),
                        );

                        room.broadcast(&ServerMessage::GameOver {
                            winner: room.game.winner,
                            reason,
                            moves,
                        });
                    }
                }
                MoveResult::Invalid(_) | MoveResult::Forbidden(_) => {}
            }
            None
        }

        ClientMessage::Undo => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };
            let player_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_id) {
                Some(r) => r,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_NOT_FOUND".to_string(),
                        message: "房间不存在".to_string(),
                    })
                }
            };

            if room.game.phase != GamePhase::Playing {
                return Some(ServerMessage::Error {
                    code: "INVALID_PHASE".to_string(),
                    message: "对局未在进行中，无法悔棋".to_string(),
                });
            }

            if room.game.move_count == 0 {
                return Some(ServerMessage::Error {
                    code: "NO_MOVES".to_string(),
                    message: "棋盘上没有棋子，无法悔棋".to_string(),
                });
            }

            let player_stone = match room.players.get(&player_id) {
                Some(p) => p.stone,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NOT_IN_ROOM".to_string(),
                        message: "您不在该房间内".to_string(),
                    })
                }
            };

            if room.ai_enabled {
                if room.game.move_count >= 2 {
                    room.game.undo();
                    room.game.undo();
                } else {
                    room.game.undo();
                }

                let snapshot = room.game.snapshot();
                room.broadcast(&ServerMessage::UndoApplied { snapshot });
                return None;
            }

            if room.pending_undo.is_some() {
                return Some(ServerMessage::Error {
                    code: "UNDO_PENDING".to_string(),
                    message: "已有悔棋请求等待处理".to_string(),
                });
            }

            if room.player_count() < 2 {
                return Some(ServerMessage::Error {
                    code: "NO_OPPONENT".to_string(),
                    message: "对手尚未加入，无法发起悔棋请求".to_string(),
                });
            }

            if let Some(last_move) = room.game.move_history.last() {
                if last_move.stone != player_stone {
                    return Some(ServerMessage::Error {
                        code: "NOT_YOUR_MOVE".to_string(),
                        message: "您只能在自己刚落子后请求悔棋".to_string(),
                    });
                }
            }

            let Some(opponent) = room.opponent_of(player_id) else {
                return Some(ServerMessage::Error {
                    code: "NO_OPPONENT".to_string(),
                    message: "对手尚未加入，无法发起悔棋请求".to_string(),
                });
            };
            let opponent_id = opponent.player_id;
            room.pending_undo = Some(player_id);
            room.send_to(
                opponent_id,
                &ServerMessage::UndoRequested {
                    requester: player_id.to_string(),
                },
            );

            None
        }

        ClientMessage::UndoResponse { accepted } => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };
            let responder_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_id) {
                Some(r) => r,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_NOT_FOUND".to_string(),
                        message: "房间不存在".to_string(),
                    })
                }
            };

            let Some(requester_id) = room.pending_undo else {
                return Some(ServerMessage::Error {
                    code: "NO_PENDING_UNDO".to_string(),
                    message: "当前没有待处理的悔棋请求".to_string(),
                });
            };

            if requester_id == responder_id {
                return Some(ServerMessage::Error {
                    code: "INVALID_UNDO_RESPONDER".to_string(),
                    message: "不能响应自己的悔棋请求".to_string(),
                });
            }

            if !accepted {
                room.pending_undo = None;
                room.send_to(
                    requester_id,
                    &ServerMessage::UndoRejected {
                        reason: "对方拒绝了悔棋请求".to_string(),
                    },
                );
                return None;
            }

            if room.game.phase != GamePhase::Playing || room.game.move_count == 0 {
                room.pending_undo = None;
                room.send_to(
                    requester_id,
                    &ServerMessage::UndoRejected {
                        reason: "当前局面无法悔棋".to_string(),
                    },
                );
                return None;
            }

            let requester_stone = match room.players.get(&requester_id) {
                Some(p) => p.stone,
                None => {
                    room.pending_undo = None;
                    return None;
                }
            };

            if let Some(last_move) = room.game.move_history.last() {
                if last_move.stone != requester_stone {
                    room.pending_undo = None;
                    room.send_to(
                        requester_id,
                        &ServerMessage::UndoRejected {
                            reason: "局面已变化，悔棋请求失效".to_string(),
                        },
                    );
                    return None;
                }
            }

            room.game.undo();
            room.pending_undo = None;
            let snapshot = room.game.snapshot();
            room.broadcast(&ServerMessage::UndoApplied { snapshot });
            None
        }

        ClientMessage::Surrender => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };
            let player_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_id) {
                Some(r) => r,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_NOT_FOUND".to_string(),
                        message: "房间不存在".to_string(),
                    })
                }
            };

            let player_stone = match room.players.get(&player_id) {
                Some(p) => p.stone,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NOT_IN_ROOM".to_string(),
                        message: "您不在该房间内".to_string(),
                    })
                }
            };

            let winner_stone = player_stone.opponent();
            room.game.phase = GamePhase::Finished;
            room.game.winner = Some(winner_stone);

            let moves: Vec<MoveRecordMsg> = room
                .game
                .move_history
                .iter()
                .map(|m| MoveRecordMsg {
                    r: m.r,
                    c: m.c,
                    stone: m.stone,
                    move_no: m.move_no,
                })
                .collect();
            save_replay(
                state,
                room.id.to_string(),
                if room.ai_enabled { "pve" } else { "pvp" },
                Some(winner_stone),
                GameOverReason::Surrender,
                moves.clone(),
            );

            room.broadcast(&ServerMessage::GameOver {
                winner: Some(winner_stone),
                reason: GameOverReason::Surrender,
                moves,
            });
            None
        }

        ClientMessage::Chat { text } => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::ChatMessage {
                        from: "系统".to_string(),
                        text: text.clone(),
                    })
                }
            };
            let player_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::ChatMessage {
                        from: "系统".to_string(),
                        text: text.clone(),
                    })
                }
            };

            let rooms = state.rooms.read().await;
            if let Some(room) = rooms.get_room(&room_id) {
                let from_name =
                    if room.players.get(&player_id).map(|p| p.stone) == Some(Stone::Black) {
                        "黑方玩家".to_string()
                    } else {
                        "白方玩家".to_string()
                    };
                room.broadcast(&ServerMessage::ChatMessage {
                    from: from_name,
                    text: text.clone(),
                });
            }
            None
        }

        ClientMessage::RequestHint => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };
            let player_id = match *current_player_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let mut rooms = state.rooms.write().await;
            let room = match rooms.get_room_mut(&room_id) {
                Some(r) => r,
                None => {
                    return Some(ServerMessage::Error {
                        code: "ROOM_NOT_FOUND".to_string(),
                        message: "房间不存在".to_string(),
                    })
                }
            };

            let player_stone = room
                .players
                .get(&player_id)
                .map(|p| p.stone)
                .unwrap_or(Stone::Black);

            // 复用房间的 AI 引擎（保持 TT 状态），若不存在则临时创建
            if room.ai_engine.is_none() {
                room.ai_engine = Some(AIEngine::new());
            }
            let Some(ai_engine) = room.ai_engine.as_mut() else {
                return Some(ServerMessage::Error {
                    code: "AI_UNAVAILABLE".to_string(),
                    message: "AI 引擎不可用".to_string(),
                });
            };

            // 读取房间实际难度，默认 Medium
            let diff = match room.game.rules.difficulty {
                Some(1) => crate::ai::ai_engine::Difficulty::Easy,
                Some(2) => crate::ai::ai_engine::Difficulty::Medium,
                Some(3) => crate::ai::ai_engine::Difficulty::Hard,
                _ => crate::ai::ai_engine::Difficulty::Medium,
            };

            if let Some((r, c)) = ai_engine.get_best_move(&room.game.board, player_stone, diff) {
                Some(ServerMessage::HintResult {
                    r,
                    c,
                    reason: "AI 建议落子此处以获取战术优势。".to_string(),
                })
            } else {
                Some(ServerMessage::Error {
                    code: "NO_HINT".to_string(),
                    message: "无法生成提示位置".to_string(),
                })
            }
        }

        ClientMessage::SetDifficulty { level } => {
            let room_id = match *current_room_id {
                Some(id) => id,
                None => {
                    return Some(ServerMessage::Error {
                        code: "NEED_SESSION".to_string(),
                        message: "需要先创建或加入房间".to_string(),
                    })
                }
            };

            let mut rooms = state.rooms.write().await;
            if let Some(room) = rooms.get_room_mut(&room_id) {
                room.game.set_difficulty(level);
            }
            None
        }

        ClientMessage::GetProgress => Some(ServerMessage::ProgressData {
            chapters: Vec::new(),
        }),

        ClientMessage::GetReplay { replay_id } => {
            let replays = match state.replays.lock() {
                Ok(store) => store,
                Err(_) => {
                    return Some(ServerMessage::Error {
                        code: "REPLAY_STORE_UNAVAILABLE".to_string(),
                        message: "棋谱存储暂不可用".to_string(),
                    })
                }
            };

            match replays.get(&replay_id) {
                Some(replay) => Some(ServerMessage::ReplayData {
                    moves: replay.moves.clone(),
                    game_type: replay.game_type.clone(),
                    winner: replay.winner,
                    reason: replay.reason.clone(),
                }),
                None => Some(ServerMessage::Error {
                    code: "REPLAY_NOT_FOUND".to_string(),
                    message: "棋谱不存在或已过期".to_string(),
                }),
            }
        }

        ClientMessage::Ping => Some(ServerMessage::Pong),
    }
}

fn save_replay(
    state: &Arc<AppState>,
    id: String,
    game_type: &str,
    winner: Option<Stone>,
    reason: GameOverReason,
    moves: Vec<MoveRecordMsg>,
) {
    if moves.is_empty() {
        return;
    }

    let replay = Replay {
        id,
        moves,
        game_type: game_type.to_string(),
        winner,
        reason,
        created_at: chrono::Utc::now(),
    };

    if let Ok(mut store) = state.replays.lock() {
        if let Err(err) = store.insert(replay) {
            log::warn!("failed to persist replay: {}", err);
        }
    }
}
