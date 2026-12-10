Present tabular data with native table semantics.

```rust
use crate::components::table::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Table {
            TableCaption { "Invoice summary" }
            TableHeader {
                TableRow {
                    TableHead { "Invoice" }
                    TableHead { "Amount" }
                }
            }
            TableBody {
                TableRow {
                    TableCell { "INV-001" }
                    TableCell { "$25" }
                }
            }
        }
    }
}
```
