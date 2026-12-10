Group message content with its reactions.

```rust
use crate::components::bubble::*;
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
```
