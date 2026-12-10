Mark a boundary in a timeline or conversation.

```rust
use crate::components::marker::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Marker {
            MarkerIcon { "•" }
            MarkerContent { "New messages" }
        }
    }
}
```
