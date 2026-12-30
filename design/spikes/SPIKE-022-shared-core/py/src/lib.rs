use gram_core::{compose, settings::LoadSettings, Input};
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;

type Diag = (usize, &'static str, bool, Option<(usize, usize)>, String);

/// `merge` of single files: (diagnostics, merged text).
#[pyfunction]
fn merge(py: Python<'_>, inputs: Vec<PyBackedStr>) -> PyResult<(Vec<Diag>, Option<String>)> {
    let done = py.allow_threads(|| {
        let names: Vec<String> = (0..inputs.len()).map(|i| format!("input{}", i + 1)).collect();
        let sources: Vec<compose::Source> = inputs
            .iter()
            .zip(&names)
            .map(|(text, name)| compose::Source {
                files: vec![Input { name, bytes: text.as_bytes() }],
                root: None,
            })
            .collect();
        compose::merge(&sources, &LoadSettings::default())
    });
    let done = done.map_err(pyo3::exceptions::PyValueError::new_err)?;
    let diagnostics = done
        .diagnostics
        .into_iter()
        .map(|d| {
            let x = d.diagnostic;
            (d.input, x.code, x.is_error(), x.span.map(|s| (s.line, s.column)), x.message)
        })
        .collect();
    Ok((diagnostics, done.text))
}

#[pymodule]
fn gramcore_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(merge, m)?)
}
