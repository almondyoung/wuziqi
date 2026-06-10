use crate::game::stone::Stone;
use crate::ws::protocol::{GameOverReason, MoveRecord};
use crate::AppState;
use axum::{
    extract::{Path as AxumPath, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Replay {
    pub id: String,
    pub moves: Vec<MoveRecord>,
    pub game_type: String,
    pub winner: Option<Stone>,
    pub reason: GameOverReason,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplaySummary {
    pub id: String,
    pub game_type: String,
    pub winner: Option<Stone>,
    pub reason: GameOverReason,
    pub move_count: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug)]
pub struct ReplayStore {
    replays: HashMap<String, Replay>,
    order: VecDeque<String>,
    capacity: usize,
    path: Option<PathBuf>,
}

impl ReplayStore {
    pub fn new(capacity: usize) -> Self {
        Self {
            replays: HashMap::new(),
            order: VecDeque::new(),
            capacity,
            path: None,
        }
    }

    pub fn from_path(capacity: usize, path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let mut store = Self {
            replays: HashMap::new(),
            order: VecDeque::new(),
            capacity,
            path: Some(path.clone()),
        };

        if !path.exists() {
            return Ok(store);
        }

        let raw = std::fs::read_to_string(&path)?;
        if raw.trim().is_empty() {
            return Ok(store);
        }

        let file: ReplayStoreFile = serde_json::from_str(&raw)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        for replay in file.replays {
            store.insert_in_memory(replay);
        }
        store.enforce_capacity();
        Ok(store)
    }

    pub fn insert(&mut self, replay: Replay) -> io::Result<()> {
        self.insert_in_memory(replay);
        self.enforce_capacity();
        self.persist()
    }

    fn insert_in_memory(&mut self, replay: Replay) {
        if !self.replays.contains_key(&replay.id) {
            self.order.push_back(replay.id.clone());
        }
        self.replays.insert(replay.id.clone(), replay);
    }

    fn enforce_capacity(&mut self) {
        while self.order.len() > self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.replays.remove(&oldest);
            }
        }
    }

    pub fn get(&self, id: &str) -> Option<&Replay> {
        self.replays.get(id)
    }

    pub fn len(&self) -> usize {
        self.replays.len()
    }

    pub fn is_empty(&self) -> bool {
        self.replays.is_empty()
    }

    pub fn list(&self) -> Vec<ReplaySummary> {
        self.order
            .iter()
            .rev()
            .filter_map(|id| self.replays.get(id))
            .map(|replay| ReplaySummary {
                id: replay.id.clone(),
                game_type: replay.game_type.clone(),
                winner: replay.winner,
                reason: replay.reason.clone(),
                move_count: replay.moves.len(),
                created_at: replay.created_at,
            })
            .collect()
    }

    pub fn delete(&mut self, id: &str) -> io::Result<bool> {
        let existed = self.replays.remove(id).is_some();
        if existed {
            self.order.retain(|value| value != id);
            self.persist()?;
        }
        Ok(existed)
    }

    fn persist(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let file = ReplayStoreFile {
            replays: self
                .order
                .iter()
                .filter_map(|id| self.replays.get(id).cloned())
                .collect(),
        };
        let json = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
        let tmp_path = tmp_path_for(path);
        std::fs::write(&tmp_path, json)?;
        std::fs::rename(tmp_path, path)?;
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct ReplayStoreFile {
    replays: Vec<Replay>,
}

fn tmp_path_for(path: &Path) -> PathBuf {
    let mut tmp = path.to_path_buf();
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!("{value}.tmp"))
        .unwrap_or_else(|| "tmp".to_string());
    tmp.set_extension(ext);
    tmp
}

pub async fn list_replays(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ReplaySummary>>, (StatusCode, String)> {
    let store = state.replays.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "replay store unavailable".to_string(),
        )
    })?;
    Ok(Json(store.list()))
}

pub async fn get_replay(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Replay>, (StatusCode, String)> {
    let store = state.replays.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "replay store unavailable".to_string(),
        )
    })?;
    store
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "replay not found".to_string()))
}

pub async fn delete_replay(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    let mut store = state.replays.lock().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "replay store unavailable".to_string(),
        )
    })?;
    match store.delete(&id) {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err((StatusCode::NOT_FOUND, "replay not found".to_string())),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(id: &str, move_no: u32) -> Replay {
        Replay {
            id: id.to_string(),
            moves: vec![MoveRecord {
                r: 7,
                c: 7,
                stone: Stone::Black,
                move_no,
            }],
            game_type: "pvp".to_string(),
            winner: Some(Stone::Black),
            reason: GameOverReason::FiveInARow,
            created_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn file_backed_store_persists_and_reloads_replays() {
        let path =
            std::env::temp_dir().join(format!("wuziqi-replays-{}.json", uuid::Uuid::new_v4()));

        {
            let mut store = ReplayStore::from_path(10, path.clone()).unwrap();
            store.insert(replay("room-a", 1)).unwrap();
        }

        let store = ReplayStore::from_path(10, path.clone()).unwrap();
        let loaded = store.get("room-a").expect("replay should be persisted");
        assert_eq!(loaded.moves.len(), 1);
        assert_eq!(loaded.moves[0].move_no, 1);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn file_backed_store_enforces_capacity() {
        let path =
            std::env::temp_dir().join(format!("wuziqi-replays-{}.json", uuid::Uuid::new_v4()));
        let mut store = ReplayStore::from_path(1, path.clone()).unwrap();
        store.insert(replay("old", 1)).unwrap();
        store.insert(replay("new", 2)).unwrap();

        assert!(store.get("old").is_none());
        assert!(store.get("new").is_some());

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn store_lists_newest_first_and_deletes() {
        let path =
            std::env::temp_dir().join(format!("wuziqi-replays-{}.json", uuid::Uuid::new_v4()));
        let mut store = ReplayStore::from_path(10, path.clone()).unwrap();
        store.insert(replay("old", 1)).unwrap();
        store.insert(replay("new", 2)).unwrap();

        let ids: Vec<_> = store.list().into_iter().map(|item| item.id).collect();
        assert_eq!(ids, vec!["new".to_string(), "old".to_string()]);

        assert!(store.delete("old").unwrap());
        assert!(store.get("old").is_none());
        assert!(!store.delete("missing").unwrap());

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn replay_handlers_list_get_and_delete() {
        let mut store = ReplayStore::new(10);
        store.insert(replay("room-a", 1)).unwrap();
        let state = Arc::new(AppState {
            rooms: tokio::sync::RwLock::new(crate::ws::room::RoomManager::new()),
            replays: std::sync::Mutex::new(store),
        });

        let Json(list) = list_replays(State(state.clone())).await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "room-a");

        let Json(loaded) = get_replay(State(state.clone()), AxumPath("room-a".to_string()))
            .await
            .unwrap();
        assert_eq!(loaded.id, "room-a");

        let status = delete_replay(State(state.clone()), AxumPath("room-a".to_string()))
            .await
            .unwrap();
        assert_eq!(status, StatusCode::NO_CONTENT);

        let missing = get_replay(State(state), AxumPath("room-a".to_string())).await;
        assert!(matches!(missing, Err((StatusCode::NOT_FOUND, _))));
    }
}
