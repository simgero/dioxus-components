use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        KbdGroup { aria_label: "Control plus K",
            Kbd { "Ctrl" }
            "+"
            Kbd { "K" }
        }
    }
}
