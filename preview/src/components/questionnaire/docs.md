Collect answers to a sequence of questions.

```rust
rsx! {
        Questionnaire { questions: vec![Question { prompt: "Preferred contact".into(), kind: QuestionKind::Single(vec!["Email".into(), "Phone".into()]), optional: false }, Question { prompt: "Extra notes".into(), kind: QuestionKind::Text, optional: true }], oncomplete: |_| {} }
}
```
