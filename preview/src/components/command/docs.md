Filter commands and activate a match by keyboard or pointer.

```rust
rsx! {
        Command { label: "Find an action", commands: vec!["Open project".into(), "Save project".into()], onselect: |_| {} }
}
```
