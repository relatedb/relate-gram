//! SPIKE-022: the text-only modules of relate-gram, compiled in place with no `relate`.
#![allow(dead_code, unused_imports)]
#[path = "../../../../../src/canonical.rs"]
pub mod canonical;
#[path = "../../../../../src/comments.rs"]
pub mod comments;
#[path = "../../../../../src/compose.rs"]
pub mod compose;
#[path = "../../../../../src/diagnostics.rs"]
pub mod diagnostics;
#[path = "../../../../../src/layout.rs"]
pub mod layout;
#[path = "../../../../../src/names.rs"]
pub mod names;
#[path = "../../../../../src/settings.rs"]
pub mod settings;
#[path = "../../../../../src/strict.rs"]
pub mod strict;
#[path = "../../../../../src/profile.rs"]
pub mod profile;
#[path = "../../../../../src/read.rs"]
pub mod read;
#[path = "../../../../../src/typed/mod.rs"]
pub mod typed;

/// `export.rs` needs a database; the one type `compose` takes from it is repeated here.
pub mod export {
    #[derive(Clone, Debug)]
    pub struct LayoutExport {
        pub root: String,
        pub files: Vec<(String, String)>,
    }
}

use diagnostics::Diagnostic;
use settings::LoadSettings;

/// The result of [`check`]: every error and warning, in source order.
#[derive(Clone, Debug)]
pub struct CheckReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl CheckReport {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

/// Parse and plan `source` as a load would, without a database. It finds every
/// error a load finds except those that depend on what a database holds (`match.*`), and none of
/// the warnings about a node that is only referenced (`id.reference-only`, which `load` still gives).
pub fn check(source: &[u8], settings: &LoadSettings) -> CheckReport {
    check_inner(source, settings, None)
}

/// [`check`], and `format.drift` for a file that is not written in `format` (ADR-021 section 2.5).
/// The file is read once for both.
pub fn check_format(
    source: &[u8],
    settings: &LoadSettings,
    format: canonical::TextFormat,
) -> CheckReport {
    check_inner(source, settings, Some(format))
}

fn check_inner(
    source: &[u8],
    settings: &LoadSettings,
    format: Option<canonical::TextFormat>,
) -> CheckReport {
    let (plan, low) = match read::read_lowered(source, settings) {
        Ok(p) => p,
        Err(f) => {
            return CheckReport {
                diagnostics: f.diagnostics,
            }
        }
    };
    // A node that is only referenced is not reported: gram reads a bare `(a)` as declaring the
    // node, and only the strict check of a stored graph asks for more (`check --join`).
    let mut diagnostics = plan.diagnostics.clone();
    if let Some(format) = format {
        diagnostics.extend(canonical::drift_of(source, &low, format));
    }
    diagnostics.sort_by_key(|d| d.span.map(|s| s.start).unwrap_or(usize::MAX));
    CheckReport { diagnostics }
}

pub use strict::{check_set, Input, SetDiagnostic, SetOptions, SetReport};
