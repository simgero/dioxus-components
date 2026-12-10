use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/kbd/style.css")]
struct Styles;

#[component]
pub fn Kbd(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(kbd {
        class: Styles::dx_kbd,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        kbd { ..merged,{children} }
    }
}

#[component]
pub fn KbdGroup(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_kbd_group,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged,{children} }
    }
}
