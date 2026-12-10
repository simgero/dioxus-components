Browse a sequence of slides with labelled controls.

```rust
use crate::components::carousel::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Carousel {
            aria_label: "Seasonal highlights",
            slides: vec![
                rsx! {
                    p { "Spring garden" }
                },
                rsx! {
                    p { "Summer garden" }
                },
            ],
        }
    }
}
```
