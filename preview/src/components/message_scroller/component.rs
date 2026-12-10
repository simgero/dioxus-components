use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/message_scroller/style.css")]
struct Styles;

#[component]
pub fn MessageScroller(id: String, label: String, #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>, children: Element) -> Element {
    let target = id.clone();
    let base = attributes!(section { class: Styles::dx_message_scroller });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { section { ..merged,
        div { id: id.clone(), class: Styles::dx_message_scroller_view, role: "log", tabindex: "0", aria_label: label,
            onmounted: move |_| {
                let script = document::eval(include_str!("follow.js"));
                let _ = script.send(id.clone());
            },
            div { {children} }
        }
        button { r#type: "button", onclick: move |_| {
            let script = document::eval("const node = document.getElementById(await dioxus.recv()); if (node) node.scrollTop = node.scrollHeight;");
            let _ = script.send(target.clone());
        }, "Jump to latest" }
    } }
}
