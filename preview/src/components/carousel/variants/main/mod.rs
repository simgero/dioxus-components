use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Carousel { aria_label: "Seasonal highlights", slides: vec![rsx! { p { "Spring garden" } }, rsx! { p { "Summer garden" } }] }
    }
}
