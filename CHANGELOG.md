# Changelog

## Unreleased

### Changed

- **Breaking:** `Watcher::new` returns `Result<Watcher, watchit::Error>`, with an error if the
  platform watcher cannot start. It used to panic.
- `Watcher::watch` takes anything that is `AsRef<Path>`, not only `&str`.

### Added

- `Watcher::watch_recursive` watches a folder and everything below it.
- `Watcher::unwatch` stops watching one path.
