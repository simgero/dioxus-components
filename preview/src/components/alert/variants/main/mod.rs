use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Alert { AlertTitle { "Storage almost full" } AlertDescription { "Archive unused files to free space." } }
    }
}
