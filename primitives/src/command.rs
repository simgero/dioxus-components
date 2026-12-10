//! Filter commands and activate a match by keyboard or pointer.

use dioxus::prelude::*;

/// Filter commands and activate a match by keyboard or pointer.
#[component]
pub fn Command(
    label: String,
    commands: Vec<String>,
    onselect: EventHandler<String>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut query = use_signal(String::new);
    let search = query().to_lowercase();
    let matches: Vec<_> = commands
        .into_iter()
        .filter(|command| command.to_lowercase().contains(&search))
        .collect();
    let mut active = use_signal(|| 0usize);
    let list_id = crate::use_unique_id()();
    let index = active().min(matches.len().saturating_sub(1));
    let selected_id = (!matches.is_empty()).then(|| format!("{list_id}-{index}"));
    let options = matches.clone();
    rsx! {
        section {..attributes,
            {children}
            input {
                role: "combobox",
                aria_autocomplete: "list",
                aria_expanded: "true",
                aria_controls: list_id.clone(),
                aria_activedescendant: selected_id,
                aria_label: label.clone(),
                value: query(),
                oninput: move |e| {
                    query.set(e.value());
                    active.set(0);
                },
                onkeydown: move |e| {
                    let last = options.len().saturating_sub(1);
                    match e.key() {
                        Key::ArrowDown => active.set((index + 1).min(last)),
                        Key::ArrowUp => active.set(index.saturating_sub(1)),
                        Key::Enter => {
                            if let Some(command) = options.get(index) {
                                onselect.call(command.clone());
                            }
                        }
                        Key::Escape => {
                            query.set(String::new());
                            active.set(0);
                        }
                        _ => return,
                    }
                    e.prevent_default();
                },
            }
            if matches.is_empty() {
                p { role: "status", "No commands found" }
            }
            ul { role: "listbox", id: list_id.clone(), aria_label: label,
                for (i, command) in matches.into_iter().enumerate() {
                    li {
                        role: "option",
                        id: "{list_id}-{i}",
                        aria_selected: i == index,
                        onpointerenter: move |_| active.set(i),
                        onclick: {
                            let command = command.clone();
                            move |_| onselect.call(command.clone())
                        },
                        "{command}"
                    }
                }
            }
        }
    }
}
