Display source code with an optional filename and copy action.

```rust
use crate::components::code_block::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        CodeBlock {
            filename: "hello.rs",
            language: "rust",
            code: "fn main() {}".to_string(),
        }
    }
}
```
