# WatchIt! :eye:

We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is built on [notify](https://crates.io/crates/notify); its tests run on Linux, macOS and Windows.

## Usage

Add watchit to your cargo.toml:

```toml
[dependencies]
    watchit = "0.3"
```

Create a watcher with a callback, then add the files to watch:

```rust,no_run
use watchit::Watcher;

let mut watcher = Watcher::new(|result| println!("{result:?}")).unwrap();
watcher.watch("file.txt").unwrap();
// Events arrive while `watcher` is alive.
std::thread::park();
```

## Reading events

The callback gets a `DebounceEventResult`, which is
`Result<Vec<DebouncedEvent>, Vec<watchit::Error>>`. All three types are exported by `watchit`.
Each event has `kind` (test it with `is_create()`, `is_modify()` or `is_remove()`) and `paths`.

```rust,no_run
use watchit::{DebounceEventResult, Watcher};

let mut watcher = Watcher::new(|result: DebounceEventResult| match result {
    Ok(events) => {
        for event in events {
            let ours = event.paths.iter().any(|p| p.ends_with("app.toml"));
            if ours && (event.kind.is_create() || event.kind.is_modify()) {
                println!("reload the config");
            }
        }
    }
    Err(errors) => eprintln!("watch errors: {errors:?}"),
})
.unwrap();
watcher.watch("config").unwrap(); // the folder that holds app.toml
watcher.watch("plugins").unwrap(); // call `watch` once for each path
std::thread::park();
```

The callback must be `FnMut`, `Send` and `'static`, and runs on a background thread.
Some programs save a file by replacing it, so watch the folder, as above, rather than the file.
The 2 seconds cannot be changed.

## Behaviour

- Events are collected for 2 seconds before the callback gets them, so expect that delay.
- The callback receives a `DebounceEventResult`: a list of events, or a list of errors.
- `Watcher::new` returns an error if the platform watcher cannot start.
- `watch`, `watch_recursive` and `unwatch` take anything that is `AsRef<Path>`.
- `watch` and `watch_recursive` return an error for a path that does not exist.
- Watching a folder reports changes to its direct entries, not to files in its subfolders.
  `watch_recursive` reports the subfolders too.
- `unwatch` stops one path and keeps the others; it is an error for a path not being watched.
- What happens when watched paths overlap (the same path twice, or a folder inside a folder
  watched recursively) is unspecified.
- Dropping the `Watcher` stops the callbacks.
