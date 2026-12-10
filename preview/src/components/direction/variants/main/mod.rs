use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        DirectionProvider { direction: Direction::Rtl, p { "مرحبا" } }
    }
}
