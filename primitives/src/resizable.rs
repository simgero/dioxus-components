//! Resize adjacent panels by dragging the divider or using the keyboard.

use dioxus::prelude::*;

/// Resize adjacent panels by dragging the divider or using the keyboard.
#[component]
pub fn Resizable(
    label: String,
    first: Element,
    second: Element,
    #[props(default = 50)] default_size: u8,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut size = use_signal(|| default_size.clamp(10, 90));
    let mut mounted = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let mut dragging = use_signal(|| false);
    let merged = attributes;
    rsx! {
        div {
            grid_template_columns: "minmax(0, {size}fr) 12px minmax(0, {100 - size()}fr)",
            onmounted: move |event| mounted.set(Some(event.data())),
            onpointermove: move |event| async move {
                if !dragging() {
                    return;
                }
                let container = mounted.peek().clone();
                if let Some(node) = container {
                    if let Ok(rect) = node.get_client_rect().await {
                        if rect.size.width > 0.0 && dragging() {
                            size.set(
                                ((event.client_coordinates().x - rect.origin.x) * 100.0
                                    / rect.size.width)
                                    .round()
                                    .clamp(10.0, 90.0) as u8,
                            );
                        }
                    }
                }
            },
            onpointerup: move |_| dragging.set(false),
            onpointercancel: move |_| dragging.set(false),
            onpointerleave: move |_| dragging.set(false),
            ..merged,
            div { {first} }
            div {
                "data-slot": "resizable-handle",
                role: "separator",
                tabindex: "0",
                aria_label: label,
                aria_orientation: "vertical",
                aria_valuemin: "10",
                aria_valuemax: "90",
                aria_valuenow: "{size}",
                onpointerdown: move |e| {
                    e.prevent_default();
                    dragging.set(true);
                },
                onkeydown: move |e| {
                    let next = match e.key() {
                        Key::ArrowLeft => size().saturating_sub(5),
                        Key::ArrowRight => size() + 5,
                        Key::Home => 10,
                        Key::End => 90,
                        _ => return,
                    };
                    e.prevent_default();
                    size.set(next.clamp(10, 90));
                },
            }
            div { {second} }
        }
    }
}
