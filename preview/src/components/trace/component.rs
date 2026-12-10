use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/trace/style.css")]
struct Styles;

#[component]
pub fn Trace(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(ol {
        class: Styles::dx_trace,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        ol { ..merged,{children} }
    }
}

#[component]
pub fn TraceItem(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(li {
        class: Styles::dx_trace_item,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        li { ..merged,{children} }
    }
}

#[component]
pub fn TraceDetails(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(details {
        class: Styles::dx_trace_details,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        details { ..merged,{children} }
    }
}

#[component]
pub fn TraceSummary(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(summary {
        class: Styles::dx_trace_summary,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        summary { ..merged,{children} }
    }
}

#[component]
pub fn TraceContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_trace_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
