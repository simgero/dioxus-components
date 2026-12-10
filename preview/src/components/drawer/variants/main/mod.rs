use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Drawer { title: "Shipping preferences", trigger: "Edit shipping",
            p { "Choose your delivery window." }
        }
    }
}
