use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/message/style.css")]
struct Styles;

#[component]
pub fn MessageGroup(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_message_group,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn Message(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(article {
        class: Styles::dx_message,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        article { ..merged,{children} }
    }
}

#[component]
pub fn MessageAvatar(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_message_avatar,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn MessageContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_message_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn MessageHeader(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(header {
        class: Styles::dx_message_header,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        header { ..merged,{children} }
    }
}

#[component]
pub fn MessageFooter(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(footer {
        class: Styles::dx_message_footer,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        footer { ..merged,{children} }
    }
}
