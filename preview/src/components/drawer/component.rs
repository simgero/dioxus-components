use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/drawer/style.css")]
struct Styles;

use super::super::sheet::{Sheet, SheetDescription, SheetTitle};

#[component]
pub fn Drawer(
    title: String,
    trigger: String,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut open = use_signal(|| false);
    let mut start = use_signal(|| None::<f64>);
    let base = attributes!(div { class: Styles::dx_drawer, "data-side": "bottom" });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: "{open}",
            onclick: move |_| open.set(true),
            "{trigger}"
        }
        Sheet {
            open: open(),
            on_open_change: move |v| open.set(v),
            attributes: merged,
            button {
                r#type: "button",
                class: Styles::dx_drawer_handle,
                aria_label: "Close drawer",
                onclick: move |_| open.set(false),
                onpointerdown: move |e| start.set(Some(e.client_coordinates().y)),
                onpointerup: move |e| {
                    let previous = start.take();
                    if previous.is_some_and(|y| e.client_coordinates().y - y > 40.0) {
                        open.set(false);
                    }
                },
                onpointercancel: move |_| start.set(None),
            }
            SheetTitle { "{title}" }
            SheetDescription { {children} }
        }
    }
}
