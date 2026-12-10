use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Questionnaire {
            questions: vec![
                Question {
                    prompt: "Preferred contact".into(),
                    kind: QuestionKind::Single(vec!["Email".into(), "Phone".into()]),
                    optional: false,
                },
                Question {
                    prompt: "Extra notes".into(),
                    kind: QuestionKind::Text,
                    optional: true,
                },
            ],
            oncomplete: |_| {},
        }
    }
}
