Combine a form control with adjacent actions or context.

```rust
rsx! {
        InputGroup { aria_label: "Website", InputGroupAddon { InputGroupText { "https://" } } input { aria_label: "Domain", placeholder: "example.com" } }
}
```
