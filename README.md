# WatchIt! :eye:

We've got our eyes on your files. WatchIt will run your callback when a file changes. It's easy to use and simple to understand. WatchIt is built on [notify](https://crates.io/crates/notify); its tests run on Linux, macOS and Windows.

## Usage

Add watchit to your `Cargo.toml`:

```toml
[dependencies]
    watchit = "0.3"
```

Create a watcher with a callback, then add the files to watch:

```rust,no_run
use watchit::Watcher;

fn main() -> Result<(), watchit::Error> {
    let mut watcher = Watcher::new(|result| println!("{result:?}"))?;
    watcher.watch("config")?; // a folder that exists
    // Events arrive while `watcher` is alive.
    loop {
        std::thread::park(); // may wake on its own, hence the loop
    }
}
```

## Reading events

The callback gets a `DebounceEventResult`, which is
`Result<Vec<DebouncedEvent>, Vec<watchit::Error>>`. `watchit` exports `Watcher`, `DebounceEventHandler`,
`DebounceEventResult`, `DebouncedEvent` and `Error`, and the code here needs no other dependency. Each event is a `notify` event with the time it was seen; read its
`kind` (test it with `is_create()`, `is_modify()` or `is_remove()`; there are other kinds) and
`paths` fields, as on [`notify::Event`](https://docs.rs/notify/9/notify/event/struct.Event.html).
To match on `notify::EventKind` or `notify::ErrorKind` themselves, also depend on `notify = "9"`.
The next example goes inside a function, such as `main` above.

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
loop {
    std::thread::park();
}
```

A callback closure must be `FnMut(DebounceEventResult)`, `Send` and `'static`, and runs on a background
thread. `Watcher::new` takes any `DebounceEventHandler`; a `std::sync::mpsc::Sender<DebounceEventResult>`
is one too.
Some programs save a file by replacing it, so watch the folder that holds it, as above, rather than
the file.

## Behaviour

- The debouncer is set to 2 seconds: the callback gets events no sooner than that after a change,
  so expect the delay. It cannot
  be changed. The exact timing, and how repeated changes are grouped, are up to
  `notify-debouncer-full`.
- The callback receives a `DebounceEventResult`: a list of events, or a list of errors.
- `Watcher::new` returns an error if the platform watcher cannot start.
- `watch`, `watch_recursive` and `unwatch` take anything that is `AsRef<Path>` and return
  `Result<(), watchit::Error>`. `watchit::Error` is `notify::Error`, a standard error type, so `?`
  works. Its kinds are listed for [`notify::Error`](https://docs.rs/notify/9/notify/struct.Error.html).
- All three take `&mut self`. A watched path may be a file or a folder.
- `watch` and `watch_recursive` return an error for a path that does not exist.
- Watching a folder reports changes to its direct entries, not to files in its subfolders.
  `watch_recursive` reports the subfolders too.
- `unwatch` stops one path and keeps the others; it is an error for a path not being watched.
- What happens when watched paths overlap (the same path twice, or a folder inside a folder
  watched recursively) is unspecified.
- Dropping the `Watcher` stops the callbacks.
- A relative path is resolved against the current directory.
- A file renamed inside a watched folder shows up in `event.paths` under its new name. The event's
  `kind`, and whether the old name appears, depend on the platform.
- Unspecified: whether `event.paths` are absolute, what a watch does after its path is deleted or
  renamed, whether watching goes on
  after an `Err`, which errors arrive there, whether a list of events can be empty, whether a change
  to a watched folder itself is reported, and what `watch_recursive` does with a file.
- Needs Rust 1.91 or newer.
