# Research: increment 2

- **Where the file side reads from.** Decision: the gram-frame lowering (rows and provenance), not the loader's `LoadPlan`. Rationale: the plan merges the appearances of an identifier and drops what the loader rejects, while the canonical form must keep the file's own elements (ADR-021 section 2.4). Alternative: the plan; rejected because a standalone reference and a path cannot be told from its output.
- **Standalone reference.** Decision: a node row whose `mentions` include a span that is not an end of an arrow hop. The mention span of an end of a hop lies inside the hop's span. Alternative: always drop references; rejected, it hides `id.undefined-reference`.
- **Value text.** Decision: `gram_value::Value::to_text` on the file side, the exporter's `value_text` on the database side; the same final function.
- **Option for conformance.** Decision: settings keys and a capability, as ADR-019 did for `extensions`.
