use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        CodeBlock {
            filename: "hello.rs",
            language: "rust",
            code: "fn main() {}".to_string(),
        }
    }
}
