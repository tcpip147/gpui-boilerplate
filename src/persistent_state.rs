use std::path::Path;

use gpui::{App, Global};
use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "state.json";

pub fn init(cx: &mut App) {
    let path = Path::new(FILE_NAME);
    if !path.exists() {
        let state = PersistentState::default();
        state.store();
    }
    let state = PersistentState::load();
    cx.set_global(state);
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default)]
pub struct PersistentState {
    pub is_dark: bool,
    pub window_width: f32,
    pub window_height: f32,
    pub window_x: f32,
    pub window_y: f32,
    pub window_maximized: bool,
}

impl Default for PersistentState {
    fn default() -> Self {
        Self {
            is_dark: false,
            window_width: 800.,
            window_height: 600.,
            window_x: 100.,
            window_y: 100.,
            window_maximized: false,
        }
    }
}

impl PersistentState {
    pub fn store(&self) {
        let json = serde_json::to_string_pretty(self).unwrap();
        std::fs::write(FILE_NAME, json).unwrap();
    }

    fn load() -> Self {
        let data = std::fs::read_to_string(FILE_NAME).unwrap();
        serde_json::from_str(&data).unwrap()
    }
}

impl Global for PersistentState {}
