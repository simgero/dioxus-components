use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Command { label: "Find an action", commands: vec!["Open project".into(), "Save project".into()], onselect: |_| {} }
    }
}
