use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/native_select/style.css")]
struct Styles;

#[component]
pub fn NativeSelect(
    onchange: Option<EventHandler<FormEvent>>,
    #[props(extends=select)]
    #[props(extends=GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(select {
        class: Styles::dx_native_select,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        select {
            onchange: move |event| {
                if let Some(handler) = onchange {
                    handler.call(event);
                }
            },
            ..merged,
            {children}
        }
    }
}

#[component]
pub fn NativeSelectOption(
    #[props(extends=option)]
    #[props(extends=GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(option {
        class: Styles::dx_native_select_option,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        option { ..merged,{children} }
    }
}

#[component]
pub fn NativeSelectOptGroup(
    #[props(extends=optgroup)]
    #[props(extends=GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(optgroup {
        class: Styles::dx_native_select_opt_group,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        optgroup { ..merged,{children} }
    }
}
