use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/message_scroller/style.css")]
struct Styles;

use dioxus_primitives::message_scroller::{self, MessageScrollerProps};

#[component]
pub fn MessageScroller(mut props: MessageScrollerProps) -> Element {
    let base = attributes!(section {
        class: Styles::dx_message_scroller
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    message_scroller::MessageScroller(props)
}
