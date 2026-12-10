Follow new messages while preserving the reading position in a transcript.

```rust
use crate::components::message_scroller::*;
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
```
