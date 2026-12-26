# Mutation record

## At `7b8c575`

2026-12-26, cargo-mutants. 15 tests (`cargo test -- --list`: 12 unit tests and 3 doc tests).
4 mutants: 4 caught, 0 missed, 0 unviable, 0 timeouts (300 s limit). Baseline passed.

## At `77e7343`

2026-12-25, cargo-mutants. 13 tests (CI log: 10 unit tests and 3 doc tests). 4 mutants: 4 caught,
0 missed, 0 unviable, 0 timeouts. Baseline passed.

## Earlier run

2026-12-24, commit `505915a3ceb12c56a9e68b53674c5a2085a6de5f`, cargo-mutants.

- 8 tests (`cargo test -- --list`); 1 mutant listed by cargo-mutants (`Watcher::watch`).
- Baseline passed. 1 caught, 0 missed, 0 unviable, 0 timeout.
- cargo-mutants does not mutate functions named `new`.
