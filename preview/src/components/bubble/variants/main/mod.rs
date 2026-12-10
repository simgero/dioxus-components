use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        BubbleGroup { Bubble { BubbleContent { "See you at ten." } BubbleReactions { span { aria_label: "One thumbs up", "👍 1" } } } }
    }
}
