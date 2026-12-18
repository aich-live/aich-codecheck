// Stable ABI module.
// Preserve the exact serialized report.
use pyo3::prelude::*;
#[pyfunction]
fn check(input: &str) -> PyResult<String> {
    core_checks::json(input).map_err(pyo3::exceptions::PyValueError::new_err)
}
#[pymodule]
fn aich_codecheck(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(check, m)?)
}
