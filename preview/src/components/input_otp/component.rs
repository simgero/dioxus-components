use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/input_otp/style.css")]
struct Styles;

#[component]
pub fn InputOtp(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(input { class: Styles::dx_input_otp,  });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { input { ..merged, {children} } }
}
