use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        NativeSelect { aria_label: "Display units",
            NativeSelectOptGroup { label: "Distance",
                NativeSelectOption { value: "km", "Kilometres" }
                NativeSelectOption { value: "mi", "Miles" }
            }
        }
    }
}
