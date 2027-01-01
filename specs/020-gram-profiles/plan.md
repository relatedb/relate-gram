# Implementation Plan: Gram profiles

**Branch**: `claude/accept-adr-025` | **Spec**: [spec.md](./spec.md) | **Decision**: [ADR-025](../../design/adr/ADR-025-gram-profiles.md)

## Approach

The profile is a change in two places per language: the reader that turns a literal into a value
(`profile`), and the one function that writes a value as text. Every writer already goes through the
latter, so quoting and escaping change once.

| Concern | Rust | Python, TypeScript |
|---|---|---|
| String spellings, tags (2.2, 2.3) | `src/profile.rs` (`convert_scalar`), `src/typed/` (text tags) | `profile`, `typed` |
| Writing strings (2.2, 2.7) | `src/names.rs` (`value_text`), used by `canonical` and `export` | `canonical`, `export` |
| Text-tag equality | `src/compose.rs` | `compose` |
| `normalize` default form, `--strip-comments` (2.4) | new `src/normalize.rs` | new in `export`/`normalize` |
| `fix` (2.5) | `src/fix.rs`, `src/fix_frame.rs` | `fix` (Python only) |
| Settings, CLI, help | `settings.rs`, `main.rs`, `help.rs` | `settings` |

The default form of `normalize` is an edit of the source text: one replacement per literal the data
profile does not accept, so order, layout and comments survive without being rebuilt. Several files
are joined as the multiline form already joins them, under one header record.

Conformance cases are written first (Constitution VI) and hold the three implementations together.

## Constitution check

- II (strictness): the documented exception for an unrecognized tag is withdrawn; the amendment
  names the one lossy report that remains for text tags (`value.tag-dropped` on `load`).
- III (identity), IV (no silent loss), V (public API only): unchanged.
- VI (test first): cases before code.
