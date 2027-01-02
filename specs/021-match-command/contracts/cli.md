# Contract: `relate-gram match`

Behaviour: ADR-026 2.1 to 2.7 and research R5.

```
relate-gram match PATTERN INPUT... [OPTIONS]
relate-gram match [-e PATTERN]... [-f FILE]... [--id ID]... INPUT... [OPTIONS]
```

Options: `--format multiline|lines`, `--lines`, `--empty-ends`, `-o FILE`, `-n|--locations`, `-c|--count`,
`-l|--files-with-matches`, `-q|--quiet`, `--max-errors N`, `-h|--help`. Any other option is a usage error.

| Stream | Content |
|---|---|
| stdout | gram, or the lines of `-n`, `-c`, `-l` |
| stderr | diagnostics as `check` renders them, and usage errors |

Exit status: 0 matched, 1 nothing matched, 2 an input with an error, a usage error, or trouble reading or writing.

Library: `relate_gram::matching` with `parse_patterns` and `search`, over text inputs and no database.
