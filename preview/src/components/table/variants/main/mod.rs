use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Table { TableCaption { "Invoice summary" } TableHeader { TableRow { TableHead { "Invoice" } TableHead { "Amount" } } } TableBody { TableRow { TableCell { "INV-001" } TableCell { "$25" } } } }
    }
}
