use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/alert/style.css")]
struct Styles;

#[component]
pub fn Alert(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert,
        role: "alert",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn AlertTitle(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(strong {
        class: Styles::dx_alert_title,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        strong { ..merged,{children} }
    }
}

#[component]
pub fn AlertDescription(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert_description,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
