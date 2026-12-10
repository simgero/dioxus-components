Choose an option using the native platform picker.

```rust
use crate::components::native_select::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        NativeSelect { aria_label: "Display units",
            NativeSelectOptGroup { label: "Distance",
                NativeSelectOption { value: "km", "Kilometres" }
                NativeSelectOption { value: "mi", "Miles" }
            }
        }
    }
}
```
