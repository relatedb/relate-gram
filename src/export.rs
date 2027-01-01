//! Exporting a Relate database as gram text (ADR-002, ADR-006 sections 2.5
//! and 2.6, ADR-008 section 2.4).
//!
//! The database is read in one transaction, nodes and relationships in `id()`
//! order. Every problem is collected before any text is produced.

use crate::canonical::{self, End, Hop, Node, OutputForm, Prop, Unit};
use crate::diagnostics::{code, Diagnostic};
use crate::names;
use crate::settings::{ExportSettings, IdentityMode};
use crate::typed::Tag;
use gram_value::tags::{Embedding, EmbeddingDtype};
use gram_value::Value as GramValue;
use relate::{Connection, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The text of a temporal value or of a list of them, as the database prints it.
enum TemporalText {
    Scalar(String),
    List(Vec<String>),
}

/// The temporal properties of one element, by key: their tag and printed text (ADR-011
/// section 2.6). Relate's own `Display` of a temporal value drops zero seconds, so the text
/// comes from Cypher's `toString` instead (specs/002-typed-tags research R1).
type Temporals = BTreeMap<String, (Tag, TemporalText)>;

struct ExNode {
    id: i64,
    labels: Vec<String>,
    props: BTreeMap<String, Value>,
    temporal: Temporals,
}

struct ExRel {
    id: i64,
    ty: String,
    props: BTreeMap<String, Value>,
    temporal: Temporals,
    start: i64,
    end: i64,
}

/// The `valueType` strings of the six temporal types, scalar and as a list.
const TEMPORAL_TYPES: [&str; 6] = [
    "DATE",
    "ZONED TIME",
    "LOCAL TIME",
    "ZONED DATETIME",
    "LOCAL DATETIME",
    "DURATION",
];

/// The Cypher expression that lists an element's temporal properties as
/// `[key, valueType, text]`, with the elements' texts for a list.
fn temporal_column(var: &str) -> String {
    let scalars: Vec<String> = TEMPORAL_TYPES
        .iter()
        .flat_map(|t| {
            [
                format!("'{t} NOT NULL'"),
                format!("'LIST<{t} NOT NULL> NOT NULL'"),
            ]
        })
        .collect();
    format!(
        "[k IN keys({var}) WHERE valueType({var}[k]) IN [{}] | [k, valueType({var}[k]), \
         CASE WHEN valueType({var}[k]) STARTS WITH 'LIST<' \
         THEN [x IN {var}[k] | toString(x)] ELSE toString({var}[k]) END]]",
        scalars.join(", ")
    )
}

/// The tag a temporal `valueType` names, and whether it is a list.
fn temporal_tag(value_type: &str) -> Option<(Tag, bool)> {
    let (inner, list) = match value_type.strip_prefix("LIST<") {
        Some(rest) => (rest, true),
        None => (value_type, false),
    };
    let tag = if inner.starts_with("DATE NOT NULL") {
        Tag::Date
    } else if inner.starts_with("ZONED TIME") {
        Tag::Time
    } else if inner.starts_with("LOCAL TIME") {
        Tag::LocalTime
    } else if inner.starts_with("ZONED DATETIME") {
        Tag::DateTime
    } else if inner.starts_with("LOCAL DATETIME") {
        Tag::LocalDateTime
    } else if inner.starts_with("DURATION") {
        Tag::Duration
    } else {
        return None;
    };
    Some((tag, list))
}

fn parse_temporals(column: &Value) -> Result<Temporals, Diagnostic> {
    let bad = || db_error("unexpected temporal column");
    let Value::List(entries) = column else {
        return Err(bad());
    };
    let mut out = Temporals::new();
    for entry in entries.iter() {
        let Value::List(e) = entry else {
            return Err(bad());
        };
        let (Some(Value::String(key)), Some(Value::String(vt)), Some(text)) =
            (e.first(), e.get(1), e.get(2))
        else {
            return Err(bad());
        };
        let (tag, list) = temporal_tag(vt).ok_or_else(bad)?;
        let text = match (list, text) {
            (false, Value::String(s)) => TemporalText::Scalar(s.to_string()),
            (true, Value::List(items)) => TemporalText::List(
                items
                    .iter()
                    .map(|i| match i {
                        Value::String(s) => Ok(s.to_string()),
                        _ => Err(bad()),
                    })
                    .collect::<Result<_, _>>()?,
            ),
            _ => return Err(bad()),
        };
        out.insert(key.to_string(), (tag, text));
    }
    Ok(out)
}

fn db_error(e: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::error_without_span(code::LOAD_DATABASE_ERROR, e.to_string())
}

fn as_int(v: &Value) -> Option<i64> {
    match v {
        Value::Int(i) => Some(*i),
        _ => None,
    }
}

fn as_map(v: &Value) -> Option<BTreeMap<String, Value>> {
    match v {
        Value::Map(m) => Some(m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()),
        _ => None,
    }
}

fn read_graph(conn: &mut Connection) -> Result<(Vec<ExNode>, Vec<ExRel>), Diagnostic> {
    let node_rows = conn
        .query(&format!(
            "MATCH (n) RETURN id(n), labels(n), properties(n), {} ORDER BY id(n)",
            temporal_column("n")
        ))
        .map_err(db_error)?
        .rows;
    let mut nodes = Vec::with_capacity(node_rows.len());
    for row in node_rows {
        let (Some(id), Value::List(labels), Some(props)) =
            (as_int(&row[0]), &row[1], as_map(&row[2]))
        else {
            return Err(db_error("unexpected node row"));
        };
        let mut labels: Vec<String> = labels
            .iter()
            .filter_map(|l| match l {
                Value::String(s) => Some(s.to_string()),
                _ => None,
            })
            .collect();
        labels.sort();
        let temporal = parse_temporals(&row[3])?;
        nodes.push(ExNode {
            id,
            labels,
            props,
            temporal,
        });
    }
    let rel_rows = conn
        .query(&format!(
            "MATCH (a)-[r]->(b) RETURN id(r), type(r), properties(r), id(a), id(b), {} \
             ORDER BY id(r)",
            temporal_column("r")
        ))
        .map_err(db_error)?
        .rows;
    let mut rels = Vec::with_capacity(rel_rows.len());
    for row in rel_rows {
        let (Some(id), Value::String(ty), Some(props), Some(start), Some(end)) = (
            as_int(&row[0]),
            &row[1],
            as_map(&row[2]),
            as_int(&row[3]),
            as_int(&row[4]),
        ) else {
            return Err(db_error("unexpected relationship row"));
        };
        let temporal = parse_temporals(&row[5])?;
        rels.push(ExRel {
            id,
            ty: ty.to_string(),
            props,
            temporal,
            start,
            end,
        });
    }
    Ok((nodes, rels))
}

fn kind_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Int(_) => "integer",
        Value::Float(_) => "float",
        Value::String(_) => "string",
        Value::List(_) => "list",
        Value::Map(_) => "map",
        Value::Node(_) => "node",
        Value::Relationship(_) => "relationship",
        Value::Path(_) => "path",
        Value::Temporal(_) => "temporal value",
        Value::Point(_) => "point",
        Value::Uuid(_) => "uuid",
        Value::Vector { .. } => "vector",
        Value::Bytes(_) => "byte array",
    }
}

/// A scalar as a `gram_value::Value`, or the reason it has no gram form (ADR-013 section 2.5).
fn scalar_value(v: &Value) -> Result<GramValue, String> {
    match v {
        Value::Int(i) => Ok(GramValue::integer(*i)),
        Value::Bool(b) => Ok(GramValue::boolean(*b)),
        Value::Float(f) if f.is_finite() => GramValue::decimal(*f).map_err(|d| d.message),
        Value::Float(f) => Err(format!("the float {f} has no gram spelling")),
        Value::String(s) if s.contains('\0') => {
            Err("a string containing a NUL character cannot be written".to_string())
        }
        Value::String(s) => Ok(GramValue::string(s.to_string())),
        Value::Point(p) => tagged("point", point_text(p.srid, p.x, p.y, p.z)?),
        Value::Uuid(u) => tagged("uuid", uuid_text(*u)),
        Value::Temporal(_) => {
            Err("a temporal value in a list that mixes kinds has no gram form".to_string())
        }
        other => Err(format!("a {} has no gram form", kind_name(other))),
    }
}

fn tagged(tag: &str, content: String) -> Result<GramValue, String> {
    GramValue::tagged(tag, content).map_err(|d| d.message)
}

/// The canonical text of a value; the writer's own errors are reported as the reason.
fn canonical(v: &GramValue) -> Result<String, String> {
    crate::names::value_text(v)
}

/// A UUID as lower-case 8-4-4-4-12 hexadecimal.
fn uuid_text(u: u128) -> String {
    let h = format!("{u:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

/// A point as a `point` tagged string of extended well-known text (ADR-011 section 2.2).
fn point_text(srid: i32, x: f64, y: f64, z: Option<f64>) -> Result<String, String> {
    if ![x, y].iter().chain(z.iter()).all(|c| c.is_finite()) {
        return Err("a point with a coordinate that is not finite has no gram form".to_string());
    }
    match (srid, z) {
        (4326 | 7203, None) => Ok(format!(
            "SRID={srid};{} {}",
            coordinate_text(x),
            coordinate_text(y)
        )),
        (4979 | 9157, Some(z)) => Ok(format!(
            "SRID={srid};{} {} {}",
            coordinate_text(x),
            coordinate_text(y),
            coordinate_text(z)
        )),
        _ => Err(format!("a point with SRID {srid} has no gram form")),
    }
}

/// A point coordinate as the shortest decimal that reads back as the same number, with no
/// exponent and no `.0` (ADR-012 section 2.6); `-0` is written `0`.
fn coordinate_text(v: f64) -> String {
    if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

/// A temporal property as gram text: the tag with the database's text, or an array of them.
fn temporal_value_text(tag: Tag, text: &TemporalText) -> Result<String, String> {
    match text {
        TemporalText::Scalar(s) => canonical(&tagged(tag.name(), s.clone())?),
        TemporalText::List(items) => {
            let parts = items
                .iter()
                .map(|s| tagged(tag.name(), s.clone()))
                .collect::<Result<Vec<_>, _>>()?;
            canonical(&GramValue::array(parts))
        }
    }
}

/// A property value as gram text, or the reason it has none (ADR-006 sections 2.5 and 2.6,
/// ADR-013 section 2.5).
fn value_text(v: &Value) -> Result<String, String> {
    match v {
        Value::List(items) => {
            let mut parts = Vec::with_capacity(items.len());
            for item in items.iter() {
                if matches!(item, Value::List(_)) {
                    return Err("a nested list has no gram form".to_string());
                }
                parts.push(scalar_value(item)?);
            }
            // Gram arrays hold one kind; Relate stores integers and floats
            // together only by converting to floats, so mixed kinds do not occur,
            // but check rather than rely on it.
            let kinds: HashSet<&str> = items.iter().map(kind_name).collect();
            if kinds.len() > 1 {
                return Err("a list of mixed kinds has no gram form".to_string());
            }
            canonical(&GramValue::array(parts))
        }
        Value::Vector { coord, coords } => {
            canonical(&vector_value(&format!("{coord:?}"), &coords.to_f64_vec())?)
        }
        other => canonical(&scalar_value(other)?),
    }
}

/// A float vector as an `embedding` tagged value (ADR-014 section 2.3).
///
/// `relate` does not export its vector kind type, so the kind is read from its `Debug` name; a
/// test creates one vector of each kind, so a renamed variant fails there. An integer kind, or a
/// name not known here, has no gram form.
fn vector_value(kind: &str, floats: &[f64]) -> Result<GramValue, String> {
    let dtype = match kind {
        "Float16" => EmbeddingDtype::F16,
        "BFloat16" => EmbeddingDtype::BF16,
        "Float32" => EmbeddingDtype::F32,
        "Float64" => EmbeddingDtype::F64,
        other => {
            return Err(format!(
                "a vector of kind {other} has no gram form; the embedding tag carries float vectors only"
            ))
        }
    };
    let bytes = crate::typed::elements::narrow(dtype, floats);
    let embedding = Embedding::new(dtype, floats.len(), bytes).map_err(|d| d.message)?;
    Ok(embedding.to_value())
}

#[derive(Clone, Copy)]
enum Kind {
    Node,
    Relationship,
}

impl Kind {
    fn label(self, id: i64) -> String {
        match self {
            Kind::Node => format!("node {id}"),
            Kind::Relationship => format!("relationship {id}"),
        }
    }
}

/// Checks one element's properties and writes each value (key, text, whether an embedding).
fn record_props(
    kind: Kind,
    id: i64,
    props: &BTreeMap<String, Value>,
    temporal: &Temporals,
    errors: &mut Vec<Diagnostic>,
) -> Vec<Prop> {
    let mut parts: Vec<Prop> = Vec::new();
    for (key, value) in props {
        if key == "@id" {
            continue; // written as the identifier, never as a key
        }
        if key.is_empty() {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_VALUE,
                format!("{} has a property with an empty key", kind.label(id)),
            ));
            continue;
        }
        if key == "@of" {
            // Only a relationship annotation carries it, and it reaches here only when the
            // `annotations` extension is off (ADR-019 section 2.6).
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_KEY_RESERVED,
                format!(
                    "{} is a relationship annotation (it has the property `@of`); name the \
                     `annotations` extension to export it (`--extension annotations`)",
                    kind.label(id)
                ),
            ));
            continue;
        }
        if key.starts_with('@') {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_KEY_RESERVED,
                format!(
                    "{} has the property `{key}`: keys that start with `@` cannot be written",
                    kind.label(id)
                ),
            ));
            continue;
        }
        if let Some((tag, text)) = temporal.get(key) {
            match temporal_value_text(*tag, text) {
                Ok(t) => parts.push(Prop {
                    key: key.clone(),
                    text: t,
                    embedding: false,
                    notes: Default::default(),
                }),
                Err(why) => errors.push(Diagnostic::error_without_span(
                    code::EXPORT_VALUE,
                    format!("{}, property `{key}`: {why}", kind.label(id)),
                )),
            }
            continue;
        }
        match value_text(value) {
            Ok(text) => parts.push(Prop {
                key: key.clone(),
                text,
                embedding: matches!(value, Value::Vector { .. }),
                notes: Default::default(),
            }),
            Err(why) => errors.push(Diagnostic::error_without_span(
                code::EXPORT_VALUE,
                format!("{}, property `{key}`: {why}", kind.label(id)),
            )),
        }
    }
    parts
}

/// The interchange record of an element: `{key: value, ...}`, or nothing.
fn record_text(
    kind: Kind,
    id: i64,
    props: &BTreeMap<String, Value>,
    temporal: &Temporals,
    errors: &mut Vec<Diagnostic>,
) -> String {
    let parts = record_props(kind, id, props, temporal, errors);
    if parts.is_empty() {
        String::new()
    } else {
        let items: Vec<String> = parts
            .iter()
            .map(|p| format!("{}: {}", names::name(&p.key), p.text))
            .collect();
        format!("{{{}}}", items.join(", "))
    }
}

/// The text of an identity value (a string, or an integer in decimal), or why it is unusable.
fn identity_text(v: &Value) -> Result<String, &'static str> {
    match v {
        Value::String(s) if s.is_empty() => Err("the value is an empty string"),
        Value::String(s) => Ok(s.to_string()),
        Value::Int(i) => Ok(i.to_string()),
        _ => Err("the value is not a string or an integer"),
    }
}

/// The identifier an element takes from its stored `@id` or a configured
/// property, or `None` if it is generated (ADR-002 sections 2.1 and 2.2).
fn derive_identity(
    kind: Kind,
    id: i64,
    props: &BTreeMap<String, Value>,
    mode: IdentityMode,
    property: Option<&str>,
    errors: &mut Vec<Diagnostic>,
) -> Option<String> {
    if mode == IdentityMode::Generate {
        return None;
    }
    if mode == IdentityMode::Auto {
        if let Some(v) = props.get("@id") {
            return match v {
                Value::String(s) if !s.is_empty() => Some(s.to_string()),
                _ => {
                    errors.push(Diagnostic::error_without_span(
                        code::EXPORT_ID_UNUSABLE,
                        format!(
                            "{} has an `@id` that is not a non-empty string",
                            kind.label(id)
                        ),
                    ));
                    None
                }
            };
        }
    }
    let property = property?;
    match props.get(property) {
        None => {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_ID_MISSING,
                format!(
                    "{} has no `{property}` property to use as its identifier",
                    kind.label(id)
                ),
            ));
            None
        }
        Some(v) => match identity_text(v) {
            Ok(t) => Some(t),
            Err(why) => {
                errors.push(Diagnostic::error_without_span(
                    code::EXPORT_ID_UNUSABLE,
                    format!(
                        "{}: `{property}` cannot be an identifier: {why}",
                        kind.label(id)
                    ),
                ));
                None
            }
        },
    }
}

/// What a stored relationship is, to an export with the `annotations` extension on (ADR-019
/// section 2.4).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Ordinary,
    /// An `@` self-loop with no `@of`: it annotates its node.
    NodeAnnotation,
    /// A relationship that carries `@of`: the index of the relationship it annotates.
    RelationshipAnnotation(usize),
}

/// The text a stored `@id` or identity property gives a relationship, if it is usable.
fn stored_identity(r: &ExRel, property: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["@id"].into_iter().chain(property) {
        if let Some(Ok(text)) = r.props.get(key).map(identity_text) {
            if !out.contains(&text) {
                out.push(text);
            }
        }
    }
    out
}

/// Classify every relationship, and check each `@of` against the relationships it names.
/// With the extension off every relationship is ordinary; a relationship annotation then fails in
/// `record_text`.
fn classify(rels: &[ExRel], settings: &ExportSettings, errors: &mut Vec<Diagnostic>) -> Vec<Role> {
    let mut roles = vec![Role::Ordinary; rels.len()];
    if !settings.extensions.annotations() {
        return roles;
    }
    let property = settings.relationship_id_property.as_deref();
    let mut by_identity: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, r) in rels.iter().enumerate() {
        for text in stored_identity(r, property) {
            by_identity.entry(text).or_default().push(i);
        }
    }
    let hint = match property {
        Some(p) => format!("matched by `@id` or `{p}`"),
        None => "matched by `@id`; if the load used a relationship identity property, set \
                 `relationship_id_property` for the export"
            .to_string(),
    };
    for (i, r) in rels.iter().enumerate() {
        let who = Kind::Relationship.label(r.id);
        let is_annotation_type = r.ty.starts_with('@');
        match r.props.get("@of") {
            Some(value) => {
                if !is_annotation_type {
                    errors.push(Diagnostic::error_without_span(
                        code::ANNOTATION_INVALID,
                        format!(
                            "{who} has `@of` but its type `{}` does not start with `@`",
                            r.ty
                        ),
                    ));
                    continue;
                }
                let Ok(target) = identity_text(value) else {
                    errors.push(Diagnostic::error_without_span(
                        code::ANNOTATION_INVALID,
                        format!("{who} has an `@of` that is not a string or an integer"),
                    ));
                    continue;
                };
                let found: Vec<usize> = by_identity
                    .get(&target)
                    .map(|v| v.iter().copied().filter(|&t| t != i).collect())
                    .unwrap_or_default();
                match found.as_slice() {
                    [t] => {
                        let t = *t;
                        if (rels[t].start, rels[t].end) == (r.start, r.end) {
                            roles[i] = Role::RelationshipAnnotation(t);
                        } else {
                            errors.push(Diagnostic::error_without_span(
                                code::ANNOTATION_INVALID,
                                format!(
                                    "{who} annotates `{target}` but joins different nodes than {}",
                                    Kind::Relationship.label(rels[t].id)
                                ),
                            ));
                        }
                    }
                    [] => errors.push(Diagnostic::error_without_span(
                        code::ANNOTATION_MISSING_TARGET,
                        format!("{who} annotates `{target}`, which names no relationship ({hint})"),
                    )),
                    many => errors.push(Diagnostic::error_without_span(
                        code::ANNOTATION_MISSING_TARGET,
                        format!(
                            "{who} annotates `{target}`, which names {} relationships ({hint})",
                            many.len()
                        ),
                    )),
                }
            }
            None if is_annotation_type && r.start == r.end => roles[i] = Role::NodeAnnotation,
            None => {}
        }
    }
    roles
}

/// The storage mode of export (ADR-023 section 2.6): every element has an identifier, and the
/// identifier is one a layout can hold. Errors are added to `errors`, one per offending element.
fn storage_mode(
    nodes: &[ExNode],
    rels: &[ExRel],
    node_ident: &[Option<String>],
    rel_ident: &[Option<String>],
    errors: &mut Vec<Diagnostic>,
) {
    let known =
        |errors: &[Diagnostic], who: &str| errors.iter().any(|e| e.message.starts_with(who));
    let start_of: HashMap<i64, Option<&str>> = nodes
        .iter()
        .zip(node_ident)
        .map(|(n, i)| (n.id, i.as_deref()))
        .collect();
    for (n, ident) in nodes.iter().zip(node_ident) {
        let who = Kind::Node.label(n.id);
        match ident {
            None if !known(errors, &who) => errors.push(Diagnostic::error_without_span(
                code::EXPORT_ID_MISSING,
                format!(
                    "{who} has no identifier; a layout directory holds only identified elements \
                     (name a property that holds it with `--identity property --node-id-property NAME`, \
                     or export a file with `relate-gram export` and name every element with \
                     `relate-gram identify --all`)"
                ),
            )),
            Some(id) => {
                for (_, m) in crate::layout::node_shape(id) {
                    errors.push(Diagnostic::error_without_span(
                        code::EXPORT_ID_UNUSABLE,
                        format!("{who}: {m}"),
                    ));
                }
            }
            None => {}
        }
    }
    for (r, ident) in rels.iter().zip(rel_ident) {
        let who = Kind::Relationship.label(r.id);
        match ident {
            None if !known(errors, &who) => errors.push(Diagnostic::error_without_span(
                code::EXPORT_ID_MISSING,
                format!(
                    "{who} has no identifier; a layout directory holds only identified elements \
                     (a relationship identifier is its start node's identifier, `~`, and a suffix; \
                     `relate-gram identify` names them in a file or directory)"
                ),
            )),
            Some(id) => {
                let start = start_of.get(&r.start).copied().flatten();
                for (_, m) in crate::layout::relationship_shape(id, start) {
                    errors.push(Diagnostic::error_without_span(
                        code::EXPORT_ID_UNUSABLE,
                        format!("{who}: {m}"),
                    ));
                }
            }
            None => {}
        }
    }
}

/// The files of a layout of `files` partitions for a graph whose every element has an identifier
/// that passed [`storage_mode`].
fn layout_files(
    nodes: &[ExNode],
    rels: &[ExRel],
    node_ident: &[Option<String>],
    rel_ident: &[Option<String>],
    files: u32,
    errors: &mut Vec<Diagnostic>,
) -> LayoutExport {
    use crate::layout;
    let by_id: HashMap<i64, &str> = nodes
        .iter()
        .zip(node_ident)
        .map(|(n, i)| (n.id, i.as_deref().unwrap_or_default()))
        .collect();
    let mut docs: BTreeMap<u32, canonical::Document> = BTreeMap::new();
    for (n, ident) in nodes.iter().zip(node_ident) {
        let ident = ident.clone().unwrap_or_default();
        docs.entry(layout::partition_of_identifier(&ident, files))
            .or_default()
            .units
            .push(Unit::Node(Node {
                labels: n.labels.clone(),
                props: record_props(Kind::Node, n.id, &n.props, &n.temporal, errors),
                defined: true,
                id: Some(ident),
                pos: Default::default(),
                notes: Default::default(),
            }));
    }
    for (r, ident) in rels.iter().zip(rel_ident) {
        let ident = ident.clone().unwrap_or_default();
        let end_of = |id: i64| End::Id(by_id.get(&id).copied().unwrap_or_default().to_string());
        docs.entry(layout::partition_of_identifier(&ident, files))
            .or_default()
            .units
            .push(Unit::Chain {
                start: end_of(r.start),
                hops: vec![Hop {
                    id: Some(ident),
                    ty: Some(r.ty.clone()),
                    props: record_props(Kind::Relationship, r.id, &r.props, &r.temporal, errors),
                    backward: false,
                    to: end_of(r.end),
                    pos: Default::default(),
                    notes: Default::default(),
                }],
            });
    }
    let root = canonical::write(
        &canonical::Document {
            record: Some(vec![
                prop("kind", &crate::names::string_literal(layout::ROOT_KIND)),
                prop("files", &files.to_string()),
                prop(
                    "partition",
                    &crate::names::string_literal(layout::PARTITION_RULE),
                ),
            ]),
            units: Vec::new(),
            record_notes: Default::default(),
            tail: Default::default(),
        },
        OutputForm::Multiline,
    );
    let files_out = docs
        .into_iter()
        .map(|(n, doc)| {
            (
                layout::file_name(n, files),
                canonical::write(&doc, OutputForm::Multiline),
            )
        })
        .collect();
    LayoutExport {
        root,
        files: files_out,
    }
}

fn prop(key: &str, text: &str) -> canonical::Prop {
    canonical::Prop {
        key: key.to_string(),
        text: text.to_string(),
        embedding: false,
        notes: Default::default(),
    }
}

/// A failed export. No text was produced.
#[derive(Clone, Debug, thiserror::Error)]
#[error("the export failed with {total} error(s)")]
pub struct ExportFailure {
    pub diagnostics: Vec<Diagnostic>,
    pub total: usize,
}

impl ExportFailure {
    fn new(diagnostics: Vec<Diagnostic>) -> Self {
        let total = diagnostics.len();
        ExportFailure { diagnostics, total }
    }
}

/// The files of a layout directory (ADR-022): the root file and the partition files that have
/// elements, each as its name and canonical text.
#[derive(Clone, Debug)]
pub struct LayoutExport {
    pub root: String,
    pub files: Vec<(String, String)>,
}

/// Export the database behind `conn` as gram text (contracts/library-api.md).
pub fn export(conn: &mut Connection, settings: &ExportSettings) -> Result<String, ExportFailure> {
    match export_with(conn, settings, None)? {
        Exported::Text(t) => Ok(t),
        Exported::Layout(_) => unreachable!("a single file was asked for"),
    }
}

/// Export the database behind `conn` as the files of a layout directory of `files` partitions
/// (ADR-022 sections 2.2 to 2.5), in the storage mode of ADR-023 section 2.6: the export fails,
/// listing the elements, for an element with no identifier, a duplicated identifier, or an
/// identifier the layout cannot hold. Every file is in the multiline format (ADR-021).
pub fn export_layout(
    conn: &mut Connection,
    settings: &ExportSettings,
    files: u32,
) -> Result<LayoutExport, ExportFailure> {
    if !crate::layout::valid_files(files as u64) {
        return Err(ExportFailure::new(vec![Diagnostic::error_without_span(
            code::EXPORT_CONFIG,
            format!(
                "the number of files must be a power of two from 1 to {}",
                crate::layout::MAX_FILES
            ),
        )]));
    }
    match export_with(conn, settings, Some(files))? {
        Exported::Layout(l) => Ok(l),
        Exported::Text(_) => unreachable!("a layout was asked for"),
    }
}

enum Exported {
    Text(String),
    Layout(LayoutExport),
}

fn export_with(
    conn: &mut Connection,
    settings: &ExportSettings,
    layout: Option<u32>,
) -> Result<Exported, ExportFailure> {
    if conn.in_transaction() {
        return Err(ExportFailure::new(vec![Diagnostic::error_without_span(
            code::EXPORT_IN_TRANSACTION,
            "the connection is already in a transaction; commit or roll it back first",
        )]));
    }
    let mut errors = Vec::new();
    match settings.identity {
        IdentityMode::Property
            if settings.node_id_property.is_none()
                && settings.relationship_id_property.is_none() =>
        {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_CONFIG,
                "the `property` identity mode needs `node_id_property` or `relationship_id_property`",
            ));
        }
        IdentityMode::Generate
            if settings.node_id_property.is_some()
                || settings.relationship_id_property.is_some() =>
        {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_CONFIG,
                "an identity property is set, but the `generate` mode ignores it",
            ));
        }
        _ => {}
    }
    if layout.is_some() {
        if settings.identity == IdentityMode::Generate {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_CONFIG,
                "a layout directory holds only identified elements; the `generate` mode writes \
                 sequential identifiers, which no layout accepts",
            ));
        }
        if settings.extensions.annotations() {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_CONFIG,
                "a layout directory does not cover annotations; turn the `annotations` extension off",
            ));
        }
    }
    if settings.form != OutputForm::Interchange && settings.extensions.annotations() {
        errors.push(Diagnostic::error_without_span(
            code::EXPORT_CONFIG,
            "the multiline and lines formats do not cover annotations; turn the `annotations` extension off",
        ));
    }
    if !errors.is_empty() {
        return Err(ExportFailure::new(errors));
    }

    // One transaction, so nodes and relationships come from one state.
    conn.begin()
        .map_err(|e| ExportFailure::new(vec![db_error(e)]))?;
    let graph = read_graph(conn);
    let _ = conn.rollback();
    let (nodes, rels) = graph.map_err(|e| ExportFailure::new(vec![e]))?;
    let roles = classify(&rels, settings, &mut errors);

    // Records first (they find every value problem), then identifiers.
    let node_records: Vec<String> = nodes
        .iter()
        .map(|n| record_text(Kind::Node, n.id, &n.props, &n.temporal, &mut errors))
        .collect();
    let rel_records: Vec<String> = rels
        .iter()
        .map(|r| {
            // `@of` is the link of a relationship annotation, never part of its record;
            // a link that fails its check is reported by `classify`.
            if settings.extensions.annotations() && r.props.contains_key("@of") {
                let mut props = r.props.clone();
                props.remove("@of");
                record_text(Kind::Relationship, r.id, &props, &r.temporal, &mut errors)
            } else {
                record_text(Kind::Relationship, r.id, &r.props, &r.temporal, &mut errors)
            }
        })
        .collect();

    let node_ident: Vec<Option<String>> = nodes
        .iter()
        .map(|n| {
            derive_identity(
                Kind::Node,
                n.id,
                &n.props,
                settings.identity,
                settings.node_id_property.as_deref(),
                &mut errors,
            )
        })
        .collect();
    let rel_ident: Vec<Option<String>> = rels
        .iter()
        .map(|r| {
            derive_identity(
                Kind::Relationship,
                r.id,
                &r.props,
                settings.identity,
                settings.relationship_id_property.as_deref(),
                &mut errors,
            )
        })
        .collect();

    // Uniqueness across nodes and relationships together (ADR-002 section 2.2).
    let mut owners: HashMap<&str, Vec<String>> = HashMap::new();
    for (n, t) in nodes.iter().zip(&node_ident) {
        if let Some(t) = t {
            owners.entry(t).or_default().push(Kind::Node.label(n.id));
        }
    }
    for (r, t) in rels.iter().zip(&rel_ident) {
        if let Some(t) = t {
            owners
                .entry(t)
                .or_default()
                .push(Kind::Relationship.label(r.id));
        }
    }
    let mut dup_keys: Vec<&&str> = owners
        .iter()
        .filter(|(_, v)| v.len() > 1)
        .map(|(k, _)| k)
        .collect();
    dup_keys.sort();
    for key in dup_keys {
        let all = &owners[*key];
        for who in all {
            errors.push(Diagnostic::error_without_span(
                code::EXPORT_ID_DUPLICATE,
                format!(
                    "{who} has the identifier `{key}`, which is also used by {}",
                    all.iter()
                        .filter(|w| *w != who)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
    }
    if let Some(files) = layout {
        storage_mode(&nodes, &rels, &node_ident, &rel_ident, &mut errors);
        if !errors.is_empty() {
            return Err(ExportFailure::new(errors));
        }
        return Ok(Exported::Layout(layout_files(
            &nodes,
            &rels,
            &node_ident,
            &rel_ident,
            files,
            &mut errors,
        )));
    }
    if !errors.is_empty() {
        return Err(ExportFailure::new(errors));
    }

    // Generated identifiers: n0, n1, ... and r0, r1, ..., skipping any in use.
    let mut used: HashSet<String> = node_ident
        .iter()
        .chain(&rel_ident)
        .flatten()
        .cloned()
        .collect();
    let mut next = |prefix: &str, counter: &mut usize| loop {
        let candidate = format!("{prefix}{counter}");
        *counter += 1;
        if used.insert(candidate.clone()) {
            return candidate;
        }
    };
    let (mut nc, mut rc, mut ac) = (0usize, 0usize, 0usize);
    let node_names: Vec<String> = node_ident
        .into_iter()
        .map(|t| t.unwrap_or_else(|| next("n", &mut nc)))
        .collect();
    // Annotations get their own generated names, so turning the extension on never renames
    // an ordinary relationship.
    let rel_names: Vec<String> = rel_ident
        .into_iter()
        .zip(&roles)
        .map(|(t, role)| {
            t.unwrap_or_else(|| match role {
                Role::Ordinary => next("r", &mut rc),
                _ => next("a", &mut ac),
            })
        })
        .collect();
    let by_id: HashMap<i64, &str> = nodes
        .iter()
        .zip(&node_names)
        .map(|(n, t)| (n.id, t.as_str()))
        .collect();

    if settings.form != OutputForm::Interchange {
        // The values were checked above; the same call writes them for the form.
        let mut sink = Vec::new();
        let mut doc = canonical::Document::default();
        for (n, ident) in nodes.iter().zip(&node_names) {
            doc.units.push(Unit::Node(Node {
                id: Some(ident.clone()),
                labels: n.labels.clone(),
                props: record_props(Kind::Node, n.id, &n.props, &n.temporal, &mut sink),
                defined: true,
                pos: Default::default(),
                notes: Default::default(),
            }));
        }
        for (i, r) in rels.iter().enumerate() {
            let end_of = |id: i64| End::Id(by_id.get(&id).copied().unwrap_or_default().to_string());
            doc.units.push(Unit::Chain {
                start: end_of(r.start),
                hops: vec![Hop {
                    id: Some(rel_names[i].clone()),
                    ty: Some(r.ty.clone()),
                    props: record_props(Kind::Relationship, r.id, &r.props, &r.temporal, &mut sink),
                    backward: false,
                    to: end_of(r.end),
                    pos: Default::default(),
                    notes: Default::default(),
                }],
            });
        }
        return Ok(Exported::Text(canonical::write(&doc, settings.form)));
    }

    let mut out = String::new();
    for ((n, ident), record) in nodes.iter().zip(&node_names).zip(&node_records) {
        out.push('(');
        out.push_str(&names::identifier(ident));
        for l in &n.labels {
            out.push(':');
            out.push_str(&names::name(l));
        }
        if !record.is_empty() {
            out.push(' ');
            out.push_str(record);
        }
        out.push_str(")\n");
    }
    if !nodes.is_empty() && roles.contains(&Role::Ordinary) {
        out.push('\n');
    }
    for (i, r) in rels
        .iter()
        .enumerate()
        .filter(|(i, _)| roles[*i] == Role::Ordinary)
    {
        let (ident, record) = (&rel_names[i], &rel_records[i]);
        let start = by_id.get(&r.start).copied().unwrap_or_default();
        let end = by_id.get(&r.end).copied().unwrap_or_default();
        out.push_str(&format!(
            "({})-[{}:{}",
            names::identifier(start),
            names::identifier(ident),
            names::name(&r.ty)
        ));
        if !record.is_empty() {
            out.push(' ');
            out.push_str(record);
        }
        out.push_str(&format!("]->({})\n", names::identifier(end)));
    }

    // The annotations come last, in the order of Relate's internal ids (ADR-019 section 2.5).
    let mut wrote_annotation = false;
    for (i, role) in roles.iter().enumerate() {
        let target = match role {
            Role::Ordinary => continue,
            Role::NodeAnnotation => {
                format!(
                    "({})",
                    names::identifier(by_id.get(&rels[i].start).copied().unwrap_or_default())
                )
            }
            Role::RelationshipAnnotation(t) => names::identifier(&rel_names[*t]),
        };
        if !wrote_annotation && !out.is_empty() {
            out.push('\n');
        }
        wrote_annotation = true;
        out.push_str(&format!("[{}", names::identifier(&rel_names[i])));
        if let Some(label) = rels[i].ty.strip_prefix('@').filter(|l| !l.is_empty()) {
            out.push(':');
            out.push_str(&names::name(label));
        }
        if !rel_records[i].is_empty() {
            out.push(' ');
            out.push_str(&rel_records[i]);
        }
        out.push_str(&format!(" | {target}]\n"));
    }
    Ok(Exported::Text(out))
}
