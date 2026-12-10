use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/message_scroller/style.css")]
struct Styles;

#[component]
pub fn MessageScroller(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(section { class: Styles::dx_message_scroller,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { section { ..merged, {children} } }
}
