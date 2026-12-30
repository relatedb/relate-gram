use gram_core::{compose, settings::LoadSettings, Input};
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(object)]
pub struct Diag {
    pub input: u32,
    pub code: String,
    pub error: bool,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub message: String,
}

#[napi(object)]
pub struct Merged {
    pub diagnostics: Vec<Diag>,
    pub text: Option<String>,
}

/// `merge` of single files.
#[napi]
pub fn merge(inputs: Vec<String>) -> Result<Merged> {
    let names: Vec<String> = (0..inputs.len()).map(|i| format!("input{}", i + 1)).collect();
    let sources: Vec<compose::Source> = inputs
        .iter()
        .zip(&names)
        .map(|(text, name)| compose::Source {
            files: vec![Input { name, bytes: text.as_bytes() }],
            root: None,
        })
        .collect();
    let done = compose::merge(&sources, &LoadSettings::default()).map_err(Error::from_reason)?;
    let diagnostics = done
        .diagnostics
        .into_iter()
        .map(|d| {
            let x = d.diagnostic;
            Diag {
                input: d.input as u32,
                error: x.is_error(),
                code: x.code.to_string(),
                line: x.span.map(|s| s.line as u32),
                column: x.span.map(|s| s.column as u32),
                message: x.message,
            }
        })
        .collect();
    Ok(Merged { diagnostics, text: done.text })
}
