use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ButtonGroup { aria_label: "History",
            button { "Undo" }
            ButtonGroupSeparator {}
            button { "Redo" }
        }
    }
}
