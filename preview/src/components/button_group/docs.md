Group related actions under an accessible name.

```rust
use crate::components::button_group::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ButtonGroup { aria_label: "History",
            button { "Undo" }
            ButtonGroupSeparator {}
            button { "Redo" }
        }
    }
}
```
