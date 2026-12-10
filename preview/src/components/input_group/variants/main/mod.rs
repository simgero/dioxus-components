use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        InputGroup { aria_label: "Website",
            InputGroupAddon {
                InputGroupText { "https://" }
            }
            input { aria_label: "Domain", placeholder: "example.com" }
        }
    }
}
