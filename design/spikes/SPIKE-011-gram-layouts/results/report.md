| Layout | clean of 16 | false conflicts | B: caught of 6 | B: missed | C3 |
| --- | --- | --- | --- | --- | --- |
| line | 5 | A2, A3, A4, A5, A6, A8, A10, A11, C1, C2, C6 | 5 | B3 | WRONG |
| line-hash | 4 | A1, A2, A3, A5, A6, A8, A9, A10, A11, C1, C2, C6 | 5 | B3 | WRONG |
| line-spaced | 6 | A2, A3, A4, A5, A6, A10, A11, C1, C2, C6 | 5 | B3 | WRONG |
| line-spaced-hash | 7 | A2, A3, A5, A6, A9, A11, C1, C2, C6 | 5 | B3 | WRONG |
| line-grouped-spaced | 6 | A2, A3, A4, A5, A6, A7, A10, A11, C2, C6 | 6 | - | c |
| props | 9 | A2, A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | WRONG |
| props-lead | 9 | A2, A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | WRONG |
| props-lead-hash | 9 | A2, A5, A6, A9, A11, C1, C6 | 4 | B3, B5 | WRONG |
| props-sorted | 10 | A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | WRONG |
| props-lead-sorted | 10 | A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | WRONG |
| props-lead-sorted-spaced | 11 | A4, A5, A6, A11, C1 | 4 | B3, B5 | WRONG |
| file-per-element | 11 | A2, A3, A11, C2, C6 | 5 | B3 | WRONG |
| file-per-node | 9 | A2, A3, A5, A6, A11, C2, C6 | 5 | B3 | WRONG |
| file-per-element-props | 15 | A11 | 4 | B3, B5 | WRONG |

| Layout | lines | grep id → whole element (of 10) | head -n K parses (of 30) | split -l 5 pieces parse | cat of two halves | lines added: node / rel |
| --- | --- | --- | --- | --- | --- | --- |
| line | 80 in 1 file(s) | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| line-hash | 80 in 1 file(s) | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| line-spaced | 159 in 1 file(s) | 10 | 30 | 32 of 32 | yes | 2 / 2 |
| line-spaced-hash | 159 in 1 file(s) | 10 | 30 | 32 of 32 | yes | 2 / 2 |
| line-grouped-spaced | 159 in 1 file(s) | 10 | 30 | 32 of 32 | yes | 2 / 2 |
| props | 439 in 1 file(s) | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-lead | 439 in 1 file(s) | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-lead-hash | 439 in 1 file(s) | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-sorted | 439 in 1 file(s) | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-lead-sorted | 439 in 1 file(s) | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-lead-sorted-spaced | 638 in 1 file(s) | 0 | 9 | 8 of 128 | yes | 7 / 5 |
| file-per-element | 80 in 80 file(s) | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| file-per-node | 80 in 40 file(s) | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| file-per-element-props | 480 in 80 file(s) | 0 | 4 | 40 of 96 | yes | 5 / 3 |
