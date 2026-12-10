use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/marker/style.css")]
struct Styles;

#[component]
pub fn Marker(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_marker,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn MarkerIcon(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_marker_icon,
        aria_hidden: "true",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}

#[component]
pub fn MarkerContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_marker_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}
