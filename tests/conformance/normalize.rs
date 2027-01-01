//! The `normalize` kind (ADR-025 section 2.4). The input is `input.txt`, or several files
//! `input-1.txt`, `input-2.txt` and so on, read as `input-N.gram` and written as one text. A success
//! is compared byte for byte with `normalized.txt`; a refusal lists its diagnostics as `Error`
//! nodes, and no `normalized.txt` exists. Every output must pass `check` and be its own
//! normalization (rules 1 and 2).
use super::case::Case;
use super::export::first_difference;
use super::{expect, settings};
use relate_gram::normalize::normalize;
use relate_gram::strict::Input;

/// Run a `normalize` case from its directory.
pub fn run_normalize(case: &Case) -> Result<(), String> {
    let options = settings::normalize_options(&case.settings)?;
    let mut read = Vec::new();
    let single = case.dir.join("input.txt");
    if single.exists() {
        let bytes = std::fs::read(single).map_err(|e| format!("input.txt: {e}"))?;
        read.push(("input.gram".to_string(), bytes));
    }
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
    let (diags, got) = match normalize(&inputs, &[], &options) {
        Ok(done) => (done.warnings, Some(done.text)),
        Err(diags) => (diags, None),
    };
    let diags: Vec<_> = diags.into_iter().map(|d| d.diagnostic).collect();
    let (errors, _) = expect::split(&diags);
    let mut problems = Vec::new();
    if let Err(e) = expect::compare_diagnostics("Error", &case.errors(), &errors) {
        problems.push(e);
    }
    match (std::fs::read(case.dir.join("normalized.txt")), got) {
        (Ok(want), Some(got)) => {
            if want != got.as_bytes() {
                problems.push(first_difference(&want, got.as_bytes()));
            }
            let checked = relate_gram::check(got.as_bytes(), &options.load);
            if checked.has_errors() {
                problems.push(format!(
                    "the output does not pass check: {:?}",
                    checked.diagnostics
                ));
            }
            let again = [Input {
                name: "input.gram",
                bytes: got.as_bytes(),
            }];
            match normalize(&again, &[], &options) {
                Ok(done) if done.text == got => {}
                Ok(done) => problems.push(format!(
                    "a second run changed the output: {}",
                    first_difference(got.as_bytes(), done.text.as_bytes())
                )),
                Err(e) => problems.push(format!("a second run failed: {e:?}")),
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
