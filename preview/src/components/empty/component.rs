use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/empty/style.css")]
struct Styles;

#[component]
pub fn Empty(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(section {
        class: Styles::dx_empty,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        section { ..merged,{children} }
    }
}

#[component]
pub fn EmptyHeader(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(header {
        class: Styles::dx_empty_header,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        header { ..merged,{children} }
    }
}

#[component]
pub fn EmptyTitle(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h2 {
        class: Styles::dx_empty_title,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        h2 { ..merged,{children} }
    }
}

#[component]
pub fn EmptyDescription(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_empty_description,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn EmptyMedia(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_empty_media,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn EmptyContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_empty_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
