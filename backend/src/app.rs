use crate::api::health::health;
use crate::api::replay::Replay;
use crate::api::replay::ReplayStore;
use crate::api::replay::{delete_replay, get_replay, list_replays};
use crate::config::AppConfig;
use crate::ws::handler::handle_ws_message;
use crate::ws::protocol::{ClientMessage, ServerMessage};
use crate::ws::room::RoomManager;
use crate::AppState;
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    http::{HeaderValue, Method},
    response::IntoResponse,
    routing::get,
    Router,
};
use std::io;
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};

pub fn build_state(config: &AppConfig) -> io::Result<Arc<AppState>> {
    Ok(Arc::new(AppState {
        rooms: RwLock::new(RoomManager::new()),
        replays: Mutex::new(ReplayStore::from_path(
            config.replay_store_capacity,
            &config.replay_store_path,
        )?),
    }))
}

pub fn build_app(state: Arc<AppState>, config: &AppConfig) -> io::Result<Router> {
    Ok(Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(health))
        .route("/api/replays", get(list_replays))
        .route("/api/replays/{id}", get(get_replay).delete(delete_replay))
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer(config)?)
        .with_state(state))
}

fn cors_layer(config: &AppConfig) -> io::Result<CorsLayer> {
    let layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any);

    if config.allowed_origins.iter().any(|origin| origin == "*") {
        return Ok(layer.allow_origin(Any));
    }

    let origins = config
        .allowed_origins
        .iter()
        .map(|origin| {
            HeaderValue::from_str(origin).map_err(|err| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("invalid ALLOWED_ORIGINS value `{origin}`: {err}"),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(layer.allow_origin(AllowOrigin::list(origins)))
}

/// WebSocket 升级处理器
async fn ws_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

/// WebSocket 连接处理
async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<ServerMessage>();

    let mut current_player_id: Option<uuid::Uuid> = None;
    let mut current_room_id: Option<uuid::Uuid> = None;

    loop {
        tokio::select! {
            ws_msg = socket.recv() => {
                let msg = match ws_msg {
                    Some(Ok(m)) => m,
                    _ => break,
                };

                let msg_text = match msg.to_text() {
                    Ok(t) => t.to_string(),
                    Err(_) => break,
                };

                let client_msg: ClientMessage = match serde_json::from_str(&msg_text) {
                    Ok(m) => m,
                    Err(_) => {
                        let err = ServerMessage::Error {
                            code: "PARSE_ERROR".to_string(),
                            message: "无法解析消息".to_string(),
                        };
                        let _ = tx.send(err);
                        continue;
                    }
                };

                if let Some(response) = handle_ws_message(
                    client_msg,
                    &state,
                    &mut current_player_id,
                    &mut current_room_id,
                    &tx,
                ).await {
                    let _ = tx.send(response);
                }
            }

            chan_msg = rx.recv() => {
                let msg = match chan_msg {
                    Some(m) => m,
                    None => break,
                };
                let text = match serde_json::to_string(&msg) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                if socket.send(Message::text(text)).await.is_err() {
                    break;
                }
            }
        }
    }

    cleanup_socket_session(&state, current_player_id, current_room_id).await;
}

async fn cleanup_socket_session(
    state: &Arc<AppState>,
    current_player_id: Option<uuid::Uuid>,
    current_room_id: Option<uuid::Uuid>,
) {
    if let (Some(pid), Some(rid)) = (current_player_id, current_room_id) {
        let mut rooms = state.rooms.write().await;
        if let Some(room) = rooms.get_room_mut(&rid) {
            room.players.remove(&pid);

            if room.players.is_empty() {
                rooms.remove_room(&rid);
            } else {
                room.broadcast(&ServerMessage::OpponentSurrendered);

                let moves: Vec<crate::ws::protocol::MoveRecord> = room
                    .game
                    .move_history
                    .iter()
                    .map(|m| crate::ws::protocol::MoveRecord {
                        r: m.r,
                        c: m.c,
                        stone: m.stone,
                        move_no: m.move_no,
                    })
                    .collect();
                let winner = room.players.values().next().map(|p| p.stone);
                save_replay(
                    state,
                    room.id.to_string(),
                    if room.ai_enabled { "pve" } else { "pvp" },
                    winner,
                    crate::ws::protocol::GameOverReason::Disconnected,
                    moves.clone(),
                );

                room.broadcast(&ServerMessage::GameOver {
                    winner,
                    reason: crate::ws::protocol::GameOverReason::Disconnected,
                    moves,
                });
            }
        }
    }
}

fn save_replay(
    state: &Arc<AppState>,
    id: String,
    game_type: &str,
    winner: Option<crate::game::stone::Stone>,
    reason: crate::ws::protocol::GameOverReason,
    moves: Vec<crate::ws::protocol::MoveRecord>,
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
