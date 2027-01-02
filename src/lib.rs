//! Load gram files into a Relate database and export a Relate database as gram.
//!
//! Behavior is decided by the ADRs under `design/adr/`; see
//! `specs/001-phase1-load-export/` for the specification and contracts.

#![forbid(unsafe_code)]

pub mod canonical;
pub(crate) mod comments;
pub mod compose;
pub mod diagnostics;
pub mod export;
pub mod fix;
pub(crate) mod fix_frame;
pub mod identify;
pub mod layout;
pub(crate) mod load;
pub mod matching;
pub mod names;
pub mod normalize;
pub(crate) mod profile;
pub(crate) mod read;
pub mod render;
pub mod replace;
pub mod settings;
pub mod strict;
pub mod typed;
pub mod writer;

use diagnostics::{code, Diagnostic};
pub use export::{export, export_layout, ExportFailure, LayoutExport};
use relate::Connection;
use settings::LoadSettings;
pub use strict::{
    check_set, check_set_layouts, has_record, joined_text, missing_ids, Input, SetDiagnostic,
    SetOptions, SetReport,
};

/// What a successful load did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadCounts {
    pub nodes_created: usize,
    pub nodes_updated: usize,
    pub relationships_created: usize,
    pub relationships_updated: usize,
    /// Elements created without an identifier (ADR-004).
    pub elements_without_identifier: usize,
    /// Nodes created only because they were referenced (ADR-001 section 2.3).
    pub reference_only_nodes: usize,
    pub tags_dropped: usize,
    /// Annotations of the file stored on nodes, written or updated (ADR-019 section 2.7).
    pub annotations_on_nodes: usize,
    /// Annotations of the file stored on relationships.
    pub annotations_on_relationships: usize,
}

/// A successful load: warnings and counts.
#[derive(Clone, Debug)]
pub struct LoadReport {
    pub diagnostics: Vec<Diagnostic>,
    pub counts: LoadCounts,
}

/// A failed load. The database is unchanged.
#[derive(Clone, Debug, thiserror::Error)]
#[error("the load failed with {total} diagnostic(s)")]
pub struct LoadFailure {
    /// Up to `max_diagnostics`, in source order.
    pub diagnostics: Vec<Diagnostic>,
    /// How many errors were found before the cap.
    pub total: usize,
}

impl LoadFailure {
    /// Errors first (capped, with `total` their number), then warnings (capped),
    /// each in source order.
    fn new(diagnostics: Vec<Diagnostic>, max: usize) -> Self {
        let (mut errors, mut warnings): (Vec<_>, Vec<_>) =
            diagnostics.into_iter().partition(Diagnostic::is_error);
        let total = errors.len();
        errors.truncate(max);
        warnings.truncate(max);
        errors.extend(warnings);
        LoadFailure {
            diagnostics: errors,
            total,
        }
    }
}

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
    // A text tag is a fault only of a load, which cannot keep it (ADR-025 section 2.3).
    diagnostics.retain(|d| d.code != code::VALUE_TAG_DROPPED);
    if let Some(format) = format {
        diagnostics.extend(canonical::drift_of(source, &low, format));
    }
    diagnostics.sort_by_key(|d| d.span.map(|s| s.start).unwrap_or(usize::MAX));
    CheckReport { diagnostics }
}

/// Load gram text into the database behind `conn` (contracts/library-api.md).
pub fn load(
    conn: &mut Connection,
    source: &[u8],
    settings: &LoadSettings,
) -> Result<LoadReport, LoadFailure> {
    if conn.in_transaction() {
        return Err(LoadFailure::new(
            vec![Diagnostic::error_without_span(
                code::LOAD_IN_TRANSACTION,
                "the connection is already in a transaction; commit or roll it back first",
            )],
            settings.max_diagnostics,
        ));
    }
    let plan = read::read(source, settings).map_err(|f| LoadFailure {
        diagnostics: f.diagnostics,
        total: f.total,
    })?;
    if plan.has_errors() {
        return Err(LoadFailure::new(plan.diagnostics, settings.max_diagnostics));
    }
    let written = load::write(conn, &plan, settings).map_err(|errors| {
        let mut all = plan.diagnostics.clone();
        all.extend(errors);
        LoadFailure::new(all, settings.max_diagnostics)
    })?;

    let mut diagnostics = plan.diagnostics.clone();
    diagnostics.extend(written.warnings.iter().cloned());
    let anonymous = plan
        .nodes
        .iter()
        .filter(|n| profile::node_identity(n, settings).is_none())
        .count()
        + plan
            .rels
            .iter()
            .filter(|r| r.annotation.is_none() && profile::rel_identity(r, settings).is_none())
            .count();
    if anonymous > 0 {
        diagnostics.push(Diagnostic::warning_without_span(
            code::LOAD_ANONYMOUS,
            format!("{anonymous} element(s) were loaded without an identifier"),
        ));
    }
    diagnostics.sort_by_key(|d| d.span.map(|s| s.start).unwrap_or(usize::MAX));
    let counts = LoadCounts {
        nodes_created: written.nodes_created,
        nodes_updated: written.nodes_updated,
        relationships_created: written.relationships_created,
        relationships_updated: written.relationships_updated,
        elements_without_identifier: anonymous,
        reference_only_nodes: written.warnings.len(),
        tags_dropped: diagnostics
            .iter()
            .filter(|d| d.code == code::VALUE_TAG_DROPPED)
            .count(),
        annotations_on_nodes: plan
            .rels
            .iter()
            .filter(|r| r.annotation == Some(profile::Annotates::Node))
            .count(),
        annotations_on_relationships: plan
            .rels
            .iter()
            .filter(|r| matches!(r.annotation, Some(profile::Annotates::Relationship(_))))
            .count(),
    };
    Ok(LoadReport {
        diagnostics,
        counts,
    })
}

/// Test hooks. Not part of the public API.
#[doc(hidden)]
pub mod __test_support {
    /// Read bytes as a load would, up to the point where the file is known to be readable: the
    /// check of ADR-007 section 2.2, now made by gram-frame (ADR-016).
    pub fn parse(input: &[u8], max_diagnostics: usize) -> Result<(), SyntaxFailure> {
        let settings = crate::settings::LoadSettings {
            max_diagnostics,
            ..Default::default()
        };
        crate::read::read(input, &settings)
            .map(|_| ())
            .map_err(|m| SyntaxFailure {
                diagnostics: m.diagnostics,
                total: m.total,
            })
    }

    /// The diagnostics of a file that could not be read: up to the cap, with the total found.
    #[derive(Debug)]
    pub struct SyntaxFailure {
        pub diagnostics: Vec<crate::diagnostics::Diagnostic>,
        pub total: usize,
    }
    /// The conversion of an embedding's elements, for the conformance runner (spec 006).
    pub use crate::typed::elements::{narrow, widen};
}
