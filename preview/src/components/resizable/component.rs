use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/resizable/style.css")]
struct Styles;

use dioxus_primitives::resizable::{self, ResizableProps};

#[component]
pub fn Resizable(mut props: ResizableProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_resizable
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    resizable::Resizable(props)
}
