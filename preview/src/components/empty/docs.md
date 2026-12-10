Explain an empty view and offer a next action.

```rust
use crate::components::empty::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Empty { aria_label: "Search results",
            EmptyHeader {
                EmptyTitle { "No matches" }
                EmptyDescription { "Try a different search term." }
            }
        }
    }
}
```
