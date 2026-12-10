use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/direction/style.css")]
struct Styles;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Direction { #[default] Ltr, Rtl }

pub fn use_direction() -> Direction {
    try_consume_context::<ReadSignal<Direction>>().map(|value| value()).unwrap_or_default()
}

#[component]
pub fn DirectionProvider(direction: ReadSignal<Direction>, #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>, children: Element) -> Element {
    use_context_provider(|| direction);
    let dir = match direction() { Direction::Ltr => "ltr", Direction::Rtl => "rtl" };
    let base = attributes!(div { class: Styles::dx_direction_provider, dir: dir });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}
