//! The help of each command (`relate-gram COMMAND --help`).

const CHECK: &str = "\
Check gram files without a database.

USAGE
    relate-gram check FILE... [OPTIONS]
    relate-gram check DIR [OPTIONS]
    relate-gram check --join INPUT... [OPTIONS]

A FILE may be `-` for standard input. A DIRECTORY is read as one graph (every `*.gram` file below
it); a layout directory also gets the layout and identifier-shape rules.

OPTIONS
    --join                          Read every INPUT as one graph in one identifier space, and
                                    report what no single file shows
    --require-ids                   Report every element that has no identifier
    --format multiline|lines        Also report a file that is not written in that format
    --lines                         The same as --format lines
    --node-id-property NAME         Use a node property as identity instead of `@id`
    --relationship-id-property NAME Use a relationship property as identity
    --extension NAME                Turn on an experimental extension (repeatable): annotations
    --tags warn|error               A tag on a tagged string: drop and warn (default) or fail
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

--join does not take --node-id-property or --relationship-id-property.

EXAMPLE
    relate-gram check people.gram
";

const LOAD: &str = "\
Load gram files into a Relate database. A load completes or changes nothing.

USAGE
    relate-gram load FILE... --db PATH [OPTIONS]

A FILE may be `-` for standard input, or a DIRECTORY, which is read as one graph.

OPTIONS
    --db PATH                       The Relate database (a directory; created if missing)
    --node-id-property NAME         Use a node property as identity instead of `@id`
    --relationship-id-property NAME Use a relationship property as identity
    --extension NAME                Turn on an experimental extension (repeatable): annotations
    --tags warn|error               A tag on a tagged string: drop and warn (default) or fail
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram load people.gram --db ./people
";

const EXPORT: &str = "\
Write a Relate database as gram.

USAGE
    relate-gram export --db PATH [OPTIONS]
    relate-gram export --db PATH --dir DIR [--files N]

OPTIONS
    --db PATH                       The Relate database
    -o, --output FILE               Write to FILE instead of standard output
    --identity auto|generate|property
                                    How identifiers are chosen (default auto)
    --node-id-property NAME         Use a node property as identity instead of `@id`
    --relationship-id-property NAME Use a relationship property as identity
    --format multiline|lines        Write each property or each element on its own line, in
                                    identifier order
    --lines                         The same as --format lines
    --extension NAME                Turn on an experimental extension (repeatable): annotations
    --dir DIR                       Write a layout directory instead of one file (every element
                                    needs an identifier)
    --files N                       With --dir: the number of partition files, a power of two from
                                    1 to 65536 (default 4096, or the count of an existing layout)
    -h, --help                      Show this help

EXAMPLE
    relate-gram export --db ./people -o people.gram
";

const NORMALIZE: &str = "\
Print a gram file as normalized gram.

USAGE
    relate-gram normalize FILE [OPTIONS]
    relate-gram normalize --format multiline|lines FILE [OPTIONS]

Without --format the file is loaded into a scratch in-memory database and exported. With it, the
text comes from the file's own parse. FILE may be `-` or a DIRECTORY, read as one graph.

OPTIONS
    --format multiline|lines        Write each property or each element on its own line, in
                                    identifier order (comments are kept)
    --lines                         The same as --format lines
    -o, --output FILE               Write to FILE instead of standard output
    --identity auto|generate|property
                                    How identifiers are chosen (default auto)
    --node-id-property NAME         Use a node property as identity instead of `@id`
    --relationship-id-property NAME Use a relationship property as identity
    --extension NAME                Turn on an experimental extension (repeatable): annotations
    --tags warn|error               A tag on a tagged string: drop and warn (default) or fail
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram normalize --lines people.gram
";

const FIX: &str = "\
Correct the errors of a file that have a mechanical fix.

USAGE
    relate-gram fix FILE [OPTIONS]

Writes FILE.fixed.gram and leaves FILE alone. A fix that needs a choice is applied only when its
option is given.

OPTIONS
    --rel-type NAME                 Give every untyped relationship the type NAME
    --direction right|left          Point every undirected or bidirectional arrow right (from the
                                    left node to the right node, as written) or left
    --octal decimal|octal           Read an octal literal such as 010 as ten or as eight
    --tags error                    Treat a tag on a tagged string as an error, so it is removed
    --format multiline|lines        Write that format (comments are kept)
    --lines                         The same as --format lines
    -o, --output FILE               Write to FILE instead (`-` for standard output)
    --in-place                      Replace FILE, after copying it to FILE.orig
    --no-backup                     With --in-place, do not copy the original
    --force                         Replace an existing output file or backup
    --no-annotate                   Do not write `// relate-gram: error[...]` comments above the
                                    lines whose errors cannot be fixed
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram fix people.gram --rel-type KNOWS --direction right
";

const IDENTIFY: &str = "\
Give every element that has no identifier one, and write the multiline format.

USAGE
    relate-gram identify INPUT [OPTIONS]
    relate-gram identify --delegate

INPUT is a file, `-` or a layout directory. A file or directory is rewritten in place.

OPTIONS
    --all                           Rename every element and rewrite every reference (renaming
                                    makes new elements: use it once)
    --generate NAME                 `prefix-counter` (default: `<prefix>.<counter>` under the
                                    writer's prefix) or `property:NAME` (a node takes its
                                    property's value)
    --prefix PREFIX, --start N      Use this writer prefix and first counter; the recorded state is
                                    neither read nor changed
    --mapping FILE                  With --all, write `old<TAB>new` for each renamed element
    --delegate                      Print the next sub-prefix of the writer and exit
    --json                          Print the report as one JSON object on standard output
    -o, --output FILE               Write the result there instead of in place (`-` for stdout)
    -h, --help                      Show this help

The writer's prefix and counter come from --prefix, then RELATE_GRAM_WRITER and
RELATE_GRAM_COUNTER, then the file relate-gram/writer in the user's configuration directory; with
none, a prefix is drawn and recorded there.

EXAMPLE
    relate-gram identify graph.gram
";

const SUM: &str = "\
Keep every element of every input.

USAGE
    relate-gram sum INPUT... [-o FILE]

An identifier that an earlier input uses is renamed (`ada` becomes `ada#2`) and its references
follow. Each input must define what it references.

Each INPUT is a file, `-` or a directory, and a directory is one input. The result is in the
multiline format, with the inputs' comments, and is written only when there are no errors.

OPTIONS
    -o, --output FILE               Write to FILE instead of standard output
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram sum a.gram b.gram -o both.gram
";

const MERGE: &str = "\
Combine inputs: elements with the same identifier are one element.

USAGE
    relate-gram merge INPUT... [-o FILE]

Labels and properties are united and a later value wins. An input may refer to elements that
none of them defines.

Each INPUT is a file, `-` or a directory, and a directory is one input. The result is in the
multiline format, with the inputs' comments, and is written only when there are no errors.

OPTIONS
    -o, --output FILE               Write to FILE instead of standard output
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram merge a.gram b.gram -o one.gram
";

const PART: &str = "\
Write one graph as a layout directory, without a database.

USAGE
    relate-gram part INPUT [--files N] -o DIR

INPUT is a file, `-` or a directory, and must pass `check --join`. A node is in the file its
identifier selects and a relationship in the file of its start node; anonymous nodes go to the
first file. `check` and `load` take the directory only when every element has an identifier and
each relationship's is `start~suffix`.

OPTIONS
    -o, --output DIR                The layout directory: empty, new, or an earlier layout
    --files N                       The number of partition files, a power of two from 1 to 65536
                                    (default 4096, or the count of an existing layout)
    --max-errors N                  List at most N errors (default 100)
    -q, --quiet                     Do not print warnings
    -h, --help                      Show this help

EXAMPLE
    relate-gram part graph.gram -o graph-dir
";

/// The help of the command `name`, when there is one.
pub(crate) fn of(name: &str) -> Option<&'static str> {
    match name {
        "check" => Some(CHECK),
        "load" => Some(LOAD),
        "export" => Some(EXPORT),
        "normalize" => Some(NORMALIZE),
        "fix" => Some(FIX),
        "identify" => Some(IDENTIFY),
        "sum" => Some(SUM),
        "merge" => Some(MERGE),
        "part" => Some(PART),
        _ => None,
    }
}
