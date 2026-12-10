use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/code_block/style.css")]
struct Styles;

use dioxus_primitives::code_block::{self, CodeBlockProps};

#[component]
pub fn CodeBlock(mut props: CodeBlockProps) -> Element {
    let base = attributes!(figure {
        class: Styles::dx_code_block
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    code_block::CodeBlock(props)
}
