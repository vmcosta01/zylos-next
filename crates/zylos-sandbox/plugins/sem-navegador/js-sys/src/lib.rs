//! No lugar do `js-sys` (ver `../wasm-bindgen`). O relógio só mede a demora das próprias peças e
//! data o que veio sem data; o sorteio só muda o número de identificação do PDF.

use std::ops::Deref;

use wasm_bindgen::JsValue;

pub struct Date;

/// Sempre 1970, no fuso de Greenwich.
impl Date {
    pub fn now() -> f64 {
        0.0
    }

    pub fn new_0() -> Date {
        Date
    }

    pub fn new(_: &JsValue) -> Date {
        Date
    }

    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn new_with_year_month_day_hr_min_sec(
        _: u32,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> Date {
        Date
    }

    pub fn get_time(&self) -> f64 {
        0.0
    }

    pub fn get_timezone_offset(&self) -> f64 {
        0.0
    }
}

pub struct Math;

impl Math {
    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn random() -> f64 {
        0.5
    }
}

pub fn global() -> JsValue {
    JsValue
}

pub struct Reflect;

impl Reflect {
    pub fn get(_: &JsValue, _: &JsValue) -> Result<JsValue, JsValue> {
        Err(JsValue)
    }
}

pub struct Function;

impl Function {
    pub fn call1(&self, _: &JsValue, _: &JsValue) -> Result<JsValue, JsValue> {
        Err(JsValue)
    }
}

pub struct Uint8Array(JsValue);

impl Uint8Array {
    pub fn new_with_length(_: u32) -> Uint8Array {
        Uint8Array(JsValue)
    }

    pub fn to_vec(&self) -> Vec<u8> {
        Vec::new()
    }
}

impl Deref for Uint8Array {
    type Target = JsValue;

    fn deref(&self) -> &JsValue {
        &self.0
    }
}
