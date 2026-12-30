//! The layout of a graph kept as a directory of partition files (ADR-022), and the identifier
//! shape rules of the storage profile (ADR-023 section 2.7).
//!
//! Pure functions: the partition of an identifier, the names of the files, the root file's record,
//! and the checks a layout directory adds. Reading and writing files is the command's job.

use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::settings::LoadSettings;
use gram_frame::lower;
use gram_value::Value;

/// The name of the root file at the top of a layout directory (ADR-022 section 2.2).
pub const ROOT_FILE: &str = "root.gram";
/// The kind of the root file's record (ADR-003 section 2.3).
pub const ROOT_KIND: &str = "composite-property-graph";
/// The only partition rule: SHA-256 of the partition key, top bits (ADR-022 section 2.3).
pub const PARTITION_RULE: &str = "sha256";
/// The number of files of a new layout (ADR-022 section 2.2).
pub const DEFAULT_FILES: u32 = 4096;
/// The most files a layout has.
pub const MAX_FILES: u32 = 65_536;

/// The lines of the `.gitignore` written beside a layout: the files Relate keeps beside a graph.
pub const GITIGNORE: &str = ".relate/\n.relate.lock\n.relate.writer\n";

/// Whether `n` is a number of files a layout may have: a power of two from 1 to 65,536.
pub fn valid_files(n: u64) -> bool {
    (1..=MAX_FILES as u64).contains(&n) && n.is_power_of_two()
}

// ---- SHA-256 (FIPS 180-4) ---------------------------------------------------------------------
//
// Python and Node have SHA-256 in their standard libraries and Rust has not; the digest of a short
// key is all the layout needs, so it is written here and checked against the published vectors in
// the unit tests and against `sha256sum` by the conformance collection.

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, b) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

// ---- partitions and names ---------------------------------------------------------------------

/// The partition key of an identifier: the text before its first `~`, or all of it (ADR-023
/// section 2.4). A node is placed by its own identifier, a relationship by its start node's.
pub fn partition_key(identifier: &str) -> &str {
    identifier.split('~').next().unwrap_or(identifier)
}

/// The partition number of a key for `files` partitions (ADR-022 section 2.3): the top bits of
/// the first two bytes of the SHA-256 digest of the key's UTF-8 text. `files` is a power of two
/// from 1 to 65,536.
pub fn partition_of(key: &str, files: u32) -> u32 {
    debug_assert!(valid_files(files as u64));
    let d = sha256(key.as_bytes());
    let top16 = u16::from_be_bytes([d[0], d[1]]) as u32;
    let k = files.trailing_zeros();
    if k == 0 {
        0
    } else {
        top16 >> (16 - k)
    }
}

/// The partition of an identifier: [`partition_of`] its [`partition_key`].
pub fn partition_of_identifier(identifier: &str, files: u32) -> u32 {
    partition_of(partition_key(identifier), files)
}

fn width(files: u32) -> usize {
    format!("{:x}", files.saturating_sub(1)).len()
}

/// The file name of partition `n` of `files` (ADR-022 section 2.4): `p`, the number in lowercase
/// hexadecimal zero-padded to the width of the largest, and `.gram`.
pub fn file_name(n: u32, files: u32) -> String {
    format!("p{:0w$x}.gram", n, w = width(files))
}

/// The partition number a file name stands for under `files`, when it is named as ADR-022
/// section 2.4 names the files of that layout; `None` for any other name.
pub fn parse_file_name(name: &str, files: u32) -> Option<u32> {
    let digits = name.strip_prefix('p')?.strip_suffix(".gram")?;
    if digits.len() != width(files)
        || !digits
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let n = u32::from_str_radix(digits, 16).ok()?;
    (n < files).then_some(n)
}

// ---- the root file ----------------------------------------------------------------------------

/// What a root file says about the layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    /// The number of files, when it is a valid one.
    pub files: Option<u32>,
}

/// Whether `bytes` is the text of a root file: a record whose `kind` is the layout kind
/// (ADR-003 section 2.3). A file that does not parse is not one.
pub fn is_root(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let low = lower(text);
    low.frame
        .row(0)
        .and_then(|r| r.props.get("kind"))
        .is_some_and(|v| matches!(v, Value::String(s) if s == ROOT_KIND))
}

/// The properties of a root file beyond the three that describe the layout: the header record of
/// the graph the directory holds, when it has one (ADR-024 section 2.4).
pub(crate) fn root_header(bytes: &[u8]) -> Vec<(String, Value)> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    let low = lower(text);
    let Some(row) = low.frame.row(0) else {
        return Vec::new();
    };
    row.props
        .iter()
        .filter(|(k, _)| !matches!(k.as_str(), "kind" | "files" | "partition"))
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

/// Read a root file and report what is wrong with it (`layout.root`, ADR-022 section 2.6), and
/// any other record property as not stored (`file.record-not-stored`, ADR-003 section 2.3).
pub fn check_root(bytes: &[u8]) -> (Root, Vec<Diagnostic>) {
    let mut out = Vec::new();
    let mut root = Root { files: None };
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    let base = bytes.len() - body.len();
    let index = LineIndex::new(body, base);
    let Ok(text) = std::str::from_utf8(bytes) else {
        out.push(Diagnostic::error_without_span(
            code::LAYOUT_ROOT,
            "the root file is not valid UTF-8",
        ));
        return (root, out);
    };
    let low = lower(text);
    let span = |r: &std::ops::Range<usize>| {
        index.span(r.start.saturating_sub(base), r.end.saturating_sub(base))
    };
    let Some(row) = low.frame.row(0) else {
        out.push(Diagnostic::error_without_span(
            code::LAYOUT_ROOT,
            "the root file has no record",
        ));
        return (root, out);
    };
    let props = low.provenance.props_of(0);
    let at = |key: &str| {
        props
            .iter()
            .find(|p| p.key == key)
            .map(|p| span(&p.value_span))
    };

    if !matches!(row.props.get("kind"), Some(Value::String(k)) if k == ROOT_KIND) {
        let message = format!("the root file's `kind` must be `{ROOT_KIND}`");
        out.push(match at("kind") {
            Some(s) => Diagnostic::error(code::LAYOUT_ROOT, s, message),
            None => Diagnostic::error_without_span(code::LAYOUT_ROOT, message),
        });
    }
    match row.props.get("files") {
        Some(Value::Integer(n)) if *n > 0 && valid_files(*n as u64) => root.files = Some(*n as u32),
        Some(other) => {
            let message = format!(
                "`files` must be a power of two from 1 to {MAX_FILES}, found {}",
                other.to_text().unwrap_or_else(|_| "that value".to_string())
            );
            out.push(match at("files") {
                Some(s) => Diagnostic::error(code::LAYOUT_ROOT, s, message),
                None => Diagnostic::error_without_span(code::LAYOUT_ROOT, message),
            });
        }
        None => out.push(Diagnostic::error_without_span(
            code::LAYOUT_ROOT,
            "the root file has no `files`: the number of partition files",
        )),
    }
    match row.props.get("partition") {
        Some(Value::String(s)) if s == PARTITION_RULE => {}
        Some(other) => {
            let shown = match other {
                Value::String(s) => s.clone(),
                v => v.to_text().unwrap_or_default(),
            };
            let message =
                format!("`partition` is `{shown}`; this tool knows only `{PARTITION_RULE}`");
            out.push(match at("partition") {
                Some(s) => Diagnostic::error(code::LAYOUT_ROOT, s, message),
                None => Diagnostic::error_without_span(code::LAYOUT_ROOT, message),
            });
        }
        None => out.push(Diagnostic::error_without_span(
            code::LAYOUT_ROOT,
            format!("the root file has no `partition`; this tool knows only `{PARTITION_RULE}`"),
        )),
    }
    // The other keys are the graph's header record (ADR-024 section 2.4): their values follow
    // the rules of any file's record. The kind is the layout's, which no graph file may have.
    // Nothing else reads the root as a file, so a syntax error after the record is reported here.
    match crate::read::read(bytes, &LoadSettings::default()) {
        Ok(plan) => out.extend(
            plan.diagnostics
                .into_iter()
                .filter(|d| d.is_error() && d.code != code::FILE_KIND),
        ),
        Err(m) => out.extend(m.diagnostics),
    }
    // The root file holds no elements.
    if low.frame.rows().len() > 1 {
        let first = low.provenance.rows().get(1).map(|r| span(&r.span));
        let message = "the root file holds the record only; elements belong in partition files";
        out.push(match first {
            Some(s) => Diagnostic::error(code::LAYOUT_ROOT, s, message),
            None => Diagnostic::error_without_span(code::LAYOUT_ROOT, message),
        });
    }
    // Any other property of the record is not stored (ADR-003 section 2.3).
    let others: Vec<&str> = props
        .iter()
        .map(|p| p.key.as_str())
        .filter(|k| !matches!(*k, "kind" | "files" | "partition"))
        .collect();
    if !others.is_empty() {
        let first = props
            .iter()
            .find(|p| !matches!(p.key.as_str(), "kind" | "files" | "partition"))
            .map(|p| span(&p.key_span));
        let message = format!(
            "the record's properties are not stored: {}",
            others.join(", ")
        );
        out.push(match first {
            Some(s) => Diagnostic::warning(code::FILE_RECORD_NOT_STORED, s, message),
            None => Diagnostic::warning_without_span(code::FILE_RECORD_NOT_STORED, message),
        });
    }
    (root, out)
}

// ---- identifier shape (ADR-023 sections 2.3 and 2.4) --------------------------------------------

/// Whether a root prefix is `w` followed by 8 to 10 characters of `a-z2-7`.
fn root_prefix_ok(p: &str) -> bool {
    let Some(rest) = p.strip_prefix('w') else {
        return false;
    };
    (8..=10).contains(&rest.len())
        && rest
            .bytes()
            .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
}

/// The root prefix of an identifier in the minted form (`<prefix>.<digits>`, ADR-023 section 2.3):
/// `Some(prefix before any `_`)` for a minted-form identifier, `None` for any other.
pub(crate) fn minted_root(id: &str) -> Option<&str> {
    let (prefix, digits) = id.rsplit_once('.')?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !prefix.starts_with('w')
        || !prefix
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return None;
    }
    Some(prefix.split('_').next().unwrap_or(prefix))
}

/// Whether `id` is in the minted form `<prefix>.<digits>` (ADR-023 section 2.3), whatever its prefix.
pub fn is_minted_form(id: &str) -> bool {
    minted_root(id).is_some()
}

/// The shape errors of an identifier (ADR-023 section 2.7): `id.prefix-shape` for a minted-form
/// identifier whose root prefix breaks the form. `what` names the part, for the message.
fn prefix_error(id: &str, what: &str) -> Option<String> {
    let root = minted_root(id)?;
    (!root_prefix_ok(root)).then(|| {
        format!(
            "{what} `{id}` is in the minted form, but its root prefix `{root}` is not `w` and 8 to 10 \
             characters of a-z2-7; that form is reserved for minted identifiers"
        )
    })
}

/// The shape errors of a node identifier: `(code, message)` pairs.
pub fn node_shape(id: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if id.contains('~') {
        out.push((
            code::ID_TILDE_IN_NODE,
            format!(
                "the node identifier `{id}` contains `~`, which is reserved for relationship \
                 identifiers"
            ),
        ));
    }
    if let Some(m) = prefix_error(id, "the node identifier") {
        out.push((code::ID_PREFIX_SHAPE, m));
    }
    out
}

/// The shape errors of a relationship identifier and its start node's identifier (`None` when the
/// start node has none).
pub fn relationship_shape(id: &str, start: Option<&str>) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let parts: Vec<&str> = id.split('~').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        out.push((
            code::ID_RELATIONSHIP_SHAPE,
            format!(
                "the relationship identifier `{id}` must be the start node's identifier, one `~`, \
                 and a suffix"
            ),
        ));
        return out;
    }
    if let Some(start) = start {
        if parts[0] != start {
            out.push((
                code::ID_SOURCE_MISMATCH,
                format!(
                    "the relationship identifier `{id}` starts with `{}`, but its start node is \
                     `{start}`",
                    parts[0]
                ),
            ));
        }
    }
    if let Some(m) = prefix_error(parts[0], "the source part of") {
        out.push((code::ID_PREFIX_SHAPE, m));
    }
    if let Some(m) = prefix_error(parts[1], "the suffix part of") {
        out.push((code::ID_PREFIX_SHAPE, m));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(d: [u8; 32]) -> String {
        d.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_published_vectors() {
        assert_eq!(
            hex(sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        let million_a = vec![b'a'; 1_000_000];
        assert_eq!(
            hex(sha256(&million_a)),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn files_must_be_powers_of_two() {
        for n in [1, 2, 256, 4096, 65_536] {
            assert!(valid_files(n));
        }
        for n in [0, 3, 100, 65_537, 131_072] {
            assert!(!valid_files(n));
        }
    }

    #[test]
    fn names_and_partitions() {
        assert_eq!(file_name(0, 1), "p0.gram");
        assert_eq!(file_name(255, 256), "pff.gram");
        assert_eq!(file_name(4095, 4096), "pfff.gram");
        assert_eq!(file_name(0, 4096), "p000.gram");
        assert_eq!(file_name(65_535, 65_536), "pffff.gram");
        assert_eq!(parse_file_name("p0a3.gram", 4096), Some(0xa3));
        assert_eq!(parse_file_name("p0A3.gram", 4096), None);
        assert_eq!(parse_file_name("pa3.gram", 4096), None);
        assert_eq!(parse_file_name("p100.gram", 256), None);
        assert_eq!(parse_file_name("p03.gram", 2), None);
        assert_eq!(parse_file_name("p1.gram", 2), Some(1));
        assert_eq!(parse_file_name("p2.gram", 2), None);
    }

    #[test]
    fn partitions_refine() {
        // The number at 2^(k+1) files is twice the number at 2^k plus the next bit.
        for key in [
            "a",
            "ada",
            "w4k2m7qxa3c_2.17",
            "crm_0123456789abcdef0123",
            "é",
        ] {
            let mut prev = partition_of(key, 1);
            assert_eq!(prev, 0);
            for k in 1..=16u32 {
                let n = partition_of(key, 1 << k);
                assert_eq!(n >> 1, prev, "{key} at {k}");
                prev = n;
            }
        }
    }

    #[test]
    fn partition_keys() {
        assert_eq!(partition_key("a"), "a");
        assert_eq!(partition_key("a~r1"), "a");
        assert_eq!(partition_of_identifier("a~r1", 256), partition_of("a", 256));
    }

    #[test]
    fn shapes() {
        assert!(node_shape("ada").is_empty());
        assert!(node_shape("w4k2m7qxa3c_2.17").is_empty());
        assert_eq!(node_shape("a~b")[0].0, "id.tilde-in-node");
        assert_eq!(node_shape("w1.5")[0].0, "id.prefix-shape");
        assert_eq!(node_shape("wendy.2")[0].0, "id.prefix-shape");
        assert!(node_shape("w.5x").is_empty());
        assert!(relationship_shape("a~r1", Some("a")).is_empty());
        assert_eq!(
            relationship_shape("ar1", Some("a"))[0].0,
            "id.relationship-shape"
        );
        assert_eq!(
            relationship_shape("a~b~c", Some("a"))[0].0,
            "id.relationship-shape"
        );
        assert_eq!(
            relationship_shape("~r", Some("a"))[0].0,
            "id.relationship-shape"
        );
        assert_eq!(
            relationship_shape("b~r", Some("a"))[0].0,
            "id.source-mismatch"
        );
        assert!(
            relationship_shape("w4k2m7qxa3c_2.17~w4k2m7qxa3c_2.5", Some("w4k2m7qxa3c_2.17"))
                .is_empty()
        );
        assert_eq!(
            relationship_shape("a~w1.5", Some("a"))[0].0,
            "id.prefix-shape"
        );
    }
}
