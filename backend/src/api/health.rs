use crate::AppState;
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthResponse {
    pub status: &'static str,
    pub version: &'static str,
    pub active_rooms: usize,
    pub stored_replays: usize,
}

pub async fn health(
    State(state): State<Arc<AppState>>,
) -> Result<Json<HealthResponse>, (StatusCode, String)> {
    let active_rooms = state.rooms.read().await.len();
    let stored_replays = state
        .replays
        .lock()
        .map_err(|_| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "replay store unavailable".to_string(),
            )
        })?
        .len();

    Ok(Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        active_rooms,
        stored_replays,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::replay::ReplayStore;
    use crate::ws::room::RoomManager;
    use std::sync::Mutex;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn health_reports_runtime_counts() {
        let mut rooms = RoomManager::new();
        rooms.create_room(false);

        let state = Arc::new(AppState {
            rooms: RwLock::new(rooms),
            replays: Mutex::new(ReplayStore::new(10)),
        });

        let Json(response) = health(State(state)).await.unwrap();

        assert_eq!(response.status, "ok");
        assert_eq!(response.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(response.active_rooms, 1);
        assert_eq!(response.stored_replays, 0);
    }
}
