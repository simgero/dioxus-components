use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/command/style.css")]
struct Styles;

use dioxus_primitives::command::{self, CommandProps};

#[component]
pub fn Command(mut props: CommandProps) -> Element {
    let base = attributes!(section {
        class: Styles::dx_command
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    command::Command(props)
}
