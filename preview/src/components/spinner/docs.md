Announce a pending operation.

```rust
use crate::components::spinner::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Spinner { "Loading invoices" }
    }
}
```
