//! Paus application shell.
//!
//! Entry point for the editor and agentic development environment. The window
//! is laid out as the shell the product will grow into: a work area on the
//! left, an agent panel on the right.

use gpui::{
    App, Application, Bounds, Context, Render, SharedString, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size,
};

/// The root view of a Paus window.
struct PausShell {
    title: SharedString,
}

impl Render for PausShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xd4d4d4))
            .child(
                // Title bar
                div()
                    .flex()
                    .items_center()
                    .px_3()
                    .py_1()
                    .bg(rgb(0x282828))
                    .border_b_1()
                    .border_color(rgb(0x3c3c3c))
                    .child(div().text_sm().child(self.title.clone())),
            )
            .child(
                // Work area and agent panel
                div()
                    .flex()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        // Editor work area
                        div()
                            .flex_1()
                            .flex_col()
                            .p_4()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x858585))
                                    .child("Editor"),
                            ),
                    )
                    .child(
                        // Agent panel
                        div()
                            .w(px(280.0))
                            .flex_col()
                            .bg(rgb(0x252526))
                            .border_l_1()
                            .border_color(rgb(0x3c3c3c))
                            .p_3()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0x858585))
                                    .child("Agents"),
                            ),
                    ),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1000.), px(700.)), cx);

        let handle = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| PausShell {
                    title: "Paus".into(),
                }),
            )
            .expect("failed to open the Paus window");

        println!("paus: window opened, id={:?}", handle.window_id());

        cx.activate(true);
    });
}
