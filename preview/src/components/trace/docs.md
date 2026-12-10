Display expandable steps in an activity log.

```rust
use crate::components::trace::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Trace { aria_label: "Import progress",
            TraceItem {
                TraceDetails {
                    TraceSummary { "Validate rows" }
                    TraceContent { "18 records accepted" }
                }
            }
        }
    }
}
```
