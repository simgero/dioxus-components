use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/code_block/style.css")]
struct Styles;

#[component]
pub fn CodeBlock(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure { class: Styles::dx_code_block,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { figure { ..merged, {children} } }
}
