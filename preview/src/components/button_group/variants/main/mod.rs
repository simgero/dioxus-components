use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ButtonGroup { aria_label: "History", button { "Undo" } ButtonGroupSeparator {} button { "Redo" } }
    }
}
