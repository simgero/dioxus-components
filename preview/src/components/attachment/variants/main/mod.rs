use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        AttachmentGroup { aria_label: "Files", Attachment { AttachmentContent { AttachmentTitle { "Invoice" } AttachmentDescription { "Text document" } } AttachmentActions { a { href: "data:text/plain,Invoice", download: "invoice.txt", "Download invoice" } } } }
    }
}
