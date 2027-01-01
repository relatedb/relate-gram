//! `sum`, `merge` and `part`: graphs combined and divided as text, with no database (ADR-024).
//!
//! An input is one file or one directory. Each input is first held to the join rules of
//! `check --join` (ADR-020), its files are parsed into the elements of the multiline writer
//! (ADR-021), and the elements of all inputs are then renamed (`sum`), combined by identifier
//! (`merge`), or divided into the partition files of a layout directory (`part`).

use crate::canonical::{self, prop_of, Document, End, Hop, Node, OutputForm, Prop, Unit};
use crate::comments::Notes;
use crate::diagnostics::{code, Diagnostic, LineIndex, Span};
use crate::export::LayoutExport;
use crate::layout;
use crate::names;
use crate::settings::LoadSettings;
use crate::strict::{self, check_set_with, Input, SetDiagnostic, SetOptions};
use gram_value::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// One input: a file, or the files of a directory in the order they are read.
#[derive(Clone, Debug)]
pub struct Source<'a> {
    /// The files that hold elements.
    pub files: Vec<Input<'a>>,
    /// The root file, when the input is a layout directory.
    pub root: Option<Input<'a>>,
}

/// What a command found and, unless it has errors, what it made.
#[derive(Clone, Debug, Default)]
pub struct Composed {
    /// `input` numbers the files of all inputs in order, each input's root file before its others.
    pub diagnostics: Vec<SetDiagnostic>,
    /// The text of `sum` and `merge`.
    pub text: Option<String>,
    /// The files of `part`.
    pub layout: Option<LayoutExport>,
    /// Identifiers `sum` renamed.
    pub renamed: usize,
    /// Property values `merge` replaced with a different one.
    pub replaced_values: usize,
    /// Relationship types `merge` replaced with a different one.
    pub replaced_types: usize,
}

impl Composed {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.diagnostic.is_error())
    }
}

/// Where something was written: a file, and the bytes of it.
#[derive(Clone, Copy, Debug)]
struct Place {
    file: usize,
    at: (usize, usize),
}

/// The header record of one input.
struct Header {
    place: Place,
    props: Vec<(String, Value)>,
}

/// One input as read: its units with the file of each, its header record, and the comments that
/// belong to no element.
struct Read {
    units: Vec<(usize, Unit)>,
    header: Option<Header>,
    comments: Loose,
}

/// The comments of the header record, of its keys, and after the last element.
#[derive(Default)]
struct Loose {
    record: Notes,
    keys: Vec<(String, Notes)>,
    tail: Notes,
}

impl Loose {
    fn take(&mut self, doc: &Document) {
        self.record.absorb(&doc.record_notes);
        for p in doc.record.iter().flatten() {
            self.keys.push((p.key.clone(), p.notes.clone()));
        }
        self.tail.absorb(&doc.tail);
    }
}

/// Put the comments of every input's header record on `record`, and return those of the record
/// itself and of the end of the file. A comment of a key the result lacks stays with the record.
fn combined_comments(read: &[Read], record: &mut Option<Vec<Prop>>) -> (Notes, Notes) {
    let (mut own, mut tail) = (Notes::default(), Notes::default());
    for r in read {
        own.absorb(&r.comments.record);
        for (key, notes) in &r.comments.keys {
            match record.iter_mut().flatten().find(|p| &p.key == key) {
                Some(p) => p.notes.absorb(notes),
                None => own.absorb(notes),
            }
        }
        tail.absorb(&r.comments.tail);
    }
    (own, tail)
}

/// The files of all inputs, for messages and positions.
#[derive(Default)]
struct Files<'a> {
    all: Vec<Input<'a>>,
    /// The line index of each file and the length of its byte order mark, built once: a file
    /// can have as many diagnostics as it has elements.
    lines: Vec<(LineIndex, usize)>,
}

impl<'a> Files<'a> {
    fn push(&mut self, file: Input<'a>) {
        let body = file
            .bytes
            .strip_prefix(&[0xEF, 0xBB, 0xBF][..])
            .unwrap_or(file.bytes);
        let base = file.bytes.len() - body.len();
        self.lines.push((LineIndex::new(body, base), base));
        self.all.push(file);
    }

    fn span(&self, p: Place) -> Span {
        let (index, base) = &self.lines[p.file];
        index.span(p.at.0.saturating_sub(*base), p.at.1.saturating_sub(*base))
    }

    fn at(&self, p: Place) -> String {
        let s = self.span(p);
        format!("{}:{}:{}", self.all[p.file].name, s.line, s.column)
    }

    fn error(&self, p: Place, code: &'static str, message: String) -> SetDiagnostic {
        SetDiagnostic {
            input: p.file,
            diagnostic: Diagnostic::error(code, self.span(p), message),
        }
    }

    fn warning(&self, p: Place, code: &'static str, message: String) -> SetDiagnostic {
        SetDiagnostic {
            input: p.file,
            diagnostic: Diagnostic::warning(code, self.span(p), message),
        }
    }
}

fn place(file: usize, pos: canonical::Pos) -> Place {
    Place {
        file,
        at: pos.0.unwrap_or_default(),
    }
}

/// Read and gate every input. `open` holds back the errors for references that no file of the
/// input defines, which `merge` decides once the inputs are combined.
fn read<'a>(
    sources: &[Source<'a>],
    settings: &LoadSettings,
    open: bool,
) -> Result<(Files<'a>, Vec<Read>, Vec<SetDiagnostic>), String> {
    let mut files = Files::default();
    let mut out: Vec<SetDiagnostic> = Vec::new();
    let mut read: Vec<Read> = Vec::new();
    for source in sources {
        let mut header: Option<Header> = None;
        let mut held: Option<String> = None;
        let mut loose = Loose::default();
        if let Some(root) = source.root {
            if let Some(doc) = std::str::from_utf8(root.bytes)
                .ok()
                .and_then(|t| canonical::from_source(t).ok())
            {
                loose.take(&doc);
            }
            let index = files.all.len();
            files.push(root);
            let (_, diags) = layout::check_root(root.bytes);
            out.extend(
                diags
                    .into_iter()
                    .filter(Diagnostic::is_error)
                    .map(|d| SetDiagnostic {
                        input: index,
                        diagnostic: d,
                    }),
            );
            held = Some(root.name.to_string());
            let mut props = layout::root_header(root.bytes);
            if !props.is_empty() {
                props.push(("kind".to_string(), Value::String("property-graph".into())));
                header = Some(Header {
                    place: Place {
                        file: index,
                        at: (0, 0),
                    },
                    props,
                });
            }
        }
        let first = files.all.len();
        source.files.iter().for_each(|f| files.push(*f));
        let mut units: Vec<(usize, Unit)> = Vec::new();
        let mut failures: Vec<SetDiagnostic> = Vec::new();
        let report = check_set_with(
            &source.files,
            settings,
            &SetOptions::default(),
            &[],
            held.as_deref(),
            &mut |i, low| {
                let input = source.files[i];
                let text = std::str::from_utf8(input.bytes).unwrap_or_default();
                match canonical::from_lowering(text, low) {
                    Ok(doc) => {
                        loose.take(&doc);
                        units.extend(doc.units.into_iter().map(|u| (first + i, u)));
                    }
                    Err(reason) => failures.push(SetDiagnostic {
                        input: first + i,
                        diagnostic: Diagnostic::error_without_span(
                            code::CONSTRUCT_UNSUPPORTED,
                            reason,
                        ),
                    }),
                }
                if header.is_none() {
                    if let (Some(_), Some(row)) =
                        (strict::record_span(input.bytes, low), low.frame.row(0))
                    {
                        let at = low.provenance.rows()[0].record_span.clone();
                        header = Some(Header {
                            place: Place {
                                file: first + i,
                                at: at.map(|r| (r.start, r.end)).unwrap_or_default(),
                            },
                            props: row
                                .props
                                .iter()
                                .map(|(k, v)| (k.to_string(), v.clone()))
                                .collect(),
                        });
                    }
                }
            },
        )?;
        let mut errors = false;
        for mut d in report.diagnostics {
            let c = d.diagnostic.code;
            if c == code::FILE_RECORD_NOT_STORED || c == code::ID_REFERENCE_ONLY {
                continue;
            }
            if open && (c == code::ID_UNDEFINED_REFERENCE || c == code::ID_REL_NEVER_DEFINED) {
                continue;
            }
            errors |= d.diagnostic.is_error();
            d.input += first;
            out.push(d);
        }
        // A file the check rejects has a reason of its own for having no text.
        if !errors {
            out.extend(failures);
        }
        read.push(Read {
            units,
            header,
            comments: loose,
        });
    }
    Ok((files, read, out))
}

// ---- walking the elements ---------------------------------------------------------------------

/// The identifier of one end.
fn end_id(e: &End) -> Option<&str> {
    match e {
        End::Id(id) => Some(id),
        End::Anon(_) => None,
    }
}

/// The hops of a chain as `(hop index, start identifier, end identifier)`, following the arrows.
fn ends<'a>(start: &'a End, hops: &'a [Hop]) -> Vec<(Option<&'a str>, Option<&'a str>)> {
    let mut left = start;
    hops.iter()
        .map(|h| {
            let (a, b) = if h.backward {
                (&h.to, left)
            } else {
                (left, &h.to)
            };
            left = &h.to;
            (end_id(a), end_id(b))
        })
        .collect()
}

/// Call `f` for every identifier of a unit: where it was written, and whether it names a
/// relationship.
fn identifiers<'a>(file: usize, u: &'a Unit, f: &mut dyn FnMut(&'a str, Place, bool)) {
    match u {
        Unit::Node(n) => {
            if let Some(id) = &n.id {
                f(id, place(file, n.pos), false);
            }
        }
        Unit::Chain { start, hops } => {
            let at = hops.first().map(|h| h.pos).unwrap_or_default();
            if let End::Id(id) = start {
                f(id, place(file, at), false);
            }
            for h in hops {
                if let End::Id(id) = &h.to {
                    f(id, place(file, h.pos), false);
                }
                if let Some(id) = &h.id {
                    f(id, place(file, h.pos), true);
                }
            }
        }
    }
}

// ---- sum: renaming ----------------------------------------------------------------------------

/// `name#7` gives `("name", Some("7"))`; anything else is the whole identifier and no counter.
/// The digits are kept as text, so a counter has no largest value.
fn counter(id: &str) -> (&str, Option<&str>) {
    if let Some((base, digits)) = id.rsplit_once('#') {
        let number = !digits.is_empty()
            && !digits.starts_with('0')
            && digits != "1"
            && digits.bytes().all(|b| b.is_ascii_digit());
        if number {
            return (base, Some(digits));
        }
    }
    (id, None)
}

/// The number after `digits`, in decimal.
fn next_number(digits: &str) -> String {
    let nines = digits.len() - digits.trim_end_matches('9').len();
    let head = &digits[..digits.len() - nines];
    let mut out = match head.as_bytes().last() {
        Some(last) => format!("{}{}", &head[..head.len() - 1], (last + 1) as char),
        None => "1".to_string(),
    };
    out.extend(std::iter::repeat_n('0', nines));
    out
}

/// Free counters. For each base, a number known to be taken points at a later one to try, so
/// that a run of taken numbers is walked once and not once for every collision.
#[derive(Default)]
struct Counters(HashMap<String, HashMap<String, String>>);

impl Counters {
    /// The first `base#n` after the number `after` that is not taken.
    fn free(&mut self, base: &str, after: &str, taken: &HashSet<String>) -> String {
        let skip = self.0.entry(base.to_string()).or_default();
        let mut n = next_number(after);
        let mut walked = Vec::new();
        let found = loop {
            if let Some(later) = skip.get(&n) {
                let later = later.clone();
                walked.push(std::mem::replace(&mut n, later));
                continue;
            }
            let candidate = format!("{base}#{n}");
            if !taken.contains(&candidate) {
                break candidate;
            }
            let later = next_number(&n);
            walked.push(std::mem::replace(&mut n, later));
        };
        for w in walked {
            skip.insert(w, n.clone());
        }
        found
    }
}

fn rename_unit(u: &mut Unit, names: &HashMap<String, String>) {
    let apply = |id: &mut String| {
        if let Some(new) = names.get(id) {
            *id = new.clone();
        }
    };
    let apply_end = |e: &mut End| {
        if let End::Id(id) = e {
            apply(id);
        }
    };
    match u {
        Unit::Node(n) => n.id.iter_mut().for_each(apply),
        Unit::Chain { start, hops } => {
            apply_end(start);
            for h in hops {
                h.id.iter_mut().for_each(apply);
                apply_end(&mut h.to);
            }
        }
    }
}

/// Give every identifier that an earlier input already uses a new one (ADR-024 section 2.2).
fn rename(files: &Files, read: &mut [Read], out: &mut Vec<SetDiagnostic>) -> usize {
    // Every identifier of every input is reserved before any new one is chosen.
    let mut taken: HashSet<String> = HashSet::new();
    for input in read.iter() {
        for (file, u) in &input.units {
            identifiers(*file, u, &mut |id, _, _| {
                taken.insert(id.to_string());
            });
        }
    }
    let originals = taken.clone();
    let mut earlier: HashSet<String> = HashSet::new();
    let mut renamed = 0;
    let mut counters = Counters::default();
    for input in read.iter_mut() {
        // In byte order, so that a node is named before the relationships that start at it.
        let mut ids: BTreeMap<String, Place> = BTreeMap::new();
        let mut starts: HashMap<String, String> = HashMap::new();
        for (file, u) in &input.units {
            identifiers(*file, u, &mut |id, at, _| {
                ids.entry(id.to_string()).or_insert(at);
            });
            if let Unit::Chain { start, hops } = u {
                for (h, (from, _)) in hops.iter().zip(ends(start, hops)) {
                    if let (Some(id), Some(from)) = (&h.id, from) {
                        starts.insert(id.clone(), from.to_string());
                    }
                }
            }
        }
        let mut names: HashMap<String, String> = HashMap::new();
        for (id, at) in &ids {
            let follows = starts.get(id).and_then(|from| {
                let suffix = id.strip_prefix(from.as_str())?.strip_prefix('~')?;
                let new = names.get(from)?;
                Some(format!("{new}~{suffix}"))
            });
            let wanted = match follows {
                Some(wanted) => wanted,
                None if earlier.contains(id) => id.clone(),
                None => continue,
            };
            let new = if !taken.contains(&wanted) {
                wanted
            } else {
                let (base, n) = counter(&wanted);
                let free = counters.free(base, n.unwrap_or("1"), &taken);
                if n.is_some() && !originals.contains(base) {
                    out.push(files.warning(
                        *at,
                        code::ID_COUNTER_WITHOUT_BASE,
                        format!(
                            "`{wanted}` is in use, so it became `{free}`; no input has `{base}`, \
                             so the number may be part of the name"
                        ),
                    ));
                }
                free
            };
            taken.insert(new.clone());
            names.insert(id.clone(), new);
        }
        earlier.extend(ids.into_keys());
        renamed += names.len();
        for (_, u) in &mut input.units {
            rename_unit(u, &names);
        }
    }
    renamed
}

// ---- combining elements -----------------------------------------------------------------------

fn endpoints_differ(files: &Files, at: Place, id: &str, first: Place) -> SetDiagnostic {
    files.error(
        at,
        code::ID_ENDPOINTS_DIFFER,
        format!(
            "this relationship connects different nodes than `{id}` at {}",
            files.at(first)
        ),
    )
}

/// The relationship of one identifier, across the files and inputs that mention it.
struct Rel {
    at: Place,
    input: usize,
    defined: bool,
    hop: Hop,
    start: End,
}

#[derive(Default)]
struct Graph {
    nodes: BTreeMap<String, Node>,
    rels: BTreeMap<String, Rel>,
    /// Identified relationships of chains through anonymous nodes: their input, their place
    /// and whether the chain defines them.
    chained: BTreeMap<String, (usize, Place, bool)>,
    /// The first place each node identifier appears.
    mentions: BTreeMap<String, Place>,
    /// Identifiers of nodes written as statements of their own.
    standalone: BTreeSet<String>,
    /// Anonymous elements and chains through anonymous nodes, as written.
    rest: Vec<Unit>,
    replaced_values: usize,
    replaced_types: usize,
}

/// Unite properties: a later value replaces an earlier one whole.
fn unite(into: &mut Vec<Prop>, from: Vec<Prop>, replaced: &mut usize) {
    for p in from {
        match into.iter_mut().find(|q| q.key == p.key) {
            Some(q) => {
                let mut notes = std::mem::take(&mut q.notes);
                notes.absorb(&p.notes);
                // Values that differ only in a text tag are one value (ADR-025 section 2.3).
                match crate::names::same_value(&q.text, &p.text) {
                    Some(text) => q.text = text,
                    None if *q != p => {
                        *replaced += 1;
                        *q = p;
                    }
                    None => {}
                }
                q.notes = notes;
            }
            None => into.push(p),
        }
    }
}

impl Graph {
    fn node(&mut self, n: Node) {
        let Some(id) = n.id.clone() else { return };
        self.standalone.insert(id.clone());
        match self.nodes.get_mut(&id) {
            Some(have) => {
                for l in n.labels {
                    if !have.labels.contains(&l) {
                        have.labels.push(l);
                    }
                }
                unite(&mut have.props, n.props, &mut self.replaced_values);
                have.defined |= n.defined;
                have.notes.absorb(&n.notes);
            }
            None => {
                self.nodes.insert(id, n);
            }
        }
    }

    fn rel(
        &mut self,
        files: &Files,
        input: usize,
        at: Place,
        start: End,
        hop: Hop,
        out: &mut Vec<SetDiagnostic>,
    ) {
        let id = hop.id.clone().unwrap_or_default();
        let defined = hop.ty.is_some();
        if let Some(&(from, first, _)) = self.chained.get(&id) {
            if from != input {
                out.push(endpoints_differ(files, at, &id, first));
                return;
            }
        }
        let Some(have) = self.rels.get_mut(&id) else {
            self.rels.insert(
                id,
                Rel {
                    at,
                    input,
                    defined,
                    hop,
                    start,
                },
            );
            return;
        };
        let same = |a: &End, b: &End| end_id(a).is_some() && end_id(a) == end_id(b);
        // Within one input the join rules have already compared the two.
        if have.input != input && !(same(&have.start, &start) && same(&have.hop.to, &hop.to)) {
            out.push(endpoints_differ(files, at, &id, have.at));
            return;
        }
        have.input = input;
        if !defined {
            have.hop.notes.absorb(&hop.notes);
            unite(&mut have.hop.props, hop.props, &mut self.replaced_values);
            return;
        }
        if !have.defined {
            let mut hop = hop;
            let mut notes = std::mem::take(&mut have.hop.notes);
            notes.absorb(&hop.notes);
            hop.notes = notes;
            have.at = at;
            have.start = start;
            have.hop = hop;
            have.defined = true;
            return;
        }
        have.hop.notes.absorb(&hop.notes);
        if have.hop.ty != hop.ty {
            self.replaced_types += 1;
            have.hop.ty = hop.ty;
        }
        unite(&mut have.hop.props, hop.props, &mut self.replaced_values);
    }

    /// Combine the elements of every input, in input order.
    fn combine(files: &Files, read: Vec<Read>, out: &mut Vec<SetDiagnostic>) -> Graph {
        let mut g = Graph::default();
        // A node in one place and a relationship in another cannot be combined.
        let mut kinds: HashMap<&str, (bool, Place, usize)> = HashMap::new();
        let mut reported: HashSet<&str> = HashSet::new();
        for (input, r) in read.iter().enumerate() {
            for (file, u) in &r.units {
                identifiers(*file, u, &mut |id, at, rel| match kinds.get(id) {
                    Some((was, first, from)) => {
                        if *was != rel && *from != input && reported.insert(id) {
                            let (was, is) = if rel {
                                ("node", "relationship")
                            } else {
                                ("relationship", "node")
                            };
                            out.push(files.error(
                                at,
                                code::ID_KIND_CONFLICT,
                                format!(
                                    "`{id}` was first used as a {was}, at {}, and cannot be used \
                                     as a {is}",
                                    files.at(*first)
                                ),
                            ));
                        }
                    }
                    None => {
                        kinds.insert(id, (rel, at, input));
                    }
                });
            }
        }
        drop(kinds);
        drop(reported);
        for (input, r) in read.into_iter().enumerate() {
            for (file, u) in r.units {
                identifiers(file, &u, &mut |id, at, rel| {
                    if !rel {
                        g.mentions.entry(id.to_string()).or_insert(at);
                    }
                });
                match u {
                    Unit::Node(n) if n.id.is_some() => g.node(n),
                    Unit::Chain { start, mut hops } if hops.len() == 1 && hops[0].id.is_some() => {
                        let hop = hops.remove(0);
                        let at = place(file, hop.pos);
                        g.rel(files, input, at, start, hop, out);
                    }
                    Unit::Chain { start, hops } => {
                        // A chain through anonymous nodes is written once; its identified
                        // relationships still take part in the comparison of endpoints.
                        g.chain(files, input, file, &hops, out);
                        g.rest.push(Unit::Chain { start, hops });
                    }
                    other => g.rest.push(other),
                }
            }
        }
        g
    }

    /// The identified relationships of a chain that stays as written: one that another input
    /// also mentions cannot be the same relationship, since an anonymous node matches no other.
    fn chain(
        &mut self,
        files: &Files,
        input: usize,
        file: usize,
        hops: &[Hop],
        out: &mut Vec<SetDiagnostic>,
    ) {
        for h in hops {
            let Some(id) = &h.id else { continue };
            let at = place(file, h.pos);
            let other = self
                .chained
                .get(id)
                .map(|&(from, first, _)| (from, first))
                .or_else(|| self.rels.get(id).map(|r| (r.input, r.at)));
            match other {
                Some((from, first)) if from != input => {
                    out.push(endpoints_differ(files, at, id, first))
                }
                _ => {
                    let have = self.chained.entry(id.clone()).or_insert((input, at, false));
                    have.2 |= h.ty.is_some();
                }
            }
        }
    }

    /// Warnings for what no input defines.
    fn unresolved(&self, files: &Files, out: &mut Vec<SetDiagnostic>) {
        for (id, at) in &self.mentions {
            if !self.nodes.get(id).is_some_and(|n| n.defined) {
                out.push(files.warning(
                    *at,
                    code::ID_UNDEFINED_REFERENCE,
                    format!("`{id}` is referenced but no input defines it"),
                ));
            }
        }
        let single = self.rels.iter().map(|(id, r)| (id, r.at, r.defined));
        let chained = self
            .chained
            .iter()
            .filter(|(id, _)| !self.rels.contains_key(*id))
            .map(|(id, &(_, at, defined))| (id, at, defined));
        for (id, at, defined) in single.chain(chained) {
            if !defined {
                out.push(files.warning(
                    at,
                    code::ID_REL_NEVER_DEFINED,
                    format!("the relationship `{id}` is referenced but no input defines it"),
                ));
            }
        }
    }

    fn units(self) -> Vec<Unit> {
        let mut units = self.rest;
        let mut rels = self.rels;
        let ends: HashSet<String> = rels
            .values()
            .flat_map(|r| [end_id(&r.start), end_id(&r.hop.to)])
            .flatten()
            .map(str::to_string)
            .collect();
        // The first relationship naming each node, in identifier order, built when first needed.
        let mut first: Option<HashMap<String, String>> = None;
        for (id, n) in self.nodes {
            // A reference to an undefined node is a statement only where nothing else names it.
            if n.defined || (self.standalone.contains(&id) && !ends.contains(&id)) {
                units.push(Unit::Node(n));
            } else if !n.notes.0.is_empty() {
                // The reference is not written, so its comments go to a relationship that
                // names the node.
                let first = first.get_or_insert_with(|| {
                    let mut named = HashMap::new();
                    for (key, r) in &rels {
                        for end in [end_id(&r.start), end_id(&r.hop.to)].into_iter().flatten() {
                            named.entry(end.to_string()).or_insert_with(|| key.clone());
                        }
                    }
                    named
                });
                if let Some(r) = first.get(&id).and_then(|key| rels.get_mut(key)) {
                    r.hop.notes.absorb(&n.notes);
                }
            }
        }
        for r in rels.into_values() {
            let mut hop = r.hop;
            hop.backward = false;
            units.push(Unit::Chain {
                start: r.start,
                hops: vec![hop],
            });
        }
        units
    }
}

// ---- header records ---------------------------------------------------------------------------

/// The type of a header value: a gram list holds one.
fn type_of(v: &Value) -> String {
    match v {
        Value::Integer(_) | Value::BigInteger(_) => "integer".into(),
        Value::Decimal(_) | Value::BigDecimal(_) => "float".into(),
        Value::Boolean(_) => "boolean".into(),
        Value::String(_) => "string".into(),
        Value::Tagged(t) if !crate::typed::TEXT_TAGS.contains(&t.tag()) => {
            format!("`{}` value", t.tag())
        }
        Value::Tagged(_) => "string".into(),
        Value::Range(_) => "range".into(),
        Value::Measurement(_) => "measurement".into(),
        Value::Array(_) => "list".into(),
        _ => "map".into(),
    }
}

/// The values one key has in the headers, combined as `sum` does (ADR-024 section 2.2).
fn accumulate(files: &Files, key: &str, values: &[(Place, Value)]) -> Result<Prop, SetDiagnostic> {
    let written = |at: Place, v: &Value| {
        prop_of(key, v).map_err(|reason| files.error(at, code::CONSTRUCT_UNSUPPORTED, reason))
    };
    let (first_at, first) = &values[0];
    let first = written(*first_at, first)?;
    let mut one = Some(first.clone());
    for (at, v) in &values[1..] {
        let next = written(*at, v)?;
        one = one.and_then(|mut have| {
            have.text = crate::names::same_value(&have.text, &next.text)?;
            Some(have)
        });
    }
    if let Some(one) = one {
        return Ok(one);
    }
    let conflict = |at: Place, what: String| {
        files.error(
            at,
            code::HEADER_TYPE_CONFLICT,
            format!(
                "the header key `{key}` {what}, unlike its value at {}; one list holds one type",
                files.at(*first_at)
            ),
        )
    };
    let mut items: Vec<Value> = Vec::new();
    // The place of each value in `items`, by its text without a text tag.
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut kind: Option<String> = None;
    for (at, v) in values {
        let list = match v {
            Value::Array(list) => list.clone(),
            other => vec![other.clone()],
        };
        for item in list {
            let is = type_of(&item);
            if matches!(&item, Value::Tagged(t) if t.tag() == "embedding") {
                return Err(conflict(*at, "is an `embedding` that differs".into()));
            }
            if matches!(item, Value::Array(_)) {
                return Err(conflict(*at, "is a list of lists".into()));
            }
            match &kind {
                Some(have) if *have != is => {
                    return Err(conflict(
                        *at,
                        format!("has type {is} here and type {have} before it"),
                    ))
                }
                Some(_) => {}
                None => kind = Some(is),
            }
            let plain = written(*at, &crate::names::without_text_tag(&item))?.text;
            match seen.get(&plain) {
                Some(&i) => {
                    if matches!(&item, Value::Tagged(_)) {
                        items[i] = item;
                    }
                }
                None => {
                    seen.insert(plain, items.len());
                    items.push(item);
                }
            }
        }
    }
    written(*first_at, &Value::Array(items))
}

/// The value one key has in the headers where a later value wins. Values that differ only in a text tag
/// are one value, which keeps its tag (ADR-025 section 2.3).
fn latest(files: &Files, key: &str, values: &[(Place, Value)]) -> Result<Prop, SetDiagnostic> {
    let written = |at: Place, v: &Value| {
        prop_of(key, v).map_err(|reason| files.error(at, code::CONSTRUCT_UNSUPPORTED, reason))
    };
    let (first_at, first) = &values[0];
    let mut one = written(*first_at, first)?;
    for (at, v) in &values[1..] {
        let mut next = written(*at, v)?;
        if let Some(text) = crate::names::same_value(&one.text, &next.text) {
            next.text = text;
        }
        one = next;
    }
    Ok(one)
}

/// The header of the result: the keys of all inputs united. `sum` accumulates differing values;
/// otherwise a later value wins. A header with no key but `kind` is the same as none.
fn header(
    files: &Files,
    read: &[Read],
    sum: bool,
    out: &mut Vec<SetDiagnostic>,
) -> Option<Vec<Prop>> {
    let mut keys: BTreeMap<&str, Vec<(Place, Value)>> = BTreeMap::new();
    for h in read.iter().filter_map(|r| r.header.as_ref()) {
        for (k, v) in &h.props {
            keys.entry(k).or_default().push((h.place, v.clone()));
        }
    }
    if keys.keys().all(|k| *k == "kind") {
        return None;
    }
    let mut props = Vec::new();
    for (key, values) in keys {
        let combined = if sum && key != "kind" {
            accumulate(files, key, &values)
        } else {
            latest(files, key, &values)
        };
        match combined {
            Ok(p) => props.push(p),
            Err(d) => out.push(d),
        }
    }
    Some(props)
}

fn finish(out: &mut [SetDiagnostic]) {
    out.sort_by_key(|d| {
        (
            d.input,
            d.diagnostic.span.map(|s| s.start).unwrap_or(usize::MAX),
        )
    });
}

// ---- the commands -----------------------------------------------------------------------------

fn compose(sources: &[Source], settings: &LoadSettings, sum: bool) -> Result<Composed, String> {
    let (files, mut read, mut out) = read(sources, settings, !sum)?;
    let mut result = Composed::default();
    if !out.iter().any(|d| d.diagnostic.is_error()) {
        let mut record = header(&files, &read, sum, &mut out);
        let (record_notes, tail) = combined_comments(&read, &mut record);
        if sum {
            result.renamed = rename(&files, &mut read, &mut out);
        }
        let graph = Graph::combine(&files, read, &mut out);
        if !sum {
            graph.unresolved(&files, &mut out);
        }
        result.replaced_values = graph.replaced_values;
        result.replaced_types = graph.replaced_types;
        if !out.iter().any(|d| d.diagnostic.is_error()) {
            let doc = Document {
                record,
                units: graph.units(),
                record_notes,
                tail,
            };
            result.text = Some(canonical::write(&doc, OutputForm::Multiline));
        }
    }
    finish(&mut out);
    result.diagnostics = out;
    Ok(result)
}

/// Every element of every input; an identifier that an earlier input uses is renamed.
pub fn sum(sources: &[Source], settings: &LoadSettings) -> Result<Composed, String> {
    compose(sources, settings, true)
}

/// Every input as one graph; elements with the same identifier are one element.
pub fn merge(sources: &[Source], settings: &LoadSettings) -> Result<Composed, String> {
    compose(sources, settings, false)
}

/// The partition of a unit (ADR-024 section 2.4).
fn partition(u: &Unit, files: u32) -> u32 {
    // The key is the node's identifier, whole: `~` separates a key from a suffix only in the
    // identifier of a relationship.
    let of = |id: Option<&str>| id.map_or(0, |id| layout::partition_of(id, files));
    match u {
        Unit::Node(n) => of(n.id.as_deref()),
        Unit::Chain { start, hops } => {
            let anonymous =
                matches!(start, End::Anon(_)) || hops.iter().any(|h| matches!(h.to, End::Anon(_)));
            if anonymous {
                0
            } else {
                of(ends(start, hops).first().and_then(|e| e.0))
            }
        }
    }
}

/// One input as a layout directory of `count` partition files.
pub fn part(source: &Source, settings: &LoadSettings, count: u32) -> Result<Composed, String> {
    if !layout::valid_files(u64::from(count)) {
        return Err(format!(
            "the number of files must be a power of two from 1 to {}",
            layout::MAX_FILES
        ));
    }
    let (files, read, mut out) = read(std::slice::from_ref(source), settings, false)?;
    let mut result = Composed::default();
    if !out.iter().any(|d| d.diagnostic.is_error()) {
        let mut record = header(&files, &read, false, &mut out);
        let (mut record_notes, tail) = combined_comments(&read, &mut record);
        let at = read[0].header.as_ref().map(|h| h.place);
        let mut root = vec![
            ("kind", names::string_literal(layout::ROOT_KIND)),
            ("files", count.to_string()),
            ("partition", names::string_literal(layout::PARTITION_RULE)),
        ]
        .into_iter()
        .map(|(key, text)| Prop {
            key: key.to_string(),
            text,
            embedding: false,
            notes: Notes::default(),
        })
        .collect::<Vec<_>>();
        for p in record.into_iter().flatten() {
            match p.key.as_str() {
                "kind" => record_notes.absorb(&p.notes),
                "files" | "partition" => out.push(files.error(
                    at.unwrap_or(Place {
                        file: 0,
                        at: (0, 0),
                    }),
                    code::HEADER_RESERVED_KEY,
                    format!(
                        "the header key `{}` describes the layout in a root file; rename it",
                        p.key
                    ),
                )),
                _ => root.push(p),
            }
        }
        let graph = Graph::combine(&files, read, &mut out);
        if !out.iter().any(|d| d.diagnostic.is_error()) {
            let mut docs: BTreeMap<u32, Document> = BTreeMap::new();
            for u in graph.units() {
                docs.entry(partition(&u, count)).or_default().units.push(u);
            }
            let root = canonical::write(
                &Document {
                    record: Some(root),
                    units: Vec::new(),
                    record_notes,
                    tail,
                },
                OutputForm::Multiline,
            );
            result.layout = Some(LayoutExport {
                root,
                files: docs
                    .into_iter()
                    .map(|(n, doc)| {
                        (
                            layout::file_name(n, count),
                            canonical::write(&doc, OutputForm::Multiline),
                        )
                    })
                    .collect(),
            });
        }
    }
    finish(&mut out);
    result.diagnostics = out;
    Ok(result)
}
