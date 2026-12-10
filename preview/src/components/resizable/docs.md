Resize adjacent panels by dragging the divider or using the keyboard.

```rust
rsx! {
        Resizable { label: "Sidebar width", first: rsx! { p { "Sidebar" } }, second: rsx! { p { "Document" } } }
}
```
