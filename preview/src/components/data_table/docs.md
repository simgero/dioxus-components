Filter, sort and page through records.

```rust
rsx! {
        DataTable { caption: "Invoices", columns: vec!["Invoice".into(), "Customer".into()], rows: vec![vec!["002".into(), "Zara".into()], vec!["001".into(), "Amir".into()]], page_size: 1 }
}
```
