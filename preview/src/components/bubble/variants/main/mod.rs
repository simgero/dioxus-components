use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        BubbleGroup {
            Bubble {
                BubbleContent { "See you at ten." }
                BubbleReactions {
                    span { aria_label: "One thumbs up", "👍 1" }
                }
            }
        }
    }
}
