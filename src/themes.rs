use gpui::{App, SharedString, px};
use gpui_component::{Theme, ThemeRegistry};
use serde::{Deserialize, Serialize};

use crate::persistent_state::PersistentState;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct State {
    theme: SharedString,
}

impl Default for State {
    fn default() -> Self {
        Self {
            theme: "Default Light".into(),
        }
    }
}

pub fn init(cx: &mut App) {
    let json = std::fs::read_to_string("").unwrap_or(String::default());
    let mut state = serde_json::from_str::<State>(&json).unwrap_or_default();
    let is_dark = cx.global::<PersistentState>().is_dark;

    if is_dark {
        state.theme = "Default Dark".into();
    }

    if let Some(theme) = ThemeRegistry::global(cx)
        .themes()
        .get(&state.theme)
        .cloned()
    {
        Theme::global_mut(cx).apply_config(&theme);
        customize_theme(cx, is_dark);
    }
}

fn customize_theme(cx: &mut App, _is_dark: bool) {
    let theme = Theme::global_mut(cx);
    theme.font_size = px(14.);
    cx.refresh_windows();
}
