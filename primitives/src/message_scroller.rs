//! Follow new messages while preserving the reading position in a transcript.

use dioxus::prelude::*;

/// Follow new messages while preserving the reading position in a transcript.
#[component]
pub fn MessageScroller(
    id: String,
    label: String,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let target = id.clone();
    let merged = attributes;
    rsx! {
        section {..merged,
            div {
                id: id.clone(),
                "data-slot": "message-scroller-view",
                role: "log",
                tabindex: "0",
                aria_label: label,
                onmounted: move |_| {
                    let script = document::eval(include_str!("js/message-scroller.js"));
                    let _ = script.send(id.clone());
                },
                div { {children} }
            }
            button {
                r#type: "button",
                onclick: move |_| {
                    let script = document::eval(
                        "const node = document.getElementById(await dioxus.recv()); if (node) node.scrollTop = node.scrollHeight;",
                    );
                    let _ = script.send(target.clone());
                },
                "Jump to latest"
            }
        }
    }
}
