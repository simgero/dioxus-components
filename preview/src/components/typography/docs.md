Compose headings, prose, lists and quotations.

```rust
use crate::components::typography::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        TypographyH2 { "Release notes" }
        TypographyP {
            "Use "
            TypographyInlineCode { "dx serve" }
            " to open the preview."
        }
    }
}
```
