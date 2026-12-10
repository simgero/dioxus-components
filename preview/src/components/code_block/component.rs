use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/code_block/style.css")]
struct Styles;

#[component]
pub fn CodeBlock(code: String, filename: String, #[props(default)] language: String, #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>, children: Element) -> Element {
    let mut feedback = use_signal(String::new);
    let to_copy = code.clone();
    let base = attributes!(figure { class: Styles::dx_code_block, aria_label: filename.as_str() });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { figure { ..merged,
        figcaption { "{filename}" }
        pre { code { "data-language": language, "{code}" } }
        button { r#type: "button", onclick: move |_| {
            let source = to_copy.clone();
            async move {
                let task = document::eval("const source = await dioxus.recv(); await navigator.clipboard.writeText(source); return true;");
                let success = task.send(source).is_ok() && task.join::<bool>().await.unwrap_or(false);
                feedback.set(if success { "Copied".into() } else { "Copy unavailable".into() });
            }
        }, "Copy code" }
        span { role: "status", "{feedback}" }
        {children}
    } }
}
