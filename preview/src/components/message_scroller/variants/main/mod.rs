use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        MessageScroller { label: "Team conversation", id: "team-transcript",
            p { "Welcome to the team." }
            p { "Thanks for inviting me." }
        }
    }
}
