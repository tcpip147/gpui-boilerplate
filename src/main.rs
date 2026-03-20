#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod persistent_state;
mod themes;

use std::future;

use gpui::{Size, *};
use gpui_component::*;
use gpui_component_assets::Assets;

use crate::persistent_state::PersistentState;

struct MainWindow {}

impl MainWindow {
    fn new() -> Self {
        Self {}
    }
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child("Hello, World!").into_element()
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            persistent_state::init(cx);
            themes::init(cx);

            cx.activate(true);

            let state = cx.global::<PersistentState>();
            let window_x = state.window_x;
            let window_y = state.window_y;
            let window_width = state.window_width;
            let window_height = state.window_height;
            let window_maximized = state.window_maximized;

            cx.spawn(async move |cx| {
                let bounds = Bounds {
                    size: Size {
                        width: px(window_width),
                        height: px(window_height),
                    },
                    origin: Point {
                        x: px(window_x),
                        y: px(window_y),
                    },
                };
                let window_options = WindowOptions {
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("GPUI Boilerplate".into()),
                        ..Default::default()
                    }),
                    window_bounds: if window_maximized {
                        Some(WindowBounds::Maximized(bounds))
                    } else {
                        Some(WindowBounds::Windowed(bounds))
                    },
                    ..Default::default()
                };

                cx.open_window(window_options, |window, cx| {
                    let view = cx.new(|_cx| MainWindow::new());
                    cx.new(|cx| {
                        cx.observe_window_bounds(window, move |_, window, cx| {
                            let state = cx.global_mut::<PersistentState>();
                            if window.is_maximized() {
                                state.window_maximized = true;
                            } else {
                                let bounds = window.bounds();
                                state.window_width = bounds.size.width.as_f32();
                                state.window_height = bounds.size.height.as_f32();
                                state.window_x = bounds.origin.x.as_f32();
                                state.window_y = bounds.origin.y.as_f32();
                                state.window_maximized = false;
                            }
                        })
                        .detach();

                        Root::new(view, window, cx).bg(cx.theme().background)
                    })
                })
                .expect("Failed to open window");
            })
            .detach();

            cx.on_app_quit({
                move |cx| {
                    let state = cx.global::<PersistentState>();
                    state.store();
                    future::ready(())
                }
            })
            .detach();
        });
}
