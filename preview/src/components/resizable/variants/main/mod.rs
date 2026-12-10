use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Resizable { label: "Sidebar width", first: rsx! { p { "Sidebar" } }, second: rsx! { p { "Document" } } }
    }
}
