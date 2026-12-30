# 14-split-without-tools

Problem demo for `part` (design note 2026-12-28, section 4.2).

Cases 1 to 4 are the "without the tool" half: they run plain shell tools against fixture files and record, in `expected.txt`, what works and what fails, which ADR-024 argues from. Case 5 divides the same fixtures with `part`.

```bash
demos/run.sh 14-split-without-tools
```
