# Command contract

```
relate-gram sum   INPUT... [-o FILE] [-q] [--max-errors N]
relate-gram merge INPUT... [-o FILE] [-q] [--max-errors N]
relate-gram part  INPUT [--files N] -o DIR [-q] [--max-errors N]
```

- Results on standard output or `-o`; diagnostics and the summary on standard error; `-q` drops warnings and the summary.
- Exit 0 success, 1 errors in the inputs (nothing written), 2 usage or input/output.
- Codes: `file.duplicate-record`, `header.type-conflict`, `header.reserved-key`, `id.counter-without-base` (warning), and the existing `id.*` codes. Under `merge`, `id.undefined-reference` and `id.rel-never-defined` are warnings.
