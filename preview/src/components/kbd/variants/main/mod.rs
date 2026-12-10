use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        KbdGroup { aria_label: "Control plus K", Kbd { "Ctrl" } "+" Kbd { "K" } }
    }
}
