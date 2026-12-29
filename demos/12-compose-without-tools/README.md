# 12-compose-without-tools

Problem demo for `sum` and `merge` (design note 2026-12-28, section 4.1).

This is the "without the tool" half. It runs plain shell tools against fixture files and records, in `expected.txt`, what works and what fails, so the problem is pinned in CI before ADR-024 argues from it. When the tool ships, its half is added to the same `run.sh` and the first half stays unchanged as the record of why the tool exists.

```bash
demos/run.sh 12-compose-without-tools
```
