//! The `identify` kind (ADR-023 section 2.9, spec 017): the rules run on `input.txt` under the
//! case's writer prefix and first counter. A success is compared byte for byte with
//! `identified.txt` (and `mapping.txt`, the `old<TAB>new` lines of `--all`); a refusal lists its
//! diagnostics as `Error` nodes, and no `identified.txt` exists.
use super::case::Case;
use super::export::first_difference;
use super::{expect, settings};
use relate_gram::identify::{identify, Minter, Options};
use relate_gram::strict::Input;
use relate_gram::writer::Prefix;

/// Run an `identify` case from its directory.
pub fn run_identify(case: &Case) -> Result<(), String> {
    let read = |name: &str| std::fs::read(case.dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let input = read("input.txt")?;
    let s = settings::identify_settings(&case.settings)?;
    let minter = Minter {
        prefix: Prefix::parse(&s.prefix)?,
        start: s.start,
    };
    let options = Options {
        all: s.all,
        generator: s.generator,
    };
    let inputs = [Input {
        name: "input.gram",
        bytes: &input,
    }];
    let result = identify(&inputs, &options, None, Some(&minter));
    let refusal = case
        .dir
        .join("identified.txt")
        .exists()
        .then_some(())
        .is_none();
    match result {
        Ok(done) => {
            if refusal {
                return Err("the case expects a refusal, and identify succeeded".into());
            }
            let want = read("identified.txt")?;
            let got = done.text.unwrap_or_default().into_bytes();
            let mut problems = Vec::new();
            if got != want {
                problems.push(first_difference(&want, &got));
            }
            let mapping: String = done
                .mapping
                .iter()
                .map(|(a, b)| format!("{a}\t{b}\n"))
                .collect();
            match std::fs::read_to_string(case.dir.join("mapping.txt")) {
                Ok(m) if m != mapping => {
                    problems.push(format!("mapping.txt: expected {m:?}, got {mapping:?}"))
                }
                Err(_) if !mapping.is_empty() && s.all => {
                    problems.push("a mapping was produced and the case has no mapping.txt".into())
                }
                _ => {}
            }
            if !case.errors().is_empty() {
                problems.push("the case lists Error nodes and identify succeeded".into());
            }
            if problems.is_empty() {
                Ok(())
            } else {
                Err(problems.join("; "))
            }
        }
        Err(f) => {
            if !refusal {
                let codes: Vec<&str> = f.items.iter().map(|i| i.diagnostic.code).collect();
                return Err(format!(
                    "identify refused ({codes:?}), and the case expects a result"
                ));
            }
            let diags: Vec<_> = f.items.iter().map(|i| i.diagnostic.clone()).collect();
            let (errors, _) = expect::split(&diags);
            expect::compare_diagnostics("Error", &case.errors(), &errors)
        }
    }
}
