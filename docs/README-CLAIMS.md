# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 10; 3 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 9; tested 9; untested 0.
- After the ROADMAP rows (new behaviour): 13 claims; tested 12; untested 1.
- After ROADMAP row 1 (2026-12-26): 15 claims; tested 14; untested 1.

Untested:

- `Watcher::new` returns an error if the platform watcher cannot start: a test cannot make it fail.

## Claims and their tests (2026-12-27)

This table replaces the totals above as the current list.

| Claim                                                     | Test, or why none                                                                                 |
| --------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| a change to a watched path runs the callback              | `reports_a_write_to_a_watched_file`                                                               |
| built on notify, tested on Linux, macOS and Windows       | manifest and CI workflow (no test)                                                                |
| the first example and `?`                                 | compiled as a doctest, not run                                                                    |
| exported names                                            | compiled by the doctests and tests; `DebouncedEvent` is not named through the public path         |
| events have `kind` and `paths`                            | a_deleted_file_is_a_remove_event, a_renamed_file_is_reported_under_its_new_name                   |
| matching notify types needs notify 9                      | no test                                                                                           |
| a callback closure is `FnMut`, `Send`, `'static`          | compiled only                                                                                     |
| a channel sender is a handler                             | `a_channel_sender_is_a_handler`                                                                   |
| the callback runs on a background thread                  | `the_callback_runs_on_another_thread_and_gets_notify_kinds`                                       |
| watch the folder for programs that replace files          | `a_folder_watch_sees_a_file_saved_by_replacing_it`                                                |
| events arrive no sooner than 2 seconds after a change     | `events_arrive_after_the_two_second_debounce`                                                     |
| the 2 seconds cannot be changed                           | no test: there is no API to call                                                                  |
| the callback gets events or errors                        | events only; no test delivers an error                                                            |
| `new` returns an error if the watcher cannot start        | no test: the failure cannot be forced                                                             |
| paths are `AsRef<Path>`; methods return `watchit::Error`  | compiled only                                                                                     |
| a watched path may be a file or a folder                  | reports_a_write_to_a_watched_file, a_folder_watch_does_not_report_files_in_subfolders             |
| a missing path is an error                                | `a_missing_file_is_an_error`                                                                      |
| direct entries only; `watch_recursive` reports subfolders | a_folder_watch_does_not_report_files_in_subfolders, a_recursive_watch_reports_files_in_subfolders |
| `unwatch`                                                 | unwatch_stops_one_path_and_keeps_the_others, unwatching_an_unwatched_path_is_an_error             |
| dropping the watcher stops the callbacks                  | `dropping_the_watcher_stops_the_callbacks`                                                        |
| a relative path is resolved against the current directory | `a_relative_path_is_resolved_against_the_current_directory`                                       |
| a renamed file is reported under its new name             | `a_renamed_file_is_reported_under_its_new_name`                                                   |
| Rust 1.91 or newer                                        | CI msrv job                                                                                       |

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test                                                        | Failed | Break                              |
| ----------------------------------------------------------- | ------ | ---------------------------------- |
| `events_arrive_after_the_two_second_debounce`               | yes    | debounce 100 ms                    |
| `a_folder_watch_does_not_report_files_in_subfolders`        | yes    | folders watched recursively        |
| `dropping_the_watcher_stops_the_callbacks`                  | yes    | dropping leaks the watcher         |
| `a_deleted_file_is_a_remove_event`                          | yes    | watch is undone at once            |
| `one_watcher_watches_two_paths`                             | yes    | watch is undone at once            |
| `a_recursive_watch_reports_files_in_subfolders`             | yes    | recursive watch made non-recursive |
| `unwatch_stops_one_path_and_keeps_the_others`               | yes    | `unwatch` does nothing             |
| `unwatching_an_unwatched_path_is_an_error`                  | yes    | `unwatch` does nothing             |
| `a_relative_path_is_resolved_against_the_current_directory` | yes    | watch is undone at once            |
| `a_renamed_file_is_reported_under_its_new_name`             | yes    | watch is undone at once            |
| `a_channel_sender_is_a_handler`                             | yes    | watch does nothing                 |
