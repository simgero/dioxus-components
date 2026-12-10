use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        CodeBlock { filename: "hello.rs", language: "rust", code: "fn main() {}".to_string() }
    }
}
