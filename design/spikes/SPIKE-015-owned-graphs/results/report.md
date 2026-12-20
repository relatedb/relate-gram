## Series A to C

| Configuration | Clean and correct (of 16) | Caught (of 6) | Silent damage | False conflicts | Proposals | Owner commits | Rounds | States failing the check on the way |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| O1-property | 16 | 5 | B5 | – | 33 | 20 | 1 | 2 (A10, C5) |
| O1-hybrid | 16 | 6 | – | – | 33 | 20 | 1 | 2 (A10, C5) |
| O1-element | 11 | 6 | – | A2, A3, A11, C2, C6 | 33 | 20 | 1 | 2 (A10, C5) |
| O2-property | 16 | 5 | B5 | – | 15 | 15 | 1 | 0 (–) |
| O2-hybrid | 16 | 6 | – | – | 15 | 15 | 1 | 0 (–) |
| O2-element | 11 | 6 | – | A2, A3, A11, C2, C6 | 15 | 15 | 1 | 0 (–) |

## Every run

| Configuration | Scenario | Outcome | Proposals | Owner commits | Rounds | Failing states on the way | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1-property | A1 | clean and correct | 2 | 2 | 1 | 0 |  |
| O1-property | A2 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | A3 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-property | A8 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | A10 | clean and correct | 3 | 2 | 1 | 1 |  |
| O1-property | A11 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | A12 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | B1 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: role: base engineer, now lead, proposed manager |
| O1-property | B2 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.cy is gone |
| O1-property | B3 | check fails | 1 | 1 | 1 | 0 | dangling reference: projects.gram |
| O1-property | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | B5 | clean and wrong | 2 | 1 | 1 | 0 | loaded: ['people.ada', 'people.bob', 'people.cy', 'projects.gram', 'projects.relate'] |
| O1-property | B6 | reported to owner | 2 | 1 | 1 | 0 | pm on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O1-property | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | C2 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | C3 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-property | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-property | C5 | reported to owner | 3 | 2 | 1 | 1 | hr on b.p1: people.ada2 is gone |
| O1-property | C6 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-property | P5 | clean and correct | 2 | 2 | 1 | 2 |  |
| O1-property | P7 | ownership check fails | 1 | 1 | 1 | 0 | a changed graphs/people.gram |
| O1-property | D8 | check fails | 2 | 2 | 1 | 1 | dangling reference: people.ada |
| O1-hybrid | A1 | clean and correct | 2 | 2 | 1 | 0 |  |
| O1-hybrid | A2 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | A3 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-hybrid | A8 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | A10 | clean and correct | 3 | 2 | 1 | 1 |  |
| O1-hybrid | A11 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | A12 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | B1 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: role: base engineer, now lead, proposed manager |
| O1-hybrid | B2 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.cy is gone |
| O1-hybrid | B3 | check fails | 1 | 1 | 1 | 0 | dangling reference: projects.gram |
| O1-hybrid | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | B5 | reported to owner | 2 | 1 | 1 | 0 | pm on b.p1: staffing.w1 changed since proposed |
| O1-hybrid | B6 | reported to owner | 2 | 1 | 1 | 0 | pm on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O1-hybrid | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | C2 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | C3 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-hybrid | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-hybrid | C5 | reported to owner | 3 | 2 | 1 | 1 | hr on b.p1: people.ada2 is gone |
| O1-hybrid | C6 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-hybrid | P5 | clean and correct | 2 | 2 | 1 | 2 |  |
| O1-hybrid | P7 | ownership check fails | 1 | 1 | 1 | 0 | a changed graphs/people.gram |
| O1-hybrid | D8 | check fails | 2 | 2 | 1 | 1 | dangling reference: people.ada |
| O1-element | A1 | clean and correct | 2 | 2 | 1 | 0 |  |
| O1-element | A2 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.ada changed since proposed |
| O1-element | A3 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.ada changed since proposed |
| O1-element | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-element | A8 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-element | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | A10 | clean and correct | 3 | 2 | 1 | 1 |  |
| O1-element | A11 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.ada changed since proposed |
| O1-element | A12 | clean and correct | 2 | 1 | 1 | 0 |  |
| O1-element | B1 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.ada changed since proposed |
| O1-element | B2 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.cy is gone |
| O1-element | B3 | check fails | 1 | 1 | 1 | 0 | dangling reference: projects.gram |
| O1-element | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | B5 | reported to owner | 2 | 1 | 1 | 0 | pm on b.p1: staffing.w1 changed since proposed |
| O1-element | B6 | reported to owner | 2 | 1 | 1 | 0 | pm on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O1-element | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | C2 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.lovelace changed since proposed |
| O1-element | C3 | clean and correct | 1 | 1 | 1 | 0 |  |
| O1-element | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O1-element | C5 | reported to owner | 3 | 2 | 1 | 1 | hr on b.p1: people.ada2 is gone |
| O1-element | C6 | reported to owner | 2 | 1 | 1 | 0 | hr on b.p1: people.ada changed since proposed |
| O1-element | P5 | clean and correct | 2 | 2 | 1 | 2 |  |
| O1-element | P7 | ownership check fails | 1 | 1 | 1 | 0 | a changed graphs/people.gram |
| O1-element | D8 | check fails | 2 | 2 | 1 | 1 | dangling reference: people.ada |
| O2-property | A1 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A2 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A3 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A8 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | A10 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A11 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | A12 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | B1 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: role: base engineer, now lead, proposed manager |
| O2-property | B2 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.cy is gone |
| O2-property | B3 | check fails | 0 | 0 | 0 | 0 | dangling reference: projects.gram |
| O2-property | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | B5 | clean and wrong | 1 | 1 | 1 | 0 | loaded: ['people.ada', 'people.bob', 'people.cy', 'projects.gram', 'projects.relate'] |
| O2-property | B6 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O2-property | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | C2 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-property | C3 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-property | C5 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada2 is gone |
| O2-property | C6 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A1 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A2 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A3 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A8 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | A10 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A11 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | A12 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | B1 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: role: base engineer, now lead, proposed manager |
| O2-hybrid | B2 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.cy is gone |
| O2-hybrid | B3 | check fails | 0 | 0 | 0 | 0 | dangling reference: projects.gram |
| O2-hybrid | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | B5 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: staffing.w1 changed since proposed |
| O2-hybrid | B6 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O2-hybrid | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | C2 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-hybrid | C3 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-hybrid | C5 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada2 is gone |
| O2-hybrid | C6 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | A1 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | A2 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada changed since proposed |
| O2-element | A3 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada changed since proposed |
| O2-element | A4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | A5 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | A6 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | A7 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | A8 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | A9 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | A10 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | A11 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada changed since proposed |
| O2-element | A12 | clean and correct | 1 | 1 | 1 | 0 |  |
| O2-element | B1 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada changed since proposed |
| O2-element | B2 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.cy is gone |
| O2-element | B3 | check fails | 0 | 0 | 0 | 0 | dangling reference: projects.gram |
| O2-element | B4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | B5 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: staffing.w1 changed since proposed |
| O2-element | B6 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: dst: base projects.relate, now projects.gram, proposed people.cy |
| O2-element | C1 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | C2 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.lovelace changed since proposed |
| O2-element | C3 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | C4 | clean and correct | 0 | 0 | 0 | 0 |  |
| O2-element | C5 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada2 is gone |
| O2-element | C6 | reported to owner | 1 | 1 | 1 | 0 | a on b.p1: people.ada changed since proposed |
| O1-property-absent-hr | P4 | pending | 2 | 1 | 5 | 0 | pending: a.p1 |
| O1-property-absent-hr-escalate | P4 | clean and correct | 2 | 2 | 2 | 0 |  |
