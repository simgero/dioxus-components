use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/button_group/style.css")]
struct Styles;

#[component]
pub fn ButtonGroup(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_button_group,
        role: "group",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn ButtonGroupText(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_button_group_text,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}

#[component]
pub fn ButtonGroupSeparator(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_button_group_separator,
        aria_hidden: "true",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}
