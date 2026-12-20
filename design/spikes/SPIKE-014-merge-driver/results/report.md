| Configuration | Clean and correct (of 16) | Real conflicts caught (of 8) | Silent damage | Conflict lines, B1–B6 and C5 |
| --- | --- | --- | --- | --- |
| line | 5 | 8 | – | 10 |
| line+driver | 15 | 7 | B5 | 12 |
| line+driver+renames-exact | 16 | 7 | B5 | 12 |
| line+driver+renames-similar | 16 | 6 | B5, R1 | 12 |
| props-lead-sorted | 10 | 7 | B5 | 18 |
| props-lead-sorted+driver | 15 | 7 | B5 | 40 |
| props-lead-sorted+driver+renames-exact | 16 | 7 | B5 | 40 |
| props-lead-sorted+driver+renames-similar | 16 | 6 | B5, R1 | 40 |
| file-per-element-props | 15 | 7 | B5 | 6 |
| file-per-element-props+driver | 15 | 7 | B5 | 30 |
| file-per-element-props+driver+renames-exact | 16 | 7 | B5 | 30 |
| file-per-element-props+driver+renames-similar | 16 | 7 | B5 | 30 |

| Configuration | A1 | A2 | A3 | A4 | A5 | A6 | A7 | A8 | A9 | A10 | A11 | A12 | B1 | B2 | B3 | B4 | B5 | B6 | C1 | C2 | C3 | C4 | C5 | C6 | R1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| line | ok | git | git | git | git | git | ok | git | ok | git | git | ok | git | git | chk | git | git | git | git | git | chk | ok | git | git | git |
| line+driver | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | git | git | ok | git | ok | git |
| line+driver+renames-exact | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | ok | ok | ok | git | ok | git |
| line+driver+renames-similar | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | ok | ok | ok | git | ok | WRONG |
| props-lead-sorted | ok | ok | ok | git | git | git | ok | ok | ok | ok | git | ok | git | git | chk | git | WRONG | git | git | ok | chk | ok | git | git | git |
| props-lead-sorted+driver | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | git | git | ok | git | ok | git |
| props-lead-sorted+driver+renames-exact | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | ok | ok | ok | git | ok | git |
| props-lead-sorted+driver+renames-similar | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | git | git | WRONG | git | ok | ok | ok | ok | git | ok | WRONG |
| file-per-element-props | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | ok | git | git | chk | git | WRONG | git | ok | ok | chk | ok | git | ok | git |
| file-per-element-props+driver | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | chk | git | WRONG | git | ok | git | chk | ok | git | ok | git |
| file-per-element-props+driver+renames-exact | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | chk | git | WRONG | git | ok | ok | chk | ok | git | ok | git |
| file-per-element-props+driver+renames-similar | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | ok | git | git | chk | git | WRONG | git | ok | ok | chk | ok | git | ok | git |

| Scheme | line (of 9) | line+driver (of 9) | line+driver+renames-exact (of 9) | line+driver+renames-similar (of 9) |
| --- | --- | --- | --- | --- |
| sequential | 3 | 4 | 4 | 4 |
| written | 3 | 8 | 8 | 8 |
| key-name | 3 | 5 | 5 | 7 |
| random | 2 | 9 | 9 | 9 |
| hier-prefix | 1 | 9 | 9 | 9 |

| sequential | line | git | dedup | git | git | dedup | git | git | ok | git |
| sequential | line+driver | git | dedup | git | git | dedup | git | ok | ok | git |
| sequential | line+driver+renames-exact | git | dedup | git | git | dedup | git | ok | ok | git |
| sequential | line+driver+renames-similar | git | dedup | git | git | dedup | git | ok | ok | git |
| written | line | git | dedup | git | git | dedup | git | git | ok | git |
| written | line+driver | ok | dedup | git | ok | dedup | ok | ok | ok | ok |
| written | line+driver+renames-exact | ok | dedup | git | ok | dedup | ok | ok | ok | ok |
| written | line+driver+renames-similar | ok | dedup | git | ok | dedup | ok | ok | ok | ok |
| key-name | line | git | dedup | git | git | dedup | ok | git | chk | git |
| key-name | line+driver | ok | dedup | git | git | dedup | ok | git | git | ok |
| key-name | line+driver+renames-exact | ok | dedup | git | git | dedup | ok | git | git | ok |
| key-name | line+driver+renames-similar | ok | dedup | git | git | dedup | ok | ok | ok | ok |
| random | line | git | git | git | ok | ok | git | git | git | git |
| random | line+driver | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| random | line+driver+renames-exact | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| random | line+driver+renames-similar | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| hier-prefix | line | git | git | git | git | git | git | git | ok | git |
| hier-prefix | line+driver | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| hier-prefix | line+driver+renames-exact | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| hier-prefix | line+driver+renames-similar | ok | ok | ok | ok | ok | ok | ok | ok | ok |
