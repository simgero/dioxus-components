use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        TypographyH2 { "Release notes" }
        TypographyP {
            "Use "
            TypographyInlineCode { "dx serve" }
            " to open the preview."
        }
    }
}
