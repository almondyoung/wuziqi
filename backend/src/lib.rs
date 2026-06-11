pub mod ai;
pub mod api;
pub mod app;
pub mod config;
pub mod db;
pub mod game;
pub mod middleware;
pub mod ws;

use crate::api::replay::ReplayStore;
use crate::ws::room::RoomManager;
use std::sync::Mutex;
use tokio::sync::RwLock;

pub struct AppState {
    pub rooms: RwLock<RoomManager>,
    pub replays: Mutex<ReplayStore>,
}
