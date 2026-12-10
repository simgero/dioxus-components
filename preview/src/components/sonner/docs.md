Show transient notifications through an application-level toaster.

```rust
use crate::components::sonner::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Toaster { Notify {} }
    }
}

#[component]
fn Notify() -> Element {
    let toaster = use_toast();
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| {
                toaster.success("Draft saved".to_string(), ToastOptions::new());
            },
            "Save draft"
        }
    }
}
```
