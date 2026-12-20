//! gramtool: the spike's bridge between the scenario harness and Relate 1.7.
//!
//! gram-apply IN OUT [CYPHER...]   load IN (if non-empty), run each statement, export to OUT
//! gram-dump IN                    load IN and print its export (exit 3 if IN does not load)
//! store-apply DIR json|markdown [CYPHER...]   open or create a Relate store, run, checkpoint
//! store-dump DIR [json|markdown]  open a store and print its export, identified by `id`
//!
//! Exit codes: 0 ok, 2 usage or I/O, 3 the input does not load or open, 4 a statement failed.

use relate::{Database, OpenOptions, SnapshotCodecKind};
use relate_gram::settings::{ExportSettings, IdentityMode, LoadSettings};
use std::process::ExitCode;

fn run(conn: &mut relate::Connection, stmts: &[String]) -> Result<(), String> {
    for s in stmts {
        conn.query(s).map_err(|e| format!("{s}\n  {e}"))?;
    }
    Ok(())
}

fn export(conn: &mut relate::Connection, id_property: Option<&str>) -> Result<String, String> {
    let settings = ExportSettings {
        identity: IdentityMode::Auto,
        node_id_property: id_property.map(String::from),
        ..ExportSettings::default()
    };
    relate_gram::export(conn, &settings).map_err(|f| {
        f.diagnostics
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn load(conn: &mut relate::Connection, path: &str) -> Result<(), String> {
    let source = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    if source.iter().all(|b| b.is_ascii_whitespace()) {
        return Ok(());
    }
    let settings = LoadSettings {
        file_name: Some(path.to_string()),
        ..LoadSettings::default()
    };
    relate_gram::load(conn, &source, &settings).map(|_| ()).map_err(|f| {
        f.diagnostics
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn fail(code: u8, msg: String) -> ExitCode {
    eprintln!("{msg}");
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return fail(2, "usage: gramtool gram-apply|gram-dump|store-apply|store-dump ...".into());
    };
    match cmd.as_str() {
        "gram-apply" | "gram-dump" => {
            let Some(input) = args.get(1) else {
                return fail(2, "missing input".into());
            };
            let db = Database::open(":memory:").expect("open :memory:");
            let mut conn = db.connect().expect("connect");
            if let Err(e) = load(&mut conn, input) {
                return fail(3, e);
            }
            if cmd == "gram-apply" {
                let Some(out) = args.get(2) else {
                    return fail(2, "missing output".into());
                };
                if let Err(e) = run(&mut conn, &args[3..]) {
                    return fail(4, e);
                }
                match export(&mut conn, None) {
                    Ok(text) => {
                        if let Err(e) = std::fs::write(out, text) {
                            return fail(2, format!("cannot write {out}: {e}"));
                        }
                    }
                    Err(e) => return fail(4, e),
                }
            } else {
                match export(&mut conn, None) {
                    Ok(text) => print!("{text}"),
                    Err(e) => return fail(4, e),
                }
            }
            ExitCode::SUCCESS
        }
        "store-apply" => {
            let (Some(dir), Some(codec)) = (args.get(1), args.get(2)) else {
                return fail(2, "usage: store-apply DIR json|markdown [CYPHER...]".into());
            };
            let kind = match codec.as_str() {
                "json" => SnapshotCodecKind::Json,
                "markdown" => SnapshotCodecKind::Markdown,
                other => return fail(2, format!("unknown codec {other}")),
            };
            let opts = OpenOptions {
                snapshot_codec: Some(kind),
                ..OpenOptions::default()
            };
            let db = match Database::open_with(dir, opts) {
                Ok(db) => db,
                Err(e) => return fail(3, format!("cannot open {dir}: {e}")),
            };
            {
                let mut conn = db.connect().expect("connect");
                if let Err(e) = run(&mut conn, &args[3..]) {
                    return fail(4, e);
                }
            }
            if let Err(e) = db.checkpoint() {
                return fail(4, format!("checkpoint: {e}"));
            }
            ExitCode::SUCCESS
        }
        "store-dump" => {
            let Some(dir) = args.get(1) else {
                return fail(2, "missing store".into());
            };
            let opened = match args.get(2).map(String::as_str) {
                Some("json") => Database::open_with(dir, OpenOptions { snapshot_codec: Some(SnapshotCodecKind::Json), ..OpenOptions::default() }),
                Some("markdown") => Database::open_with(dir, OpenOptions { snapshot_codec: Some(SnapshotCodecKind::Markdown), ..OpenOptions::default() }),
                _ => Database::open(dir),
            };
            let db = match opened {
                Ok(db) => db,
                Err(e) => return fail(3, format!("cannot open {dir}: {e}")),
            };
            let mut conn = db.connect().expect("connect");
            match export(&mut conn, Some("id")) {
                Ok(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(4, e),
            }
        }
        other => fail(2, format!("unknown command {other}")),
    }
}
