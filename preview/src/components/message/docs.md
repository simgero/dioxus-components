Display a conversation entry with author and timestamp.

```rust
rsx! {
        MessageGroup { Message { aria_label: "Message from Alex", MessageContent { MessageHeader { "Alex" } p { "The report is ready." } MessageFooter { time { datetime: "09:30", "09:30" } } } } }
}
```
