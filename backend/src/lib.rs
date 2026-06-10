pub mod game;
pub mod ai;
pub mod ws;
pub mod api;
pub mod config;
pub mod db;
pub mod middleware;

use std::sync::Mutex;
use tokio::sync::RwLock;
use crate::api::replay::ReplayStore;
use crate::ws::room::RoomManager;

pub struct AppState {
    pub rooms: RwLock<RoomManager>,
    pub replays: Mutex<ReplayStore>,
}
