use crate::Method;
use bamboo_core::{
    InputMethod as BambooInputMethod,
    Mode,
    parallel::process_batch,
};

pub fn transform_batch(inputs: &[&str], method: Method) -> Vec<String> {
    let input_method = match method {
        Method::Telex => BambooInputMethod::telex(),
        Method::Vni => BambooInputMethod::vni(),
    };

    process_batch(inputs, &input_method, Mode::Vietnamese)
}
