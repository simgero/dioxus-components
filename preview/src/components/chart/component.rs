use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/chart/style.css")]
struct Styles;

#[component]
pub fn Chart(
    title: String,
    values: Vec<(String, f64)>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let maximum = values
        .iter()
        .map(|(_, v)| v.abs())
        .filter(|v| v.is_finite())
        .fold(0.0, f64::max);
    let base = attributes!(figure {
        class: Styles::dx_chart,
        aria_label: title.as_str()
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        figure {..merged,
            figcaption { {title} }
            dl {
                for (label, value) in values {
                    dt { "{label}" }
                    dd {
                        "{value}"
                        if maximum > 0.0 && value.is_finite() {
                            div {
                                aria_hidden: "true",
                                class: Styles::dx_chart_bar,
                                width: "{100.0 * value.abs() / maximum}%",
                            }
                        }
                    }
                }
            }
            {children}
        }
    }
}
