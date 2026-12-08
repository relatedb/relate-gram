# A CI gate that explains itself

`broken.gram` has the problems files really have: a relationship with no type, an undirected one, and an octal-looking
number. `run.sh` walks through four steps with the `relate-gram` command:

1. `check` exits non-zero and prints each problem with its line and a marker, which is what fails a build.
2. `fix` with no options changes nothing it should not decide: it marks the errors in a copy, and says which option
   would repair each.
3. `fix` with the choices (`--rel-type KNOWS --direction right --octal decimal`) repairs the file and lists what it did.
4. `check` passes.

As a CI step or a pre-commit hook:

```yaml
- run: relate-gram check data/*.gram          # fails the job with located errors
```

```yaml
# .pre-commit-config.yaml
repos:
  - repo: local
    hooks:
      - id: relate-gram
        name: relate-gram check
        entry: relate-gram check
        language: system
        files: \.gram$
```

`fix` never changes the original unless you pass `--in-place`, and then it keeps a `.orig` copy.
