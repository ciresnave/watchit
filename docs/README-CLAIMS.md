# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 10; 3 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 9; tested 9; untested 0.

Known-bad check: the remove-event test fails when the watch is undone. The other tests were not checked that way.
