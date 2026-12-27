# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 10; 3 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 9; tested 9; untested 0.
- After the ROADMAP rows (new behaviour): 13 claims; tested 12; untested 1.
- After ROADMAP row 1 (2026-12-26): 15 claims; tested 14; untested 1.

Untested:

- `Watcher::new` returns an error if the platform watcher cannot start: a test cannot make it fail.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `events_arrive_after_the_two_second_debounce` | yes | debounce 100 ms |
| `a_folder_watch_does_not_report_files_in_subfolders` | yes | folders watched recursively |
| `dropping_the_watcher_stops_the_callbacks` | yes | dropping leaks the watcher |
| `a_deleted_file_is_a_remove_event` | yes | watch is undone at once |
| `one_watcher_watches_two_paths` | yes | watch is undone at once |
| `a_recursive_watch_reports_files_in_subfolders` | yes | recursive watch made non-recursive |
| `unwatch_stops_one_path_and_keeps_the_others` | yes | `unwatch` does nothing |
| `unwatching_an_unwatched_path_is_an_error` | yes | `unwatch` does nothing |
| `a_relative_path_is_resolved_against_the_current_directory` | yes | watch is undone at once |
| `a_renamed_file_is_reported_under_its_new_name` | yes | watch is undone at once |
