# Command contract

- `export --canonical|--lines`, `normalize --canonical|--lines`: canonical text or the stream. Mutually exclusive. With `--extension annotations`: usage error, exit 2.
- `check --canonical FILE...` (also with `--join`): adds `canonical.drift` errors; exit 1 when any.
- `fix --canonical FILE`: after the other fixes, writes the canonical text.
- Library: `canonical::canonical_text`, `canonical::stream_text`, `canonical::drift`; `ExportSettings::form`.
