use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade},
    http::{HeaderValue, Method},
    response::IntoResponse,
    routing::get,
    Router,
};
use std::error::Error;
use std::io;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::RwLock;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};
use wuziqi_backend::api::health::health;
use wuziqi_backend::api::replay::Replay;
use wuziqi_backend::api::replay::ReplayStore;
use wuziqi_backend::api::replay::{delete_replay, get_replay, list_replays};
use wuziqi_backend::config::AppConfig;
use wuziqi_backend::ws::handler::handle_ws_message;
use wuziqi_backend::ws::protocol::{ClientMessage, ServerMessage};
use wuziqi_backend::ws::room::RoomManager;
use wuziqi_backend::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    env_logger::init();
    log::info!("🚀 五子棋后端启动中...");
    let config = AppConfig::from_env()?;

    let state = Arc::new(AppState {
        rooms: RwLock::new(RoomManager::new()),
        replays: Mutex::new(ReplayStore::from_path(1_000, &config.replay_store_path)?),
    });

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/health", get(health))
        .route("/api/replays", get(list_replays))
        .route("/api/replays/{id}", get(get_replay).delete(delete_replay))
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer(&config)?)
        .with_state(state);

    let bind_addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    log::info!("✅ 服务器运行在 http://{}", bind_addr);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn cors_layer(config: &AppConfig) -> Result<CorsLayer, io::Error> {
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

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            log::warn!("failed to install Ctrl-C handler: {}", err);
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                log::warn!("failed to install SIGTERM handler: {}", err);
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    log::info!("shutdown signal received");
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
            // 1. 接收来自客户端的 WebSocket 消息
            ws_msg = socket.recv() => {
                let msg = match ws_msg {
                    Some(Ok(m)) => m,
                    _ => break, // 连接断开或发生错误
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

            // 2. 接收来自通道（广播或其他推送）的消息，并推送到客户端
            chan_msg = rx.recv() => {
                let msg = match chan_msg {
                    Some(m) => m,
                    None => break,
                };
                let text = match serde_json::to_string(&msg) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                if socket.send(axum::extract::ws::Message::text(text)).await.is_err() {
                    break;
                }
            }
        }
    }

    // 断开连接时的清理与通知
    if let (Some(pid), Some(rid)) = (current_player_id, current_room_id) {
        let mut rooms = state.rooms.write().await;
        if let Some(room) = rooms.get_room_mut(&rid) {
            // 从房间中移除玩家
            room.players.remove(&pid);

            if room.players.is_empty() {
                // 如果房间空了，彻底销毁房间
                rooms.remove_room(&rid);
            } else {
                // 通知对手自己已断线，且游戏结束
                room.broadcast(&ServerMessage::OpponentSurrendered);

                let moves: Vec<wuziqi_backend::ws::protocol::MoveRecord> = room
                    .game
                    .move_history
                    .iter()
                    .map(|m| wuziqi_backend::ws::protocol::MoveRecord {
                        r: m.r,
                        c: m.c,
                        stone: m.stone,
                        move_no: m.move_no,
                    })
                    .collect();
                let winner = room.players.values().next().map(|p| p.stone);
                save_replay(
                    &state,
                    room.id.to_string(),
                    if room.ai_enabled { "pve" } else { "pvp" },
                    winner,
                    wuziqi_backend::ws::protocol::GameOverReason::Disconnected,
                    moves.clone(),
                );

                room.broadcast(&ServerMessage::GameOver {
                    winner,
                    reason: wuziqi_backend::ws::protocol::GameOverReason::Disconnected,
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
    winner: Option<wuziqi_backend::game::stone::Stone>,
    reason: wuziqi_backend::ws::protocol::GameOverReason,
    moves: Vec<wuziqi_backend::ws::protocol::MoveRecord>,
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
