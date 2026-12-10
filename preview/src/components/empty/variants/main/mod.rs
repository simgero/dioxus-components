use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Empty { aria_label: "Search results", EmptyHeader { EmptyTitle { "No matches" } EmptyDescription { "Try a different search term." } } }
    }
}
