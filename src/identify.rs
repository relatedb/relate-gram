//! The `identify` command's rules: give elements identifiers (ADR-023 section 2.9; spec 017).
//!
//! The input is one gram file, or the partition files of a layout directory. The rules read no
//! files and no writer state: the caller passes the texts and, when minted identifiers are needed,
//! the writer's prefix and first counter.
//!
//! By default the command names the elements that have no identifier and keeps every other
//! identifier (the canonical writer may spell it differently). With `--all` every element is renamed and every reference
//! rewritten. The work is done on the canonical model of a file (`canonical::Document`), so the
//! result is the canonical text (ADR-021) by construction.
//!
//! A run is two steps, so that the writer state is touched only when it is needed and only after
//! the input has passed every check that does not depend on it: [`prepare`] gates and plans the
//! input and says how many minted identifiers it needs; [`Prepared::finish`] assigns them and
//! returns the new texts.

use crate::canonical::{self, Document, End, Hop, Node, OutputForm, Pos, Prop, Unit};
use crate::comments::Notes;
use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::layout;
use crate::settings::LoadSettings;
use crate::strict::{self, Input, SetOptions};
use crate::writer::Prefix;
use std::collections::{HashMap, HashSet};

/// How a selected element gets its identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Generator {
    /// `<prefix>.<counter>` under the writer prefix (ADR-023 section 2.3).
    PrefixCounter,
    /// A node takes the value of its property of this name; a relationship takes a minted suffix.
    Property(String),
}

impl Generator {
    /// `prefix-counter` or `property:NAME`.
    pub fn parse(text: &str) -> Result<Generator, String> {
        if text == "prefix-counter" {
            return Ok(Generator::PrefixCounter);
        }
        if let Some(name) = text.strip_prefix("property:") {
            if !name.is_empty() {
                return Ok(Generator::Property(name.to_string()));
            }
        }
        Err(format!(
            "unknown generator `{text}`: the generators are `prefix-counter` and `property:NAME`"
        ))
    }

    pub fn label(&self) -> String {
        match self {
            Generator::PrefixCounter => "prefix-counter".to_string(),
            Generator::Property(n) => format!("property:{n}"),
        }
    }
}

/// What a run is asked to do.
#[derive(Clone, Debug)]
pub struct Options {
    /// Select every element, not only those with no identifier.
    pub all: bool,
    pub generator: Generator,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            all: false,
            generator: Generator::PrefixCounter,
        }
    }
}

/// The writer's prefix and the first counter to use.
#[derive(Clone, Debug)]
pub struct Minter {
    pub prefix: Prefix,
    pub start: u64,
}

/// One reason a run stopped: a diagnostic, and the input it belongs to when it has a position.
#[derive(Clone, Debug)]
pub struct FailureItem {
    pub input: Option<usize>,
    pub diagnostic: Diagnostic,
}

/// Why a run stopped. Nothing was written.
#[derive(Clone, Debug, Default)]
pub struct Failure {
    pub items: Vec<FailureItem>,
}

impl Failure {
    fn one(input: Option<usize>, diagnostic: Diagnostic) -> Failure {
        Failure {
            items: vec![FailureItem { input, diagnostic }],
        }
    }
    fn message(code: &'static str, message: impl Into<String>) -> Failure {
        Failure::one(None, Diagnostic::error_without_span(code, message))
    }
}

/// What a run read, kept and named (FR-009).
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub read: usize,
    pub kept: usize,
    pub named: usize,
    pub generator: String,
    /// The writer prefix, when a minted identifier was written.
    pub prefix: Option<String>,
    /// The first and last counter used, when a minted identifier was written.
    pub counters: Option<(u64, u64)>,
    /// The files whose text changed or that were removed.
    pub files: Vec<String>,
}

/// A file to write, or to remove when `text` is `None`.
#[derive(Clone, Debug)]
pub struct OutFile {
    pub name: String,
    pub text: Option<String>,
}

/// The outcome of a run.
#[derive(Clone, Debug, Default)]
pub struct Identified {
    pub files: Vec<OutFile>,
    pub report: Report,
    /// `(old, new)` for each renamed element that had an identifier, in the byte order of the old.
    pub mapping: Vec<(String, String)>,
    /// The counter after the last one used.
    pub next_counter: u64,
    /// For a single file: its whole new text, whether or not it differs from the input.
    pub text: Option<String>,
}

// ---- the flat model -----------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Ref {
    /// A node named by its identifier.
    Id(String),
    /// A node written in place: an index into `Prepared::nodes`.
    Node(usize),
}

#[derive(Clone, Debug)]
struct FNode {
    node: Node,
    /// The identifier the node was written with.
    orig: Option<String>,
    file: usize,
}

#[derive(Clone, Debug)]
struct FRel {
    id: Option<String>,
    ty: Option<String>,
    props: Vec<Prop>,
    source: Ref,
    target: Ref,
    pos: Pos,
    notes: Notes,
    file: usize,
}

#[derive(Clone, Debug)]
enum NodeSlot {
    /// A node written with this identifier, to be renamed (`--all`).
    Old(String),
    /// A node written without an identifier: an index into `nodes`.
    Anon(usize),
}

#[derive(Clone, Debug)]
enum RelSlot {
    /// A relationship written with this identifier, to be renamed (`--all`): the index of the
    /// occurrence its source is taken from.
    Old(String, usize),
    /// A relationship written without an identifier: an index into `rels`.
    Anon(usize),
}

/// An input that has passed the gate, with its plan. See [`prepare`].
pub struct Prepared {
    names: Vec<String>,
    texts: Vec<String>,
    layout_files: Option<u32>,
    record: Option<Vec<Prop>>,
    record_notes: Notes,
    /// The comments after the last element of each input.
    tails: Vec<Notes>,
    generator: Generator,
    keep: Vec<(usize, Unit)>,
    nodes: Vec<FNode>,
    rels: Vec<FRel>,
    touched: HashSet<usize>,
    node_slots: Vec<(NodeSlot, Option<String>)>,
    rel_slots: Vec<RelSlot>,
    existing: HashSet<String>,
    read: usize,
}

fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    match digits.as_bytes() {
        [] => false,
        [b'0'] => true,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}

/// The string a quoted gram string stands for.
fn unquote(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next()? {
            '\\' => '\\',
            '"' => '"',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            '/' => '/',
            _ => return None,
        });
    }
    Some(out)
}

/// The identifier a property value gives, or why it gives none.
fn identifier_of(p: &Prop) -> Result<String, String> {
    if p.embedding {
        return Err("it is an embedding, not a string or an integer".to_string());
    }
    // A text tag does not make a value different (ADR-025 section 2.3).
    let written = p.text.as_str();
    let plain;
    let t = match written.split_once('`') {
        Some((tag, rest)) if crate::typed::TEXT_TAGS.contains(&tag) => {
            plain = format!(
                "\"{}\"",
                rest.strip_suffix('`')
                    .unwrap_or(rest)
                    .replace("\\`", "`")
                    .replace('"', "\\\"")
            );
            plain.as_str()
        }
        _ => written,
    };
    let value = if is_integer(t) {
        t.to_string()
    } else if t.starts_with('"') {
        unquote(t).ok_or_else(|| "it is a string the command cannot read".to_string())?
    } else if t
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '@'))
        && !matches!(t, "true" | "false" | "null")
    {
        t.to_string()
    } else {
        return Err("it is not a string or an integer".to_string());
    };
    if value.is_empty() {
        return Err("it is empty".to_string());
    }
    if value.contains('~') {
        return Err("it contains `~`, which is reserved for relationship identifiers".to_string());
    }
    if layout::is_minted_form(&value) {
        return Err(
            "it takes the minted form of ADR-023 section 2.3, which is reserved".to_string(),
        );
    }
    Ok(value)
}

fn touches(u: &Unit, all: bool) -> bool {
    if all {
        return true;
    }
    match u {
        Unit::Node(n) => n.id.is_none(),
        Unit::Chain { start, hops } => {
            hops.len() > 1
                || matches!(start, End::Anon(_))
                || hops
                    .iter()
                    .any(|h| h.id.is_none() || matches!(h.to, End::Anon(_)))
        }
    }
}

/// One field of a mapping line, with backslash, tab, newline and carriage return written as `\\`,
/// `\t`, `\n` and `\r`, so that a line splits into its two fields at the one tab.
pub fn escape_mapping_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    for c in field.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}

/// The text of a mapping file: `old<TAB>new` per line, each field escaped.
pub fn mapping_text(mapping: &[(String, String)]) -> String {
    let mut text = String::new();
    for (old, new) in mapping {
        text.push_str(&escape_mapping_field(old));
        text.push('\t');
        text.push_str(&escape_mapping_field(new));
        text.push('\n');
    }
    text
}

/// The error at `node`'s position in input `file`. `indexes` holds one line index per input.
fn at(
    indexes: &[LineIndex],
    file: usize,
    pos: Pos,
    code: &'static str,
    message: String,
) -> FailureItem {
    let diagnostic = match pos.0 {
        Some((start, end)) => Diagnostic::error(code, indexes[file].span(start, end), message),
        None => Diagnostic::error_without_span(code, message),
    };
    FailureItem {
        input: Some(file),
        diagnostic,
    }
}

/// Gate and plan an input.
///
/// `inputs` is one file, or the partition files of a layout directory (the root file left out;
/// `layout_files` is then the number of files its root declares). The gate is the join rules of
/// ADR-020 and nothing more: an anonymous element, a misplaced one or an identifier that breaks the
/// shape rules does not stop the run (`check` reports them).
pub fn prepare(
    inputs: &[Input],
    options: &Options,
    layout_files: Option<u32>,
) -> Result<Prepared, Failure> {
    if layout_files.is_none() && inputs.len() != 1 {
        return Err(Failure::message(
            code::IDENTIFY_INPUT,
            "identify takes one file or one layout directory",
        ));
    }
    if let Some(n) = layout_files {
        if !layout::valid_files(u64::from(n)) {
            return Err(Failure::message(
                code::IDENTIFY_INPUT,
                format!(
                    "a layout has a power of two from 1 to {} partition files, found {n}",
                    layout::MAX_FILES
                ),
            ));
        }
    }
    // The gate reads each input; its parse is the one the canonical model is built from, so the
    // input is read once and no lowering outlives its input.
    let mut built: Vec<Option<Result<Document, String>>> =
        (0..inputs.len()).map(|_| None).collect();
    let report = strict::check_set_with(
        inputs,
        &LoadSettings::default(),
        &SetOptions::default(),
        &[],
        layout_files.map(|_| crate::layout::ROOT_FILE),
        &mut |i, low| {
            let text = std::str::from_utf8(inputs[i].bytes).unwrap_or_default();
            built[i] = Some(canonical::from_lowering(text, low));
        },
    )
    .map_err(|m| Failure::message(code::IDENTIFY_INPUT, m))?;
    if report.has_errors() {
        return Err(Failure {
            items: report
                .diagnostics
                .iter()
                .filter(|d| d.diagnostic.is_error())
                .map(|d| FailureItem {
                    input: Some(d.input),
                    diagnostic: d.diagnostic.clone(),
                })
                .collect(),
        });
    }

    let mut texts: Vec<String> = Vec::new();
    let mut docs: Vec<Document> = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        let text = String::from_utf8_lossy(input.bytes).into_owned();
        let doc = built[i]
            .take()
            .expect("an input without errors was read")
            .map_err(|reason| {
                Failure::one(
                    Some(i),
                    Diagnostic::error_without_span(code::CONSTRUCT_UNSUPPORTED, reason),
                )
            })?;
        texts.push(text);
        docs.push(doc);
    }
    let indexes: Vec<LineIndex> = texts
        .iter()
        .map(|t| LineIndex::new(t.as_bytes(), 0))
        .collect();
    let record = if layout_files.is_none() {
        docs[0].record.clone()
    } else {
        None
    };
    // A partition file has no header record.
    let record_notes = if layout_files.is_none() {
        docs[0].record_notes.clone()
    } else {
        Notes::default()
    };
    let tails: Vec<Notes> = docs.iter().map(|d| d.tail.clone()).collect();

    // One document: the units of every input, each remembering its input, in canonical order.
    let mut merged: Vec<Unit> = Vec::new();
    let mut tags: Vec<usize> = Vec::new();
    for (i, d) in docs.into_iter().enumerate() {
        for u in d.units {
            tags.push(i);
            merged.push(u);
        }
    }
    let order = canonical::sorted_indices(&merged);

    // Everything the input already defines, for the refusal of a reissued identifier, and the
    // number of elements.
    let mut existing: HashSet<String> = HashSet::new();
    let mut node_ids: HashSet<String> = HashSet::new();
    let mut anonymous = 0usize;
    let mut rel_ids: HashSet<String> = HashSet::new();
    for u in &merged {
        match u {
            Unit::Node(n) => match &n.id {
                Some(id) => {
                    node_ids.insert(id.clone());
                }
                None => anonymous += 1,
            },
            Unit::Chain { start, hops } => {
                let mut ends = vec![start];
                ends.extend(hops.iter().map(|h| &h.to));
                for e in ends {
                    match e {
                        End::Id(id) => {
                            node_ids.insert(id.clone());
                        }
                        End::Anon(_) => anonymous += 1,
                    }
                }
                for h in hops {
                    match &h.id {
                        Some(id) => {
                            rel_ids.insert(id.clone());
                        }
                        None => anonymous += 1,
                    }
                }
            }
        }
    }
    existing.extend(node_ids.iter().cloned());
    existing.extend(rel_ids.iter().cloned());
    let read = node_ids.len() + rel_ids.len() + anonymous;

    // Flatten the units the run touches.
    let mut keep: Vec<(usize, Unit)> = Vec::new();
    let mut nodes: Vec<FNode> = Vec::new();
    let mut rels: Vec<FRel> = Vec::new();
    let mut touched: HashSet<usize> = HashSet::new();
    for &ix in &order {
        let file = tags[ix];
        let u = &merged[ix];
        if !touches(u, options.all) {
            keep.push((file, u.clone()));
            continue;
        }
        touched.insert(file);
        match u {
            Unit::Node(n) => nodes.push(FNode {
                node: n.clone(),
                orig: n.id.clone(),
                file,
            }),
            Unit::Chain { start, hops } => {
                let mut refs: Vec<Ref> = Vec::new();
                let mut push_end = |e: &End, nodes: &mut Vec<FNode>| match e {
                    End::Id(id) => refs.push(Ref::Id(id.clone())),
                    End::Anon(n) => {
                        nodes.push(FNode {
                            node: n.clone(),
                            orig: None,
                            file,
                        });
                        refs.push(Ref::Node(nodes.len() - 1));
                    }
                };
                push_end(start, &mut nodes);
                for h in hops {
                    push_end(&h.to, &mut nodes);
                }
                for (i, h) in hops.iter().enumerate() {
                    let (a, b) = (refs[i].clone(), refs[i + 1].clone());
                    let (source, target) = if h.backward { (b, a) } else { (a, b) };
                    rels.push(FRel {
                        id: h.id.clone(),
                        ty: h.ty.clone(),
                        props: h.props.clone(),
                        source,
                        target,
                        pos: h.pos,
                        notes: h.notes.clone(),
                        file,
                    });
                }
            }
        }
    }

    // The slots to name, in the order of assignment.
    let mut node_slots: Vec<(NodeSlot, Option<String>)> = Vec::new();
    let mut rel_slots: Vec<RelSlot> = Vec::new();
    if options.all {
        let mut old: Vec<String> = node_ids.iter().cloned().collect();
        old.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        for id in old {
            node_slots.push((NodeSlot::Old(id), None));
        }
    }
    for (i, n) in nodes.iter().enumerate() {
        if n.orig.is_none() {
            node_slots.push((NodeSlot::Anon(i), None));
        }
    }
    if options.all {
        let mut first: HashMap<&str, usize> = HashMap::new();
        for (i, r) in rels.iter().enumerate() {
            if let Some(id) = &r.id {
                let defines = r.ty.is_some() || !r.props.is_empty();
                match first.get(id.as_str()) {
                    Some(&j) if rels[j].ty.is_some() || !rels[j].props.is_empty() => {}
                    Some(_) if !defines => {}
                    _ => {
                        first.insert(id.as_str(), i);
                    }
                }
            }
        }
        let mut old: Vec<(&str, usize)> = first.into_iter().collect();
        old.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        for (id, i) in old {
            rel_slots.push(RelSlot::Old(id.to_string(), i));
        }
    }
    for (i, r) in rels.iter().enumerate() {
        if r.id.is_none() {
            rel_slots.push(RelSlot::Anon(i));
        }
    }

    // A property generator: each selected node takes its value, checked now (it needs no writer).
    let mut failure = Failure::default();
    if let Generator::Property(name) = &options.generator {
        let mut taken: HashMap<String, usize> = HashMap::new();
        // The node a renamed identifier is read from: its defining occurrence, else the first.
        let mut by_old: HashMap<&str, usize> = HashMap::new();
        for (i, n) in nodes.iter().enumerate() {
            if let Some(id) = n.orig.as_deref() {
                match by_old.get(id) {
                    Some(&j) if nodes[j].node.defined || !n.node.defined => {}
                    _ => {
                        by_old.insert(id, i);
                    }
                }
            }
        }
        for slot in node_slots.iter_mut() {
            let own_old: Option<String> = match &slot.0 {
                NodeSlot::Old(id) => Some(id.clone()),
                NodeSlot::Anon(_) => None,
            };
            let ni: Option<usize> = match &slot.0 {
                NodeSlot::Anon(i) => Some(*i),
                NodeSlot::Old(id) => by_old.get(id.as_str()).copied(),
            };
            let Some(ni) = ni else {
                if let NodeSlot::Old(id) = &slot.0 {
                    failure.items.push(FailureItem {
                        input: None,
                        diagnostic: Diagnostic::error_without_span(
                            code::IDENTIFY_PROPERTY_MISSING,
                            format!(
                                "the node `{id}` is defined nowhere, so it has no property `{name}`"
                            ),
                        ),
                    });
                }
                continue;
            };
            let (file, pos) = (nodes[ni].file, nodes[ni].node.pos);
            let Some(prop) = nodes[ni].node.props.iter().find(|p| &p.key == name) else {
                failure.items.push(at(
                    &indexes,
                    file,
                    pos,
                    code::IDENTIFY_PROPERTY_MISSING,
                    format!("this node has no property `{name}`"),
                ));
                continue;
            };
            match identifier_of(prop) {
                Err(why) => failure.items.push(at(
                    &indexes,
                    file,
                    pos,
                    code::IDENTIFY_PROPERTY_UNUSABLE,
                    format!("the value of `{name}` cannot be an identifier: {why}"),
                )),
                Ok(v) => {
                    if let Some(&first) = taken.get(&v) {
                        failure.items.push(at(
                            &indexes,
                            file,
                            pos,
                            code::IDENTIFY_PROPERTY_DUPLICATE,
                            format!(
                                "the value `{v}` of `{name}` is also taken by the node at {}",
                                position(&indexes, nodes[first].file, nodes[first].node.pos)
                            ),
                        ));
                    } else if existing.contains(&v) && own_old.as_deref() != Some(v.as_str()) {
                        failure.items.push(at(
                            &indexes,
                            file,
                            pos,
                            code::IDENTIFY_PROPERTY_DUPLICATE,
                            format!(
                                "the value `{v}` of `{name}` is already the identifier of another \
                                 element"
                            ),
                        ));
                    } else {
                        taken.insert(v.clone(), ni);
                        slot.1 = Some(v);
                    }
                }
            }
        }
    }
    if !failure.items.is_empty() {
        return Err(failure);
    }

    Ok(Prepared {
        names: inputs.iter().map(|i| i.name.to_string()).collect(),
        texts,
        layout_files,
        record,
        record_notes,
        tails,
        generator: options.generator.clone(),
        keep,
        nodes,
        rels,
        touched,
        node_slots,
        rel_slots,
        existing,
        read,
    })
}

fn position(indexes: &[LineIndex], file: usize, pos: Pos) -> String {
    match pos.0 {
        Some((start, end)) => {
            let s = indexes[file].span(start, end);
            format!("line {}, column {}", s.line, s.column)
        }
        None => "an earlier position".to_string(),
    }
}

impl Prepared {
    /// How many minted identifiers a run needs: the nodes a `prefix-counter` run names, and every
    /// relationship it names (their suffixes are always minted).
    pub fn mints_needed(&self) -> u64 {
        let nodes = self
            .node_slots
            .iter()
            .filter(|(_, value)| value.is_none())
            .count();
        (nodes + self.rel_slots.len()) as u64
    }

    /// Assign the identifiers and return the new texts, or why the run is refused. `minter` is
    /// needed exactly when [`Prepared::mints_needed`] is more than zero.
    pub fn finish(self, minter: Option<&Minter>) -> Result<Identified, Failure> {
        let needed = self.mints_needed();
        if needed > 0 && minter.is_none() {
            return Err(Failure::message(
                code::IDENTIFY_INPUT,
                "a writer prefix is needed to name these elements",
            ));
        }
        if let Some(m) = minter {
            if needed > 0 && m.start.checked_add(needed).is_none() {
                return Err(Failure::message(
                    code::IDENTIFY_INPUT,
                    format!(
                        "the counter {} cannot number {needed} more element(s) without running \
                         out of counters; take a new prefix (--prefix)",
                        m.start
                    ),
                ));
            }
        }
        let mut counter = minter.map_or(0, |m| m.start);
        let mut take = |m: &Minter| -> String {
            let id = m.prefix.identifier(counter);
            counter += 1;
            id
        };
        let mut reissued: Option<String> = None;

        // Nodes.
        let mut node_map: HashMap<String, String> = HashMap::new();
        let mut anon_new: HashMap<usize, String> = HashMap::new();
        let mut mapping: Vec<(String, String)> = Vec::new();
        for (slot, value) in &self.node_slots {
            let new = match value {
                Some(v) => v.clone(),
                None => {
                    let id = take(minter.expect("checked above"));
                    if reissued.is_none() && self.existing.contains(&id) {
                        reissued = Some(id.clone());
                    }
                    id
                }
            };
            match slot {
                NodeSlot::Old(old) => {
                    mapping.push((old.clone(), new.clone()));
                    node_map.insert(old.clone(), new);
                }
                NodeSlot::Anon(i) => {
                    anon_new.insert(*i, new);
                }
            }
        }
        let node_id = |i: usize| -> String {
            match &self.nodes[i].orig {
                Some(id) => node_map.get(id).cloned().unwrap_or_else(|| id.clone()),
                None => anon_new[&i].clone(),
            }
        };
        let resolve = |r: &Ref| -> String {
            match r {
                Ref::Id(id) => node_map.get(id).cloned().unwrap_or_else(|| id.clone()),
                Ref::Node(i) => node_id(*i),
            }
        };

        // Relationships: the source with its final identifier, `~`, and a minted suffix.
        let mut rel_map: HashMap<String, String> = HashMap::new();
        let mut rel_anon: HashMap<usize, String> = HashMap::new();
        for slot in &self.rel_slots {
            let (i, old) = match slot {
                RelSlot::Old(id, i) => (*i, Some(id)),
                RelSlot::Anon(i) => (*i, None),
            };
            let suffix = take(minter.expect("checked above"));
            let id = format!("{}~{suffix}", resolve(&self.rels[i].source));
            if reissued.is_none() && self.existing.contains(&id) {
                reissued = Some(id.clone());
            }
            match old {
                Some(old) => {
                    mapping.push((old.clone(), id.clone()));
                    rel_map.insert(old.clone(), id);
                }
                None => {
                    rel_anon.insert(i, id);
                }
            }
        }
        if let Some(id) = reissued {
            let m = minter.expect("a minted identifier was taken");
            return Err(Failure::message(
                code::IDENTIFY_REISSUE,
                format!(
                    "the prefix {} with the counter {} would reissue the identifier `{id}`, which \
                     the input already defines; take a new prefix (--prefix) or a later --start",
                    m.prefix, m.start
                ),
            ));
        }
        mapping.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));

        // The units, each with the input it came from.
        let mut units: Vec<(usize, Unit)> = self.keep.clone();
        for (i, n) in self.nodes.iter().enumerate() {
            units.push((
                n.file,
                Unit::Node(Node {
                    id: Some(node_id(i)),
                    labels: n.node.labels.clone(),
                    props: n.node.props.clone(),
                    // A reference to an identifier stays one; only an element that had no
                    // identifier becomes a definition.
                    defined: n.node.defined || n.orig.is_none(),
                    pos: n.node.pos,
                    notes: n.node.notes.clone(),
                }),
            ));
        }
        for (i, r) in self.rels.iter().enumerate() {
            let id = match &r.id {
                Some(old) => rel_map.get(old).cloned().unwrap_or_else(|| old.clone()),
                None => rel_anon[&i].clone(),
            };
            units.push((
                r.file,
                Unit::Chain {
                    start: End::Id(resolve(&r.source)),
                    hops: vec![Hop {
                        id: Some(id),
                        ty: r.ty.clone(),
                        props: r.props.clone(),
                        backward: false,
                        to: End::Id(resolve(&r.target)),
                        pos: r.pos,
                        notes: r.notes.clone(),
                    }],
                },
            ));
        }

        let named = self.node_slots.len() + self.rel_slots.len();
        let mut report = Report {
            read: self.read,
            kept: self.read.saturating_sub(named),
            named,
            generator: self.generator.label(),
            ..Report::default()
        };
        if let Some(m) = minter {
            if needed > 0 {
                report.prefix = Some(m.prefix.to_string());
                report.counters = Some((m.start, m.start + needed - 1));
            }
        }

        let (files, text) = match self.layout_files {
            None => {
                let (files, text) = self.single_file(units);
                (files, Some(text))
            }
            Some(n) => (self.partition_files(units, n)?, None),
        };
        report.files = files.iter().map(|f| f.name.clone()).collect();
        Ok(Identified {
            files,
            report,
            mapping,
            next_counter: counter,
            text,
        })
    }

    fn single_file(&self, units: Vec<(usize, Unit)>) -> (Vec<OutFile>, String) {
        let doc = Document {
            record: self.record.clone(),
            units: units.into_iter().map(|(_, u)| u).collect(),
            record_notes: self.record_notes.clone(),
            tail: self.tails[0].clone(),
        };
        let text = canonical::write(&doc, OutputForm::Multiline);
        if text == self.texts[0] {
            return (Vec::new(), text);
        }
        (
            vec![OutFile {
                name: self.names[0].clone(),
                text: Some(text.clone()),
            }],
            text,
        )
    }

    /// Group the units by the partition file their identifier selects, and say which files change:
    /// those that held a touched unit and those that receive a unit from another file.
    fn partition_files(
        &self,
        units: Vec<(usize, Unit)>,
        files: u32,
    ) -> Result<Vec<OutFile>, Failure> {
        let mut groups: HashMap<String, Vec<Unit>> = HashMap::new();
        let mut dirty: HashSet<String> = self
            .touched
            .iter()
            .map(|&i| self.names[i].clone())
            .collect();
        for (file, u) in units {
            let id = match &u {
                Unit::Node(n) => n.id.clone(),
                Unit::Chain { hops, .. } => hops.first().and_then(|h| h.id.clone()),
            };
            let Some(id) = id else {
                return Err(Failure::message(
                    code::IDENTIFY_INPUT,
                    "an element has no identifier after naming; this is a bug in identify",
                ));
            };
            let name = layout::file_name(layout::partition_of_identifier(&id, files), files);
            if name != self.names[file] {
                dirty.insert(name.clone());
                dirty.insert(self.names[file].clone());
            }
            groups.entry(name).or_default().push(u);
        }
        let mut out: Vec<OutFile> = Vec::new();
        let mut names: Vec<String> = dirty.into_iter().collect();
        names.sort();
        for name in names {
            let before = self.names.iter().position(|n| *n == name);
            let tail = before.map_or_else(Notes::default, |i| self.tails[i].clone());
            let held = groups.remove(&name);
            // A file whose elements all leave is kept for the comments at its end.
            match held.or_else(|| (!tail.0.is_empty()).then(Vec::new)) {
                Some(units) => {
                    let text = canonical::write(
                        &Document {
                            record: None,
                            units,
                            record_notes: Notes::default(),
                            tail,
                        },
                        OutputForm::Multiline,
                    );
                    if before.is_none_or(|i| self.texts[i] != text) {
                        out.push(OutFile {
                            name,
                            text: Some(text),
                        });
                    }
                }
                None => {
                    if before.is_some() {
                        out.push(OutFile { name, text: None });
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Gate, plan and finish in one step, for callers that already hold the writer's prefix.
pub fn identify(
    inputs: &[Input],
    options: &Options,
    layout_files: Option<u32>,
    minter: Option<&Minter>,
) -> Result<Identified, Failure> {
    prepare(inputs, options, layout_files)?.finish(minter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(text: &str) -> String {
        let inputs = [Input {
            name: "g.gram",
            bytes: text.as_bytes(),
        }];
        let minter = Minter {
            prefix: Prefix::parse("w4k2m7qxa3c").unwrap(),
            start: 1,
        };
        identify(&inputs, &Options::default(), None, Some(&minter))
            .unwrap_or_else(|f| panic!("{:?}", f.items[0].diagnostic.message))
            .text
            .unwrap()
    }

    #[test]
    fn an_anonymous_node_is_selected_and_a_named_one_is_not() {
        let out = named("(a {})\n(:B)\n");
        assert!(
            out.contains("(a {})") && out.contains("(w4k2m7qxa3c.1:B)"),
            "{out}"
        );
    }

    #[test]
    fn mapping_fields_escape_what_would_break_a_line() {
        let text = mapping_text(&[("a\tb\nc\\d\re".to_string(), "x".to_string())]);
        assert_eq!(text, "a\\tb\\nc\\\\d\\re\tx\n");
        assert_eq!(text.matches('\t').count(), 1);
    }

    #[test]
    fn a_bare_empty_node_is_selected() {
        let out = named("()\n");
        assert!(out.contains("(w4k2m7qxa3c.1 {})"), "{out}");
    }

    #[test]
    fn an_inline_anonymous_end_becomes_its_own_statement() {
        let out = named("(a {})\n(a)-[:R]->(:B)\n");
        assert!(out.contains("(w4k2m7qxa3c.1:B)"), "{out}");
        assert!(
            out.contains("(a)-[`a~w4k2m7qxa3c.2`:R]->(w4k2m7qxa3c.1)"),
            "{out}"
        );
    }

    #[test]
    fn a_backward_hop_takes_its_stored_source() {
        let out = named("(a {})\n(b {})\n(a)<-[:R]-(b)\n");
        assert!(out.contains("(b)-[`b~w4k2m7qxa3c.1`:R]->(a)"), "{out}");
    }

    #[test]
    fn a_chain_is_split_one_statement_per_hop() {
        let out = named("(a {})\n(b {})\n(a)-[:R]->(:M)-[:R]->(b)\n");
        assert_eq!(out.matches("-[").count(), 2, "{out}");
        assert!(out.contains("(w4k2m7qxa3c.1:M)"), "{out}");
        assert_eq!(
            out.matches("(w4k2m7qxa3c.1:M)").count(),
            1,
            "defined once: {out}"
        );
    }
}
