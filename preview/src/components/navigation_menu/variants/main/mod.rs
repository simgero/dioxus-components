use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        NavigationMenu { aria_label: "Product links",
            NavigationMenuItem { index: 0usize,
                NavigationMenuTrigger { "Resources" }
                NavigationMenuContent {
                    NavigationMenuLink {
                        index: 0usize,
                        value: "home".to_string(),
                        to: crate::Route::home(),
                        "Overview"
                    }
                }
            }
        }
    }
}
