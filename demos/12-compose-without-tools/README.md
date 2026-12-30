# 12-compose-without-tools

Problem demo for `sum` and `merge` (design note 2026-12-28, section 4.1).

Cases 1 to 6 are the "without the tool" half: they run plain shell tools against fixture files and record, in `expected.txt`, what works and what fails, which ADR-024 argues from. Cases 7 and 8 put the same fixtures together with `sum` and `merge`.

```bash
demos/run.sh 12-compose-without-tools
```
