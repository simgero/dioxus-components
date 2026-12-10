use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/questionnaire/style.css")]
struct Styles;

#[derive(Clone, PartialEq)]
pub enum QuestionKind { Single(Vec<String>), Multiple(Vec<String>), Text }

#[derive(Clone, PartialEq)]
pub struct Question { pub prompt: String, pub kind: QuestionKind, pub optional: bool }

#[component]
pub fn Questionnaire(questions: Vec<Question>, oncomplete: EventHandler<Vec<Vec<String>>>, #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>, children: Element) -> Element {
    let mut step = use_signal(|| 0usize);
    let mut answers = use_signal(|| std::collections::BTreeMap::<usize, Vec<String>>::new());
    let mut done = use_signal(|| false);
    let count = questions.len();
    let index = step().min(count.saturating_sub(1));
    let base = attributes!(form { class: Styles::dx_questionnaire });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { form { onsubmit: move |event| {
        event.prevent_default();
        if index + 1 < count { step.set(index + 1); } else {
            oncomplete.call((0..count).map(|i| answers.read().get(&i).cloned().unwrap_or_default()).collect());
            done.set(true);
        }
    }, ..merged, {children}
        if done() { p { role: "status", "Answers submitted" } }
        else if let Some(question) = questions.get(index) {
            fieldset { key: "{index}", legend { "{question.prompt}" }
                match &question.kind {
                    QuestionKind::Text => rsx! { textarea { aria_label: question.prompt.clone(),
                        value: answers.read().get(&index).and_then(|a| a.first()).cloned().unwrap_or_default(),
                        oninput: move |e| { answers.write().insert(index, vec![e.value()]); }
                    } },
                    QuestionKind::Single(options) | QuestionKind::Multiple(options) => {
                        let multiple = matches!(&question.kind, QuestionKind::Multiple(_));
                        rsx! { for option in options.iter().cloned() {
                            label { input { r#type: if multiple { "checkbox" } else { "radio" }, name: "answer", checked: answers.read().get(&index).is_some_and(|a| a.contains(&option)),
                                onchange: { let value = option.clone(); move |e| {
                                    let mut all = answers.write();
                                    let entry = all.entry(index).or_default();
                                    if !multiple { entry.clear(); }
                                    entry.retain(|a| a != &value);
                                    if e.checked() { entry.push(value.clone()); }
                                } }
                            } "{option}" }
                        } }
                    }
                }
            }
            button { r#type: "button", disabled: index == 0, onclick: move |_| step.set(index.saturating_sub(1)), "Previous question" }
            button { r#type: "submit", disabled: !question.optional && !answers.read().get(&index).is_some_and(|a| a.iter().any(|s| !s.trim().is_empty())),
                if index + 1 == count { "Finish" } else { "Next question" }
            }
        }
    } }
}
