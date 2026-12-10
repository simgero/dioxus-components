Present an attached file with metadata and actions.

```rust
use crate::components::attachment::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        AttachmentGroup { aria_label: "Files",
            Attachment {
                AttachmentContent {
                    AttachmentTitle { "Invoice" }
                    AttachmentDescription { "Text document" }
                }
                AttachmentActions {
                    a {
                        href: "data:text/plain,Invoice",
                        download: "invoice.txt",
                        "Download invoice"
                    }
                }
            }
        }
    }
}
```
