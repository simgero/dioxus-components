use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Trace { aria_label: "Import progress", TraceItem { TraceDetails { TraceSummary { "Validate rows" } TraceContent { "18 records accepted" } } } }
    }
}
