| Scheme | Identifiers for ada, relate, w1, and a sub-agent's first node | elements (of 9) | line (of 9) | union (of 9) | partition (of 9) | partition-props (of 9) | Silent damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | `n0`, `n2`, `r0`, `n3` | 4 | 3 | 3 | – | – | – |
| written | `ada`, `relate`, `_m1`, `a1_00` | 7 | 3 | 5 | – | – | I6 (union) |
| key-name | `ada`, `relate`, `ada_works_on_relate`, `a1_00` | 5 | 3 | 4 | – | – | – |
| key-name+alias | `ada`, `relate`, `ada_works_on_relate`, `a1_00` | 6 | 4 | 5 | – | – | – |
| content-hash | `haf296045156e`, `h6005be3a1933`, `h54860e0b2e4a`, `h2d1caf62cb80` | 9 | 5 | 5 | – | – | – |
| random | `x8158c6f59b8c`, `x08f5edfd14a5`, `x44ba6c1252af`, `x173ce3aacd2c` | 9 | 2 | 5 | – | – | – |
| time-ordered | `u00000152a80b`, `u000003d82f4f`, `u00000484b0f5`, `u0010107dc6b1` | 9 | 1 | 6 | – | – | – |
| writer-prefixed | `m1`, `m3`, `mr1`, `c1` | 9 | 0 | 5 | 8 | 9 | – |
| hier-prefix | `p0_1`, `p0_3`, `p0_4`, `p1_1_1` | 9 | 1 | 6 | 8 | 9 | – |
| writer-prefixed-local | `m1`, `m3`, `mr1`, `c1` | 8 | 0 | 5 | 7 | 8 | – |

**elements**

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | git | dedup | git | git | dedup | git | ok | ok | git |
| written | ok | dedup | git | git | dedup | ok | ok | ok | ok |
| key-name | ok | dedup | git | git | dedup | ok | git | chk | ok |
| key-name+alias | ok | dedup | git | git | dedup | ok | git | ok | ok |
| content-hash | ok | dedup | ok | ok | dedup | ok | ok | ok | ok |
| random | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| time-ordered | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| writer-prefixed | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| hier-prefix | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| writer-prefixed-local | ok | ok | ok | ok | ok | ok | ok | ok | git |

**line**

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | git | dedup | git | git | dedup | git | git | ok | git |
| written | git | dedup | git | git | dedup | git | git | ok | git |
| key-name | git | dedup | git | git | dedup | ok | git | chk | git |
| key-name+alias | git | dedup | git | git | dedup | ok | git | ok | git |
| content-hash | ok | dedup | ok | ok | dedup | git | git | git | git |
| random | git | git | git | ok | ok | git | git | git | git |
| time-ordered | git | git | git | git | git | git | git | ok | git |
| writer-prefixed | git | git | git | git | git | git | git | git | git |
| hier-prefix | git | git | git | git | git | git | git | ok | git |
| writer-prefixed-local | git | git | git | git | git | git | git | git | git |

**union**

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | chk | dedup | chk | chk | dedup | chk | chk | ok | chk |
| written | ok | dedup | chk | ok | dedup | WRONG | chk | ok | chk |
| key-name | ok | dedup | chk | chk | dedup | ok | chk | chk | chk |
| key-name+alias | ok | dedup | chk | chk | dedup | ok | chk | ok | chk |
| content-hash | ok | dedup | ok | ok | dedup | chk | chk | chk | chk |
| random | ok | ok | ok | ok | ok | chk | chk | chk | chk |
| time-ordered | ok | ok | ok | ok | ok | chk | chk | ok | chk |
| writer-prefixed | ok | ok | ok | ok | ok | chk | chk | chk | chk |
| hier-prefix | ok | ok | ok | ok | ok | chk | chk | ok | chk |
| writer-prefixed-local | ok | ok | ok | ok | ok | chk | chk | chk | chk |

**partition**

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| writer-prefixed | ok | ok | ok | ok | ok | ok | git | ok | ok |
| hier-prefix | ok | ok | ok | ok | ok | ok | git | ok | ok |
| writer-prefixed-local | ok | ok | ok | ok | ok | ok | git | ok | git |

**partition-props**

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| writer-prefixed | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| hier-prefix | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| writer-prefixed-local | ok | ok | ok | ok | ok | ok | ok | ok | git |

- sequential union I1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- sequential union I3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- sequential union I4 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- sequential union I6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- sequential union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- sequential union I9 check fails: after merging into a: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- written union I3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- written union I6 clean and wrong: nodes 23 (want 23), rels 23 (want 22); missing []
- written union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- written union I9 check fails: after merging into b: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- key-name elements I8 check fails: strict: a node is referenced but never defined
- key-name line I8 check fails: strict: a node is referenced but never defined
- key-name union I3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- key-name union I4 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- key-name union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- key-name union I8 check fails: relationship dee_knows_ada refers to deleted node
- key-name union I9 check fails: after merging into a: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- key-name+alias union I3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- key-name+alias union I4 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- key-name+alias union I7 check fails: alias: ada is both moved to lovelace and defined
- key-name+alias union I9 check fails: after merging into a: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- content-hash union I6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- content-hash union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- content-hash union I8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- content-hash union I9 check fails: after merging into b: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- random union I6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- random union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- random union I8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- random union I9 check fails: after merging into a: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- time-ordered union I6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- time-ordered union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- time-ordered union I9 check fails: after merging into a: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- writer-prefixed union I6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed union I8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed union I9 check fails: after merging into a: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- hier-prefix union I6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- hier-prefix union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- hier-prefix union I9 check fails: after merging into a: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- writer-prefixed-local union I6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed-local union I7 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed-local union I8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- writer-prefixed-local union I9 check fails: after merging into a: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
