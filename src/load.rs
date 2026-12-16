//! Matching a load plan against the database and writing it in one
//! transaction (ADR-001 section 2.7, research R4 to R6).

use crate::diagnostics::Span;
use crate::diagnostics::{code, Diagnostic};
use crate::names::cypher_name;
use crate::profile::{
    node_identity, rel_identity, Annotates, LoadPlan, Lowered, PlannedNode, PlannedRel,
};
use crate::settings::LoadSettings;
use crate::typed::Tag;
use gram_value::Value as GramValue;
use relate::{Connection, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// The most rows one statement carries (research R5).
const BATCH: usize = 5_000;

#[derive(Debug, Default)]
pub(crate) struct Written {
    pub nodes_created: usize,
    pub nodes_updated: usize,
    pub relationships_created: usize,
    pub relationships_updated: usize,
    /// Warnings that depend on what the database held.
    pub warnings: Vec<Diagnostic>,
}

fn db_error(e: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::error_without_span(code::LOAD_DATABASE_ERROR, e.to_string())
}

/// The Relate value for a lowered value that is not typed: the one conversion of ADR-013
/// section 2.4. A kind the lowering excludes is an error, not a silent null.
fn to_value(v: &GramValue) -> Result<Value, Diagnostic> {
    match v {
        GramValue::Integer(i) => Ok(Value::Int(*i)),
        GramValue::Decimal(d) => Ok(Value::Float(d.get())),
        GramValue::Boolean(b) => Ok(Value::Bool(*b)),
        GramValue::String(s) => Ok(Value::String(Arc::from(s.as_str()))),
        GramValue::Array(items) => Ok(Value::List(Arc::new(
            items.iter().map(to_value).collect::<Result<Vec<_>, _>>()?,
        ))),
        other => Err(db_error(format!(
            "a {} value cannot be stored as a property",
            other.kind().name()
        ))),
    }
}

fn map_value(map: BTreeMap<String, Value>) -> Value {
    Value::Map(Arc::new(map))
}

/// The properties to write for an element. `identity` is the gram identifier to
/// store as `@id`, or `None` when identity comes from a property. `annotates` is set for the
/// relationship that stores an annotation, which carries `@of` when its target is a
/// relationship (ADR-019 section 2.3).
fn props_value(
    identity: Option<&str>,
    props: &[(String, Lowered)],
    annotates: Option<&Annotates>,
) -> Result<Value, Diagnostic> {
    let mut map: BTreeMap<String, Value> = BTreeMap::new();
    if let Some(id) = identity {
        map.insert("@id".to_string(), Value::String(Arc::from(id)));
    }
    if let Some(Annotates::Relationship(target)) = annotates {
        map.insert("@of".to_string(), Value::String(Arc::from(target.as_str())));
    }
    for (k, v) in props.iter().filter(|(_, v)| !v.is_typed()) {
        map.insert(k.clone(), to_value(&v.value)?);
    }
    Ok(map_value(map))
}

fn int_value(v: &Value) -> Option<i64> {
    match v {
        Value::Int(i) => Some(*i),
        _ => None,
    }
}

/// The text of a stored identity value (ADR-001 section 2.1).
fn stored_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string()),
        Value::Int(i) => Some(i.to_string()),
        _ => None,
    }
}

/// The sorted, de-duplicated label set that groups nodes.
fn label_set(n: &PlannedNode) -> Vec<String> {
    let mut l = n.labels.clone();
    l.sort();
    l.dedup();
    l
}

fn label_pattern(var: &str, set: &[String]) -> Result<String, Diagnostic> {
    let mut pattern = String::from(var);
    for l in set {
        pattern.push(':');
        pattern.push_str(&cypher_name(l).map_err(|_| db_error("a label contains a NUL"))?);
    }
    Ok(pattern)
}

fn batch_params(rows: Vec<Value>) -> BTreeMap<String, Value> {
    let mut params = BTreeMap::new();
    params.insert("rows".to_string(), Value::List(Arc::new(rows)));
    params
}

struct StoredRel {
    id: i64,
    ty: String,
    start: i64,
    end: i64,
}

/// One scan of the existing elements, as a table from identity text (ADR-001
/// section 2.7; SPIKE-001 section 4.6).
#[derive(Default)]
struct IdentityTable {
    nodes: HashMap<String, Vec<i64>>,
    rels: HashMap<String, Vec<StoredRel>>,
    /// Stored annotations with no identity, by type, endpoints and `@of` (ADR-019 section 2.3).
    anonymous_annotations: HashMap<(String, i64, i64, Option<String>), Vec<i64>>,
}

fn scan(conn: &mut Connection, settings: &LoadSettings) -> Result<IdentityTable, Diagnostic> {
    let node_prop = settings.node_id_property.as_deref().unwrap_or("@id");
    let rel_prop = settings
        .relationship_id_property
        .as_deref()
        .unwrap_or("@id");
    let node_q = format!(
        "MATCH (n) RETURN id(n), n.{}",
        cypher_name(node_prop).map_err(|_| db_error("the identity property contains a NUL"))?
    );
    let rel_q = format!(
        "MATCH (a)-[r]->(b) RETURN id(r), r.{}, type(r), id(a), id(b), r.`@of`",
        cypher_name(rel_prop).map_err(|_| db_error("the identity property contains a NUL"))?
    );
    let mut table = IdentityTable::default();
    for row in conn.query(&node_q).map_err(db_error)?.rows {
        if let (Some(id), Some(text)) = (int_value(&row[0]), stored_text(&row[1])) {
            table.nodes.entry(text).or_default().push(id);
        }
    }
    for row in conn.query(&rel_q).map_err(db_error)?.rows {
        let (Some(id), Some(start), Some(end)) =
            (int_value(&row[0]), int_value(&row[3]), int_value(&row[4]))
        else {
            continue;
        };
        let ty = match &row[2] {
            Value::String(s) => s.to_string(),
            _ => continue,
        };
        let Some(text) = stored_text(&row[1]) else {
            if ty.starts_with('@') {
                table
                    .anonymous_annotations
                    .entry((ty, start, end, stored_text(&row[5])))
                    .or_default()
                    .push(id);
            }
            continue;
        };
        table
            .rels
            .entry(text)
            .or_default()
            .push(StoredRel { id, ty, start, end });
    }
    Ok(table)
}

/// For each planned element, the stored element it matches, if any.
struct Resolution {
    node: Vec<Option<i64>>,
    rel: Vec<Option<i64>>,
}

fn resolve(
    plan: &LoadPlan,
    table: &IdentityTable,
    settings: &LoadSettings,
) -> Result<Resolution, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    // Nodes and relationships share the `@id` space only when both use it.
    let shared = settings.node_id_property.is_none() && settings.relationship_id_property.is_none();
    let mut node: Vec<Option<i64>> = Vec::with_capacity(plan.nodes.len());
    for n in &plan.nodes {
        let Some(text) = node_identity(n, settings) else {
            node.push(None);
            continue;
        };
        match table.nodes.get(&text).map(Vec::as_slice) {
            None => {
                if shared && table.rels.contains_key(&text) {
                    errors.push(Diagnostic::error(
                        code::MATCH_KIND_DIFFERS,
                        n.span,
                        format!(
                            "`{text}` is a stored relationship, and the file uses it as a node"
                        ),
                    ));
                }
                node.push(None);
            }
            Some([one]) => node.push(Some(*one)),
            Some(many) => {
                errors.push(Diagnostic::error(
                    code::MATCH_DB_DUPLICATE,
                    n.span,
                    format!(
                        "{} stored nodes have the identity `{text}`: ids {}",
                        many.len(),
                        join_ids(many)
                    ),
                ));
                node.push(None);
            }
        }
    }
    let mut rel: Vec<Option<i64>> = Vec::with_capacity(plan.rels.len());
    for r in &plan.rels {
        let Some(text) = rel_identity(r, settings) else {
            // An annotation with no identity is the stored one of the same type on the same
            // target, if there is one (ADR-019 section 2.3).
            let stored = match (&r.annotation, node[r.start], node[r.end]) {
                (Some(_), Some(start), Some(end)) => {
                    let (ty, _, _, of) = r.anonymous_key();
                    table.anonymous_annotations.get(&(ty, start, end, of))
                }
                _ => None,
            };
            match stored.map(Vec::as_slice) {
                None => rel.push(None),
                Some([one]) => rel.push(Some(*one)),
                Some(many) => {
                    errors.push(Diagnostic::error(
                        code::MATCH_DB_DUPLICATE,
                        r.span,
                        format!(
                            "{} stored annotations of this type have no identity on this target: ids {}",
                            many.len(),
                            join_ids(many)
                        ),
                    ));
                    rel.push(None);
                }
            }
            continue;
        };
        match table.rels.get(&text).map(Vec::as_slice) {
            None => {
                if shared && table.nodes.contains_key(&text) {
                    errors.push(Diagnostic::error(
                        code::MATCH_KIND_DIFFERS,
                        r.span,
                        format!(
                            "`{text}` is a stored node, and the file uses it as a relationship"
                        ),
                    ));
                }
                rel.push(None);
            }
            Some([one]) => {
                let ty = r.rel_type.as_deref().unwrap_or_default();
                let ends = (node[r.start], node[r.end]);
                if one.ty != ty || ends != (Some(one.start), Some(one.end)) {
                    errors.push(Diagnostic::error(
                        code::MATCH_TYPE_DIFFERS,
                        r.span,
                        format!(
                            "the stored relationship `{text}` is `{}` from node {} to node {}; \
                             the file has `{ty}` between different nodes or a different type",
                            one.ty, one.start, one.end
                        ),
                    ));
                }
                rel.push(Some(one.id));
            }
            Some(many) => {
                let ids: Vec<i64> = many.iter().map(|m| m.id).collect();
                errors.push(Diagnostic::error(
                    code::MATCH_DB_DUPLICATE,
                    r.span,
                    format!(
                        "{} stored relationships have the identity `{text}`: ids {}",
                        many.len(),
                        join_ids(&ids)
                    ),
                ));
                rel.push(None);
            }
        }
    }
    // A relationship annotation names its target by identity: the file or the database holds it
    // (ADR-019 section 2.4).
    let in_file: std::collections::HashSet<String> = plan
        .rels
        .iter()
        .filter(|r| r.annotation.is_none())
        .filter_map(|r| rel_identity(r, settings))
        .collect();
    for r in &plan.rels {
        if let Some(Annotates::Relationship(target)) = &r.annotation {
            if !in_file.contains(target) && !table.rels.contains_key(target) {
                errors.push(Diagnostic::error(
                    code::ANNOTATION_MISSING_TARGET,
                    r.span,
                    format!("the annotated relationship `{target}` is in neither the file nor the database"),
                ));
            }
        }
    }
    if errors.is_empty() {
        Ok(Resolution { node, rel })
    } else {
        Err(errors)
    }
}

fn join_ids(ids: &[i64]) -> String {
    ids.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Match the plan against the database and write it. On any failure the
/// transaction is rolled back and the errors returned; on success it is committed.
pub(crate) fn write(
    conn: &mut Connection,
    plan: &LoadPlan,
    settings: &LoadSettings,
) -> Result<Written, Vec<Diagnostic>> {
    conn.begin().map_err(|e| vec![db_error(e)])?;
    match write_in_transaction(conn, plan, settings) {
        Ok(w) => {
            conn.commit().map_err(|e| vec![db_error(e)])?;
            Ok(w)
        }
        Err(e) => {
            let _ = conn.rollback();
            Err(e)
        }
    }
}

fn write_in_transaction(
    conn: &mut Connection,
    plan: &LoadPlan,
    settings: &LoadSettings,
) -> Result<Written, Vec<Diagnostic>> {
    probe_sixteen_bit(conn, plan)?;
    let table = scan(conn, settings).map_err(|e| vec![e])?;
    let res = resolve(plan, &table, settings)?;
    let (written, node_ids, rel_ids) =
        write_plan(conn, plan, settings, &res).map_err(|e| vec![e])?;
    write_typed(conn, plan, &node_ids, &rel_ids)?;
    Ok(written)
}

/// Find out, before anything is written, whether the database accepts 16-bit vectors, if the plan
/// holds any `F16` or `BF16` embedding (ADR-014 section 2.2).
///
/// Relate refuses the 16-bit kinds unless `RELATE_PREVIEW=float16-coordinate-types` is set, and
/// it decides from the statement text, so the failure of the batch statement would quote no
/// content and point at one value of many. One probe lets the load stop with nothing written
/// and report every affected value. The loader never sets the flag: it belongs to the caller's
/// environment.
fn probe_sixteen_bit(conn: &mut Connection, plan: &LoadPlan) -> Result<(), Vec<Diagnostic>> {
    let affected: Vec<Span> = plan
        .nodes
        .iter()
        .flat_map(|n| n.props.iter())
        .chain(plan.rels.iter().flat_map(|r| r.props.iter()))
        .filter(|(_, v)| matches!(embedding_kind(v), "FLOAT16" | "BFLOAT16"))
        .map(|(_, v)| v.span)
        .collect();
    if affected.is_empty() {
        return Ok(());
    }
    let Err(e) = conn.query("RETURN vector([0.0], 1, FLOAT16)") else {
        return Ok(());
    };
    Err(affected
        .into_iter()
        .map(|span| {
            Diagnostic::error(
                code::VALUE_TAG_CONTENT,
                span,
                format!(
                    "this database does not accept 16-bit vectors ({e}); start the process with \
                     RELATE_PREVIEW=float16-coordinate-types to load `F16` and `BF16` embeddings"
                ),
            )
        })
        .collect())
}

/// What a typed write sets: one property of one element, to a typed value or a list of them.
struct TypedWrite<'a> {
    node: bool,
    id: i64,
    key: &'a str,
    value: &'a Lowered,
}

/// The statement group a typed write belongs to: all writes of one kind of element, key and
/// tag, scalar or list, run as one batched statement (ADR-011 section 2.7).
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
struct TypedGroup {
    node: bool,
    key: String,
    tag: Tag,
    /// The Cypher vector kind for an embedding (a literal in the statement, ADR-014 section 2.2);
    /// empty for every other tag.
    kind: &'static str,
    list: bool,
}

fn typed_tag(v: &Lowered) -> Option<Tag> {
    match &v.value {
        GramValue::Tagged(t) => Tag::from_name(t.tag()),
        GramValue::Array(items) => match items.first() {
            Some(GramValue::Tagged(t)) => Tag::from_name(t.tag()),
            _ => None,
        },
        _ => None,
    }
}

/// The parameter value for one typed value: its normal content, or for a point its numbers.
fn typed_param(v: &GramValue) -> Value {
    let GramValue::Tagged(t) = v else {
        return Value::Null;
    };
    if t.tag() == "point" {
        if let Ok(Some(i)) = gram_value::tags::interpret_tag("point", t.content()) {
            if let gram_value::tags::Typed::Point(p) = i.typed {
                let mut m = BTreeMap::new();
                m.insert("x".to_string(), Value::Float(p.x));
                m.insert("y".to_string(), Value::Float(p.y));
                m.insert("z".to_string(), p.z.map_or(Value::Null, Value::Float));
                m.insert("srid".to_string(), Value::Int(p.srid.unwrap_or(0) as i64));
                return map_value(m);
            }
        }
    }
    if t.tag() == "embedding" {
        if let Ok(Some(i)) = gram_value::tags::interpret_tag("embedding", t.content()) {
            if let gram_value::tags::Typed::Embedding(e) = i.typed {
                let floats = crate::typed::elements::widen(e.dtype(), e.bytes());
                return Value::List(Arc::new(floats.into_iter().map(Value::Float).collect()));
            }
        }
    }
    Value::String(Arc::from(t.content()))
}

/// The Cypher vector kind an embedding's dtype is stored as, or empty if `v` is not an embedding.
fn embedding_kind(v: &Lowered) -> &'static str {
    use gram_value::tags::{interpret_tag, EmbeddingDtype, Typed};
    let GramValue::Tagged(t) = &v.value else {
        return "";
    };
    if t.tag() != "embedding" {
        return "";
    }
    match interpret_tag("embedding", t.content()) {
        Ok(Some(i)) => match i.typed {
            Typed::Embedding(e) => match e.dtype() {
                EmbeddingDtype::F16 => "FLOAT16",
                EmbeddingDtype::BF16 => "BFLOAT16",
                EmbeddingDtype::F32 => "FLOAT32",
                EmbeddingDtype::F64 => "FLOAT64",
            },
            _ => "",
        },
        _ => "",
    }
}

/// The Cypher expression that builds a typed value from `var` (a row's `v`, or a list element).
fn typed_expr(tag: Tag, kind: &str, var: &str) -> String {
    match tag {
        Tag::Embedding => format!("vector({var}, size({var}), {kind})"),
        Tag::Point => format!(
            "CASE WHEN {var}.z IS NULL THEN point({{x: {var}.x, y: {var}.y, srid: {var}.srid}}) \
             ELSE point({{x: {var}.x, y: {var}.y, z: {var}.z, srid: {var}.srid}}) END"
        ),
        other => format!("{}({var})", other.name()),
    }
}

/// The spans of every typed value in a group, for reporting, with the content each was
/// written as.
fn group_spans(values: &[&Lowered]) -> Vec<(Tag, Span, String)> {
    let mut out = Vec::new();
    for v in values {
        match &v.value {
            GramValue::Tagged(t) => {
                if let Some(tag) = Tag::from_name(t.tag()) {
                    out.push((tag, v.span, t.content().to_string()));
                }
            }
            GramValue::Array(items) => {
                for (item, span) in items.iter().zip(&v.items) {
                    if let GramValue::Tagged(t) = item {
                        if let Some(tag) = Tag::from_name(t.tag()) {
                            out.push((tag, *span, t.content().to_string()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The zone name inside the brackets of a datetime text, if any.
fn zone_of(text: &str) -> Option<&str> {
    let open = text.find('[')?;
    text[open + 1..].strip_suffix(']')
}

/// Report a database rejection of one group as `value.tag-content` at the values it names.
/// A failed statement poisons the transaction, so rows cannot be retried one by one; the
/// values are found by matching the text the message quotes (ADR-011 section 2.3).
fn typed_failure(message: &str, values: &[&Lowered]) -> Vec<Diagnostic> {
    let spans = group_spans(values);
    let mut hits: Vec<&(Tag, Span, String)> = spans
        .iter()
        .filter(|(_, _, text)| {
            !text.is_empty()
                && (message.contains(text.as_str())
                    || zone_of(text).is_some_and(|z| message.contains(z)))
        })
        .collect();
    if hits.is_empty() {
        hits = spans.iter().take(1).collect();
    }
    hits.iter()
        .map(|(tag, span, _)| {
            Diagnostic::error(
                code::VALUE_TAG_CONTENT,
                *span,
                format!(
                    "the database rejected the content of the `{}` tag: {message}",
                    tag.name()
                ),
            )
        })
        .collect()
}

/// Write the typed values of the plan: one batched statement per (element kind, key, tag,
/// scalar or list) group, by internal id, after the basic properties (ADR-011 section 2.7).
fn write_typed(
    conn: &mut Connection,
    plan: &LoadPlan,
    node_ids: &[i64],
    rel_ids: &[i64],
) -> Result<(), Vec<Diagnostic>> {
    let mut writes: Vec<TypedWrite<'_>> = Vec::new();
    for (k, n) in plan.nodes.iter().enumerate() {
        for (key, value) in n.props.iter().filter(|(_, v)| v.is_typed()) {
            writes.push(TypedWrite {
                node: true,
                id: node_ids[k],
                key,
                value,
            });
        }
    }
    for (k, r) in plan.rels.iter().enumerate() {
        for (key, value) in r.props.iter().filter(|(_, v)| v.is_typed()) {
            writes.push(TypedWrite {
                node: false,
                id: rel_ids[k],
                key,
                value,
            });
        }
    }
    let mut groups: BTreeMap<TypedGroup, Vec<&TypedWrite<'_>>> = BTreeMap::new();
    for w in &writes {
        let Some(tag) = typed_tag(w.value) else {
            continue;
        };
        let group = TypedGroup {
            node: w.node,
            key: w.key.to_string(),
            tag,
            kind: embedding_kind(w.value),
            list: matches!(w.value.value, GramValue::Array(_)),
        };
        groups.entry(group).or_default().push(w);
    }
    for (group, members) in groups {
        let name =
            cypher_name(&group.key).map_err(|_| vec![db_error("a property key contains a NUL")])?;
        let expr = if group.list {
            format!("[x IN r.v | {}]", typed_expr(group.tag, group.kind, "x"))
        } else {
            typed_expr(group.tag, group.kind, "r.v")
        };
        let pattern = if group.node { "(n)" } else { "()-[n]->()" };
        let cypher =
            format!("UNWIND $rows AS r MATCH {pattern} WHERE id(n) = r.id SET n.{name} = {expr}");
        for chunk in members.chunks(BATCH) {
            let rows: Vec<Value> = chunk
                .iter()
                .map(|w| {
                    let mut row = BTreeMap::new();
                    row.insert("id".to_string(), Value::Int(w.id));
                    let v = match &w.value.value {
                        GramValue::Array(items) => {
                            Value::List(Arc::new(items.iter().map(typed_param).collect()))
                        }
                        single => typed_param(single),
                    };
                    row.insert("v".to_string(), v);
                    map_value(row)
                })
                .collect();
            if let Err(e) = conn.query_with_params(&cypher, batch_params(rows)) {
                let values: Vec<&Lowered> = chunk.iter().map(|w| w.value).collect();
                return Err(typed_failure(&e.to_string(), &values));
            }
        }
    }
    Ok(())
}

fn node_stored_id<'a>(n: &'a PlannedNode, settings: &LoadSettings) -> Option<&'a str> {
    // With an identity property the gram identifier is not stored (ADR-001 section 2.10).
    if settings.node_id_property.is_some() {
        None
    } else {
        n.key.as_deref()
    }
}

fn rel_stored_id<'a>(r: &'a PlannedRel, settings: &LoadSettings) -> Option<&'a str> {
    if settings.relationship_id_property.is_some() {
        None
    } else {
        r.key.as_deref()
    }
}

fn write_plan(
    conn: &mut Connection,
    plan: &LoadPlan,
    settings: &LoadSettings,
    res: &Resolution,
) -> Result<(Written, Vec<i64>, Vec<i64>), Diagnostic> {
    let mut written = Written::default();
    let mut ids: Vec<i64> = res.node.iter().map(|m| m.unwrap_or(0)).collect();

    // Create the unmatched nodes: runs of consecutive nodes with one label set,
    // in order of first appearance.
    let to_create: Vec<usize> = (0..plan.nodes.len())
        .filter(|i| res.node[*i].is_none())
        .collect();
    let mut i = 0;
    while i < to_create.len() {
        let set = label_set(&plan.nodes[to_create[i]]);
        let mut j = i;
        while j < to_create.len() && j - i < BATCH && label_set(&plan.nodes[to_create[j]]) == set {
            j += 1;
        }
        let pattern = label_pattern("n", &set)?;
        let rows = to_create[i..j]
            .iter()
            .map(|&k| {
                let n = &plan.nodes[k];
                let mut row = BTreeMap::new();
                row.insert("i".to_string(), Value::Int(k as i64));
                row.insert(
                    "props".to_string(),
                    props_value(node_stored_id(n, settings), &n.props, None)?,
                );
                Ok(map_value(row))
            })
            .collect::<Result<Vec<Value>, Diagnostic>>()?;
        let cypher =
            format!("UNWIND $rows AS r CREATE ({pattern}) SET n = r.props RETURN r.i, id(n)");
        let result = conn
            .query_with_params(&cypher, batch_params(rows))
            .map_err(db_error)?;
        if result.rows.len() != j - i {
            return Err(db_error(
                "a node batch returned an unexpected number of rows",
            ));
        }
        for row in &result.rows {
            let (Some(k), Some(id)) = (int_value(&row[0]), int_value(&row[1])) else {
                return Err(db_error("a node batch returned a non-integer id"));
            };
            ids[k as usize] = id;
        }
        written.nodes_created += j - i;
        i = j;
    }

    // Update the matched nodes the file defines: the file's properties win,
    // stated labels are added, nothing else changes. A matched reference is left alone.
    let matched_defined: Vec<usize> = (0..plan.nodes.len())
        .filter(|&i| res.node[i].is_some() && plan.nodes[i].defined)
        .collect();
    for chunk in matched_defined.chunks(BATCH) {
        let rows = chunk
            .iter()
            .map(|&k| {
                let n = &plan.nodes[k];
                let mut row = BTreeMap::new();
                row.insert("id".to_string(), Value::Int(ids[k]));
                row.insert("props".to_string(), props_value(None, &n.props, None)?);
                Ok(map_value(row))
            })
            .collect::<Result<Vec<Value>, Diagnostic>>()?;
        conn.query_with_params(
            "UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET n += r.props",
            batch_params(rows),
        )
        .map_err(db_error)?;
    }
    let mut by_labels: BTreeMap<Vec<String>, Vec<Value>> = BTreeMap::new();
    for &k in &matched_defined {
        let set = label_set(&plan.nodes[k]);
        if !set.is_empty() {
            let mut row = BTreeMap::new();
            row.insert("id".to_string(), Value::Int(ids[k]));
            by_labels.entry(set).or_default().push(map_value(row));
        }
    }
    for (set, rows) in by_labels {
        let pattern = label_pattern("n", &set)?;
        for chunk in rows.chunks(BATCH) {
            conn.query_with_params(
                &format!("UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET {pattern}"),
                batch_params(chunk.to_vec()),
            )
            .map_err(db_error)?;
        }
    }
    written.nodes_updated = matched_defined.len();

    // Update the matched relationships.
    let matched_rels: Vec<usize> = (0..plan.rels.len())
        .filter(|&i| res.rel[i].is_some())
        .collect();
    for chunk in matched_rels.chunks(BATCH) {
        let rows = chunk
            .iter()
            .map(|&k| {
                let r = &plan.rels[k];
                let mut row = BTreeMap::new();
                row.insert("id".to_string(), Value::Int(res.rel[k].unwrap_or_default()));
                row.insert(
                    "props".to_string(),
                    props_value(None, &r.props, r.annotation.as_ref())?,
                );
                Ok(map_value(row))
            })
            .collect::<Result<Vec<Value>, Diagnostic>>()?;
        conn.query_with_params(
            "UNWIND $rows AS r MATCH ()-[x]->() WHERE id(x) = r.id SET x += r.props",
            batch_params(rows),
        )
        .map_err(db_error)?;
    }
    written.relationships_updated = matched_rels.len();

    // Create the unmatched relationships: runs with one type, in order of appearance.
    let mut rel_ids: Vec<i64> = res.rel.iter().map(|m| m.unwrap_or(0)).collect();
    let rel_create: Vec<usize> = (0..plan.rels.len())
        .filter(|i| res.rel[*i].is_none())
        .collect();
    let ty_of = |k: usize| plan.rels[k].rel_type.as_deref().unwrap_or_default();
    let mut i = 0;
    while i < rel_create.len() {
        let ty = ty_of(rel_create[i]);
        let mut j = i;
        while j < rel_create.len() && j - i < BATCH && ty_of(rel_create[j]) == ty {
            j += 1;
        }
        let name = cypher_name(ty).map_err(|_| db_error("a type contains a NUL"))?;
        let rows = rel_create[i..j]
            .iter()
            .map(|&k| {
                let r = &plan.rels[k];
                let mut row = BTreeMap::new();
                row.insert("i".to_string(), Value::Int(k as i64));
                row.insert("s".to_string(), Value::Int(ids[r.start]));
                row.insert("e".to_string(), Value::Int(ids[r.end]));
                row.insert(
                    "props".to_string(),
                    props_value(rel_stored_id(r, settings), &r.props, r.annotation.as_ref())?,
                );
                Ok(map_value(row))
            })
            .collect::<Result<Vec<Value>, Diagnostic>>()?;
        let cypher = format!(
            "UNWIND $rows AS r MATCH (a) WHERE id(a) = r.s MATCH (b) WHERE id(b) = r.e \
             CREATE (a)-[x:{name}]->(b) SET x = r.props RETURN r.i, id(x)"
        );
        let result = conn
            .query_with_params(&cypher, batch_params(rows))
            .map_err(db_error)?;
        if result.rows.len() != j - i {
            return Err(db_error(
                "a relationship batch returned an unexpected number of rows",
            ));
        }
        for row in &result.rows {
            let (Some(k), Some(id)) = (int_value(&row[0]), int_value(&row[1])) else {
                return Err(db_error("a relationship batch returned a non-integer id"));
            };
            rel_ids[k as usize] = id;
        }
        written.relationships_created += j - i;
        i = j;
    }

    // Nodes created only because they were referenced (ADR-001 section 2.3).
    for (k, n) in plan.nodes.iter().enumerate() {
        if res.node[k].is_none() {
            written.warnings.extend(n.reference_only_warning());
        }
    }
    Ok((written, ids, rel_ids))
}
