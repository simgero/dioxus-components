use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/input_otp/style.css")]
struct Styles;

use dioxus_primitives::input_otp::{self, InputOtpProps};

#[component]
pub fn InputOtp(mut props: InputOtpProps) -> Element {
    let base = attributes!(input {
        class: Styles::dx_input_otp
    });
    props.attributes = merge_attributes(vec![base, props.attributes]);
    input_otp::InputOtp(props)
}
