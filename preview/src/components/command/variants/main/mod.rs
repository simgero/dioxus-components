use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut chosen = use_signal(String::new);
    rsx! {
        Command {
            label: "Find an action",
            commands: vec!["Open project".into(), "Save project".into()],
            onselect: move |value| chosen.set(value),
        }
        output { "{chosen}" }
    }
}
