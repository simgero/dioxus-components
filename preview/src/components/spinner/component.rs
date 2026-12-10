use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/spinner/style.css")]
struct Styles;

#[component]
pub fn Spinner(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_spinner,
        role: "status",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}
