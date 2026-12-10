use dioxus::prelude::*;
use super::super::component::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Questionnaire { questions: vec![Question { prompt: "Preferred contact".into(), kind: QuestionKind::Single(vec!["Email".into(), "Phone".into()]), optional: false }, Question { prompt: "Extra notes".into(), kind: QuestionKind::Text, optional: true }], oncomplete: |_| {} }
    }
}
