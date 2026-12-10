use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/field/style.css")]
struct Styles;

#[component]
pub fn FieldSet(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(fieldset {
        class: Styles::dx_field_set,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        fieldset { ..merged,{children} }
    }
}

#[component]
pub fn FieldLegend(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(legend {
        class: Styles::dx_field_legend,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        legend { ..merged,{children} }
    }
}

#[component]
pub fn FieldGroup(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_field_group,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn Field(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_field,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn FieldContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_field_content,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn FieldTitle(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(strong {
        class: Styles::dx_field_title,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        strong { ..merged,{children} }
    }
}

#[component]
pub fn FieldDescription(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_field_description,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn FieldError(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_field_error,
        role: "alert",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn FieldSeparator(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_field_separator,
        role: "separator",
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
