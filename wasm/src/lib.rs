// JSON in and out.
// Errors propagate as exceptions.
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub fn check(input: &str) -> Result<String, JsValue> {
    aich_codecheck::json(input).map_err(|e| JsValue::from_str(&e))
}
