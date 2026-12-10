use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        DirectionProvider { direction: Direction::Rtl,
            Greeting {}
        }
    }
}

#[component]
fn Greeting() -> Element {
    let direction = use_direction();
    rsx! { p { if direction == Direction::Rtl { "مرحبا" } else { "Welcome" } } }
}
