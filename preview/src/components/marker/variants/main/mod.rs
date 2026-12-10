use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Marker {
            MarkerIcon { "•" }
            MarkerContent { "New messages" }
        }
    }
}
