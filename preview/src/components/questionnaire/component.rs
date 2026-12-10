use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/questionnaire/style.css")]
struct Styles;

#[component]
pub fn Questionnaire(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(form { class: Styles::dx_questionnaire,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { form { ..merged, {children} } }
}
