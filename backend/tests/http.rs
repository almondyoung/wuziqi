use axum::{
    body::{to_bytes, Body},
    http::{header, Method, Request, StatusCode},
};
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;
use tower::ServiceExt;
use wuziqi_backend::{
    api::replay::{Replay, ReplayStore},
    app::build_app,
    config::AppConfig,
    game::stone::Stone,
    ws::{
        protocol::{GameOverReason, MoveRecord},
        room::RoomManager,
    },
    AppState,
};

fn test_config() -> AppConfig {
    AppConfig {
        server_host: "127.0.0.1".to_string(),
        server_port: 0,
        database_url: "postgres://localhost/wuziqi".to_string(),
        jwt_secret: "test-secret".to_string(),
        replay_store_path: "unused.json".to_string(),
        replay_store_capacity: 100,
        allowed_origins: vec!["https://game.example.com".to_string()],
    }
}

fn replay(id: &str) -> Replay {
    Replay {
        id: id.to_string(),
        moves: vec![MoveRecord {
            r: 7,
            c: 7,
            stone: Stone::Black,
            move_no: 1,
        }],
        game_type: "pvp".to_string(),
        winner: Some(Stone::Black),
        reason: GameOverReason::FiveInARow,
        created_at: chrono::Utc::now(),
    }
}

fn test_state() -> Arc<AppState> {
    let mut store = ReplayStore::new(100);
    store.insert(replay("room-a")).unwrap();

    Arc::new(AppState {
        rooms: RwLock::new(RoomManager::new()),
        replays: Mutex::new(store),
    })
}

#[tokio::test]
async fn health_route_reports_json_status() {
    let app = build_app(test_state(), &test_config()).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["stored_replays"], 1);
}

#[tokio::test]
async fn replay_routes_list_fetch_and_delete() {
    let app = build_app(test_state(), &test_config()).unwrap();

    let list_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/replays")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_response.status(), StatusCode::OK);
    let body = to_bytes(list_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["id"], "room-a");

    let get_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/replays/room-a")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);

    let delete_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri("/api/replays/room-a")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

    let missing_response = app
        .oneshot(
            Request::builder()
                .uri("/api/replays/room-a")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn cors_rejects_unlisted_origin() {
    let app = build_app(test_state(), &test_config()).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/health")
                .header(header::ORIGIN, "https://evil.example.com")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .is_none());
}

#[tokio::test]
async fn cors_allows_configured_origin() {
    let app = build_app(test_state(), &test_config()).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/health")
                .header(header::ORIGIN, "https://game.example.com")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(&"https://game.example.com".parse().unwrap())
    );
}
