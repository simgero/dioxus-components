Resize adjacent panels by dragging the divider or using the keyboard.

```rust
use crate::components::resizable::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Resizable {
            label: "Sidebar width",
            first: rsx! {
                p { "Sidebar" }
            },
            second: rsx! {
                p { "Document" }
            },
        }
    }
}
```
