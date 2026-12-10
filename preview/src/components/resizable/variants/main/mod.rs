use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Resizable {
            label: "Sidebar width",
            first: rsx! {
                p { "Sidebar" }
            },
            second: rsx! {
                p { "Document" }
            },
        }
    }
}
