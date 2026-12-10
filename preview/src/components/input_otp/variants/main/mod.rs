use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        InputOtp { aria_label: "Verification code", length: 6 }
    }
}
