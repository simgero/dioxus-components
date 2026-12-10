Choose an option using the native platform picker.

```rust
rsx! {
        NativeSelect { aria_label: "Display units", NativeSelectOptGroup { label: "Distance", NativeSelectOption { value: "km", "Kilometres" } NativeSelectOption { value: "mi", "Miles" } } }
}
```
