use gram_frame::lower;
fn show(src: &str) {
    let low = lower(src);
    println!("=== {:?}", src);
    for d in &low.diagnostics { println!("  diag {:?} {:?}", d.code, d.span); }
    for (i, r) in low.provenance.rows().iter().enumerate() {
        println!("  row{i} {:?} {:?} id={:?} arrow={:?}", r.spelling, r.span, r.id_span, r.arrow);
    }
    for p in low.provenance.props() {
        println!("  prop {} val={:?} kind={} tag={:?} items={:?} map={:?}", p.key, p.value_span, p.value_node_kind, p.tag_span, p.array_items, p.map_entries.len());
    }
}
#[test]
fn probe() {
    let f = "```\nl1\nl2\n```";
    show(&format!("(a {{k: 1, k: {f}, o: 010}})\n"));
    show(&format!("(a:A {{s: {f}}})\n(a:B)\n"));
    show(&format!("(a {{s: {f}, d: date`bad`}})\n"));
    show(&format!("(a)-[r:T {{s: {f}}}]->(b)\n(a)-[r]->(c {{s: {f}}})\n"));
}
