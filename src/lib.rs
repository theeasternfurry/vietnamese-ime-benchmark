use uvie::{InputMethod, UltraFastViEngine};
/// vi-rs exposes a batch transformation API.
pub fn vi_transform(input: &str, method: Method) -> String {
    let definition = match method {
        Method::Telex => &vi::TELEX,
        Method::Vni => &vi::VNI,
    };

    let mut output = String::with_capacity(input.len());
    vi::methods::transform_buffer(definition, input.chars(), &mut output);
    output
}

/// uvie-rs exposes a stateful, per-keystroke API.
/// A trailing space commits the word; the engine is cleared between samples.
pub fn uvie_transform(input: &str, method: Method) -> String {
    let mut engine = UltraFastViEngine::new();
    engine.set_input_method(match method {
        Method::Telex => InputMethod::Telex,
        Method::Vni => InputMethod::Vni,
    });

    for ch in input.chars() {
        engine.feed(ch);
    }
    engine.feed(' ');

    let mut output = String::with_capacity(input.len());
    output.push_str(engine.committed_text());
    output.push_str(engine.current_composing());
    output.trim_end().to_owned()
}

#[derive(Clone, Copy, Debug)]
pub enum Method {
    Telex,
    Vni,
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub name: &'static str,
    pub input: &'static str,
    pub expected: &'static str,
}

pub const TELEX_BASIC: &[Sample] = &[
    Sample { name: "viet", input: "vieetj", expected: "việt" },
    Sample { name: "tieng", input: "tieengs", expected: "tiếng" },
];

pub const TELEX_COMPLEX: &[Sample] = &[
    Sample { name: "nghieng", input: "nghieengs", expected: "nghiếng" },
    Sample { name: "duong", input: "dduwowngf", expected: "đường" },
];

pub const VNI_BASIC: &[Sample] = &[
    Sample { name: "viet", input: "viet65", expected: "việt" },
    Sample { name: "tieng", input: "tieng61", expected: "tiếng" },
];

pub const VNI_COMPLEX: &[Sample] = &[
    Sample { name: "nghieng", input: "nghieng61", expected: "nghiếng" },
    Sample { name: "duong", input: "d9u7o72ng", expected: "đường" },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_sample(sample: Sample, method: Method) {
        let vi_output = vi_transform(sample.input, method);
        assert_eq!(vi_output, sample.expected, "vi-rs: {}", sample.name);

        let uvie_output = uvie_transform(sample.input, method);
        assert_eq!(uvie_output, sample.expected, "uvie-rs: {}", sample.name);
    }

    #[test]
    fn telex_samples_match_expected_output() {
        for sample in TELEX_BASIC.iter().chain(TELEX_COMPLEX) {
            assert_sample(*sample, Method::Telex);
        }
    }

    #[test]
    fn vni_samples_match_expected_output() {
        for sample in VNI_BASIC.iter().chain(VNI_COMPLEX) {
            assert_sample(*sample, Method::Vni);
        }
    }
}
