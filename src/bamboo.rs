use crate::Method;

use bamboo_core::{
    Engine,
    InputMethod as BambooInputMethod,
    Mode,
};

pub fn transform(input: &str, method: Method) -> String {
    let input_method = match method {
        Method::Telex => BambooInputMethod::telex(),
        Method::Vni => BambooInputMethod::vni(),
    };

    let mut engine = Engine::new(input_method);
    let _ = engine.process(input, Mode::Vietnamese);

    engine.output().into_owned()
}
