use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/direction/style.css")]
struct Styles;

use dioxus_primitives::direction::{self, DirectionProviderProps};
pub use dioxus_primitives::direction::{use_direction, Direction};

#[component]
pub fn DirectionProvider(mut props: DirectionProviderProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_direction_provider
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    direction::DirectionProvider(props)
}
