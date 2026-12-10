use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Chart {
            title: "Orders by quarter",
            values: vec![("First quarter".into(), 24.0), ("Second quarter".into(), 38.0)],
        }
    }
}
