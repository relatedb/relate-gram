import gram_frame, relate
from gram_value import IntegerValue, StringValue, BooleanValue, DecimalValue
def py(v):
    if isinstance(v,(IntegerValue,StringValue,BooleanValue,DecimalValue)): return v.value
    raise ValueError(f"unsupported {v.kind}")
def load(conn, text):
    rows, diags = gram_frame.lower(text)
    errs=[d for d in diags if d[1]=="error"]
    if errs: return errs
    cur = conn.cursor(); conn.autocommit = False
    for i,(id_,labels,props,members) in enumerate(rows):
        if i==0 or members: continue            # frame row, relationships handled below
        cur.execute(f"CREATE (n{''.join(':'+l for l in labels)} {{`@id`: $id}}) SET n += $p", {"id":id_,"p":{k:py(v) for k,v in props.entries}})
    for i,(id_,labels,props,members) in enumerate(rows):
        if i and members:
            a,b = rows[members[0]][0], rows[members[1]][0]
            cur.execute(f"MATCH (a {{`@id`:$a}}),(b {{`@id`:$b}}) CREATE (a)-[r:{labels[0]} {{`@id`:$id}}]->(b) SET r += $p", {"a":a,"b":b,"id":id_,"p":{k:py(v) for k,v in props.entries}})
    conn.commit(); return []
c = relate.connect(":memory:")
print(load(c, '(a:A {x: 1, s: "hi"})-[r:R {w: 2}]->(b:B)\n(b {y: true})'))
print(load(c, '(a:A {x: 1, s: "hi"})-[r:R {w: 2}]->(b:B)'))
cur=c.cursor(); cur.execute("MATCH (n)-[r]->(m) RETURN n.x, r.w, labels(m)"); print(cur.fetchall())
