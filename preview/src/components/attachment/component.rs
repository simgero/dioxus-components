use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/attachment/style.css")]
struct Styles;

#[component]
pub fn AttachmentGroup(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(ul {
        class: Styles::dx_attachment_group,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        ul { ..merged,{children} }
    }
}

#[component]
pub fn Attachment(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(li {
        class: Styles::dx_attachment,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        li { ..merged,{children} }
    }
}

#[component]
pub fn AttachmentMedia(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_attachment_media,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn AttachmentContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_attachment_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn AttachmentTitle(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(strong {
        class: Styles::dx_attachment_title,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        strong { ..merged,{children} }
    }
}

#[component]
pub fn AttachmentDescription(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_attachment_description,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn AttachmentActions(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_attachment_actions,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
