//! Browse a sequence of slides with labelled controls.

use crate::{dioxus_attributes::attributes, merge_attributes};
use dioxus::prelude::*;

/// Browse a sequence of slides with labelled controls.
#[component]
pub fn Carousel(
    slides: Vec<Element>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut current = use_signal(|| 0usize);
    let last = slides.len().saturating_sub(1);
    let index = current().min(last);
    let count = slides.len();
    let base = attributes!(section {
        role: "region",
        aria_roledescription: "carousel"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        section {..merged,
            {children}
            div { aria_live: "polite",
                if let Some(slide) = slides.get(index) {
                    div {
                        role: "group",
                        aria_roledescription: "slide",
                        aria_label: "{index + 1} of {count}",
                        {slide.clone()}
                    }
                }
            }
            button {
                r#type: "button",
                disabled: index == 0,
                onclick: move |_| current.set(index.saturating_sub(1)),
                "Previous slide"
            }
            button {
                r#type: "button",
                disabled: index == last,
                onclick: move |_| current.set((index + 1).min(last)),
                "Next slide"
            }
        }
    }
}
