# Changelog

## [Unreleased]

- In 0.1.0 the README example did not compile; it now shows a callback that prints each result.

## 0.3.1 - 2026-12-27 (allocated by pm-assist; docs and tests)

- Docs reworded, two tests added, mutation record.

## 0.3.0 - 2026-12-26 (allocated by pm-assist; Breaking)

### Changed

- **Breaking:** `Watcher::new` returns `Result<Watcher, watchit::Error>`, with an error if the
  platform watcher cannot start. It used to panic.
- `Watcher::watch` takes anything that is `AsRef<Path>`, not only `&str`.

### Added

- `Watcher::watch_recursive` watches a folder and everything below it.
- `Watcher::unwatch` stops watching one path.
