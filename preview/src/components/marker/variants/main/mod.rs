use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Marker { MarkerIcon { "•" } MarkerContent { "New messages" } }
    }
}
