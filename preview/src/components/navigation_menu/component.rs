use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/navigation_menu/style.css")]
struct Styles;

#[component]
pub fn Root(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { class: Styles::dx_root,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}
