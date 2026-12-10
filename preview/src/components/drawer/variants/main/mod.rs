use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Drawer { title: "Shipping preferences", trigger: "Edit shipping", p { "Choose your delivery window." } }
    }
}
