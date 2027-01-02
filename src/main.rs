//! The `relate-gram` command: check, load, export and normalize gram files.

mod help;

use relate::{Connection, Database};
use relate_gram::canonical::{OutputForm, TextFormat};
use relate_gram::diagnostics::Diagnostic;
use relate_gram::fix::{Direction, FixOptions, OctalAs};
use relate_gram::identify::{self, Generator, Minter};
use relate_gram::matching;
use relate_gram::normalize::NormalizeOptions;
use relate_gram::render::render;
use relate_gram::settings::{ExportSettings, Extensions, IdentityMode, LoadSettings};
use relate_gram::writer::{self, Prefix};
use std::io::{Read, Write};
use std::process::ExitCode;

const HELP: &str = "\
relate-gram: load gram files into Relate, and export Relate databases as gram

USAGE
    relate-gram check FILE...             Check files without a database
    relate-gram check --join INPUT...     Check files and directories as one graph (see below)
    relate-gram load FILE... --db PATH    Load files into the Relate database at PATH
    relate-gram export --db PATH          Write the database at PATH as gram to stdout
    relate-gram export --db PATH --dir DIR [--files N]
                                          Write the database as a layout directory: a root file and
                                          multiline partition files (every element needs an identifier)
    relate-gram check DIR                 Check a directory as one graph; a layout directory also gets
                                          the layout and identifier-shape rules
    relate-gram match PATTERN INPUT...    Print the nodes and relationships that match a pattern
    relate-gram normalize INPUT...        Print any gram as data: strings quoted, everything else
                                          as written, without a database
    relate-gram normalize --format multiline|lines INPUT...
                                          Print it with one property or one element per line
    relate-gram fix FILE [OPTIONS]        Correct the errors of a file that have a mechanical fix;
                                          writes FILE.fixed.gram and leaves FILE alone
    relate-gram identify INPUT [OPTIONS]  Give the elements of a file or layout directory that have
                                          no identifier one, and write the multiline format (see below)
    relate-gram identify --delegate       Print the next sub-prefix of the writer, for a sub-agent
    relate-gram sum INPUT... [-o FILE]    Every element of every input; an identifier that an
                                          earlier input uses is renamed (see below)
    relate-gram merge INPUT... [-o FILE]  Every input as one graph; elements with the same
                                          identifier are one element, and later values win
    relate-gram part INPUT [--files N] -o DIR
                                          Write one graph as a layout directory, without a database

FILE may be `-` for standard input. `check`, `load` and `normalize` also take a DIRECTORY: every
`*.gram` file below it (names starting with a dot are skipped) is read as one graph.

JOIN
    --join            Read every INPUT (a file, `-`, or a directory with its `*.gram` files below it)
                      as one graph in one identifier space, and report what no single file shows:
                      a node no input defines, an identifier defined twice, an identifier used as
                      both a node and a relationship, a relationship whose appearances disagree.
    --require-ids     Report every element that has no identifier (with --join, across all inputs).
    --format NAME     Also report each file that is not written in that format (`format.drift`).
    --join does not take --node-id-property or --relationship-id-property.

OPTIONS
    --db PATH                       The Relate database (a directory; created by `load`)
    --node-id-property NAME         Use a node property as identity instead of `@id`
    --relationship-id-property NAME Use a relationship property as identity
    --extension NAME                Turn on an experimental extension (repeatable; `check`, `load`, `export`
                                    and `normalize`): annotations
    --identity auto|generate|property
                                    How `export` chooses identifiers (default auto)
    --format multiline|lines        `export`, `normalize`: write that format, each property or each
                                    element on its own line, in identifier order; `check`: report
                                    drift from it
    --lines                         The same as --format lines
    --strip-comments                `normalize`: leave every comment out
    --dir DIR                       `export`: write a layout directory (ADR-022) instead of one file
    --files N                       With --dir: the number of partition files, a power of two from 1 to
                                    65536 (default 4096, or the count of an existing layout)
    --max-errors N                  List at most N errors (default 100)
    -o, --output FILE               Write export or normalize output to FILE instead of stdout
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help; after a command, the help of that command
    -V, --version                   Show the version

SUM, MERGE AND PART
    Each INPUT is a file, `-` or a directory, and a directory is one input. The result is written
    in the multiline format, with their comments, to standard output or -o, and only when there are
    no errors. `sum` renames a later `ada` to `ada#2` and follows its references; each input must
    define what it references. `merge` unites labels and properties, and may leave references
    that no input defines. `part` chooses a partition file by the node identifier (a relationship
    goes with its start node; anonymous nodes go to the first file).

IDENTIFY OPTIONS
    --all                           Rename every element, not only those with no identifier, and
                                    rewrite every reference (renaming makes new elements: use it once)
    --generate NAME                 `prefix-counter` (default: `<prefix>.<counter>` under the writer's
                                    prefix) or `property:NAME` (a node takes its property's value)
    --prefix PREFIX, --start N      Use this writer prefix and first counter; the recorded state is
                                    neither read nor changed
    --mapping FILE                  With --all, write `old<TAB>new` for each renamed element (`-` is
                                    standard output; not with --json); not a file identify reads or writes
    --delegate                      Print the next sub-prefix of the writer and exit
    --json                          Print the report as one JSON object on standard output
    -o, --output FILE               Write the result there instead of in place (`-` for stdout)
    A file or directory is rewritten in place. The writer's prefix and counter come from --prefix,
    then RELATE_GRAM_WRITER and RELATE_GRAM_COUNTER, then the file relate-gram/writer in the user's
    configuration directory; with none, a prefix is drawn and recorded there.

FIX OPTIONS
    --rel-type NAME                 Give every untyped relationship the type NAME
    --direction right|left          Point every undirected or bidirectional arrow right (from the
                                    left node to the right node, as written) or left
    --octal decimal|octal           Read an octal literal such as 010 as ten or as eight
    -o, --output FILE               Write to FILE instead (`-` for standard output)
    --in-place                      Replace FILE, after copying it to FILE.orig
    --no-backup                     With --in-place, do not copy the original
    --force                         Replace an existing output file or backup
    --no-annotate                   Do not write `// relate-gram: error[...]` comments above the
                                    lines whose errors cannot be fixed (earlier ones are removed)
    Without --in-place the original is never changed, and an existing FILE.fixed.gram is never
    replaced. A fix that needs a choice is applied only when its option is given.

EXIT STATUS
    0 success, 1 the files have errors (`match`: nothing matched), 2 bad usage or an input/output
    problem (`match`: also an input with errors)

Behavior is specified in the ADRs under design/adr/ of the relate-gram repository.
";

#[derive(Default)]
struct Options {
    files: Vec<String>,
    db: Option<String>,
    output: Option<String>,
    quiet: bool,
    join: bool,
    require_ids: bool,
    format: Option<TextFormat>,
    strip_comments: bool,
    dir: Option<String>,
    files_n: Option<u32>,
    load: LoadSettings,
    export: ExportSettings,
    fix: FixOptions,
    extensions: Vec<String>,
    in_place: bool,
    no_backup: bool,
    force: bool,
    all: bool,
    generator: Option<Generator>,
    prefix: Option<Prefix>,
    start: Option<u64>,
    delegate: bool,
    mapping: Option<String>,
    json: bool,
    /// `match`: the patterns of `-e` and `-f` in order, `--id`, `--empty-ends` and what to write
    /// in place of gram.
    patterns: Vec<PatternArg>,
    ids: Vec<String>,
    empty_ends: bool,
    reports: Vec<Report>,
}

/// Where pattern text comes from.
enum PatternArg {
    Text(String),
    File(String),
}

/// What `match` writes in place of the matched elements.
#[derive(Clone, Copy, PartialEq)]
enum Report {
    Locations,
    Count,
    Files,
    Quiet,
}

/// The options `match` takes; any other is a usage error (ADR-026 section 2.1).
const MATCH_OPTIONS: [&str; 20] = [
    "-e",
    "-f",
    "--id",
    "--empty-ends",
    "--format",
    "--lines",
    "-o",
    "--output",
    "-n",
    "--locations",
    "-c",
    "--count",
    "-l",
    "--files-with-matches",
    "-q",
    "--quiet",
    "--max-errors",
    "-h",
    "--help",
    "-",
];

enum Command {
    Check,
    Load,
    Export,
    Normalize,
    Fix,
    Identify,
    Sum,
    Merge,
    Part,
    Match,
}

struct Usage(String);

fn usage<T>(message: impl Into<String>) -> Result<T, Usage> {
    Err(Usage(message.into()))
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, Usage> {
    match args.next() {
        Some(v) => Ok(v),
        None => usage(format!("{flag} needs a value")),
    }
}

fn parse(args: Vec<String>) -> Result<Option<(Command, Options)>, Usage> {
    let mut it = args.into_iter();
    let first = it.next();
    let name = first.clone().unwrap_or_default();
    let command = match first.as_deref() {
        None | Some("-h") | Some("--help") => {
            print!("{HELP}");
            return Ok(None);
        }
        Some("help") => {
            print!("{}", it.next().and_then(|c| help::of(&c)).unwrap_or(HELP));
            return Ok(None);
        }
        Some("-V") | Some("--version") => {
            println!("relate-gram {}", env!("CARGO_PKG_VERSION"));
            return Ok(None);
        }
        Some("check") => Command::Check,
        Some("load") => Command::Load,
        Some("export") => Command::Export,
        Some("normalize") => Command::Normalize,
        Some("fix") => Command::Fix,
        Some("identify") => Command::Identify,
        Some("sum") => Command::Sum,
        Some("merge") => Command::Merge,
        Some("part") => Command::Part,
        Some("match") => Command::Match,
        Some(other) => return usage(format!("unknown command `{other}`")),
    };
    let mut o = Options::default();
    // `fix` marks the errors it cannot fix with comments unless told not to.
    o.fix.annotate = true;
    while let Some(arg) = it.next() {
        let matching = matches!(command, Command::Match);
        if matching && arg.starts_with('-') && !MATCH_OPTIONS.contains(&arg.as_str()) {
            return usage(format!("match does not take `{arg}`"));
        }
        match arg.as_str() {
            "-e" if matching => o.patterns.push(PatternArg::Text(value(&mut it, &arg)?)),
            "-f" if matching => o.patterns.push(PatternArg::File(value(&mut it, &arg)?)),
            "--id" if matching => o.ids.push(value(&mut it, &arg)?),
            "--empty-ends" if matching => o.empty_ends = true,
            "-n" | "--locations" if matching => o.reports.push(Report::Locations),
            "-c" | "--count" if matching => o.reports.push(Report::Count),
            "-l" | "--files-with-matches" if matching => o.reports.push(Report::Files),
            "-q" | "--quiet" if matching => {
                o.quiet = true;
                o.reports.push(Report::Quiet);
            }
            "-h" | "--help" => {
                print!("{}", help::of(&name).unwrap_or(HELP));
                return Ok(None);
            }
            "--db" => o.db = Some(value(&mut it, "--db")?),
            "-o" | "--output" => o.output = Some(value(&mut it, "--output")?),
            "-q" | "--quiet" => o.quiet = true,
            "--join" => o.join = true,
            "--require-ids" => o.require_ids = true,
            "--format" => {
                let v = value(&mut it, "--format")?;
                let form = match TextFormat::from_name(&v) {
                    Some(f) => f,
                    None => return usage(format!("--format takes multiline or lines, not `{v}`")),
                };
                if o.format.is_some_and(|f| f != form) {
                    return usage("two different formats were asked for");
                }
                o.format = Some(form);
            }
            "--lines" => {
                if o.format.is_some_and(|f| f != TextFormat::Lines) {
                    return usage("two different formats were asked for");
                }
                o.format = Some(TextFormat::Lines);
            }
            "--dir" => o.dir = Some(value(&mut it, "--dir")?),
            "--files" => {
                let v = value(&mut it, "--files")?;
                o.files_n = match v.parse::<u64>() {
                    Ok(n) if relate_gram::layout::valid_files(n) => Some(n as u32),
                    _ => {
                        return usage(format!(
                            "--files takes a power of two from 1 to {}, not `{v}`",
                            relate_gram::layout::MAX_FILES
                        ))
                    }
                }
            }
            "--identity" if matches!(command, Command::Normalize) => {
                return usage(
                    "--identity was removed from normalize, which keeps identifiers as written; \
                     `identify` names elements",
                )
            }
            "--node-id-property" | "--relationship-id-property"
                if matches!(command, Command::Normalize) =>
            {
                return usage(format!(
                    "{arg} was removed from normalize, which keeps identifiers as written; \
                     `identify --generate property:NAME` names elements from a property"
                ))
            }
            "--node-id-property" => {
                let v = value(&mut it, &arg)?;
                o.load.node_id_property = Some(v.clone());
                o.export.node_id_property = Some(v);
            }
            "--relationship-id-property" => {
                let v = value(&mut it, &arg)?;
                o.load.relationship_id_property = Some(v.clone());
                o.export.relationship_id_property = Some(v);
            }
            "--extension" => o.extensions.push(value(&mut it, &arg)?),
            "--tags" => {
                return usage(
                    "--tags was removed: a tag outside the known ones is an error, and a text \
                     tag such as md is read as a string",
                )
            }
            "--strip-comments" => o.strip_comments = true,
            "--identity" => {
                o.export.identity = match value(&mut it, &arg)?.as_str() {
                    "auto" => IdentityMode::Auto,
                    "generate" => IdentityMode::Generate,
                    "property" => IdentityMode::Property,
                    other => {
                        return usage(format!(
                            "--identity takes auto, generate or property, not `{other}`"
                        ))
                    }
                }
            }
            "--rel-type" => o.fix.rel_type = Some(value(&mut it, &arg)?),
            "--direction" => {
                o.fix.direction = Some(match value(&mut it, &arg)?.as_str() {
                    "right" => Direction::Right,
                    "left" => Direction::Left,
                    other => {
                        return usage(format!("--direction takes right or left, not `{other}`"))
                    }
                })
            }
            "--octal" => {
                o.fix.octal = Some(match value(&mut it, &arg)?.as_str() {
                    "decimal" => OctalAs::Decimal,
                    "octal" => OctalAs::Octal,
                    other => {
                        return usage(format!("--octal takes decimal or octal, not `{other}`"))
                    }
                })
            }
            "--all" => o.all = true,
            "--generate" => {
                let v = value(&mut it, &arg)?;
                o.generator = Some(Generator::parse(&v).map_err(Usage)?);
            }
            "--prefix" => {
                let v = value(&mut it, &arg)?;
                o.prefix = Some(Prefix::parse(&v).map_err(Usage)?);
            }
            "--start" => {
                let v = value(&mut it, &arg)?;
                o.start = match v.parse::<u64>() {
                    Ok(n) => Some(n),
                    Err(_) => return usage(format!("--start takes a number, not `{v}`")),
                }
            }
            "--delegate" => o.delegate = true,
            "--mapping" => o.mapping = Some(value(&mut it, &arg)?),
            "--json" => o.json = true,
            "--in-place" => o.in_place = true,
            "--no-backup" => o.no_backup = true,
            "--force" => o.force = true,
            "--no-annotate" => o.fix.annotate = false,
            "--max-errors" => {
                let v = value(&mut it, &arg)?;
                o.load.max_diagnostics = match v.parse::<usize>() {
                    Ok(n) if n > 0 => n,
                    _ => return usage(format!("--max-errors takes a positive number, not `{v}`")),
                }
            }
            "-" => o.files.push(arg),
            flag if flag.starts_with('-') => return usage(format!("unknown option `{flag}`")),
            _ => o.files.push(arg),
        }
    }
    if matches!(command, Command::Match) {
        o.reports.dedup();
        if o.reports.len() > 1 {
            return usage("give at most one of -n, -c, -l and -q");
        }
        if !o.reports.is_empty() && (o.format.is_some() || o.empty_ends) {
            return usage("--format, --lines and --empty-ends apply to gram output only");
        }
        if o.patterns.is_empty() && o.ids.is_empty() {
            if o.files.is_empty() {
                return usage("match needs a PATTERN and at least one INPUT");
            }
            o.patterns.push(PatternArg::Text(o.files.remove(0)));
        }
        if o.files.is_empty() {
            return usage("match needs at least one INPUT");
        }
        let stdin_patterns = o
            .patterns
            .iter()
            .filter(|p| matches!(p, PatternArg::File(f) if f == "-"))
            .count();
        if stdin_patterns + o.files.iter().filter(|f| *f == "-").count() > 1 {
            return usage("standard input can be given only once");
        }
        return Ok(Some((command, o)));
    }
    match command {
        Command::Check if o.files.is_empty() => return usage("check needs at least one FILE"),
        Command::Load if o.files.is_empty() => return usage("load needs at least one FILE"),
        Command::Load | Command::Export if o.db.is_none() => {
            return usage("this command needs --db PATH")
        }
        Command::Normalize if o.files.is_empty() => {
            return usage("normalize needs at least one INPUT")
        }
        Command::Export if !o.files.is_empty() => return usage("export takes no FILE"),
        Command::Fix if o.files.len() != 1 => return usage("fix needs exactly one FILE"),
        Command::Fix if o.in_place && o.output.is_some() => {
            return usage("--in-place and --output cannot be used together")
        }
        Command::Fix if o.in_place && o.files[0] == "-" => {
            return usage("--in-place needs a file, not standard input")
        }
        Command::Sum if o.files.is_empty() => return usage("sum needs at least one INPUT"),
        Command::Merge if o.files.is_empty() => return usage("merge needs at least one INPUT"),
        Command::Part if o.files.len() != 1 => {
            return usage("part needs exactly one INPUT (a file, `-` or a directory)")
        }
        Command::Part if o.output.as_deref().is_none_or(|d| d == "-") => {
            return usage("part needs -o DIR, the layout directory to write")
        }
        Command::Sum | Command::Merge | Command::Part
            if o.load.node_id_property.is_some() || o.load.relationship_id_property.is_some() =>
        {
            return usage(
                "sum, merge and part do not take --node-id-property or \
                 --relationship-id-property: elements are matched by their gram identifiers",
            )
        }
        Command::Sum | Command::Merge | Command::Part if !o.extensions.is_empty() => {
            return usage("sum, merge and part take no --extension")
        }
        Command::Sum | Command::Merge | Command::Part if o.db.is_some() => {
            return usage("sum, merge and part use no database; --db does not apply")
        }
        Command::Sum | Command::Merge | Command::Part if o.format.is_some() => {
            return usage("sum, merge and part write the multiline format; --format does not apply")
        }
        Command::Identify if o.delegate => {
            if !o.files.is_empty() {
                return usage("--delegate takes no INPUT");
            }
            if o.all {
                return usage("--all and --delegate cannot be used together");
            }
        }
        Command::Identify if o.files.len() != 1 => {
            return usage("identify needs exactly one INPUT (a file, `-` or a layout directory)")
        }
        Command::Identify => {
            if o.start.is_some() && o.prefix.is_none() {
                return usage("--start needs --prefix: a counter belongs to a prefix");
            }
            if is_dir(&o.files[0]) && o.output.is_some() {
                return usage("a layout directory is rewritten in place; -o does not apply");
            }
            let graph_to_stdout = if is_dir(&o.files[0]) {
                false
            } else {
                match o.output.as_deref() {
                    Some(path) => path == "-",
                    None => o.files[0] == "-",
                }
            };
            if graph_to_stdout && o.json {
                return usage("--json needs the graph to go to a file: standard output is taken");
            }
            if graph_to_stdout && o.mapping.as_deref() == Some("-") {
                return usage(
                    "--mapping - needs the graph to go to a file: standard output is taken",
                );
            }
            if o.mapping.is_some() && !o.all {
                return usage("--mapping records the renames of --all; give --all too");
            }
            if o.json && o.mapping.as_deref() == Some("-") {
                return usage(
                    "--json and --mapping - both take standard output; give --mapping a file",
                );
            }
        }
        _ => {}
    }
    if !matches!(command, Command::Identify)
        && (o.all
            || o.generator.is_some()
            || o.prefix.is_some()
            || o.start.is_some()
            || o.delegate
            || o.mapping.is_some()
            || o.json)
    {
        return usage(
            "--all, --generate, --prefix, --start, --delegate, --mapping and --json are options of identify",
        );
    }
    if !o.extensions.is_empty() {
        if let Command::Fix = command {
            return usage("fix takes no --extension; it corrects the errors of the strict subset");
        }
        let set = Extensions::from_names(o.extensions.iter().map(String::as_str))
            .map_err(|d| Usage(d.message))?;
        o.load.extensions = set;
        o.export.extensions = set;
    }
    if o.dir.is_some() {
        if !matches!(command, Command::Export) {
            return usage("--dir is an option of export");
        }
        if o.format.is_some() {
            return usage(
                "export --dir always writes the multiline format; --format and --lines do not apply",
            );
        }
        if o.output.is_some() {
            return usage("export --dir writes a directory; --output does not apply");
        }
        if !o.extensions.is_empty() {
            return usage("export --dir does not cover the annotations extension");
        }
        if o.export.identity == IdentityMode::Generate {
            return usage(
                "export --dir holds only identified elements; --identity generate does not apply",
            );
        }
    }
    if o.files_n.is_some() && o.dir.is_none() && !matches!(command, Command::Part) {
        return usage("--files is an option of export --dir and part");
    }
    if o.format.is_some() && matches!(command, Command::Fix) {
        return usage(
            "--format was removed from fix, which only corrects mistakes; `normalize --format` \
             writes that format",
        );
    }
    if o.strip_comments && !matches!(command, Command::Normalize) {
        return usage("--strip-comments is an option of normalize");
    }
    if o.format.is_some() && matches!(command, Command::Load | Command::Identify) {
        return usage("--format is an option of check, export and normalize");
    }
    if o.format.is_some()
        && !o.extensions.is_empty()
        && matches!(command, Command::Export | Command::Normalize)
    {
        return usage("--format and --lines do not cover the annotations extension");
    }
    match command {
        Command::Export | Command::Normalize => {
            o.export.form = o.format.map(OutputForm::from).unwrap_or_default();
        }
        _ => {}
    }
    if o.join && !matches!(command, Command::Check) {
        return usage("--join is an option of check");
    }
    if o.require_ids && !matches!(command, Command::Check) {
        return usage("--require-ids is an option of check");
    }
    if o.join && (o.load.node_id_property.is_some() || o.load.relationship_id_property.is_some()) {
        return usage(
            "--join does not take --node-id-property or --relationship-id-property: with \
             identity from a property a gram identifier resolves references only within its \
             own file",
        );
    }
    if o.files.iter().filter(|f| *f == "-").count() > 1 {
        return usage("standard input can be given only once");
    }
    Ok(Some((command, o)))
}

fn read(file: &str) -> Result<(String, Vec<u8>), String> {
    if file == "-" {
        let mut bytes = Vec::new();
        std::io::stdin()
            .read_to_end(&mut bytes)
            .map_err(|e| format!("cannot read standard input: {e}"))?;
        Ok(("<stdin>".to_string(), bytes))
    } else {
        let bytes = std::fs::read(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        Ok((file.to_string(), bytes))
    }
}

/// The inputs of a strict check: files and `-` as given, and for a directory every `*.gram` file below
/// it in the byte order of the relative paths, skipping entries whose name starts with a dot and
/// symbolic links (ADR-020 section 2.1).
fn expand(args: &[String]) -> Result<Vec<String>, String> {
    fn walk(dir: &std::path::Path, rel: &str, out: &mut Vec<String>) -> Result<(), String> {
        let entries =
            std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let kind = entry
                .file_type()
                .map_err(|e| format!("cannot read {}: {e}", entry.path().display()))?;
            if kind.is_symlink() {
                continue;
            }
            let rel_name = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            if kind.is_dir() {
                walk(&entry.path(), &rel_name, out)?;
            } else if kind.is_file() && name.ends_with(".gram") {
                out.push(rel_name);
            }
        }
        Ok(())
    }
    let mut all = Vec::new();
    for arg in args {
        let path = std::path::Path::new(arg);
        if arg != "-" && path.is_dir() {
            let mut found = Vec::new();
            walk(path, "", &mut found)?;
            if found.is_empty() {
                return Err(format!("no .gram file under {arg}"));
            }
            found.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
            all.extend(
                found
                    .into_iter()
                    .map(|rel| path.join(rel).display().to_string()),
            );
        } else {
            all.push(arg.clone());
        }
    }
    Ok(all)
}

/// The directories among `args` that are layout directories: they have a `root.gram` whose kind
/// is the layout kind (ADR-022 section 2.2).
fn layout_dirs(args: &[String]) -> Vec<String> {
    args.iter()
        .filter(|a| {
            a.as_str() != "-"
                && std::fs::read(std::path::Path::new(a).join(relate_gram::layout::ROOT_FILE))
                    .map(|b| relate_gram::layout::is_root(&b))
                    .unwrap_or(false)
        })
        .cloned()
        .collect()
}

fn has_dir(args: &[String]) -> bool {
    args.iter()
        .any(|a| a != "-" && std::path::Path::new(a).is_dir())
}

/// What a check of a set of inputs found.
struct SetOutcome {
    files: usize,
    errors: usize,
    warnings: usize,
}

/// The inputs as one graph (ADR-020): `check --join`, and `check DIR`, `load DIR` and `normalize DIR`.
/// A layout directory among them also gets the storage rules (ADR-020 section 7).
fn set_check(args: &[String], o: &Options, drift: bool) -> Result<SetOutcome, String> {
    if has_dir(args)
        && (o.load.node_id_property.is_some() || o.load.relationship_id_property.is_some())
    {
        return Err(
            "--node-id-property and --relationship-id-property do not apply to a directory: a \
             gram identifier resolves references within its own file only when identity comes \
             from a property"
                .to_string(),
        );
    }
    let names = expand(args)?;
    let mut read_all = Vec::new();
    for file in &names {
        read_all.push(read(file)?);
    }
    let inputs: Vec<relate_gram::Input> = read_all
        .iter()
        .map(|(name, bytes)| relate_gram::Input { name, bytes })
        .collect();
    let layouts = layout_dirs(args);
    let layout_refs: Vec<&str> = layouts.iter().map(String::as_str).collect();
    let report = relate_gram::check_set_layouts(
        &inputs,
        &o.load,
        &relate_gram::SetOptions {
            require_ids: o.require_ids,
        },
        &layout_refs,
    )?;
    let (mut errors, mut warnings, mut shown, mut hidden) = (0, 0, 0, 0);
    for d in &report.diagnostics {
        let (name, bytes) = &read_all[d.input];
        if d.diagnostic.is_error() {
            errors += 1;
            if shown >= o.load.max_diagnostics {
                hidden += 1;
                continue;
            }
            shown += 1;
        } else {
            warnings += 1;
            if o.quiet {
                continue;
            }
        }
        eprintln!("{}", render(&d.diagnostic, bytes, name));
    }
    if let Some(form) = o.format.filter(|_| drift) {
        for (name, bytes) in &read_all {
            if let Some(d) = relate_gram::canonical::drift(bytes, form) {
                errors += 1;
                if shown < o.load.max_diagnostics {
                    shown += 1;
                    eprintln!("{}", render(&d, bytes, name));
                } else {
                    hidden += 1;
                }
            }
        }
    }
    if hidden > 0 {
        eprintln!(
            "{hidden} more error(s) not shown (--max-errors {})",
            o.load.max_diagnostics
        );
    }
    if report
        .diagnostics
        .iter()
        .any(|d| d.diagnostic.code == relate_gram::diagnostics::code::FILE_DUPLICATE_RECORD)
    {
        eprintln!("{}", repair_note(args, o)?);
    }
    Ok(SetOutcome {
        files: inputs.len(),
        errors,
        warnings,
    })
}

/// The partition files of a directory read as a graph, in order: every file `expand` finds except
/// the root file of a layout directory, which describes the layout and holds no elements.
fn graph_files(dir: &str) -> Result<Vec<String>, String> {
    let layout = !layout_dirs(&[dir.to_string()]).is_empty();
    let root = std::path::Path::new(dir)
        .join(relate_gram::layout::ROOT_FILE)
        .display()
        .to_string();
    Ok(expand(&[dir.to_string()])?
        .into_iter()
        .filter(|f| !(layout && *f == root))
        .collect())
}

/// The files of a directory read as a graph, as one text.
fn joined_text(dir: &str) -> Result<Vec<u8>, String> {
    let mut read_all = Vec::new();
    for f in graph_files(dir)? {
        read_all.push(read(&f)?);
    }
    let inputs: Vec<relate_gram::Input> = read_all
        .iter()
        .map(|(name, bytes)| relate_gram::Input { name, bytes })
        .collect();
    Ok(relate_gram::joined_text(&inputs))
}

/// A path as a shell word.
fn shell_word(path: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    if !path.is_empty() && path.chars().all(plain) {
        path.to_string()
    } else {
        format!("'{}'", path.replace('\'', "'\\''"))
    }
}

/// The commands that make one graph with one header record of inputs that have several
/// (ADR-020 section 8). `args` are the inputs as the user gave them.
fn repair_note(args: &[String], o: &Options) -> Result<String, String> {
    let mut merge: Vec<String> = Vec::new();
    let mut anonymous = false;
    let mut directory = false;
    let mut notes: Vec<String> = Vec::new();
    for arg in args {
        if !is_dir(arg) {
            if arg != "-" {
                anonymous |= !relate_gram::missing_ids(&read(arg)?.1, &o.load).is_empty();
            }
            merge.push(shell_word(arg));
            continue;
        }
        directory = true;
        let layout = !layout_dirs(std::slice::from_ref(arg)).is_empty();
        let files = graph_files(arg)?;
        let mut holders = Vec::new();
        for f in &files {
            let bytes = read(f)?.1;
            anonymous |= !relate_gram::missing_ids(&bytes, &o.load).is_empty();
            if relate_gram::has_record(&bytes) {
                holders.push(f);
            }
        }
        if layout && !holders.is_empty() {
            for f in holders {
                notes.push(format!(
                    "{f} is a partition file, and the header record of a layout is in {}: move \
                     what you want to keep into that file and delete the record from {f}",
                    std::path::Path::new(arg)
                        .join(relate_gram::layout::ROOT_FILE)
                        .display()
                ));
            }
            merge.push(shell_word(arg));
        } else if holders.len() > 1 {
            merge.extend(files.iter().map(|f| shell_word(f)));
        } else {
            merge.push(shell_word(arg));
        }
    }
    if !notes.is_empty() {
        return Ok(notes.join("\n"));
    }
    let mut out = String::from(
        "one header record has to go. `merge` combines them, taking the inputs in this order, \
         so a later value wins:\n",
    );
    out.push_str(&format!(
        "    relate-gram merge {} -o graph.gram\n",
        merge.join(" ")
    ));
    if anonymous && directory {
        out.push_str("    relate-gram identify graph.gram -o graph.gram\n");
    }
    if directory {
        out.push_str("    relate-gram part graph.gram -o NEWDIR\n");
    }
    out.pop();
    Ok(out)
}

/// Read the inputs of `sum`, `merge` and `part`: a directory is one input.
struct ComposeInput {
    root: Option<(String, Vec<u8>)>,
    files: Vec<(String, Vec<u8>)>,
}

fn compose_input(arg: &str) -> Result<ComposeInput, String> {
    if !is_dir(arg) {
        return Ok(ComposeInput {
            root: None,
            files: vec![read(arg)?],
        });
    }
    let root = if layout_dirs(&[arg.to_string()]).is_empty() {
        None
    } else {
        let path = std::path::Path::new(arg).join(relate_gram::layout::ROOT_FILE);
        Some(read(&path.display().to_string())?)
    };
    let mut files = Vec::new();
    for f in graph_files(arg)? {
        files.push(read(&f)?);
    }
    Ok(ComposeInput { root, files })
}

/// `sum`, `merge` and `part` (ADR-024): all of the result, or nothing.
fn run_compose(command: &Command, o: &Options) -> Result<ExitCode, String> {
    use relate_gram::{compose, layout, Input};
    let mut read_all = Vec::new();
    for arg in &o.files {
        read_all.push(compose_input(arg)?);
    }
    let input = |(name, bytes): &'_ (String, Vec<u8>)| -> (String, Vec<u8>) {
        (name.clone(), bytes.clone())
    };
    let flat: Vec<(String, Vec<u8>)> = read_all
        .iter()
        .flat_map(|i| i.root.iter().chain(&i.files).map(input))
        .collect();
    let sources: Vec<compose::Source> = read_all
        .iter()
        .map(|i| compose::Source {
            root: i.root.as_ref().map(|(name, bytes)| Input { name, bytes }),
            files: i
                .files
                .iter()
                .map(|(name, bytes)| Input { name, bytes })
                .collect(),
        })
        .collect();

    let target = std::path::PathBuf::from(o.output.clone().unwrap_or_default());
    let mut existing = (None, false);
    let result = match command {
        Command::Sum => compose::sum(&sources, &o.load),
        Command::Merge => compose::merge(&sources, &o.load),
        _ => {
            existing = layout_target(&target, "part")?;
            let count = o.files_n.or(existing.0).unwrap_or(layout::DEFAULT_FILES);
            compose::part(&sources[0], &o.load, count)
        }
    }?;

    let (mut errors, mut hidden) = (0, 0);
    for d in &result.diagnostics {
        let (name, bytes) = &flat[d.input];
        if d.diagnostic.is_error() {
            errors += 1;
            if errors > o.load.max_diagnostics {
                hidden += 1;
                continue;
            }
        } else if o.quiet {
            continue;
        }
        eprintln!("{}", render(&d.diagnostic, bytes, name));
    }
    if hidden > 0 {
        eprintln!(
            "{hidden} more error(s) not shown (--max-errors {})",
            o.load.max_diagnostics
        );
    }
    if errors > 0 {
        if result
            .diagnostics
            .iter()
            .any(|d| d.diagnostic.code == relate_gram::diagnostics::code::FILE_DUPLICATE_RECORD)
        {
            eprintln!("{}", repair_note(&o.files, o)?);
        }
        eprintln!("nothing written ({errors} error(s))");
        return Ok(ExitCode::from(COULD_NOT));
    }

    if let Some(text) = &result.text {
        match o.output.as_deref() {
            Some(path) if path != "-" => {
                let path = std::path::Path::new(path);
                let like = std::fs::metadata(path).ok();
                write_atomically(path, text.as_bytes(), like.as_ref())?;
            }
            _ => emit(text, &None)?,
        }
    }
    if let Some(out) = &result.layout {
        let count = o.files_n.or(existing.0).unwrap_or(layout::DEFAULT_FILES);
        let summary = write_layout(&target, count, existing, out)?;
        if !o.quiet {
            eprintln!("{summary}");
        }
    }
    if !o.quiet {
        match command {
            Command::Sum if result.renamed > 0 => {
                eprintln!("renamed {} identifier(s)", result.renamed)
            }
            Command::Merge if result.replaced_values + result.replaced_types > 0 => eprintln!(
                "replaced {} property value(s) and {} relationship type(s)",
                result.replaced_values, result.replaced_types
            ),
            _ => {}
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Load a directory into the database: check it as one graph first (nothing is loaded when it has
/// errors), then load its files in order. Returns whether it failed.
fn load_dir(conn: &mut Connection, dir: &str, o: &Options, summary: bool) -> Result<bool, String> {
    let outcome = set_check(&[dir.to_string()], o, true)?;
    if outcome.errors > 0 {
        eprintln!(
            "{dir}: not loaded ({} error(s)); the database is unchanged\n",
            outcome.errors
        );
        return Ok(true);
    }
    // The files are loaded as one text: the check above found what a single file cannot show, and
    // a load per file costs a scan of the database for each of them (4,096 files took 4 minutes
    // for 100,000 elements, against 3 seconds for one).
    let all = joined_text(dir)?;
    let mut settings = o.load.clone();
    settings.file_name = None;
    let total = match relate_gram::load(conn, &all, &settings) {
        Ok(report) => {
            let diags: Vec<Diagnostic> = report
                .diagnostics
                .into_iter()
                .filter(|d| d.code != "id.reference-only" && d.is_error())
                .collect();
            show(&diags, &all, dir, o.quiet);
            report.counts
        }
        Err(f) => {
            show(&f.diagnostics, &all, dir, o.quiet);
            eprintln!(
                "{dir}: not loaded ({} error(s)); the database is unchanged\n",
                f.total
            );
            return Ok(true);
        }
    };
    if summary {
        println!(
            "{dir}: {} node(s) and {} relationship(s) created, {} and {} updated",
            total.nodes_created,
            total.relationships_created,
            total.nodes_updated,
            total.relationships_updated
        );
    }
    Ok(false)
}

/// What is at the place a layout directory is to be written: the number of files of the layout
/// that is there, and whether there is one. `command` names the writer in the refusal.
fn layout_target(dir: &std::path::Path, command: &str) -> Result<(Option<u32>, bool), String> {
    use relate_gram::layout;
    if !dir.exists() {
        return Ok((None, false));
    }
    if !dir.is_dir() {
        return Err(format!("{} is not a directory", dir.display()));
    }
    let root = dir.join(layout::ROOT_FILE);
    let root_bytes = std::fs::read(&root).ok().filter(|b| layout::is_root(b));
    if let Some(bytes) = root_bytes {
        let (r, diags) = layout::check_root(&bytes);
        if r.files.is_none() || diags.iter().any(|d| d.is_error()) {
            show(&diags, &bytes, &root.display().to_string(), false);
            return Err(format!(
                "{} is not a valid root file; correct it, or remove it and the partition files",
                root.display()
            ));
        }
        return Ok((r.files, true));
    }
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for e in entries {
        let e = e.map_err(|e| e.to_string())?;
        if !e.file_name().to_string_lossy().starts_with('.') {
            return Err(format!(
                "{} holds files and no layout root (a `{}` of kind `{}`); \
                 {command} writes only into an empty directory or a layout directory",
                dir.display(),
                layout::ROOT_FILE,
                layout::ROOT_KIND
            ));
        }
    }
    Ok((None, false))
}

/// Write the files of a layout of `files` partitions into `dir` (ADR-022 section 2.7). Returns
/// the summary line: `export --dir` prints it on standard output, `part` on standard error.
fn write_layout(
    dir: &std::path::Path,
    files: u32,
    (existing, is_layout): (Option<u32>, bool),
    out: &relate_gram::LayoutExport,
) -> Result<String, String> {
    use relate_gram::layout;
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let mut written: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (name, text) in &out.files {
        write_atomically(&dir.join(name), text.as_bytes(), None)?;
        written.insert(name.clone());
    }
    write_atomically(&dir.join(layout::ROOT_FILE), out.root.as_bytes(), None)?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        write_atomically(&ignore, layout::GITIGNORE.as_bytes(), None)?;
    }
    // Partition files of the earlier layout (or of partitions that are now empty) are removed.
    let mut removed = 0;
    if is_layout {
        for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let partition_name = [Some(files), existing]
                .into_iter()
                .flatten()
                .any(|f| layout::parse_file_name(&name, f).is_some());
            if partition_name
                && !written.contains(&name)
                && e.file_type().map(|t| t.is_file()).unwrap_or(false)
            {
                std::fs::remove_file(e.path()).map_err(|e| format!("cannot remove {name}: {e}"))?;
                removed += 1;
            }
        }
    }
    Ok(format!(
        "{}: wrote {} partition file(s) of {files} and {}{}",
        dir.display(),
        out.files.len(),
        layout::ROOT_FILE,
        if removed > 0 {
            format!("; removed {removed} file(s) of the earlier layout")
        } else {
            String::new()
        }
    ))
}

/// `export --dir`: write the database as a layout directory (ADR-022).
fn run_export_dir(o: &Options) -> Result<ExitCode, String> {
    use relate_gram::layout;
    let dir = std::path::Path::new(o.dir.as_deref().unwrap_or_default());
    let existing = layout_target(dir, "export --dir")?;
    let files = o.files_n.or(existing.0).unwrap_or(layout::DEFAULT_FILES);
    let db = open(o.db.as_deref().unwrap_or_default())?;
    let mut conn = db.connect().map_err(|e| e.to_string())?;
    let out = match relate_gram::export_layout(&mut conn, &o.export, files) {
        Ok(out) => out,
        Err(f) => {
            show(&f.diagnostics, b"", "", false);
            eprintln!("not exported ({} error(s))", f.total);
            return Ok(ExitCode::from(COULD_NOT));
        }
    };
    println!("{}", write_layout(dir, files, existing, &out)?);
    Ok(ExitCode::SUCCESS)
}

fn is_dir(arg: &str) -> bool {
    arg != "-" && std::path::Path::new(arg).is_dir()
}

fn show(diags: &[Diagnostic], source: &[u8], name: &str, quiet: bool) {
    for d in diags {
        if quiet && !d.is_error() {
            continue;
        }
        eprintln!("{}", render(d, source, name));
    }
}

fn count(diags: &[Diagnostic]) -> (usize, usize) {
    let errors = diags.iter().filter(|d| d.is_error()).count();
    (errors, diags.len() - errors)
}

fn emit(text: &str, output: &Option<String>) -> Result<(), String> {
    match output {
        Some(path) => std::fs::write(path, text).map_err(|e| format!("cannot write {path}: {e}")),
        None => std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string()),
    }
}

fn open(path: &str) -> Result<Database, String> {
    Database::open(path).map_err(|e| format!("cannot open the database at {path}: {e}"))
}

/// The exit status rule of ADR-009 section 2.3, beside 0 for success and yes: the command ran and
/// the answer is no (`check` found errors, `fix` left some).
const NO: u8 = 1;
/// The command could not do what was asked: refused input, a usage mistake, or trouble reading or
/// writing.
const COULD_NOT: u8 = 2;

fn run(command: Command, o: Options) -> Result<ExitCode, String> {
    let mut status = 0;
    match command {
        Command::Check if o.join => {
            let r = set_check(&o.files, &o, true)?;
            println!(
                "checked {} file(s): {} error(s), {} warning(s)",
                r.files, r.errors, r.warnings
            );
            status = if r.errors > 0 { NO } else { 0 };
        }
        Command::Check => {
            let (mut errors, mut warnings, mut checked) = (0, 0, 0);
            for file in &o.files {
                if file != "-" && std::path::Path::new(file).is_dir() {
                    let r = set_check(std::slice::from_ref(file), &o, true)?;
                    errors += r.errors;
                    warnings += r.warnings;
                    checked += r.files;
                    continue;
                }
                checked += 1;
                let (name, bytes) = read(file)?;
                let mut diagnostics = match o.format {
                    Some(form) => relate_gram::check_format(&bytes, &o.load, form),
                    None => relate_gram::check(&bytes, &o.load),
                }
                .diagnostics;
                if o.require_ids {
                    diagnostics.extend(relate_gram::missing_ids(&bytes, &o.load));
                }
                diagnostics.sort_by_key(|d| d.span.map(|s| s.start).unwrap_or(usize::MAX));
                show(&diagnostics, &bytes, &name, o.quiet);
                let (e, w) = count(&diagnostics);
                errors += e;
                warnings += w;
            }
            println!("checked {checked} file(s): {errors} error(s), {warnings} warning(s)");
            status = if errors > 0 { NO } else { 0 };
        }
        Command::Load => {
            let db = open(o.db.as_deref().unwrap_or_default())?;
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            for file in &o.files {
                if file != "-" && std::path::Path::new(file).is_dir() {
                    if load_dir(&mut conn, file, &o, true)? {
                        status = COULD_NOT;
                        break;
                    }
                    continue;
                }
                let (name, bytes) = read(file)?;
                let mut settings = o.load.clone();
                settings.file_name = Some(name.clone());
                match relate_gram::load(&mut conn, &bytes, &settings) {
                    Ok(report) => {
                        show(&report.diagnostics, &bytes, &name, o.quiet);
                        let c = &report.counts;
                        println!(
                            "{name}: {} node(s) and {} relationship(s) created, {} and {} updated",
                            c.nodes_created,
                            c.relationships_created,
                            c.nodes_updated,
                            c.relationships_updated
                        );
                        if c.annotations_on_nodes + c.annotations_on_relationships > 0 {
                            println!(
                                "{name}: {} annotation(s) of nodes and {} of relationships (counted in the relationships above)",
                                c.annotations_on_nodes, c.annotations_on_relationships
                            );
                        }
                    }
                    Err(f) => {
                        show(&f.diagnostics, &bytes, &name, o.quiet);
                        eprintln!(
                            "{name}: not loaded ({} error(s)); the database is unchanged\n",
                            f.total
                        );
                        status = COULD_NOT;
                        break;
                    }
                }
            }
        }
        Command::Export if o.dir.is_some() => return run_export_dir(&o),
        Command::Export => {
            let db = open(o.db.as_deref().unwrap_or_default())?;
            let mut conn = db.connect().map_err(|e| e.to_string())?;
            match relate_gram::export(&mut conn, &o.export) {
                Ok(text) => emit(&text, &o.output)?,
                Err(f) => {
                    show(&f.diagnostics, b"", "", false);
                    eprintln!("not exported ({} error(s))", f.total);
                    status = COULD_NOT;
                }
            }
        }
        Command::Fix => return run_fix(o),
        Command::Identify => return run_identify(&o),
        Command::Sum | Command::Merge | Command::Part => return run_compose(&command, &o),
        Command::Match => return run_match(&o),
        Command::Normalize => {
            if run_normalize(&o)? {
                status = COULD_NOT;
            }
        }
    }
    Ok(ExitCode::from(status))
}

/// `normalize` (ADR-025 section 2.4): the inputs as one text in the data profile. True when
/// nothing was written.
fn run_normalize(o: &Options) -> Result<bool, String> {
    let mut read_all = Vec::new();
    for file in expand(&o.files)? {
        read_all.push(read(&file)?);
    }
    let inputs: Vec<relate_gram::Input> = read_all
        .iter()
        .map(|(name, bytes)| relate_gram::Input { name, bytes })
        .collect();
    let layouts = layout_dirs(&o.files);
    let layout_refs: Vec<&str> = layouts.iter().map(String::as_str).collect();
    let options = NormalizeOptions {
        format: o.format,
        strip_comments: o.strip_comments,
        join: o.files.len() > 1 || has_dir(&o.files),
        load: o.load.clone(),
    };
    let (diagnostics, text) =
        match relate_gram::normalize::normalize(&inputs, &layout_refs, &options) {
            Ok(done) => (done.warnings, Some(done.text)),
            Err(diagnostics) => (diagnostics, None),
        };
    let (mut errors, mut hidden) = (0, 0);
    for d in &diagnostics {
        if d.diagnostic.is_error() {
            errors += 1;
            if errors > o.load.max_diagnostics {
                hidden += 1;
                continue;
            }
        } else if o.quiet {
            continue;
        }
        let (name, bytes) = read_all
            .get(d.input)
            .map_or(("", &[][..]), |(n, b)| (n.as_str(), b.as_slice()));
        eprintln!("{}", render(&d.diagnostic, bytes, name));
    }
    if hidden > 0 {
        eprintln!(
            "{hidden} more error(s) not shown (--max-errors {})",
            o.load.max_diagnostics
        );
    }
    let Some(text) = text else {
        eprintln!("{}: not normalized ({errors} error(s))", o.files.join(" "));
        if diagnostics
            .iter()
            .any(|d| d.diagnostic.code == relate_gram::diagnostics::code::FILE_DUPLICATE_RECORD)
        {
            eprintln!("{}", repair_note(&o.files, o)?);
        }
        return Ok(true);
    };
    emit(&text, &o.output)?;
    Ok(false)
}

/// The patterns of a run, all read before any input is (ADR-026 section 2.2). `None` when one has
/// errors, which are printed.
fn read_patterns(o: &Options) -> Result<Option<Vec<matching::Pattern>>, String> {
    let (mut patterns, mut bytes) = (Vec::new(), 0);
    for arg in &o.patterns {
        let (name, text) = match arg {
            PatternArg::Text(text) => ("pattern".to_string(), text.clone()),
            PatternArg::File(file) => {
                let (name, bytes) = read(file)?;
                let text =
                    String::from_utf8(bytes).map_err(|_| format!("{name} is not valid UTF-8"))?;
                (name, text)
            }
        };
        bytes += text.len();
        if bytes > matching::MAX_PATTERN_BYTES {
            return Err(format!(
                "more than {} bytes of pattern text",
                matching::MAX_PATTERN_BYTES
            ));
        }
        match matching::parse_patterns(&text) {
            Ok(found) => patterns.extend(found),
            Err(diagnostics) => {
                for d in diagnostics {
                    eprint!("{}", render(&d, text.as_bytes(), &name));
                }
                return Ok(None);
            }
        }
        if patterns.len() > matching::MAX_PATTERNS {
            return Err(format!("more than {} patterns", matching::MAX_PATTERNS));
        }
    }
    if patterns.is_empty() && o.ids.is_empty() {
        return Err("the pattern text holds no pattern".to_string());
    }
    Ok(Some(patterns))
}

/// `match` (ADR-026).
fn run_match(o: &Options) -> Result<ExitCode, String> {
    let Some(patterns) = read_patterns(o)? else {
        return Ok(ExitCode::from(COULD_NOT));
    };
    let mut read_all = Vec::new();
    for arg in &o.files {
        if is_dir(arg) {
            for file in graph_files(arg)? {
                read_all.push(read(&file)?);
            }
        } else {
            read_all.push(read(arg)?);
        }
    }
    let inputs: Vec<relate_gram::Input> = read_all
        .iter()
        .map(|(name, bytes)| relate_gram::Input { name, bytes })
        .collect();
    let query = matching::Query {
        patterns,
        ids: o.ids.clone(),
        empty_ends: o.empty_ends,
        format: o.format,
    };
    let found = matching::search(&inputs, &o.load, &query)?;

    let (mut errors, mut hidden) = (0, 0);
    for d in &found.diagnostics {
        if d.diagnostic.is_error() {
            errors += 1;
            if errors > o.load.max_diagnostics {
                hidden += 1;
                continue;
            }
        } else if o.quiet {
            continue;
        }
        let (name, bytes) = &read_all[d.input];
        eprint!("{}", render(&d.diagnostic, bytes, name));
    }
    if hidden > 0 {
        eprintln!(
            "{hidden} more error(s) not shown (--max-errors {})",
            o.load.max_diagnostics
        );
    }

    let name = |input: usize| match read_all[input].0.as_str() {
        "<stdin>" => "-",
        name => name,
    };
    let out = match o.reports.first() {
        None => found.text.clone(),
        Some(Report::Quiet) => String::new(),
        Some(Report::Count) => format!("{}\n", found.count),
        Some(Report::Locations) => found
            .locations
            .iter()
            .map(|l| {
                let id =
                    l.id.as_ref()
                        .map(|id| format!("\t{}", identify::escape_mapping_field(id)))
                        .unwrap_or_default();
                format!("{}:{}:{}{id}\n", name(l.input), l.line, l.column)
            })
            .collect(),
        Some(Report::Files) => {
            let mut inputs: Vec<usize> = found.locations.iter().map(|l| l.input).collect();
            inputs.dedup();
            inputs.iter().map(|&i| format!("{}\n", name(i))).collect()
        }
    };
    emit(&out, &o.output)?;
    Ok(ExitCode::from(if errors > 0 {
        COULD_NOT
    } else if found.count > 0 {
        0
    } else {
        NO
    }))
}

/// `people.gram` becomes `people.fixed.gram`; any other name gets `.fixed` appended.
fn fixed_name(path: &str) -> String {
    match path.strip_suffix(".gram") {
        Some(stem) => format!("{stem}.fixed.gram"),
        None => format!("{path}.fixed"),
    }
}

/// Write `text` to `path` through a temporary file in the same directory, keeping
/// the permissions of `like` if given.
fn write_atomically(
    path: &std::path::Path,
    text: &[u8],
    like: Option<&std::fs::Metadata>,
) -> Result<(), String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.relate-gram-{}.tmp", std::process::id()));
    relate_gram::replace::write_private(&tmp, text, like)?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot write {}: {e}", path.display())
    })
}

/// Whether `a` and `b` name the same file, or would once the missing one were created.
fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    fn resolved(path: &std::path::Path) -> std::path::PathBuf {
        if let Ok(p) = std::fs::canonicalize(path) {
            return p;
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        match (std::fs::canonicalize(parent), path.file_name()) {
            (Ok(p), Some(n)) => p.join(n),
            _ => path.to_path_buf(),
        }
    }
    resolved(a) == resolved(b)
}

/// The partition files of a layout directory, as `(name, bytes)`, and the file count its root
/// declares. Files that are not partition files are left out (ADR-022 section 2.6).
/// A file's name and bytes.
type NamedFile = (String, Vec<u8>);

fn read_layout(dir: &std::path::Path) -> Result<(Vec<NamedFile>, u32), String> {
    use relate_gram::layout;
    let root = dir.join(layout::ROOT_FILE);
    let bytes = std::fs::read(&root).ok().filter(|b| layout::is_root(b));
    let Some(bytes) = bytes else {
        return Err(format!(
            "{} holds files and no layout root (a `{}` of kind `{}`); identify takes a file or a \
             layout directory",
            dir.display(),
            layout::ROOT_FILE,
            layout::ROOT_KIND
        ));
    };
    let (r, diags) = layout::check_root(&bytes);
    let Some(files) = r.files.filter(|_| !diags.iter().any(|d| d.is_error())) else {
        show(&diags, &bytes, &root.display().to_string(), false);
        return Err(format!("{} is not a valid root file", root.display()));
    };
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for e in std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || layout::parse_file_name(&name, files).is_none()
            || !e.file_type().map(|t| t.is_file()).unwrap_or(false)
        {
            continue;
        }
        let bytes = std::fs::read(e.path())
            .map_err(|er| format!("cannot read {}: {er}", e.path().display()))?;
        out.push((name, bytes));
    }
    out.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Ok((out, files))
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The report as JSON; `written` names the files the command wrote.
fn report_json(r: &identify::Report, written: &[String]) -> String {
    let num = |v: Option<u64>| v.map_or("null".to_string(), |n| n.to_string());
    let files: Vec<String> = written.iter().map(|f| json_string(f)).collect();
    format!(
        "{{\"read\":{},\"kept\":{},\"named\":{},\"generator\":{},\"prefix\":{},\"from\":{},\"to\":{},\"files\":[{}]}}",
        r.read,
        r.kept,
        r.named,
        json_string(&r.generator),
        r.prefix.as_deref().map_or("null".to_string(), json_string),
        num(r.counters.map(|c| c.0)),
        num(r.counters.map(|c| c.1)),
        files.join(",")
    )
}

/// Refuse a `--mapping` file that is the input, the graph output, a file of the layout or the
/// writer's state: it would be overwritten.
fn check_mapping_target(
    target: &str,
    o: &Options,
    directory: bool,
    layout_files: Option<u32>,
    env: &writer::Env,
) -> Result<(), String> {
    use relate_gram::layout;
    use std::path::Path;
    let target_path = Path::new(target);
    let refuse = |what: &str| {
        Err(format!(
            "--mapping {target} would overwrite {what}; give --mapping another file"
        ))
    };
    if !directory && o.files[0] != "-" && same_path(target_path, Path::new(&o.files[0])) {
        return refuse("the input");
    }
    if let Some(out) = o.output.as_deref().filter(|p| *p != "-") {
        if same_path(target_path, Path::new(out)) {
            return refuse("the graph output");
        }
    }
    if directory {
        let dir = Path::new(&o.files[0]);
        let name = target_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let in_dir = target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let inside = same_path(in_dir, dir);
        let is_layout_file = name == layout::ROOT_FILE
            || layout_files.is_some_and(|n| layout::parse_file_name(&name, n).is_some());
        if inside && is_layout_file {
            return refuse("a file of the layout");
        }
    }
    if let Ok(state) = env.state_path() {
        let lock = state.with_file_name("writer.lock");
        if same_path(target_path, &state) || same_path(target_path, &lock) {
            return refuse("the writer's state");
        }
    }
    Ok(())
}

/// `identify`: name elements (ADR-023 section 2.9).
fn run_identify(o: &Options) -> Result<ExitCode, String> {
    let env = writer::Env::from_process();
    if o.delegate {
        let sub = writer::delegate(o.prefix.as_ref(), o.start, &env)?;
        println!("{sub}");
        return Ok(ExitCode::SUCCESS);
    }
    let input = &o.files[0];
    let directory = is_dir(input);
    let (named, layout_files): (Vec<NamedFile>, Option<u32>) = if directory {
        let (files, n) = read_layout(std::path::Path::new(input))?;
        (files, Some(n))
    } else {
        let (name, bytes) = read(input)?;
        (vec![(name, bytes)], None)
    };
    let inputs: Vec<relate_gram::strict::Input> = named
        .iter()
        .map(|(name, bytes)| relate_gram::strict::Input { name, bytes })
        .collect();
    if let Some(target) = o.mapping.as_deref().filter(|t| *t != "-") {
        check_mapping_target(target, o, directory, layout_files, &env)?;
    }
    let options = identify::Options {
        all: o.all,
        generator: o.generator.clone().unwrap_or(Generator::PrefixCounter),
    };
    let refused = |f: &identify::Failure| {
        for item in &f.items {
            match item.input {
                Some(i) => eprintln!(
                    "{}",
                    render(&item.diagnostic, inputs[i].bytes, inputs[i].name)
                ),
                None => eprintln!("{}", render(&item.diagnostic, b"", "")),
            }
        }
        eprintln!(
            "not identified ({} error(s)); nothing was changed",
            f.items.len()
        );
        ExitCode::from(2)
    };
    let prepared = match identify::prepare(&inputs, &options, layout_files) {
        Ok(p) => p,
        Err(f) => {
            let status = refused(&f);
            let duplicate = relate_gram::diagnostics::code::FILE_DUPLICATE_RECORD;
            if f.items.iter().any(|i| i.diagnostic.code == duplicate) {
                eprintln!("{}", repair_note(std::slice::from_ref(&o.files[0]), o)?);
            }
            return Ok(status);
        }
    };
    // The writer is needed only when a minted identifier is.
    let mut writer_session = None;
    let minter = if prepared.mints_needed() > 0 {
        let (w, session) = writer::resolve(o.prefix.as_ref(), o.start, &env)?;
        let m = Minter {
            prefix: w.prefix.clone(),
            start: w.start,
        };
        writer_session = Some((w, session));
        Some(m)
    } else {
        None
    };
    let identified = match prepared.finish(minter.as_ref()) {
        Ok(i) => i,
        Err(f) => return Ok(refused(&f)),
    };
    // Reserve the counters before any file is written: a failed write leaves a gap, never a reissue.
    if let Some((w, session)) = writer_session.as_mut() {
        session.reserve(w, identified.next_counter)?;
    }

    if let Some(target) = &o.mapping {
        let text = identify::mapping_text(&identified.mapping);
        if target == "-" {
            print!("{text}");
        } else {
            std::fs::write(target, text).map_err(|e| format!("cannot write {target}: {e}"))?;
        }
    }

    let mut wrote = String::new();
    if directory {
        relate_gram::replace::replace_partitions(std::path::Path::new(input), &identified.files)?;
    } else {
        let text = identified.text.clone().unwrap_or_default();
        match o.output.as_deref() {
            Some("-") => {
                emit(&text, &None)?;
                wrote = "wrote: standard output".to_string();
            }
            Some(path) => {
                std::fs::write(path, &text).map_err(|e| format!("cannot write {path}: {e}"))?;
                wrote = format!("wrote: {path}");
            }
            None if input == "-" => {
                emit(&text, &None)?;
                wrote = "wrote: standard output".to_string();
            }
            None => {
                if !identified.files.is_empty() {
                    let path = std::path::Path::new(input);
                    let meta = std::fs::metadata(path).ok();
                    write_atomically(path, text.as_bytes(), meta.as_ref())?;
                }
            }
        }
    }

    let r = &identified.report;
    if o.all && o.mapping.is_none() {
        eprintln!("note: the old identifiers are not recorded; pass --mapping FILE to keep them");
    }
    if o.json {
        let written: Vec<String> = if directory {
            r.files.clone()
        } else {
            match o.output.as_deref() {
                Some("-") => Vec::new(),
                Some(path) => vec![path.to_string()],
                None if input == "-" => Vec::new(),
                None if identified.files.is_empty() => Vec::new(),
                None => vec![input.clone()],
            }
        };
        println!("{}", report_json(r, &written));
    } else {
        eprintln!(
            "identify: {} elements read, {} kept, {} named",
            r.read, r.kept, r.named
        );
        match (&r.prefix, r.counters) {
            (Some(p), Some((a, b))) => {
                eprintln!("generator: {}, prefix {p}, counter {a}..{b}", r.generator)
            }
            _ => eprintln!("generator: {}", r.generator),
        }
        if !wrote.is_empty() {
            eprintln!("{wrote}");
        } else if !r.files.is_empty() {
            eprintln!("changed: {}", r.files.join(", "));
        } else if input != "-" {
            eprintln!("changed: nothing");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn run_fix(o: Options) -> Result<ExitCode, String> {
    let file = &o.files[0];
    let (name, bytes) = read(file)?;
    let outcome = match relate_gram::fix::fix(&bytes, &o.load, &o.fix) {
        Ok(outcome) => outcome,
        Err(f) => {
            eprintln!("{name}: {f}");
            return Ok(ExitCode::from(1));
        }
    };

    let stdout = file == "-" || o.output.as_deref() == Some("-");
    let output_path = if stdout {
        None
    } else if o.in_place {
        Some(std::fs::canonicalize(file).map_err(|e| format!("cannot resolve {file}: {e}"))?)
    } else {
        Some(std::path::PathBuf::from(
            o.output.clone().unwrap_or_else(|| fixed_name(file)),
        ))
    };

    // The output is written only if it differs from the input: a fix applied, or
    // markers added or removed.
    if outcome.text == bytes {
        show(&outcome.remaining, &bytes, &name, o.quiet);
        if outcome.has_errors() {
            hint(&outcome.remaining, &o);
            eprintln!("{name}: no fix applies and no annotation to change; nothing was written");
            return Ok(ExitCode::from(1));
        }
        eprintln!("{name}: no errors; nothing to fix");
        return Ok(ExitCode::SUCCESS);
    }

    let mut shown_as = "standard output".to_string();
    if let Some(path) = &output_path {
        shown_as = path.display().to_string();
        if o.output.is_none() && !o.in_place && path.exists() && !o.force {
            return Err(format!(
                "{} already exists; use -o to name another file, or --force to replace it",
                path.display()
            ));
        }
        if o.in_place && !o.no_backup {
            let backup = std::path::PathBuf::from(format!("{}.orig", path.display()));
            if backup.exists() && !o.force {
                return Err(format!(
                    "{} already exists; use --no-backup to skip the copy, or --force to replace it",
                    backup.display()
                ));
            }
            std::fs::write(&backup, &bytes)
                .map_err(|e| format!("cannot write {}: {e}", backup.display()))?;
        }
        let like = if o.in_place {
            std::fs::metadata(path).ok()
        } else {
            None
        };
        write_atomically(path, &outcome.text, like.as_ref())?;
    } else {
        std::io::stdout()
            .write_all(&outcome.text)
            .map_err(|e| e.to_string())?;
    }

    let mut by_code: Vec<(&str, usize, String)> = Vec::new();
    for f in &outcome.applied {
        match by_code.iter_mut().find(|(c, _, _)| *c == f.code) {
            Some(entry) => entry.1 += 1,
            None => by_code.push((f.code, 1, f.description.clone())),
        }
    }
    if outcome.applied.is_empty() {
        eprintln!("{name}: no fix applies");
    } else {
        eprintln!(
            "{name}: applied {} fix(es) in {} round(s):",
            outcome.applied.len(),
            outcome.rounds
        );
        for (code, n, what) in &by_code {
            eprintln!("  {n} x {code}: {what}");
        }
    }
    if outcome.annotations_added > 0 {
        eprintln!(
            "marked {} error(s) with `// relate-gram:` comments (remove them with --no-annotate)",
            outcome.annotations_added
        );
    }
    if outcome.annotations_removed > 0 {
        eprintln!(
            "removed {} earlier annotation(s)",
            outcome.annotations_removed
        );
    }
    eprintln!("wrote {shown_as}");
    let label = if output_path.is_some() {
        shown_as.as_str()
    } else {
        name.as_str()
    };
    show(&outcome.remaining, &outcome.text, label, o.quiet);
    if outcome.has_errors() {
        hint(&outcome.remaining, &o);
        eprintln!(
            "{label}: {} error(s) remain",
            outcome.remaining.iter().filter(|d| d.is_error()).count()
        );
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

/// Say which options would make the remaining errors fixable.
fn hint(remaining: &[Diagnostic], o: &Options) {
    let given = |code: &str| match code {
        "rel.no-type" => o.fix.rel_type.is_some(),
        "rel.undirected" | "rel.bidirectional" => o.fix.direction.is_some(),
        "value.octal" => o.fix.octal.is_some(),
        _ => true,
    };
    let mut seen: Vec<(&str, &str, usize)> = Vec::new();
    for d in remaining.iter().filter(|d| d.is_error()) {
        if let (Some(opt), false) = (relate_gram::fix::needs(d.code), given(d.code)) {
            match seen.iter_mut().find(|(c, _, _)| *c == d.code) {
                Some(e) => e.2 += 1,
                None => seen.push((d.code, opt, 1)),
            }
        }
    }
    for (code, opt, n) in seen {
        eprintln!("hint: {n} error(s) of {code} can be fixed with {opt}");
    }
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1).collect()) {
        // Help or the version was asked for, and has been printed.
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some((command, options))) => match run(command, options) {
            Ok(code) => code,
            Err(message) => {
                eprintln!("relate-gram: {message}");
                ExitCode::from(2)
            }
        },
        Err(Usage(message)) => {
            eprintln!("relate-gram: {message}\n\nRun `relate-gram --help` for usage.");
            ExitCode::from(2)
        }
    }
}
