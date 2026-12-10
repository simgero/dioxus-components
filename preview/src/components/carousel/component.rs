use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/carousel/style.css")]
struct Styles;

use dioxus_primitives::carousel::{self, CarouselProps};

#[component]
pub fn Carousel(mut props: CarouselProps) -> Element {
    let base = attributes!(section {
        class: Styles::dx_carousel
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    carousel::Carousel(props)
}
