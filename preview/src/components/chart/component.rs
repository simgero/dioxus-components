use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/chart/style.css")]
struct Styles;

#[component]
pub fn Chart(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure { class: Styles::dx_chart,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { figure { ..merged, {children} } }
}
