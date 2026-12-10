use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/table/style.css")]
struct Styles;

#[component]
pub fn Table(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(table {
        class: Styles::dx_table,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        table { ..merged,{children} }
    }
}

#[component]
pub fn TableHeader(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(thead {
        class: Styles::dx_table_header,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        thead { ..merged,{children} }
    }
}

#[component]
pub fn TableBody(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(tbody {
        class: Styles::dx_table_body,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        tbody { ..merged,{children} }
    }
}

#[component]
pub fn TableFooter(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(tfoot {
        class: Styles::dx_table_footer,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        tfoot { ..merged,{children} }
    }
}

#[component]
pub fn TableRow(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(tr {
        class: Styles::dx_table_row,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        tr { ..merged,{children} }
    }
}

#[component]
pub fn TableHead(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(th {
        class: Styles::dx_table_head,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        th { ..merged,{children} }
    }
}

#[component]
pub fn TableCell(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(td {
        class: Styles::dx_table_cell,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        td { ..merged,{children} }
    }
}

#[component]
pub fn TableCaption(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(caption {
        class: Styles::dx_table_caption,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        caption { ..merged,{children} }
    }
}
