//! The `sum`, `merge` and `part` kinds (ADR-024, spec 018). The inputs are `input-1.txt`,
//! `input-2.txt` and so on, read as files named `input-N.gram`; `part` takes one input, so
//! several files make one directory. A success is compared byte for byte with `composed.txt`,
//! which for `part` is each file of the layout under a `== name` line; a refusal lists its
//! diagnostics as `Error` nodes, and no `composed.txt` exists.
use super::case::{Case, Kind};
use super::export::first_difference;
use super::{expect, settings};
use relate_gram::compose::{merge, part, sum, Source};
use relate_gram::settings::LoadSettings;
use relate_gram::strict::Input;

/// Run a `sum`, `merge` or `part` case from its directory.
pub fn run_compose(case: &Case) -> Result<(), String> {
    let files = settings::compose_settings(&case.settings, case.kind)?;
    let mut read = Vec::new();
    for n in 1.. {
        let path = case.dir.join(format!("input-{n}.txt"));
        if !path.exists() {
            break;
        }
        let bytes = std::fs::read(path).map_err(|e| format!("input-{n}.txt: {e}"))?;
        read.push((format!("input-{n}.gram"), bytes));
    }
    let inputs: Vec<Input> = read
        .iter()
        .map(|(name, bytes)| Input { name, bytes })
        .collect();
    let one_each: Vec<Source> = inputs
        .iter()
        .map(|i| Source {
            files: vec![*i],
            root: None,
        })
        .collect();
    let settings = LoadSettings::default();
    let done = match case.kind {
        Kind::Sum => sum(&one_each, &settings)?,
        Kind::Merge => merge(&one_each, &settings)?,
        _ => part(
            &Source {
                files: inputs.clone(),
                root: None,
            },
            &settings,
            files,
        )?,
    };
    let got = done.text.clone().or_else(|| {
        done.layout.as_ref().map(|l| {
            let mut out = format!("== root.gram\n{}", l.root);
            for (name, text) in &l.files {
                out.push_str(&format!("== {name}\n{text}"));
            }
            out
        })
    });
    let diags: Vec<_> = done
        .diagnostics
        .iter()
        .map(|d| d.diagnostic.clone())
        .collect();
    let (errors, warnings) = expect::split(&diags);
    let mut problems = Vec::new();
    if let Err(e) = expect::compare_diagnostics("Error", &case.errors(), &errors) {
        problems.push(e);
    }
    if let Err(e) = expect::compare_diagnostics("Warning", &case.warnings(), &warnings) {
        problems.push(e);
    }
    match (std::fs::read(case.dir.join("composed.txt")), got) {
        (Ok(want), Some(got)) => {
            if want != got.as_bytes() {
                problems.push(first_difference(&want, got.as_bytes()));
            }
        }
        (Ok(_), None) => problems.push("nothing was made, and the case expects a result".into()),
        (Err(_), Some(_)) => problems.push("the case expects a refusal".into()),
        (Err(_), None) => {}
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}
