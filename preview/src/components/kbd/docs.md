Identify the keys in a keyboard shortcut.

```rust
use crate::components::kbd::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        KbdGroup { aria_label: "Control plus K",
            Kbd { "Ctrl" }
            "+"
            Kbd { "K" }
        }
    }
}
```
