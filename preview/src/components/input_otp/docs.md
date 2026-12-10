Enter a numeric one-time password.

```rust
use crate::components::input_otp::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        InputOtp { aria_label: "Verification code", length: 6 }
    }
}
```
