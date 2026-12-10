use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        InputOtp { aria_label: "Verification code", length: 6 }
    }
}
