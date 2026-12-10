use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/typography/style.css")]
struct Styles;

#[component]
pub fn TypographyH1(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h1 {
        class: Styles::dx_typography_h1,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        h1 { ..merged,{children} }
    }
}

#[component]
pub fn TypographyH2(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h2 {
        class: Styles::dx_typography_h2,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        h2 { ..merged,{children} }
    }
}

#[component]
pub fn TypographyH3(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h3 {
        class: Styles::dx_typography_h3,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        h3 { ..merged,{children} }
    }
}

#[component]
pub fn TypographyH4(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h4 {
        class: Styles::dx_typography_h4,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        h4 { ..merged,{children} }
    }
}

#[component]
pub fn TypographyP(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_typography_p,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn TypographyBlockquote(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(blockquote {
        class: Styles::dx_typography_blockquote,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        blockquote { ..merged,{children} }
    }
}

#[component]
pub fn TypographyList(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(ul {
        class: Styles::dx_typography_list,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        ul { ..merged,{children} }
    }
}

#[component]
pub fn TypographyInlineCode(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(code {
        class: Styles::dx_typography_inline_code,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        code { ..merged,{children} }
    }
}

#[component]
pub fn TypographyLead(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_typography_lead,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}

#[component]
pub fn TypographyLarge(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_typography_large,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}

#[component]
pub fn TypographySmall(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(small {
        class: Styles::dx_typography_small,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        small { ..merged,{children} }
    }
}

#[component]
pub fn TypographyMuted(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_typography_muted,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        p { ..merged,{children} }
    }
}
