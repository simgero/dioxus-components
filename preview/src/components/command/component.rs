use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/command/style.css")]
struct Styles;

#[component]
pub fn Command(label: String, commands: Vec<String>, onselect: EventHandler<String>, #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>, children: Element) -> Element {
    let mut query = use_signal(String::new);
    let search = query().to_lowercase();
    let matches: Vec<_> = commands.into_iter().filter(|command| command.to_lowercase().contains(&search)).collect();
    let first = matches.first().cloned();
    let base = attributes!(section { class: Styles::dx_command });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { section { ..merged, {children}
        input { r#type: "search", aria_label: label, value: query(), oninput: move |e| query.set(e.value()),
            onkeydown: move |e| {
                if e.key() == Key::Enter { if let Some(command) = first.clone() { e.prevent_default(); onselect.call(command); } }
            }
        }
        if matches.is_empty() { p { role: "status", "No commands found" } }
        ul { for command in matches {
            li { key: "{command}", button { r#type: "button", onclick: { let command = command.clone(); move |_| onselect.call(command.clone()) }, "{command}" } }
        } }
    } }
}
