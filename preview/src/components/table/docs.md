Present tabular data with native table semantics.

```rust
rsx! {
        Table { TableCaption { "Invoice summary" } TableHeader { TableRow { TableHead { "Invoice" } TableHead { "Amount" } } } TableBody { TableRow { TableCell { "INV-001" } TableCell { "$25" } } } }
}
```
