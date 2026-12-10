Group message content with its reactions.

```rust
rsx! {
        BubbleGroup { Bubble { BubbleContent { "See you at ten." } BubbleReactions { span { aria_label: "One thumbs up", "👍 1" } } } }
}
```
