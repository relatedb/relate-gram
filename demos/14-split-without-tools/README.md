# 14-split-without-tools

Problem demo for `split --by-prefix` (design note 2026-12-28, section 4.2).

This is the "without the tool" half. It runs plain shell tools against fixture files and records, in `expected.txt`, what works and what fails, so the problem is pinned in CI before ADR-024 argues from it. When the tool ships, its half is added to the same `run.sh` and the first half stays unchanged as the record of why the tool exists.

```bash
demos/run.sh 14-split-without-tools
```
