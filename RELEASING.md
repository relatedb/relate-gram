# Releasing relate-gram

## A release (binaries on GitHub)

1. Make sure `main` is green: CI passes, and `cargo test --release --test perf -- --ignored` if anything
   in load or export changed.
2. Set `version` in `Cargo.toml`, add the version's section to `CHANGELOG.md` (with its date), and commit
   both: `git commit -am "Release X.Y.Z"`. Run `cargo build` so `Cargo.lock` follows.
3. Tag it and push the tag: `git tag vX.Y.Z && git push origin main vX.Y.Z`.
4. The `release` workflow builds `relate-gram` for macOS (Apple silicon and Intel) and Linux (x86-64),
   checks that the tag matches `Cargo.toml`, and creates the GitHub release with the binaries,
   `SHA256SUMS`, and the changelog section as the notes. It fails before building if the tag and version
   differ. When the release exists, the same run tests the crate and publishes it to crates.io (see below).
5. Download one binary from the release and run `relate-gram --version` and the quickstart, and check that
   `https://crates.io/crates/relate-gram` shows the version.

To rehearse without releasing, run the workflow by hand (Actions, release, Run workflow, leave
"dry run" on): it builds all three binaries and attaches them to the run as artifacts, runs the crate's
tests and `cargo publish --dry-run`, and creates and uploads nothing.

## Publishing to crates.io

The last job of the `release` workflow, `publish`, uploads the crate with the repository secret
`CARGO_REGISTRY_TOKEN`. It runs after the GitHub release is created and only on a tag push: it runs
`cargo test --locked`, `cargo package --locked --list` and `cargo publish --locked --dry-run`, then
`cargo publish --locked`. A manual run of the workflow stops after the dry run.

The tag, `Cargo.toml` version and changelog must agree first (the `version` job checks this). A published
version cannot be replaced, only yanked. If `publish` fails after the release was created, fix the cause and
re-run the failed job from the Actions page; the release and its binaries stay as they are.

## Dependency updates

When a new Relate minor version is released, re-run the tests and the performance check, then widen the
`~1.7` requirement in `Cargo.toml` deliberately. `gram-frame` is pinned exactly while it is 0.x; a bump reruns
the whole suite, the conformance collection and the performance check (ADR-016 section 2.4).

## Publishing the Python package to PyPI

The package in `python/` versions independently of the crate (ADR-017 section 2.6). Its `pyproject.toml` has the version.

1. Set the version in `python/pyproject.toml` and `python/src/relate_gram/__init__.py`, and describe the change in `python/CHANGELOG.md`.
2. Run `pytest python/tests` in a clean virtual environment (`pip install ./python pytest`), and check that the collection version in `conformance/VERSION` is the one `python/README.md` states.
3. Merge to `main`, then push the tag `python-vX.Y.Z` (an annotated tag on `main`). The workflow `.github/workflows/release-python.yml` checks that the tag matches the version, runs the tests, builds, runs `twine check` and publishes to PyPI with trusted publishing (OIDC); no token is stored (a published version cannot be replaced, only yanked). The trusted publisher is set once on pypi.org (project settings, or a pending publisher for the first upload: owner `relatedb`, repository `relate-gram`, workflow `release-python.yml`, environment `pypi`), and the repository needs an environment named `pypi`.
4. When gram-frame changes, bump the exact pin in `python/pyproject.toml` (ADR-017 section 2.5), rerun the suite in both flag passes, and list the change in the changelog.

## Publishing the TypeScript package to npm

The package in `typescript/` versions independently of the crate and of the Python package (ADR-018 section 2.5). Its `package.json` has the version.

1. Set the version in `typescript/package.json` and describe the change in `typescript/CHANGELOG.md`.
2. Run `npm install && npm test` in `typescript/` on Node 22.18 and on the current LTS, and check that the collection version in `conformance/VERSION` is the one `typescript/README.md` states.
3. Run `npm pack` in `typescript/` (it builds `dist/` first) and check the file list.
4. Merge to `main`, then push the tag `typescript-vX.Y.Z` (an annotated tag on `main`). The workflow `.github/workflows/release-typescript.yml` checks that the tag matches the version, runs the tests and publishes with npm trusted publishing (OIDC, with provenance); no token is stored. The package is `@relate/contrib-gram`, public (a published version cannot be replaced, only deprecated). The trusted publisher is set once on npmjs.com (package settings, Trusted Publisher: GitHub Actions, organization `relatedb`, repository `relate-gram`, workflow `release-typescript.yml`, no environment).
5. When gram-frame changes, bump the exact pin of `@gram-data/frame` in `typescript/package.json` (ADR-018 section 2.1), rerun the suite in both flag passes, and list the change in the changelog.
