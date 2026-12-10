//! Set the writing direction for a subtree.

use crate::{dioxus_attributes::attributes, merge_attributes};
use dioxus::prelude::*;

/// Inline writing direction for descendants.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Direction {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

/// Read the nearest provider, defaulting to left-to-right.
pub fn use_direction() -> Direction {
    try_consume_context::<ReadSignal<Direction>>()
        .map(|value| value())
        .unwrap_or_default()
}

/// Set the writing direction for a subtree.
#[component]
pub fn DirectionProvider(
    direction: ReadSignal<Direction>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    use_context_provider(|| direction);
    let dir = match direction() {
        Direction::Ltr => "ltr",
        Direction::Rtl => "rtl",
    };
    let base = attributes!(div { dir: dir });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,{children} }
    }
}
