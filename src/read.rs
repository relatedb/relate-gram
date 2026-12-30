//! Reading gram bytes through gram-frame (ADR-016 section 2.1).
//!
//! Input handling that is not gram stays here: the input must be valid UTF-8 (a bad byte is an
//! error at its position), and a file with a syntax error or a missing token reports those
//! diagnostics and nothing else, so no value is read from a malformed tree (ADR-007 section 2.2,
//! ADR-016 section 2.2). A clean file is lowered to a frame and the Relate profile applied.

use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::profile::{self, LoadPlan, Source};
use crate::settings::LoadSettings;
use gram_frame::{lower, Code as FrameCode};

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// The diagnostics of a file that could not be read: up to the cap, with the total found.
#[derive(Debug)]
pub struct Malformed {
    pub diagnostics: Vec<Diagnostic>,
    pub total: usize,
}

/// A file that is readable (no syntax error), and what the profile made of it.
pub(crate) fn read(input: &[u8], settings: &LoadSettings) -> Result<LoadPlan, Malformed> {
    read_lowered(input, settings).map(|(plan, _)| plan)
}

/// As [`read`], and the lowering the plan was made from, for a caller that needs both.
pub(crate) fn read_lowered(
    input: &[u8],
    settings: &LoadSettings,
) -> Result<(LoadPlan, gram_frame::Lowering), Malformed> {
    let (body, base) = match input.strip_prefix(BOM) {
        Some(rest) => (rest, BOM.len()),
        None => (input, 0),
    };
    let index = LineIndex::new(body, base);
    let text = match std::str::from_utf8(input) {
        Ok(t) => t,
        Err(e) => {
            let at = e.valid_up_to().saturating_sub(base);
            let span = index.span(at, at + e.error_len().unwrap_or(1));
            return Err(Malformed {
                diagnostics: vec![Diagnostic::error(
                    code::INPUT_ENCODING,
                    span,
                    "the input is not valid UTF-8",
                )],
                total: 1,
            });
        }
    };

    let low = lower(text);
    let mut syntax: Vec<Diagnostic> = low
        .diagnostics
        .iter()
        .filter_map(|d| {
            let span = index.span(
                d.span.start.saturating_sub(base),
                d.span.end.saturating_sub(base),
            );
            match d.code {
                FrameCode::SyntaxError => {
                    Some(Diagnostic::error(code::PARSE_ERROR, span, "syntax error"))
                }
                FrameCode::MissingToken => {
                    let what = d.message.strip_prefix("missing ").unwrap_or(&d.message);
                    Some(Diagnostic::error(
                        code::PARSE_MISSING,
                        span,
                        format!("expected {what}"),
                    ))
                }
                _ => None,
            }
        })
        .collect();
    if !syntax.is_empty() {
        syntax.sort_by_key(|d| d.span.map(|s| s.start));
        let total = syntax.len();
        // A failure keeps one diagnostic whatever the cap: callers read an empty list as success.
        syntax.truncate(settings.max_diagnostics.max(1));
        return Err(Malformed {
            diagnostics: syntax,
            total,
        });
    }

    let src = Source {
        text,
        index: &index,
        base,
    };
    let plan = profile::build(&low, &src, settings);
    Ok((plan, low))
}
