use crate::py::*;
use serde_json::{Map, Value};
pub fn check_svg_transform_anim(_d: &Map<String, Value>) -> Result<Value, PyErr> {
    Err(err("NaoPortado", "pendente".to_string()))
}
