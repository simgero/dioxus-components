Display a conversation entry with author and timestamp.

```rust
use crate::components::message::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        MessageGroup {
            Message { aria_label: "Message from Alex",
                MessageContent {
                    MessageHeader { "Alex" }
                    p { "The report is ready." }
                    MessageFooter {
                        time { datetime: "09:30", "09:30" }
                    }
                }
            }
        }
    }
}
```
