use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/questionnaire/style.css")]
struct Styles;

use dioxus_primitives::questionnaire::{self, QuestionnaireProps};
pub use dioxus_primitives::questionnaire::{Question, QuestionKind};

#[component]
pub fn Questionnaire(mut props: QuestionnaireProps) -> Element {
    let base = attributes!(form {
        class: Styles::dx_questionnaire
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    questionnaire::Questionnaire(props)
}
