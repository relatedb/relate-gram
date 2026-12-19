| Configuration | Read | Clean and correct (of 16) | git conflict | Check fails | Real conflicts caught (of 7) | Silent damage |
| --- | --- | --- | --- | --- | --- | --- |
| line | lenient | 5 | 11 | 0 | 6 | B3, C3 |
| line | strict | 5 | 11 | 0 | 7 | – |
| line | combine | 5 | 11 | 0 | 7 | – |
| line+tomb | lenient | 5 | 11 | 0 | 6 | B3, C3 |
| line+tomb | strict | 5 | 11 | 0 | 7 | – |
| line+tomb | combine | 5 | 11 | 0 | 7 | – |
| line+union | lenient | 9 | 0 | 6 | 4 | B2, B3, C2, C3, C5 |
| line+union | strict | 9 | 0 | 6 | 5 | B2, C2, C5 |
| line+union | combine | 10 | 0 | 4 | 5 | A10, B2, C2, C5 |
| line+union+tomb | lenient | 9 | 0 | 7 | 6 | B3, C3 |
| line+union+tomb | strict | 9 | 0 | 7 | 7 | – |
| line+union+tomb | combine | 10 | 0 | 6 | 7 | – |
| props-lead-sorted | lenient | 10 | 6 | 0 | 5 | B3, B5, C3 |
| props-lead-sorted | strict | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted | combine | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted+tomb | lenient | 10 | 6 | 0 | 5 | B3, B5, C3 |
| props-lead-sorted+tomb | strict | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted+tomb | combine | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted+union | lenient | 12 | 0 | 4 | 3 | B2, B3, B5, C3, C5 |
| props-lead-sorted+union | strict | 12 | 0 | 4 | 4 | B2, B5, C5 |
| props-lead-sorted+union | combine | 12 | 0 | 4 | 4 | B2, B5, C5 |
| props-lead-sorted+union+tomb | lenient | 12 | 0 | 4 | 5 | B3, B5, C3 |
| props-lead-sorted+union+tomb | strict | 12 | 0 | 4 | 6 | B5 |
| props-lead-sorted+union+tomb | combine | 12 | 0 | 4 | 6 | B5 |
| file-per-element | lenient | 11 | 5 | 0 | 6 | B3, C3 |
| file-per-element | strict | 11 | 5 | 0 | 7 | – |
| file-per-element | combine | 11 | 5 | 0 | 7 | – |
| file-per-element+tomb | lenient | 11 | 5 | 0 | 6 | B3, C3 |
| file-per-element+tomb | strict | 11 | 5 | 0 | 7 | – |
| file-per-element+tomb | combine | 11 | 5 | 0 | 7 | – |
| file-per-element+union | lenient | 11 | 1 | 4 | 6 | B3, C3 |
| file-per-element+union | strict | 11 | 1 | 4 | 7 | – |
| file-per-element+union | combine | 11 | 1 | 4 | 7 | – |
| file-per-element+union+tomb | lenient | 11 | 0 | 5 | 6 | B3, C3 |
| file-per-element+union+tomb | strict | 11 | 0 | 5 | 7 | – |
| file-per-element+union+tomb | combine | 11 | 0 | 5 | 7 | – |
| file-per-element-props | lenient | 15 | 1 | 0 | 5 | B3, B5, C3 |
| file-per-element-props | strict | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props | combine | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props+tomb | lenient | 14 | 2 | 0 | 5 | B3, B5, C3 |
| file-per-element-props+tomb | strict | 14 | 2 | 0 | 6 | B5 |
| file-per-element-props+tomb | combine | 14 | 2 | 0 | 6 | B5 |
| file-per-element-props+union | lenient | 15 | 0 | 1 | 5 | B3, B5, C3 |
| file-per-element-props+union | strict | 15 | 0 | 1 | 6 | B5 |
| file-per-element-props+union | combine | 15 | 0 | 1 | 6 | B5 |
| file-per-element-props+union+tomb | lenient | 14 | 0 | 2 | 5 | B3, B5, C3 |
| file-per-element-props+union+tomb | strict | 14 | 0 | 2 | 6 | B5 |
| file-per-element-props+union+tomb | combine | 14 | 0 | 2 | 6 | B5 |
| line+tomb-del | lenient | 5 | 11 | 0 | 6 | B3, C3 |
| line+tomb-del | strict | 5 | 11 | 0 | 7 | – |
| line+tomb-del | combine | 5 | 11 | 0 | 7 | – |
| line+union+tomb-del | lenient | 9 | 0 | 6 | 6 | B3, C2, C3 |
| line+union+tomb-del | strict | 9 | 0 | 6 | 7 | C2 |
| line+union+tomb-del | combine | 10 | 0 | 5 | 7 | C2 |
| props-lead-sorted+tomb-del | lenient | 10 | 6 | 0 | 5 | B3, B5, C3 |
| props-lead-sorted+tomb-del | strict | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted+tomb-del | combine | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted+union+tomb-del | lenient | 12 | 0 | 4 | 5 | B3, B5, C3 |
| props-lead-sorted+union+tomb-del | strict | 12 | 0 | 4 | 6 | B5 |
| props-lead-sorted+union+tomb-del | combine | 12 | 0 | 4 | 6 | B5 |
| file-per-element+tomb-del | lenient | 11 | 5 | 0 | 6 | B3, C3 |
| file-per-element+tomb-del | strict | 11 | 5 | 0 | 7 | – |
| file-per-element+tomb-del | combine | 11 | 5 | 0 | 7 | – |
| file-per-element+union+tomb-del | lenient | 11 | 1 | 4 | 6 | B3, C3 |
| file-per-element+union+tomb-del | strict | 11 | 1 | 4 | 7 | – |
| file-per-element+union+tomb-del | combine | 11 | 1 | 4 | 7 | – |
| file-per-element-props+tomb-del | lenient | 15 | 1 | 0 | 5 | B3, B5, C3 |
| file-per-element-props+tomb-del | strict | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props+tomb-del | combine | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props+union+tomb-del | lenient | 15 | 0 | 1 | 5 | B3, B5, C3 |
| file-per-element-props+union+tomb-del | strict | 15 | 0 | 1 | 6 | B5 |
| file-per-element-props+union+tomb-del | combine | 15 | 0 | 1 | 6 | B5 |

- line lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line strict B3 check fails: strict: a node is referenced but never defined
- line strict C3 check fails: strict: a node is referenced but never defined
- line combine B3 check fails: strict: a node is referenced but never defined
- line combine C3 check fails: strict: a node is referenced but never defined
- line+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line+tomb strict B3 check fails: relationship w3 refers to deleted node
- line+tomb strict C3 check fails: relationship w3 refers to deleted node
- line+tomb combine B3 check fails: relationship w3 refers to deleted node
- line+tomb combine C3 check fails: relationship w3 refers to deleted node
- line+union lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- line+union lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line+union lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union lenient C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line+union lenient C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- line+union lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- line+union strict B3 check fails: strict: a node is referenced but never defined
- line+union strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union strict C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union strict C3 check fails: strict: a node is referenced but never defined
- line+union strict C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- line+union strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union combine A10 clean and wrong: extra nodes: [('bob', ('Person',), (('id', 'bob'), ('name', 'Bob')))]
- line+union combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- line+union combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- line+union combine B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- line+union combine B3 check fails: strict: a node is referenced but never defined
- line+union combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- line+union combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- line+union combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- line+union combine C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union combine C3 check fails: strict: a node is referenced but never defined
- line+union combine C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- line+union combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- line+union+tomb lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line+union+tomb lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb lenient C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line+union+tomb lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict B3 check fails: relationship w3 refers to deleted node
- line+union+tomb strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb strict C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict C3 check fails: relationship w3 refers to deleted node
- line+union+tomb strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union+tomb combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union+tomb combine A10 check fails: combine: node bob is both deleted and defined
- line+union+tomb combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- line+union+tomb combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- line+union+tomb combine B2 check fails: combine: node cy is both deleted and defined
- line+union+tomb combine B3 check fails: relationship w3 refers to deleted node
- line+union+tomb combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- line+union+tomb combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- line+union+tomb combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- line+union+tomb combine C2 check fails: combine: node ada is both deleted and defined
- line+union+tomb combine C3 check fails: relationship w3 refers to deleted node
- line+union+tomb combine C5 check fails: combine: node ada2 is both deleted and defined
- line+union+tomb combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- props-lead-sorted lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted strict B3 check fails: strict: a node is referenced but never defined
- props-lead-sorted strict C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted combine B3 check fails: strict: a node is referenced but never defined
- props-lead-sorted combine C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted+tomb strict B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+tomb strict C3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+tomb combine B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+tomb combine C3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union lenient A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union lenient A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union lenient B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted+union lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union lenient B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted+union lenient C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union lenient C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union strict A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union strict A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union strict B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union strict B3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union strict B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union strict C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union strict C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union strict C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union combine A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union combine A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union combine B2 clean and wrong: loaded: ['ada', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union combine B3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union combine B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union combine C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union combine C5 clean and wrong: loaded: ['ada', 'ada2', 'bob', 'cy', 'gram', 'relate']
- props-lead-sorted+union combine C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb lenient A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb lenient A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted+union+tomb lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb lenient B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted+union+tomb lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb lenient C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb strict A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb strict A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb strict B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb strict B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb strict C3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb strict C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb combine A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb combine A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb combine B2 check fails: combine: node cy is both deleted and defined
- props-lead-sorted+union+tomb combine B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb combine B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb combine C3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb combine C5 check fails: combine: node ada2 is both deleted and defined
- props-lead-sorted+union+tomb combine C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element strict B3 check fails: strict: a node is referenced but never defined
- file-per-element strict C3 check fails: strict: a node is referenced but never defined
- file-per-element combine B3 check fails: strict: a node is referenced but never defined
- file-per-element combine C3 check fails: strict: a node is referenced but never defined
- file-per-element+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element+tomb strict B3 check fails: relationship w3 refers to deleted node
- file-per-element+tomb strict C3 check fails: relationship w3 refers to deleted node
- file-per-element+tomb combine B3 check fails: relationship w3 refers to deleted node
- file-per-element+tomb combine C3 check fails: relationship w3 refers to deleted node
- file-per-element+union lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element+union lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element+union lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict B3 check fails: strict: a node is referenced but never defined
- file-per-element+union strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union strict C3 check fails: strict: a node is referenced but never defined
- file-per-element+union strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- file-per-element+union combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- file-per-element+union combine B3 check fails: strict: a node is referenced but never defined
- file-per-element+union combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- file-per-element+union combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- file-per-element+union combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- file-per-element+union combine C3 check fails: strict: a node is referenced but never defined
- file-per-element+union combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- file-per-element+union+tomb lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element+union+tomb lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb lenient C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element+union+tomb lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict B3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb strict C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict C3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union+tomb combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union+tomb combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- file-per-element+union+tomb combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- file-per-element+union+tomb combine B2 check fails: combine: node cy is both deleted and defined
- file-per-element+union+tomb combine B3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- file-per-element+union+tomb combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- file-per-element+union+tomb combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- file-per-element+union+tomb combine C2 check fails: combine: node ada is both deleted and defined
- file-per-element+union+tomb combine C3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb combine C5 check fails: combine: node ada2 is both deleted and defined
- file-per-element+union+tomb combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- file-per-element-props lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props strict B3 check fails: strict: a node is referenced but never defined
- file-per-element-props strict C3 check fails: strict: a node is referenced but never defined
- file-per-element-props combine B3 check fails: strict: a node is referenced but never defined
- file-per-element-props combine C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props+tomb strict B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+tomb strict C3 check fails: relationship w3 refers to deleted node
- file-per-element-props+tomb combine B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+tomb combine C3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props+union lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union lenient B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props+union strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union strict B3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union strict B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union strict C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union combine B3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union combine B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union combine C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union+tomb lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props+union+tomb lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb lenient B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb lenient C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props+union+tomb lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb strict B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb strict B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb strict C2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb strict C3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb combine B2 check fails: combine: node cy is both deleted and defined
- file-per-element-props+union+tomb combine B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb combine B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb combine C2 check fails: combine: node ada is both deleted and defined
- file-per-element-props+union+tomb combine C3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb combine C5 check fails: combine: node ada2 is both deleted and defined
- line+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- line+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- line+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- line+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- line+union+tomb-del lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- line+union+tomb-del lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb-del lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb-del lenient C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- line+union+tomb-del lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict A8 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict A10 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- line+union+tomb-del strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb-del strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- line+union+tomb-del strict C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- line+union+tomb-del strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- line+union+tomb-del combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union+tomb-del combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- line+union+tomb-del combine A10 check fails: combine: node bob is both deleted and defined
- line+union+tomb-del combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- line+union+tomb-del combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- line+union+tomb-del combine B2 check fails: combine: node cy is both deleted and defined
- line+union+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- line+union+tomb-del combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- line+union+tomb-del combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- line+union+tomb-del combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- line+union+tomb-del combine C2 clean and wrong: missing nodes: [('lovelace', ('Person',), (('id', 'lovelace'), ('name', 'Ada'), ('role', 'lead')))]; extra nodes: [('ada', ('Person',), (('id', 'ada'), ('name',
- line+union+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- line+union+tomb-del combine C5 check fails: combine: node ada2 is both deleted and defined
- line+union+tomb-del combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- props-lead-sorted+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union+tomb-del lenient A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del lenient A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb-del lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- props-lead-sorted+union+tomb-del lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del lenient B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- props-lead-sorted+union+tomb-del lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb-del lenient C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del strict A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del strict A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb-del strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb-del strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del strict B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union+tomb-del strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- props-lead-sorted+union+tomb-del strict C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del combine A4 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del combine A6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- props-lead-sorted+union+tomb-del combine B2 check fails: combine: node cy is both deleted and defined
- props-lead-sorted+union+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- props-lead-sorted+union+tomb-del combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- props-lead-sorted+union+tomb-del combine B6 check fails: error[parse.error]: syntax error
- props-lead-sorted+union+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- props-lead-sorted+union+tomb-del combine C5 check fails: combine: node ada2 is both deleted and defined
- props-lead-sorted+union+tomb-del combine C6 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- file-per-element+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- file-per-element+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- file-per-element+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- file-per-element+union+tomb-del lenient A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element+union+tomb-del lenient B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb-del lenient B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element+union+tomb-del lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del lenient C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict A2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict A3 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict A11 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict B1 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb-del strict B4 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict B5 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb-del strict B6 check fails: error[id.duplicate-definition]: this relationship is defined twice; define it once and refer to it elsewhere as `[id]`
- file-per-element+union+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- file-per-element+union+tomb-del strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del strict C6 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element+union+tomb-del combine A2 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union+tomb-del combine A3 check fails: combine: node ada: role is 'lead' and 'engineer'
- file-per-element+union+tomb-del combine A11 check fails: combine: node ada: name is 'Ada' and 'Ada_L'
- file-per-element+union+tomb-del combine B1 check fails: combine: node ada: role is 'lead' and 'manager'
- file-per-element+union+tomb-del combine B2 check fails: combine: node cy is both deleted and defined
- file-per-element+union+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- file-per-element+union+tomb-del combine B4 check fails: combine: node dee: name is 'Dee' and 'Deirdre'
- file-per-element+union+tomb-del combine B5 check fails: combine: relationship w1 defined twice with different type or ends
- file-per-element+union+tomb-del combine B6 check fails: combine: relationship w2 defined twice with different type or ends
- file-per-element+union+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- file-per-element+union+tomb-del combine C5 check fails: combine: node ada2 is both deleted and defined
- file-per-element+union+tomb-del combine C6 check fails: combine: node ada: name is 'Lovelace' and 'Ada'
- file-per-element-props+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union+tomb-del lenient A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del lenient B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb-del lenient B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb-del lenient B3 clean and wrong: extra nodes: [('gram', (), ())]
- file-per-element-props+union+tomb-del lenient B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del lenient B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb-del lenient C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- file-per-element-props+union+tomb-del lenient C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb-del strict A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del strict B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb-del strict B2 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb-del strict B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb-del strict B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del strict B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb-del strict C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union+tomb-del strict C5 check fails: error[id.duplicate-definition]: this node is defined twice; define it once and refer to it elsewhere as `(id)`
- file-per-element-props+union+tomb-del combine A11 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del combine B1 check fails: error[key.duplicate]: the key `role` is repeated in one record
- file-per-element-props+union+tomb-del combine B2 check fails: combine: node cy is both deleted and defined
- file-per-element-props+union+tomb-del combine B3 check fails: relationship w3 refers to deleted node
- file-per-element-props+union+tomb-del combine B4 check fails: error[key.duplicate]: the key `name` is repeated in one record
- file-per-element-props+union+tomb-del combine B6 check fails: error[parse.error]: syntax error
- file-per-element-props+union+tomb-del combine C3 check fails: strict: a node is referenced but never defined
- file-per-element-props+union+tomb-del combine C5 check fails: combine: node ada2 is both deleted and defined
