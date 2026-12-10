use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        TypographyH2 { "Release notes" } TypographyP { "Use " TypographyInlineCode { "dx serve" } " to open the preview." }
    }
}
