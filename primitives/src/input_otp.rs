//! Enter a numeric one-time password.

use crate::{dioxus_attributes::attributes, merge_attributes};
use dioxus::prelude::*;

/// Enter a numeric one-time password.
#[component]
pub fn InputOtp(
    #[props(default = 6)] length: usize,
    oninput: Option<EventHandler<String>>,
    oncomplete: Option<EventHandler<String>>,
    #[props(extends=GlobalAttributes)]
    #[props(extends=input)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut value = use_signal(String::new);
    let base = attributes!(input {
        inputmode: "numeric",
        autocomplete: "one-time-code",
        pattern: "[0-9]*"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        input {
            value: value(),
            oninput: move |event| {
                let digits: String = event
                    .value()
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(length)
                    .collect();
                let completed = digits.len() == length && digits != value();
                value.set(digits.clone());
                if let Some(handler) = oninput {
                    handler.call(digits.clone());
                }
                if completed {
                    if let Some(handler) = oncomplete {
                        handler.call(digits);
                    }
                }
            },
            ..merged,
        }
    }
}
