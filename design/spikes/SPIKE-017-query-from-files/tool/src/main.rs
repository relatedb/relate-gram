//! gramcodec: SPIKE-017's tool. A minimal gram folder codec for Relate 1.7
//! (`relate::folder_codec`), and the timings the spike reads.
//!
//! open DIR [CYPHER...]            open DIR through the codec, run each query, print timings
//! write DIR CYPHER...             open, run each statement, checkpoint (writes the files back)
//! mem [CYPHER...] -- FILE...      relate_gram::load the files into :memory:, run each query
//! store-load DIR FILE...          load the files into a stored (snapshot) database at DIR
//! store-open DIR [CYPHER...]      open that stored database, run each query
//! decode DIR                      the codec's decode alone, and gram-frame's reading
//!                                 of the files as one text and one by one in parallel
//!
//! Each command prints one JSON object of timings (milliseconds) and query answers.
//! With GRAMCODEC_TRACE set, the codec reports each call Relate makes and its time.
//!
//! The codec reads `*.gram` files written one element per line: nodes
//! `(key:Label {k: v})` and relationships `(a)-[id:TYPE {k: v}]->(b)`. A
//! node's gram identifier is its folder key; a relationship's identifier
//! travels as its `@id` property. Encode keeps every element in the file
//! that holds it, puts a relationship with no home beside its start node,
//! and anything else new in `new.gram`, sorted, one element per line.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

use gram_frame::{classify, lower, GraphClass};
use gram_value::Value as GV;
use relate::folder_codec::{
    CheckAnswer, CodecError, CodecGraph, CodecInfo, CodecNode, CodecOntology, CodecRel,
    CodecState, CypherValue, DecodeInput, Decoded, EncodeInput, Encoded, FolderCodec,
    FolderCodecError, FolderFile, FolderPatch, GraphDelta, IndexMap, NodeKey, RefusalPoint,
};
use relate::{Database, OpenOptions};
use relate_gram::settings::LoadSettings;

#[derive(Debug)]
struct Gram {
    info: CodecInfo,
}

impl Gram {
    fn new() -> Self {
        Self {
            info: CodecInfo {
                file_extensions: vec!["gram".to_string()],
                refusal_point: RefusalPoint::Checkpoint,
                ..CodecInfo::new("gram", "0.0.1")
            },
        }
    }
}

fn value(v: &GV, at: &str) -> Result<CypherValue, CodecError> {
    Ok(match v {
        GV::Integer(i) => CypherValue::Int(*i),
        GV::Decimal(d) => CypherValue::Float(d.get()),
        GV::Boolean(b) => CypherValue::Bool(*b),
        GV::String(s) => CypherValue::Str(s.clone()),
        GV::Array(a) => CypherValue::List(
            a.iter()
                .map(|x| value(x, at))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        other => {
            return Err(CodecError::unsupported(format!(
                "{at}: value {other:?} is outside the spike codec"
            )))
        }
    })
}

fn props(m: &gram_value::Map, at: &str) -> Result<IndexMap<String, CypherValue>, CodecError> {
    m.iter()
        .map(|(k, v)| Ok((k.clone(), value(v, at)?)))
        .collect()
}

impl FolderCodec for Gram {
    fn info(&self) -> &CodecInfo {
        &self.info
    }

    fn select(
        &self,
        paths: &[String],
        _: Option<&CodecOntology>,
    ) -> Result<Vec<String>, FolderCodecError> {
        trace(&format!("select over {} paths", paths.len()));
        Ok(paths
            .iter()
            .filter(|p| self.info.has_file_extension(p))
            .cloned()
            .collect())
    }

    fn decode(&self, input: DecodeInput<'_>) -> Result<Decoded, FolderCodecError> {
        trace(&format!("decode {} files", input.files.len()));
        let started = Instant::now();
        // One text for the whole folder, so a reference in one file resolves
        // to a definition in another.
        let mut text = String::new();
        for f in input.files {
            let t = std::str::from_utf8(&f.bytes)
                .map_err(|e| CodecError::malformed(format!("{}: {e}", f.path)))?;
            text.push_str(t);
            text.push('\n');
        }
        let low = lower(&text);
        if let Some(d) = low
            .diagnostics
            .iter()
            .find(|d| d.severity == gram_frame::Severity::Error)
        {
            return Err(CodecError::malformed(format!("{d:?}")).into());
        }
        let rows = low.frame.rows();
        let classes = classify(&low.frame);
        let mut graph = CodecGraph::default();
        for (h, row) in rows.iter().enumerate().skip(1) {
            match classes[h] {
                GraphClass::Node => {
                    let key = row.id.clone().ok_or_else(|| {
                        CodecError::unsupported("an anonymous node has no folder key")
                    })?;
                    graph.nodes.push(CodecNode {
                        props: props(&row.props, &key)?,
                        labels: row.labels.clone(),
                        key,
                    });
                }
                GraphClass::Relationship => {
                    let at = row.id.clone().unwrap_or_else(|| format!("row {h}"));
                    let end = |i: usize| {
                        rows[row.members[i] as usize]
                            .id
                            .clone()
                            .ok_or_else(|| CodecError::unsupported("an anonymous endpoint"))
                    };
                    let mut p = props(&row.props, &at)?;
                    if let Some(id) = &row.id {
                        p.insert("@id".to_string(), CypherValue::Str(id.clone()));
                    }
                    graph.rels.push(CodecRel {
                        rel_type: row.labels.first().cloned().unwrap_or_default(),
                        start: end(0)?,
                        end: end(1)?,
                        props: p,
                    });
                }
                _ => {
                    return Err(CodecError::unsupported(format!(
                        "{at}: only nodes and relationships",
                        at = row.id.clone().unwrap_or_default()
                    ))
                    .into())
                }
            }
        }
        trace(&format!("decode took {} ms", ms(started)));
        Ok(Decoded {
            graph,
            state: CodecState::default(),
        })
    }

    fn encode(&self, input: EncodeInput<'_>) -> Result<Encoded, FolderCodecError> {
        trace(&format!("encode {} files", input.files.len()));
        let started = Instant::now();
        // Where each element lives now: its key at the head of its line.
        let mut home: HashMap<String, String> = HashMap::new();
        for f in input.files {
            let t = String::from_utf8_lossy(&f.bytes);
            for line in t.lines() {
                if let Some((node, rel)) = line_keys(line) {
                    home.insert(rel.map_or(node, |r| format!("-{r}")), f.path.clone());
                }
            }
        }
        let fallback = if input.files.len() == 1 {
            input.files[0].path.clone()
        } else {
            "new.gram".to_string()
        };
        let mut keys = Vec::new();
        let mut key_of: HashMap<i64, String> = HashMap::new();
        let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for n in &input.graph.nodes {
            let key = n.key.clone().unwrap_or_else(|| {
                let k = format!("new_{}", n.id);
                keys.push(NodeKey {
                    id: n.id,
                    key: k.clone(),
                });
                k
            });
            key_of.insert(n.id, key.clone());
            let path = home.get(&key).cloned().unwrap_or_else(|| fallback.clone());
            let line = format!("({key}{}{})", labels(&n.labels), record(&n.props, None));
            out.entry(path).or_default().push((format!("0{key}"), line));
        }
        for r in &input.graph.rels {
            let s = key_of[&r.start].clone();
            let e = key_of[&r.end].clone();
            let id = match r.props.get("@id") {
                Some(CypherValue::Str(s)) => Some(s.clone()),
                _ => None,
            };
            let path = id
                .as_ref()
                .and_then(|i| home.get(&format!("-{i}")))
                .or_else(|| home.get(&s))
                .cloned()
                .unwrap_or_else(|| fallback.clone());
            let line = format!(
                "({s})-[{}:{}{}]->({e})",
                id.clone().unwrap_or_default(),
                r.rel_type,
                record(&r.props, Some("@id"))
            );
            let sort = format!("1{}", id.unwrap_or_else(|| format!("{s}>{e}")));
            out.entry(path).or_default().push((sort, line));
        }
        let mut writes = Vec::new();
        for (path, mut lines) in out {
            lines.sort();
            let mut text = String::new();
            for (_, l) in lines {
                text.push_str(&l);
                text.push('\n');
            }
            writes.push(FolderFile {
                path,
                bytes: text.into_bytes(),
            });
        }
        let written: std::collections::HashSet<&str> =
            writes.iter().map(|w| w.path.as_str()).collect();
        let deletes = input
            .files
            .iter()
            .filter(|f| !written.contains(f.path.as_str()))
            .map(|f| f.path.clone())
            .collect();
        trace(&format!("encode took {} ms", ms(started)));
        Ok(Encoded {
            patch: FolderPatch {
                writes,
                deletes,
                keys,
            },
            state: CodecState::default(),
        })
    }

    fn check(
        &self,
        _: &[String],
        _: &[FolderFile],
        _: &GraphDelta,
        _: Option<&CodecOntology>,
    ) -> Result<CheckAnswer, FolderCodecError> {
        Ok(CheckAnswer::Admit)
    }
}

fn trace(what: &str) {
    if std::env::var_os("GRAMCODEC_TRACE").is_some() {
        eprintln!("gramcodec: {what}");
    }
}

/// The node key at the head of a canonical line, and the relationship's
/// identifier when the line is a relationship.
fn line_keys(line: &str) -> Option<(String, Option<String>)> {
    let rest = line.strip_prefix('(')?;
    let stop = |c: char| matches!(c, ':' | ')' | ' ' | '{');
    let end = rest.find(stop)?;
    let node = rest[..end].to_string();
    let after = &rest[end..];
    if let Some(i) = after.find(")-[") {
        let r = &after[i + 3..];
        let e = r.find(|c: char| matches!(c, ':' | ']' | ' ' | '{'))?;
        let id = &r[..e];
        return Some((node, (!id.is_empty()).then(|| id.to_string())));
    }
    Some((node, None))
}

fn labels(ls: &[String]) -> String {
    ls.iter().map(|l| format!(":{l}")).collect()
}

fn record(p: &IndexMap<String, CypherValue>, skip: Option<&str>) -> String {
    let mut entries: Vec<_> = p.iter().filter(|(k, _)| Some(k.as_str()) != skip).collect();
    if entries.is_empty() {
        return String::new();
    }
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let body: Vec<String> = entries
        .iter()
        .map(|(k, v)| format!("{k}: {}", render(v)))
        .collect();
    format!(" {{{}}}", body.join(", "))
}

fn render(v: &CypherValue) -> String {
    match v {
        CypherValue::Int(i) => i.to_string(),
        CypherValue::Float(f) => format!("{f:?}"),
        CypherValue::Bool(b) => b.to_string(),
        CypherValue::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        CypherValue::List(l) => format!(
            "[{}]",
            l.iter().map(render).collect::<Vec<_>>().join(", ")
        ),
        other => format!("\"{other:?}\""),
    }
}

// ---- the timings ---------------------------------------------------------

fn ms(t: Instant) -> f64 {
    (t.elapsed().as_secs_f64() * 1e6).round() / 1e3
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

struct Report(Vec<(String, String)>);

impl Report {
    fn num(&mut self, k: &str, v: f64) {
        self.0.push((k.to_string(), v.to_string()));
    }
    fn text(&mut self, k: &str, v: &str) {
        self.0.push((k.to_string(), json_str(v)));
    }
    fn print(&self) {
        let body: Vec<String> = self
            .0
            .iter()
            .map(|(k, v)| format!("{}: {v}", json_str(k)))
            .collect();
        println!("{{{}}}", body.join(", "));
    }
}

fn queries(conn: &mut relate::Connection, qs: &[String], rep: &mut Report) -> Result<(), String> {
    for (i, q) in qs.iter().enumerate() {
        let t = Instant::now();
        let r = conn.query(q).map_err(|e| format!("{q}: {e}"))?;
        rep.num(&format!("q{i}_ms"), ms(t));
        rep.text(&format!("q{i}"), &format!("{:?}", r.rows));
    }
    Ok(())
}

fn codec_opts() -> OpenOptions {
    OpenOptions {
        folder_codec: Some(Arc::new(Gram::new())),
        ..OpenOptions::default()
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let mut rep = Report(Vec::new());
    let cmd = args.first().ok_or("usage: gramcodec open|write|mem|store-load|store-open")?;
    match cmd.as_str() {
        "open" | "write" => {
            let dir = args.get(1).ok_or("missing DIR")?;
            let t = Instant::now();
            let db = Database::open_with(dir, codec_opts()).map_err(|e| e.to_string())?;
            rep.num("open_ms", ms(t));
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            queries(&mut conn, &args[2..], &mut rep)?;
            if cmd == "write" {
                let t = Instant::now();
                db.checkpoint().map_err(|e| e.to_string())?;
                rep.num("checkpoint_ms", ms(t));
            }
            let t = Instant::now();
            drop(conn);
            drop(db);
            rep.num("close_ms", ms(t));
        }
        "mem" => {
            let split = args.iter().position(|a| a == "--").ok_or("missing --")?;
            let mut source = Vec::new();
            let t = Instant::now();
            for f in &args[split + 1..] {
                source.extend(std::fs::read(f).map_err(|e| format!("{f}: {e}"))?);
                source.push(b'\n');
            }
            rep.num("read_ms", ms(t));
            let t = Instant::now();
            let db = Database::open(":memory:").map_err(|e| e.to_string())?;
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            relate_gram::load(&mut conn, &source, &LoadSettings::default())
                .map_err(|f| format!("{:?}", f.diagnostics.first()))?;
            rep.num("load_ms", ms(t));
            queries(&mut conn, &args[1..split], &mut rep)?;
        }
        "decode" => {
            // The codec's decode alone, on every *.gram file under DIR: the
            // part of an open that is the codec's, not Relate's.
            let dir = args.get(1).ok_or("missing DIR")?;
            let t = Instant::now();
            let mut files = Vec::new();
            let mut stack = vec![std::path::PathBuf::from(dir)];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).map_err(|e| e.to_string())? {
                    let p = e.map_err(|e| e.to_string())?.path();
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if name.starts_with('.') {
                        continue;
                    }
                    if p.is_dir() {
                        stack.push(p);
                    } else if name.ends_with(".gram") {
                        files.push(FolderFile {
                            path: p.display().to_string(),
                            bytes: std::fs::read(&p).map_err(|e| e.to_string())?,
                        });
                    }
                }
            }
            rep.num("read_ms", ms(t));
            let t = Instant::now();
            let state = CodecState::default();
            let decoded = Gram::new()
                .decode(DecodeInput {
                    files: &files,
                    ontology: None,
                    state: &state,
                    value_encoding: 0,
                })
                .map_err(|e| e.to_string())?;
            rep.num("decode_ms", ms(t));
            rep.num("nodes", decoded.graph.nodes.len() as f64);
            rep.num("rels", decoded.graph.rels.len() as f64);
            let t = Instant::now();
            let low = lower(&String::from_utf8_lossy(
                &files.iter().flat_map(|f| f.bytes.clone()).collect::<Vec<u8>>(),
            ));
            rep.num("lower_only_ms", ms(t));
            rep.num("rows", low.frame.rows().len() as f64);
            // Each file read on its own, the files spread over the cores: what
            // a codec could do if a file's references to other files' nodes
            // were joined after reading.
            let t = Instant::now();
            let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
            let chunk = files.len().div_ceil(cores).max(1);
            let rows: usize = std::thread::scope(|sc| {
                let hs: Vec<_> = files
                    .chunks(chunk)
                    .map(|part| {
                        sc.spawn(move || {
                            part.iter()
                                .map(|f| lower(&String::from_utf8_lossy(&f.bytes)).frame.rows().len())
                                .sum::<usize>()
                        })
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap_or(0)).sum()
            });
            rep.num("lower_per_file_parallel_ms", ms(t));
            rep.num("cores", cores as f64);
            rep.num("rows_per_file_total", rows as f64);
        }
        "store-load" => {
            let dir = args.get(1).ok_or("missing DIR")?;
            let mut source = Vec::new();
            for f in &args[2..] {
                source.extend(std::fs::read(f).map_err(|e| format!("{f}: {e}"))?);
                source.push(b'\n');
            }
            let t = Instant::now();
            let db = Database::open(dir).map_err(|e| e.to_string())?;
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            relate_gram::load(&mut conn, &source, &LoadSettings::default())
                .map_err(|f| format!("{:?}", f.diagnostics.first()))?;
            rep.num("load_ms", ms(t));
            let t = Instant::now();
            db.checkpoint().map_err(|e| e.to_string())?;
            rep.num("checkpoint_ms", ms(t));
        }
        "store-open" => {
            let dir = args.get(1).ok_or("missing DIR")?;
            let t = Instant::now();
            let db = Database::open(dir).map_err(|e| e.to_string())?;
            rep.num("open_ms", ms(t));
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            queries(&mut conn, &args[2..], &mut rep)?;
        }
        other => return Err(format!("unknown command {other}")),
    }
    rep.print();
    Ok(())
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(3)
        }
    }
}
