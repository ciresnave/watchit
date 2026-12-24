# watchit roadmap

1. `Watcher::new` panics if the platform watcher cannot start; return a `Result`.
2. `watch` takes `&str`; take `impl AsRef<Path>`.
3. There is no way to stop watching one file, or to watch a folder recursively.
