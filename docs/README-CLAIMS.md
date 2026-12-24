# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 10; 3 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 9; tested 9; untested 0.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `events_arrive_after_the_two_second_debounce` | yes | debounce 100 ms |
| `a_folder_watch_does_not_report_files_in_subfolders` | yes | folders watched recursively |
| `dropping_the_watcher_stops_the_callbacks` | yes | dropping leaks the watcher |
| `a_deleted_file_is_a_remove_event` | yes | watch is undone at once |
| `one_watcher_watches_two_paths` | yes | watch is undone at once |
