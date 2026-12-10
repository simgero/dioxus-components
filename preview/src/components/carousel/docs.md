Browse a sequence of slides with labelled controls.

```rust
rsx! {
        Carousel { aria_label: "Seasonal highlights", slides: vec![rsx! { p { "Spring garden" } }, rsx! { p { "Summer garden" } }] }
}
```
