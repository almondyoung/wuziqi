use std::sync::Arc;

use std::sync::Mutex;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;
use wuziqi_backend::api::replay::ReplayStore;
use wuziqi_backend::game::stone::Stone;
use wuziqi_backend::ws::handler::handle_ws_message;
use wuziqi_backend::ws::protocol::{ClientMessage, ServerMessage};
use wuziqi_backend::ws::room::RoomManager;
use wuziqi_backend::AppState;

fn test_state() -> Arc<AppState> {
    Arc::new(AppState {
        rooms: RwLock::new(RoomManager::new()),
        replays: Mutex::new(ReplayStore::new(100)),
    })
}

fn test_session() -> (
    Option<Uuid>,
    Option<Uuid>,
    mpsc::UnboundedSender<ServerMessage>,
    mpsc::UnboundedReceiver<ServerMessage>,
) {
    let (tx, rx) = mpsc::unbounded_channel();
    (None, None, tx, rx)
}

fn drain_until<F>(
    rx: &mut mpsc::UnboundedReceiver<ServerMessage>,
    predicate: F,
) -> Option<ServerMessage>
where
    F: Fn(&ServerMessage) -> bool,
{
    while let Ok(msg) = rx.try_recv() {
        if predicate(&msg) {
            return Some(msg);
        }
    }
    None
}

#[tokio::test]
async fn place_stone_requires_session() {
    let state = test_state();
    let (mut player_id, mut room_id, tx, _rx) = test_session();

    let response = handle_ws_message(
        ClientMessage::PlaceStone { r: 7, c: 7 },
        &state,
        &mut player_id,
        &mut room_id,
        &tx,
    )
    .await;

    assert!(matches!(
        response,
        Some(ServerMessage::Error { ref code, .. }) if code == "NEED_SESSION"
    ));
}

#[tokio::test]
async fn pve_rejects_out_of_bounds_move() {
    let state = test_state();
    let (mut player_id, mut room_id, tx, _rx) = test_session();

    let response = handle_ws_message(
        ClientMessage::CreateRoom {
            ai_enabled: true,
            difficulty: Some(1),
        },
        &state,
        &mut player_id,
        &mut room_id,
        &tx,
    )
    .await;
    assert!(matches!(response, Some(ServerMessage::RoomJoined { .. })));

    let response = handle_ws_message(
        ClientMessage::PlaceStone { r: 99, c: 99 },
        &state,
        &mut player_id,
        &mut room_id,
        &tx,
    )
    .await;

    assert!(matches!(
        response,
        Some(ServerMessage::Error { ref code, .. }) if code == "INVALID_MOVE"
    ));
}

#[tokio::test]
async fn pvp_rejects_occupied_position() {
    let state = test_state();
    let (mut black_id, mut black_room_id, black_tx, _black_rx) = test_session();
    let (mut white_id, mut white_room_id, white_tx, _white_rx) = test_session();

    let response = handle_ws_message(
        ClientMessage::CreateRoom {
            ai_enabled: false,
            difficulty: None,
        },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;

    let room_id = match response {
        Some(ServerMessage::RoomJoined { room_id, .. }) => room_id,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    let response = handle_ws_message(
        ClientMessage::JoinRoom { room_id },
        &state,
        &mut white_id,
        &mut white_room_id,
        &white_tx,
    )
    .await;
    assert!(matches!(response, Some(ServerMessage::RoomJoined { .. })));

    let response = handle_ws_message(
        ClientMessage::PlaceStone { r: 7, c: 7 },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;
    assert!(response.is_none());

    let response = handle_ws_message(
        ClientMessage::PlaceStone { r: 7, c: 7 },
        &state,
        &mut white_id,
        &mut white_room_id,
        &white_tx,
    )
    .await;

    assert!(matches!(
        response,
        Some(ServerMessage::Error { ref code, .. }) if code == "INVALID_MOVE"
    ));
}

#[tokio::test]
async fn pvp_undo_requires_opponent_acceptance() {
    let state = test_state();
    let (mut black_id, mut black_room_id, black_tx, mut black_rx) = test_session();
    let (mut white_id, mut white_room_id, white_tx, mut white_rx) = test_session();

    let response = handle_ws_message(
        ClientMessage::CreateRoom {
            ai_enabled: false,
            difficulty: None,
        },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;

    let room_id = match response {
        Some(ServerMessage::RoomJoined { room_id, .. }) => room_id,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    let response = handle_ws_message(
        ClientMessage::JoinRoom { room_id },
        &state,
        &mut white_id,
        &mut white_room_id,
        &white_tx,
    )
    .await;
    assert!(matches!(response, Some(ServerMessage::RoomJoined { .. })));

    let response = handle_ws_message(
        ClientMessage::PlaceStone { r: 7, c: 7 },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;
    assert!(response.is_none());

    let response = handle_ws_message(
        ClientMessage::Undo,
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;
    assert!(response.is_none());

    let request = drain_until(&mut white_rx, |msg| {
        matches!(msg, ServerMessage::UndoRequested { .. })
    });
    assert!(matches!(request, Some(ServerMessage::UndoRequested { .. })));

    let response = handle_ws_message(
        ClientMessage::UndoResponse { accepted: true },
        &state,
        &mut white_id,
        &mut white_room_id,
        &white_tx,
    )
    .await;
    assert!(response.is_none());

    let applied = drain_until(&mut black_rx, |msg| {
        matches!(msg, ServerMessage::UndoApplied { .. })
    });
    match applied {
        Some(ServerMessage::UndoApplied { snapshot }) => {
            assert_eq!(snapshot.move_count, 0);
            assert!(snapshot
                .board
                .iter()
                .flatten()
                .all(|stone| *stone == wuziqi_backend::game::stone::Stone::Empty));
        }
        other => panic!("expected UndoApplied, got {other:?}"),
    }
}

#[tokio::test]
async fn game_over_saves_authoritative_replay() {
    let state = test_state();
    let (mut black_id, mut black_room_id, black_tx, _black_rx) = test_session();
    let (mut white_id, mut white_room_id, white_tx, _white_rx) = test_session();

    let response = handle_ws_message(
        ClientMessage::CreateRoom {
            ai_enabled: false,
            difficulty: None,
        },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;

    let room_id = match response {
        Some(ServerMessage::RoomJoined { room_id, .. }) => room_id,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    let response = handle_ws_message(
        ClientMessage::JoinRoom {
            room_id: room_id.clone(),
        },
        &state,
        &mut white_id,
        &mut white_room_id,
        &white_tx,
    )
    .await;
    assert!(matches!(response, Some(ServerMessage::RoomJoined { .. })));

    let moves = [
        (true, 7, 3),
        (false, 8, 3),
        (true, 7, 4),
        (false, 8, 4),
        (true, 7, 5),
        (false, 8, 5),
        (true, 7, 6),
        (false, 8, 6),
        (true, 7, 7),
    ];

    for (is_black, r, c) in moves {
        let response = if is_black {
            handle_ws_message(
                ClientMessage::PlaceStone { r, c },
                &state,
                &mut black_id,
                &mut black_room_id,
                &black_tx,
            )
            .await
        } else {
            handle_ws_message(
                ClientMessage::PlaceStone { r, c },
                &state,
                &mut white_id,
                &mut white_room_id,
                &white_tx,
            )
            .await
        };
        assert!(response.is_none());
    }

    let response = handle_ws_message(
        ClientMessage::GetReplay { replay_id: room_id },
        &state,
        &mut black_id,
        &mut black_room_id,
        &black_tx,
    )
    .await;

    match response {
        Some(ServerMessage::ReplayData {
            moves,
            game_type,
            winner,
            reason: _,
        }) => {
            assert_eq!(moves.len(), 9);
            assert_eq!(game_type, "pvp");
            assert_eq!(winner, Some(Stone::Black));
        }
        other => panic!("expected ReplayData, got {other:?}"),
    }
}
