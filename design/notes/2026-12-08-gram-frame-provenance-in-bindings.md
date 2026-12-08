# Draft ask for gram-frame: provenance in the Python and npm bindings

Not filed. Filing is the user's call.

relate-gram's profile and fixer read gram-frame's `Provenance` and the diagnostic fields `related`, `focus_span` and `dropped`. The 0.1.8 Python wheel and npm package return only rows (`id`, `labels`, `props`, `members`) and diagnostics (`code`, `severity`, `start`, `end`, `line`, `column`, `help`). A relate-gram port in either language cannot report the positions of its own rejections (the arrow of a relationship with no type, the array of mixed values) or fix a file.

Ask: return, from `lower`, per row its span, id span, arrow (span and form), label and bracket spans, `mentions`, `record_span` and `doc_comment`; per property the key span, value span, value node kind, tag span, array items and map entries; the multi-line string spans; and on each diagnostic its `related`, `focus_span` and `dropped`. Offsets are UTF-8 bytes, as the diagnostics' already are. The shape can follow the Rust types one to one.

Why it is enough: with it each port is the Relate profile, the Cypher loader and the exporter, with no reader of its own. Evidence: design/spikes/SPIKE-009-ports-on-gram-frame-bindings.
