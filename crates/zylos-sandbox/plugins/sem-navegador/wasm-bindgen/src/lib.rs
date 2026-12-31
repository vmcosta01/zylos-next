//! No lugar do `wasm-bindgen`: as peças da storytold também rodam em página da web, e por isso
//! chamam o navegador. No sandbox não há navegador, e um plugin que importa funções dele não
//! carrega. Aqui só existe o que essas peças usam, e todo valor é "indefinido".

pub struct JsValue;

impl JsValue {
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(_: &str) -> JsValue {
        JsValue
    }

    pub fn from_f64(_: f64) -> JsValue {
        JsValue
    }

    pub fn is_undefined(&self) -> bool {
        true
    }

    pub fn is_null(&self) -> bool {
        false
    }
}

pub trait JsCast: Sized {
    fn dyn_into<T>(self) -> Result<T, Self> {
        Err(self)
    }
}

impl JsCast for JsValue {}
