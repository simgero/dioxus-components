use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        FieldSet {
            FieldLegend { "Contact details" }
            Field {
                label { r#for: "contact-email", "Email address" }
                input {
                    id: "contact-email",
                    r#type: "email",
                    aria_describedby: "email-hint",
                }
                FieldDescription { id: "email-hint", "Used for account notices." }
            }
        }
    }
}
