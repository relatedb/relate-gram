| Scenario | gram-text-end | gram-text-sorted | gram-export | relate-json | vault | vault-no-sidecar | vault-no-sidecar-no-views |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | ok | ok | ok | FC | FC | FC | ok |
| A2 | FC | FC | FC | FC | FC | ok | ok |
| A3 | FC | FC | FC | FC | FC | FC | ok |
| A4 | FC | FC | FC | FC | FC | FC | ok |
| A5 | FC | FC | FC | FC | FC | FC | FC |
| A6 | FC | FC | FC | FC | FC | FC | FC |
| A7 | ok | ok | ok | FC | FC | FC | ok |
| A8 | FC | FC | FC | FC | FC | FC | ok |
| A9 | FC | ok | FC | FC | FC | FC | ok |
| A10 | FC | FC | FC | FC | FC | FC | ok |
| A11 | FC | FC | FC | FC | FC | FC | FC |
| A12 | ok | ok | ok | ok | FC | ok | ok |
| B1 | c | c | c | c | c | c | c |
| B2 | c | c | c | c | c | c | c |
| B3 | MISS | MISS | MISS | c | c | c | MISS |
| B4 | c | c | c | c | c | c | MISS |
| B5 | c | c | c | c | c | c | c |
| B6 | c | c | c | c | c | c | c |
| C1 | FC | ok | FC | FC | FC | FC | ok |
| C2 | FC | FC | FC | FC | FC | ok | ok |
| C3 | WRONG | WRONG | WRONG | c | c | c | ok |
| C4 | FC | ok | FC | FC | FC | FC | FC |
| C5 | c | c | c | c | c | c | c |
| C6 | FC | FC | FC | FC | FC | FC | FC |

| Format | ok | FC | c | MISS | WRONG | BAD |
| --- | --- | --- | --- | --- | --- | --- |
| gram-text-end | 3 | 13 | 6 | 1 | 1 | 0 |
| gram-text-sorted | 6 | 10 | 6 | 1 | 1 | 0 |
| gram-export | 3 | 13 | 6 | 1 | 1 | 0 |
| relate-json | 1 | 15 | 8 | 0 | 0 | 0 |
| vault | 0 | 16 | 8 | 0 | 0 | 0 |
| vault-no-sidecar | 3 | 13 | 8 | 0 | 0 | 0 |
| vault-no-sidecar-no-views | 12 | 5 | 5 | 2 | 0 | 0 |

- gram-text-end B3 clean, missed conflict: extra nodes: [('gram', (), ())]
- gram-text-end C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- gram-text-sorted B3 clean, missed conflict: extra nodes: [('gram', (), ())]
- gram-text-sorted C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- gram-export B3 clean, missed conflict: extra nodes: [('gram', (), ())]
- gram-export C3 clean and wrong: extra nodes: [('gram', (), ())]; missing rels: [('WORKS_ON', 'cy', 'gramlang', (('id', 'w3'),))]; extra rels: [('WORKS_ON', 'cy', 'gram', (('id', 'w3'),))]
- vault-no-sidecar-no-views B3 clean, missed conflict: error[export.id-missing]: node 6 has no `id` property to use as its identifier
- vault-no-sidecar-no-views B4 clean, missed conflict: error[export.id-duplicate]: node 7 has the identifier `dee`, which is also used by node 8

  gram-text-end                A2   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                A3   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                A4   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                A5   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                A6   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                A8   files=1 hunks=1 lines=4 ['data.gram']
  gram-text-end                A9   files=1 hunks=1 lines=200 ['data.gram']
  gram-text-end                A10  files=1 hunks=1 lines=3 ['data.gram']
  gram-text-end                A11  files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                B1   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                B2   files=1 hunks=1 lines=1 ['data.gram']
  gram-text-end                B4   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                B5   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                B6   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                C1   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                C2   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                C4   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-end                C5   files=1 hunks=1 lines=1 ['data.gram']
  gram-text-end                C6   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A2   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A3   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A4   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A5   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A6   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             A8   files=1 hunks=1 lines=4 ['data.gram']
  gram-text-sorted             A10  files=1 hunks=1 lines=3 ['data.gram']
  gram-text-sorted             A11  files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             B1   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             B2   files=1 hunks=1 lines=1 ['data.gram']
  gram-text-sorted             B4   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             B5   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             B6   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             C2   files=1 hunks=1 lines=2 ['data.gram']
  gram-text-sorted             C5   files=1 hunks=1 lines=1 ['data.gram']
  gram-text-sorted             C6   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A2   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A3   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A4   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A5   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A6   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  A8   files=1 hunks=1 lines=4 ['data.gram']
  gram-export                  A9   files=1 hunks=1 lines=200 ['data.gram']
  gram-export                  A10  files=1 hunks=1 lines=3 ['data.gram']
  gram-export                  A11  files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  B1   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  B2   files=1 hunks=1 lines=1 ['data.gram']
  gram-export                  B4   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  B5   files=1 hunks=1 lines=1 ['data.gram']
  gram-export                  B6   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  C1   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  C2   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  C4   files=1 hunks=1 lines=2 ['data.gram']
  gram-export                  C5   files=1 hunks=1 lines=1 ['data.gram']
  gram-export                  C6   files=1 hunks=1 lines=2 ['data.gram']
  relate-json                  A1   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A2   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A3   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A4   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A5   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A6   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A7   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A8   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A9   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A10  files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  A11  files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B1   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B2   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B3   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B4   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B5   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  B6   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  C1   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  C2   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  C3   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  C4   files=1 hunks=1 lines=2 ['store/graph.json']
  relate-json                  C5   files=2 hunks=2 lines=6 ['store/graph.json', 'store/manifest.json']
  relate-json                  C6   files=1 hunks=1 lines=2 ['store/graph.json']
  vault                        A1   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/log.md']
  vault                        A2   files=1 hunks=1 lines=6 ['store/.relate/manifest.json']
  vault                        A3   files=2 hunks=2 lines=11 ['store/.relate/manifest.json', 'store/log.md']
  vault                        A4   files=3 hunks=4 lines=14 ['store/.relate/manifest.json', 'store/Person/index.md', 'store/log.md']
  vault                        A5   files=2 hunks=3 lines=12 ['store/.relate/manifest.json', 'store/Person/Ada.md']
  vault                        A6   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/Person/Ada.md']
  vault                        A7   files=2 hunks=3 lines=10 ['store/.relate/manifest.json', 'store/log.md']
  vault                        A8   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/log.md']
  vault                        A9   files=3 hunks=4 lines=1598 ['store/.relate/manifest.json', 'store/Item/index.md', 'store/log.md']
  vault                        A10  files=2 hunks=2 lines=7 ['store/.relate/manifest.json', 'store/log.md']
  vault                        A11  files=3 hunks=3 lines=14 ['store/.relate/manifest.json', 'store/Person/Ada_L.md', 'store/log.md']
  vault                        A12  files=1 hunks=1 lines=2 ['store/.relate/manifest.json']
  vault                        B1   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/Person/Ada.md']
  vault                        B2   files=3 hunks=2 lines=7 ['store/.relate/manifest.json', 'store/Person/Cy.md', 'store/log.md']
  vault                        B3   files=2 hunks=3 lines=9 ['store/.relate/manifest.json', 'store/log.md']
  vault                        B4   files=3 hunks=4 lines=14 ['store/.relate/manifest.json', 'store/Person/index.md', 'store/log.md']
  vault                        B5   files=2 hunks=3 lines=13 ['store/.relate/manifest.json', 'store/Person/Ada.md']
  vault                        B6   files=2 hunks=3 lines=10 ['store/.relate/manifest.json', 'store/Person/Bob.md']
  vault                        C1   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/log.md']
  vault                        C2   files=1 hunks=1 lines=6 ['store/.relate/manifest.json']
  vault                        C3   files=2 hunks=3 lines=10 ['store/.relate/manifest.json', 'store/log.md']
  vault                        C4   files=2 hunks=2 lines=8 ['store/.relate/manifest.json', 'store/Person/Lovelace.md']
  vault                        C5   files=3 hunks=3 lines=24 ['store/.relate/manifest.json', 'store/Person/Ada2.md', 'store/log.md']
  vault                        C6   files=3 hunks=3 lines=12 ['store/.relate/manifest.json', 'store/Person/Lovelace.md', 'store/log.md']
  vault-no-sidecar             A1   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             A3   files=1 hunks=1 lines=3 ['store/log.md']
  vault-no-sidecar             A4   files=2 hunks=2 lines=4 ['store/Person/index.md', 'store/log.md']
  vault-no-sidecar             A5   files=1 hunks=1 lines=4 ['store/Person/Ada.md']
  vault-no-sidecar             A6   files=1 hunks=1 lines=4 ['store/Person/Ada.md']
  vault-no-sidecar             A7   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             A8   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             A9   files=2 hunks=2 lines=400 ['store/Item/index.md', 'store/log.md']
  vault-no-sidecar             A10  files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             A11  files=2 hunks=2 lines=6 ['store/Person/Ada_L.md', 'store/log.md']
  vault-no-sidecar             B1   files=1 hunks=1 lines=2 ['store/Person/Ada.md']
  vault-no-sidecar             B2   files=2 hunks=1 lines=2 ['store/Person/Cy.md', 'store/log.md']
  vault-no-sidecar             B3   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             B4   files=2 hunks=2 lines=4 ['store/Person/index.md', 'store/log.md']
  vault-no-sidecar             B5   files=1 hunks=1 lines=5 ['store/Person/Ada.md']
  vault-no-sidecar             B6   files=1 hunks=1 lines=2 ['store/Person/Bob.md']
  vault-no-sidecar             C1   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             C3   files=1 hunks=1 lines=2 ['store/log.md']
  vault-no-sidecar             C4   files=1 hunks=1 lines=2 ['store/Person/Lovelace.md']
  vault-no-sidecar             C5   files=2 hunks=1 lines=3 ['store/Person/Ada2.md', 'store/log.md']
  vault-no-sidecar             C6   files=3 hunks=3 lines=8 ['store/Person/Lovelace.md', 'store/Person/index.md', 'store/log.md']
  vault-no-sidecar-no-views    A5   files=1 hunks=1 lines=4 ['store/Person/Ada.md']
  vault-no-sidecar-no-views    A6   files=1 hunks=1 lines=4 ['store/Person/Ada.md']
  vault-no-sidecar-no-views    A11  files=1 hunks=1 lines=3 ['store/Person/Ada_L.md']
  vault-no-sidecar-no-views    B1   files=1 hunks=1 lines=2 ['store/Person/Ada.md']
  vault-no-sidecar-no-views    B2   files=1 hunks=0 lines=0 ['store/Person/Cy.md']
  vault-no-sidecar-no-views    B5   files=1 hunks=1 lines=5 ['store/Person/Ada.md']
  vault-no-sidecar-no-views    B6   files=1 hunks=1 lines=2 ['store/Person/Bob.md']
  vault-no-sidecar-no-views    C4   files=1 hunks=1 lines=2 ['store/Person/Lovelace.md']
  vault-no-sidecar-no-views    C5   files=1 hunks=0 lines=0 ['store/Person/Ada2.md']
  vault-no-sidecar-no-views    C6   files=1 hunks=1 lines=4 ['store/Person/Lovelace.md']
