use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/data_table/style.css")]
struct Styles;

use dioxus_primitives::data_table::{self, DataTableProps};

#[component]
pub fn DataTable(mut props: DataTableProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_data_table
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    data_table::DataTable(props)
}
